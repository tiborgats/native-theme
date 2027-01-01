use std::cell::RefCell;
use std::rc::Rc;

use iced_core::keyboard::key;
use iced_core::layout::Layout;
use iced_core::text::LineHeight;
use iced_core::time::{Duration, Instant};
use iced_core::window::RedrawRequest;
use iced_core::{
    Color, Element, Event, Pixels, Point, Rectangle, Size, Theme, Vector, keyboard, mouse,
};
use native_theme::{ListRule, MotionPreference, Preset, ThemeContext};

use super::*;
use crate::paint::paint_part;
use crate::widgets::Icon;
use crate::widgets::drop_down::tests::{key_event, near, over, send, send_told};
use crate::widgets::rows::content;
use crate::widgets::text_field::tests::{
    El, Swatch, TestResult, Window, assert_focus_fades_from_the_hovered_line, kde, lined,
};

const SIZE: Size = Size::new(300.0, 200.0);
const ID: &str = "list";

type Chosen = Rc<RefCell<Vec<usize>>>;

/// A label of 14 px on a line of 18, as a 10 pt Noto Sans line is (K173).
fn label(text: &str) -> El<'_> {
    iced_widget::text(text)
        .size(Pixels(14.0))
        .line_height(LineHeight::Absolute(Pixels(18.0)))
        .into()
}

/// A 16 px square svg.
fn square() -> svg::Handle {
    svg::Handle::from_memory(
        b"<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'>\
          <rect width='16' height='16' fill='black'/></svg>"
            .as_slice(),
    )
}

/// The list of `r` of `rows` at the window's top-left corner, `height`
/// high, the one at `selected` chosen, each choice pushed to the list
/// returned.
fn list_of(
    r: &ResolvedTheme,
    rows: Vec<ListRow<'static, (), iced::Renderer>>,
    selected: Option<usize>,
    height: Length,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let list = List::new(r, rows, selected, move |i| push.borrow_mut().push(i))?
        .height(height)
        .id(widget::Id::new(ID));
    let element: Element<'static, (), Theme, iced::Renderer> = list.into();
    Ok((Window::new(element, SIZE)?, chosen))
}

/// `count` rows of [`label`], the one at `selected` chosen.
fn rows_of(
    r: &ResolvedTheme,
    count: usize,
    selected: Option<usize>,
    height: Length,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    list_of(
        r,
        (0..count).map(|_| ListRow::new(label("Row"))).collect(),
        selected,
        height,
    )
}

/// The list's box and each node of its rows.
fn nodes<'w>(window: &'w Window<'_>) -> (Rectangle, Vec<Layout<'w>>) {
    let list = Layout::new(&window.node);
    (
        list.bounds(),
        content(list)
            .map(|rows| rows.children().collect())
            .unwrap_or_default(),
    )
}

/// The pixel at logical `(x, y)` of a scale 1 shot.
pub(crate) fn px(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> Option<[u8; 3]> {
    window.pixel(shot, 1.0, x as u32, y as u32)
}

fn at(point: Point) -> mouse::Cursor {
    mouse::Cursor::Available(point)
}

fn press() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

/// The window drawn at scale 1 over white with the pointer at `cursor`.
pub(crate) fn shot_at(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    let viewport = Rectangle::with_size(window.size);
    shot_within(window, cursor, viewport)
}

/// [`shot_at`], the list drawn in what shows `viewport` of it.
fn shot_within(window: &mut Window<'_>, cursor: mouse::Cursor, viewport: Rectangle) -> Vec<u8> {
    use iced::advanced::renderer::Headless as _;
    use iced_core::Renderer as _;
    window.renderer.reset(Rectangle::with_size(window.size));
    window.element.as_widget().draw(
        &window.tree,
        &mut window.renderer,
        &Theme::Light,
        &iced_core::renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&window.node),
        cursor,
        &viewport,
    );
    let physical = Size::new(window.size.width as u32, window.size.height as u32);
    window.renderer.screenshot(physical, 1.0, Color::WHITE)
}

/// A part's fill, where stated as one colour.
fn fill(part: &native_theme::PartStyle) -> Result<Color, Box<dyn std::error::Error>> {
    Ok(crate::fill_of(part, "fill")?.ok_or("no fill")?)
}

/// kde-breeze's list rows (K150, K154, D42): the first row's top 2 inside
/// the list's edge, the line and the frame's padding; a row of text 24
/// high, a row with a 16 px icon 26.
#[test]
fn kde_rows_are_24_and_26_with_an_icon() -> TestResult {
    let r = kde();
    let rows = vec![
        ListRow::new(label("Plain")),
        ListRow::new(label("Icon")).icon(Icon::in_text_color(square())),
    ];
    let (window, _) = list_of(&r, rows, None, Length::Shrink)?;
    let (list, nodes) = nodes(&window);
    let (Some(plain), Some(icon)) = (nodes.first(), nodes.get(1)) else {
        return Err("no rows".into());
    };
    let (plain, icon) = (plain.bounds(), icon.bounds());
    assert_eq!(plain.y - list.y, 2.0, "inside the line and the padding");
    assert_eq!(plain.height, 24.0);
    assert_eq!(icon.y, plain.y + plain.height, "rows touch");
    assert_eq!(icon.height, 26.0);
    assert_eq!(
        list.height,
        2.0 + 24.0 + 26.0 + 2.0,
        "the frame round its rows"
    );
    Ok(())
}

/// A row's icon stands `list.icon_inset` (5) from the row's side, the text
/// `list.icon_text_gap` (7) after the 16 px icon (K153, K154); a row of
/// text alone has its text at the row's padding (6).
#[test]
fn a_rows_icon_and_text_stand_at_the_insets() -> TestResult {
    let r = kde();
    let rows = vec![
        ListRow::new(label("Icon")).icon(Icon::in_text_color(square())),
        ListRow::new(label("Plain")),
    ];
    let (window, _) = list_of(&r, rows, None, Length::Shrink)?;
    let (_, nodes) = nodes(&window);
    let (Some(first), Some(second)) = (nodes.first(), nodes.get(1)) else {
        return Err("no rows".into());
    };
    let row = first.bounds();
    let parts: Vec<Rectangle> = first.children().map(|n| n.bounds()).collect();
    let (Some(text), Some(icon)) = (parts.first(), parts.get(1)) else {
        return Err("no label or icon".into());
    };
    assert_eq!(icon.x - row.x, 5.0);
    assert_eq!(icon.width, 16.0);
    assert_eq!(text.x - row.x, 5.0 + 16.0 + 7.0);
    assert_eq!(icon.y - row.y, 5.0, "centred down the 26 px row");
    let plain = second.children().next().ok_or("no label")?.bounds();
    assert_eq!(plain.x - second.bounds().x, 6.0);
    Ok(())
}

/// From right to left a row's icon and label are mirrored.
#[test]
fn a_row_from_right_to_left_is_mirrored() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let rows = vec![ListRow::new(label("Icon")).icon(Icon::in_text_color(square()))];
    let (window, _) = list_of(&r, rows, None, Length::Shrink)?;
    let (_, nodes) = nodes(&window);
    let first = nodes.first().ok_or("no row")?;
    let row = first.bounds();
    let parts: Vec<Rectangle> = first.children().map(|n| n.bounds()).collect();
    let (Some(text), Some(icon)) = (parts.first(), parts.get(1)) else {
        return Err("no label or icon".into());
    };
    assert_eq!(row.x + row.width - (icon.x + icon.width), 5.0);
    assert_eq!(row.x + row.width - (text.x + text.width), 5.0 + 16.0 + 7.0);
    Ok(())
}

/// A row with an icon where the theme states no icon size or gap: the
/// list is not built, the home named (Settled 1).
#[test]
fn an_icon_without_a_stated_size_is_unmapped() -> TestResult {
    let mut r = kde();
    r.list.icon_size = None;
    let rows = vec![ListRow::new(label("Icon")).icon(Icon::in_text_color(square()))];
    let err = List::<(), iced::Renderer>::new(&r, rows, None, |_| ()).err();
    assert_eq!(err, Some(Unmapped("list.icon_size")));
    let mut r = kde();
    r.list.icon_text_gap = None;
    let rows = vec![ListRow::new(label("Icon")).icon(Icon::in_text_color(square()))];
    let err = List::<(), iced::Renderer>::new(&r, rows, None, |_| ()).err();
    assert_eq!(err, Some(Unmapped("list.icon_text_gap")));
    let plain = vec![ListRow::new(label("Plain"))];
    assert!(List::<(), iced::Renderer>::new(&r, plain, None, |_| ()).is_ok());
    Ok(())
}

/// A hovered row is outlined in a line other than its fill (K143); a
/// selected one's outline is its fill (D38), so its edge and its inside
/// are one colour.
#[test]
fn hovered_and_selected_rows_are_outlined() -> TestResult {
    let r = kde();
    let (mut window, _) = rows_of(&r, 3, Some(0), Length::Shrink)?;
    let (_, nodes) = nodes(&window);
    let (Some(selected), Some(hovered)) = (nodes.first(), nodes.get(1)) else {
        return Err("no rows".into());
    };
    let (selected, hovered) = (selected.bounds(), hovered.bounds());
    let shot = shot_at(&mut window, at(hovered.center()));
    // The highlight's edge: the margin's first column in, the middle down.
    let edge = |row: Rectangle| (row.x + 1.0, row.center_y());
    let inside = |row: Rectangle| (row.x + 4.0, row.center_y());
    let (ex, ey) = edge(hovered);
    let (ix, iy) = inside(hovered);
    assert_ne!(
        px(&window, &shot, ex, ey),
        px(&window, &shot, ix, iy),
        "hovered"
    );
    let (ex, ey) = edge(selected);
    let (ix, iy) = inside(selected);
    assert_eq!(
        px(&window, &shot, ex, ey),
        px(&window, &shot, ix, iy),
        "selected"
    );
    Ok(())
}

/// kde-more.md K310 (M33), scale 2: in kde-breeze dark, a list without the
/// focus, the pointer on row 1, the hover box stands 1 logical px (2
/// device px) inside the row, its line 2 device px #1a3849 to #1a3b4d,
/// its fill #16232b, each within 2 a channel; device column 1 is the
/// view's ground #141618.
#[test]
fn the_hover_at_scale_2_is_breezes() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let scale = 2.0_f32;
    let (mut window, _) = rows_of(&r, 3, None, Length::Fill)?;
    let row = nodes(&window).1.get(1).ok_or("no row")?.bounds();
    let cursor = at(row.center());
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: row.center(),
    });
    let _ = send(&mut window, moved, cursor);
    let shot = window.shot_under(scale, cursor);
    let device = Point::new(row.x * scale, row.center_y() * scale);
    let (x, y) = (device.x.round() as u32, device.y as u32);
    let column = |dx: u32| window.pixel(&shot, scale, x + dx, y);
    let line = |got: Option<[u8; 3]>| {
        apart(got, Some([0x1a, 0x38, 0x49])) <= 2 || apart(got, Some([0x1a, 0x3b, 0x4d])) <= 2
    };
    assert!(
        apart(column(1), Some([0x14, 0x16, 0x18])) <= 2,
        "{:?}",
        column(1)
    );
    assert!(
        line(column(2)) && line(column(3)),
        "{:?}",
        [column(2), column(3)]
    );
    assert!(
        apart(column(6), Some([0x16, 0x23, 0x2b])) <= 2,
        "{:?}",
        column(6)
    );
    Ok(())
}

/// Probe G9 (K451): below scale 1 KDE's list clips a row's hover box to
/// the item's rect less 1 on each side, snapped to device pixels: at 0.5 a
/// hovered row whose top device row holds the logical pixel above the
/// clip's top draws nothing there, the view's ground #141618 showing (in
/// kde-breeze dark, the view without the focus), and its hover box on the
/// device row the clip starts on.
#[test]
fn below_one_a_rows_hover_box_is_cut_to_the_row_less_one() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let scale = 0.5_f32;
    let rows: Vec<_> = (0..3).map(|_| ListRow::new(label("Row"))).collect();
    let list = List::new(&r, rows, None, |_| ())?.id(widget::Id::new(ID));
    let element: Element<'static, (), Theme, iced::Renderer> = list.into();
    let element = crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, element);
    let mut window = Window::new(element, SIZE)?;
    let rows: Vec<Rectangle> = nodes(&window).1.iter().map(|row| row.bounds()).collect();
    let device = |y: f32| (f64::from(scale) * f64::from(y)).round() as u32;
    // Past the first row, whose top device row the frame's line takes.
    let row = (rows.iter().skip(1))
        .find(|row| device(row.y + 1.0) > device(row.y))
        .ok_or("no row whose clip starts a device row lower")?;
    let cursor = at(row.center());
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: row.center(),
    });
    let _ = send(&mut window, moved, cursor);
    let shot = window.shot_under(scale, cursor);
    let x = (row.center_x() * scale) as u32;
    let ground = Some([0x14, 0x16, 0x18]);
    let top = window.pixel(&shot, scale, x, device(row.y));
    assert!(apart(top, ground) <= 2, "the row's top device row: {top:?}");
    let first = window.pixel(&shot, scale, x, device(row.y + 1.0));
    assert!(
        apart(first, ground) > 2,
        "the clip's first device row: {first:?}"
    );
    Ok(())
}

/// The cut of probe G9 is the row's highlight box, the theme's highlight
/// margins: adwaita's list highlight states none, so below scale 1 its
/// selected row's fill reaches the device row the row's top lies in, where
/// kde-breeze's (margin 1) leaves the view's ground.
#[test]
fn below_one_a_highlight_without_margins_is_not_cut() -> TestResult {
    let mut tried = 0;
    for (scale, selected) in [0.5_f32, 0.75, 0.6]
        .into_iter()
        .flat_map(|scale| (1..3).map(move |selected| (scale, selected)))
    {
        let device = |y: f32| (f64::from(scale) * f64::from(y)).round() as u32;
        let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let ground = fill(&r.list.container(WidgetState::NONE))?;
        let chosen = fill(
            &r.list
                .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
        )?;
        assert_ne!(ground, chosen);
        let rows: Vec<_> = (0..3).map(|_| ListRow::new(label("Row"))).collect();
        let list = List::new(&r, rows, Some(selected), |_| ())?.id(widget::Id::new(ID));
        let element: Element<'static, (), Theme, iced::Renderer> = list.into();
        let element = crate::widgets::window_scale(Some(scale), element);
        let mut window = Window::new(element, SIZE)?;
        let row = nodes(&window).1.get(selected).ok_or("no row")?.bounds();
        // A row whose clip less 1 would start a device row lower.
        if device(row.y + 1.0) == device(row.y) {
            continue;
        }
        tried += 1;
        let shot = window.shot(scale);
        let x = (row.center_x() * scale) as u32;
        let top = window.pixel(&shot, scale, x, device(row.y));
        assert!(
            !near(top, ground, 2.0),
            "at {scale}, row {selected}'s top device row: {top:?}"
        );
    }
    assert!(tried > 0, "no row to try");
    Ok(())
}

/// The cut to whole device rows is the highlight's stated clip (K764): a
/// theme that states kde-breeze's margin of 1 round the highlight and no
/// clip (Adwaita, patched) draws below scale 1 the selected row's box
/// where it lies, its fill reaching into the device row the row's top lies
/// in, where kde-breeze's clip leaves the view's ground.
#[test]
fn below_one_a_highlight_with_no_clip_stated_is_not_cut() -> TestResult {
    use native_theme::{Edges, PartPatch, ThemePatch};

    let patch =
        ThemePatch::new().list(ListRule::new().highlight(PartPatch::new().margin(Edges::all(1.0))));
    let r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let mut tried = 0;
    for (scale, selected) in [0.5_f32, 0.75, 0.6]
        .into_iter()
        .flat_map(|scale| (1..3).map(move |selected| (scale, selected)))
    {
        let device = |y: f32| (f64::from(scale) * f64::from(y)).round() as u32;
        let state = WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW;
        assert_eq!(r.list.highlight(state).margin, Edges::all(1.0));
        assert_eq!(r.list.highlight(state).clip, None);
        let ground = fill(&r.list.container(WidgetState::NONE))?;
        let rows: Vec<_> = (0..3).map(|_| ListRow::new(label("Row"))).collect();
        let list = List::new(&r, rows, Some(selected), |_| ())?.id(widget::Id::new(ID));
        let element: Element<'static, (), Theme, iced::Renderer> = list.into();
        let qt = Some(native_theme::RasterRule::QtRaster);
        let element = crate::widgets::window_scale_ruled(Some(scale), qt, element);
        let mut window = Window::new(element, SIZE)?;
        let row = nodes(&window).1.get(selected).ok_or("no row")?.bounds();
        // A box, 1 inside the row, whose top lies in the lower half of a
        // device row: Qt's clip rounds it a row lower, leaving that one.
        let top = f64::from(scale) * f64::from(row.y + 1.0);
        if device(row.y + 1.0) as f64 <= top {
            continue;
        }
        tried += 1;
        let shot = window.shot(scale);
        let x = (row.center_x() * scale) as u32;
        let top = window.pixel(&shot, scale, x, top.floor() as u32);
        assert!(
            !near(top, ground, 2.0),
            "at {scale}, row {selected}'s box's first device row: {top:?}"
        );
    }
    assert!(tried > 0, "no row to try");
    Ok(())
}

/// Without the focus the selected row is `list.highlight(SELECTED |
/// UNFOCUSED_VIEW)`; with it, `list.highlight(SELECTED)` (L2), and the
/// frame's line turns `list.container(FOCUSED)`'s (K162).
#[test]
fn a_list_without_the_focus_draws_the_inactive_selection() -> TestResult {
    let r = kde();
    let (mut window, _) = rows_of(&r, 3, Some(1), Length::Shrink)?;
    let (list, nodes) = nodes(&window);
    let row = nodes.get(1).ok_or("no row")?.bounds();
    let away = mouse::Cursor::Unavailable;
    let l = &r.list;
    let unfocused = fill(&l.highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW))?;
    let focused = fill(&l.highlight(WidgetState::SELECTED))?;
    assert_ne!(unfocused, focused);
    let rest_line = crate::stroke_color_of(&l.container(WidgetState::NONE)).ok_or("no line")?;
    let focus_line =
        crate::stroke_color_of(&l.container(WidgetState::FOCUSED)).ok_or("no focus line")?;
    assert_ne!(rest_line, focus_line);
    let middle = (row.center_x(), row.center_y());
    let line = (list.x, list.center_y());
    let shot = shot_at(&mut window, away);
    assert!(near(px(&window, &shot, middle.0, middle.1), unfocused, 2.0));
    assert!(near(px(&window, &shot, line.0, line.1), rest_line, 2.0));
    window.focus(ID);
    let shot = shot_at(&mut window, away);
    assert!(near(px(&window, &shot, middle.0, middle.1), focused, 2.0));
    assert!(near(px(&window, &shot, line.0, line.1), focus_line, 2.0));
    Ok(())
}

/// Each part of a disabled list is the theme's answer with `DISABLED`
/// (kde-breeze, K222, K224): the frame and its line, the rows, their labels
/// and icons, hovered and selected ones too; it answers no press and no key
/// and is no Tab stop.
#[test]
fn a_disabled_list_asks_every_part_so() -> TestResult {
    let r = kde();
    let l = &r.list;
    let disabled = WidgetState::DISABLED;
    let layer = |under: Color, part: &native_theme::PartStyle| -> Mapped<Color> {
        Ok(over(
            under,
            crate::fill_of(part, "fill")?.unwrap_or(Color::TRANSPARENT),
        ))
    };
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let row = || ListRow::new(Element::new(Swatch(16.0))).icon(Icon::in_text_color(square()));
    let list = List::new(&r, (0..3).map(|_| row()), Some(1), move |i| {
        push.borrow_mut().push(i);
    })?
    .id(widget::Id::new(ID))
    .enabled(false);
    let mut window = Window::new(list.into(), SIZE)?;
    let rows: Vec<(Rectangle, Vec<Rectangle>)> = nodes(&window)
        .1
        .iter()
        .map(|row| (row.bounds(), row.children().map(|n| n.bounds()).collect()))
        .collect();
    let bounds = window.node.bounds();
    let first = rows.first().ok_or("no row")?.0.center();
    let second = rows.get(1).ok_or("no row")?.0.center();
    for cursor in [mouse::Cursor::Unavailable, at(first), at(second)] {
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: cursor.position().unwrap_or_default(),
        });
        let _ = send(&mut window, moved, cursor);
        let shot = shot_at(&mut window, cursor);
        let mut held = disabled;
        if cursor.is_over(bounds) {
            held |= WidgetState::HOVER;
        }
        let frame = over(Color::WHITE, fill(&l.container(held))?);
        let got = px(&window, &shot, bounds.center_x(), bounds.y + 1.0);
        assert!(near(got, frame, 1.0), "the frame {held:?}: {got:?}");
        let line = crate::stroke_color_of(&l.container(held)).ok_or("no line")?;
        let got = px(&window, &shot, bounds.x, bounds.center_y());
        assert!(near(got, line, 2.0), "its line {held:?}: {got:?}");
        for (i, (row, parts)) in rows.iter().enumerate() {
            let mut flags = disabled | WidgetState::UNFOCUSED_VIEW;
            if i == 1 {
                flags |= WidgetState::SELECTED;
            }
            if cursor.is_over(*row) {
                flags |= WidgetState::HOVER;
            }
            let inside = layer(layer(frame, &l.row(flags))?, &l.highlight(flags))?;
            let got = px(&window, &shot, row.x + 3.0, row.center_y());
            assert!(near(got, inside, 1.0), "row {flags:?}: {got:?}");
            let [label, icon] = parts.as_slice() else {
                return Err("no label or icon".into());
            };
            let color = crate::text_color_of(&l.item_label(flags)).ok_or("no label colour")?;
            let got = px(&window, &shot, label.center_x(), label.center_y());
            assert!(near(got, over(inside, color), 1.0), "label: {got:?}");
            let paint = MarkPaint::of(&l.item_icon(flags));
            assert!(paint.gray, "K224: a disabled icon is grey");
            let drawn = paint.over(color);
            let drawn = Color {
                a: drawn.a * paint.opacity.ok_or("no icon opacity")?,
                ..drawn
            };
            let got = px(&window, &shot, icon.center_x(), icon.center_y());
            assert!(near(got, over(inside, drawn), 2.0), "icon: {got:?}");
        }
    }
    for event in [
        press(),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ] {
        assert!(!window.event(event, at(first)).captured);
    }
    window.focus(ID);
    assert_eq!(window.focused(), None);
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(!window.event(down, at(first)).captured);
    assert!(chosen.borrow().is_empty());
    Ok(())
}

/// The frame's line under the pointer without the focus is
/// `list.container(HOVER)`'s (design run 2, m2).
#[test]
fn the_frame_under_the_pointer_takes_its_hovered_line() -> TestResult {
    let r = kde();
    let hover =
        crate::stroke_color_of(&r.list.container(WidgetState::HOVER)).ok_or("no hovered line")?;
    let (mut window, _) = rows_of(&r, 3, None, Length::Shrink)?;
    let (list, _) = nodes(&window);
    let over = at(list.center());
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved {
            position: list.center(),
        }),
        over,
    );
    let shot = shot_at(&mut window, over);
    assert!(near(
        px(&window, &shot, list.x, list.center_y()),
        hover,
        2.0
    ));
    Ok(())
}

/// A list's rows go along their highlight's transition: the one the pointer
/// comes to in, the one it leaves out at the same time, with no further
/// frame once both stand. Without the code both change in the frame of the
/// pointer's move.
#[test]
fn the_rows_go_along_their_transition() -> TestResult {
    use crate::widgets::text_field::tests::{Timed, assert_between, reddened};

    let hover = WidgetState::HOVER;
    let r = reddened(Preset::KdeBreeze, hover, |patch, states, part| {
        patch.list(ListRule::new().states(states).highlight(part))
    });
    let rows = (0..3).map(|_| ListRow::new(label("Row"))).collect();
    let list = List::new(&r, rows, None, |_| ())?;
    let mut t = Timed::new(list.into(), SIZE)?;
    let rows: Vec<Rectangle> = nodes(&t.window).1.iter().map(|row| row.bounds()).collect();
    let (Some(first), Some(second)) = (rows.first(), rows.get(1)) else {
        return Err("no rows".into());
    };
    // Near the rows' end, off their labels.
    let inside = |row: &Rectangle| ((row.x + row.width) as u32 - 8, row.center_y() as u32);
    let (over, next) = (at(first.center()), at(second.center()));
    let (first, second) = (inside(first), inside(second));
    let (white, red) = ([255; 3], [255, 0, 0]);
    let is = |got, part, what: &str| assert_between(got, white, red, part, what);
    is(
        t.at(0, mouse::Cursor::Unavailable).px(first),
        0.0,
        "at rest",
    );
    is(t.at(100, over).px(first), 0.0, "as the pointer comes");
    assert!(t.redraw, "on its way");
    is(t.at(150, over).px(first), 0.5, "half-way");
    is(t.at(200, over).px(first), 1.0, "there");
    let _ = t.at(300, next);
    let passing = t.at(325, next);
    is(passing.px(first), 0.75, "the first as it goes");
    is(passing.px(second), 0.25, "the second as it comes");
    let _ = t.at(1000, next);
    is(t.at(2000, next).px(second), 1.0, "at last");
    assert!(!t.redraw, "once they stand");
    Ok(())
}

/// The frame of the current row goes along its own transition, in its own
/// corners and box as it goes out too. Without the code it is there and gone
/// at once.
#[test]
fn the_current_rows_frame_goes_along_its_transition() -> TestResult {
    use crate::widgets::row::RowLook;
    use crate::widgets::rows::layers::{LayerFades, ShownRow, focus_place_of, frame_state};
    use crate::widgets::text_field::tests::reddened;

    let none = WidgetState::NONE;
    let r = reddened(
        Preset::KdeBreeze,
        WidgetState::FOCUSED,
        |patch, states, part| patch.list(ListRule::new().states(states).item_focus(part)),
    );
    let look = list_look(&r, true)?;
    let start = Instant::now();
    let held = frame_state(none, none, Some(true));
    let way = |fades: &mut LayerFades, ms: u64, focus: WidgetState| {
        let row = ShownRow {
            index: 1,
            state: none,
            focus,
            moves: &look.moves,
        };
        let now = start + Duration::from_millis(ms);
        let runs = fades.frame(none, &[row], now);
        let frame = |state| look.focus.get(focus_place_of(state)?)?.as_ref();
        (runs, fades.way(row, |_| None, frame).focus)
    };
    let alpha = |row: &Option<RowLook>| row.as_ref()?.highlight().fill().map(|fill| fill.a);
    let near = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 1e-3);
    let mut fades = LayerFades::default();
    assert_eq!(way(&mut fades, 0, none), (false, None), "not current");
    assert!(way(&mut fades, 100, held).0, "it comes");
    let (_, coming) = way(&mut fades, 150, held);
    assert!(near(alpha(&coming), 0.5), "{coming:?}");
    assert_eq!(way(&mut fades, 200, held), (false, None), "whole");
    assert!(way(&mut fades, 300, none).0, "it goes");
    let (_, going) = way(&mut fades, 325, none);
    assert!(near(alpha(&going), 0.75), "{going:?}");
    assert_eq!(
        going.map(|row| (row.highlight().radii(), row.corners)),
        coming.map(|row| (row.highlight().radii(), row.corners))
    );
    assert_eq!(way(&mut fades, 400, none), (false, None), "gone");
    Ok(())
}

/// K194 on the frame round a list: its line fades as a field's.
#[test]
fn the_frames_focus_fade_starts_from_the_hovered_line() -> TestResult {
    let r = lined(|patch, state, part| patch.list(ListRule::new().states(state).container(part)));
    let rows = || ListRow::new(label("Row"));
    let list = List::new(&r, vec![rows(), rows(), rows()], None, |_| ())?
        .height(Length::Fixed(120.0))
        .id(widget::Id::new(ID));
    assert_focus_fades_from_the_hovered_line(
        list.into(),
        SIZE,
        (0, 60),
        Point::new(20.0, 100.0),
        ID,
    )
}

/// A press on a row chooses it and gives the list the focus, the press
/// alone, before its release, as KDE's (kde-more.md K300).
#[test]
fn a_press_selects_and_takes_the_focus() -> TestResult {
    let r = kde();
    let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
    let (_, nodes) = nodes(&window);
    let row = nodes.get(2).ok_or("no row")?.bounds();
    let (captured, published) = send_told(&mut window, press(), at(row.center()));
    assert!(captured);
    assert_eq!(published, 1);
    assert_eq!(*chosen.borrow(), vec![2]);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    Ok(())
}

/// A press on the list's scroll bar gives the list the focus, as a press
/// inside it does (K212): after the press and a release with the pointer
/// off the bar, the list holds the focus and the handle is drawn as in a
/// list that held it before; nothing is chosen.
#[test]
fn a_press_on_the_bar_gives_the_list_the_focus() -> TestResult {
    let r = kde();
    let height = Length::Fixed(100.0);
    let mut shots = Vec::new();
    for focused_before in [false, true] {
        let (mut window, chosen) = rows_of(&r, 20, None, height)?;
        if focused_before {
            window.focus(ID);
        }
        let (list, _) = nodes(&window);
        let bar = Point::new(list.x + list.width - 4.0, list.center_y());
        let off = Point::new(list.x + 20.0, list.center_y());
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::CursorMoved { position: bar }),
            at(bar),
        );
        assert!(
            send(&mut window, press(), at(bar)),
            "the bar takes the press"
        );
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::CursorMoved { position: off }),
            at(off),
        );
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            at(off),
        );
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
        assert!(chosen.borrow().is_empty(), "nothing chosen");
        let shot = shot_at(&mut window, at(off));
        shots.push(px(&window, &shot, bar.x, bar.y));
    }
    assert_eq!(shots.first(), shots.get(1), "the focused view's handle");
    Ok(())
}

/// Where the theme states no `list.interaction`, a press on the list's bar
/// gives it no focus, as iced's `Scrollable` takes none.
#[test]
fn without_the_item_views_rule_a_press_on_the_bar_gives_no_focus() -> TestResult {
    let mut r = kde();
    r.list.interaction = None;
    let (mut window, chosen) = rows_of(&r, 20, None, Length::Fixed(100.0))?;
    let (list, _) = nodes(&window);
    let bar = Point::new(list.x + list.width - 4.0, list.center_y());
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved { position: bar }),
        at(bar),
    );
    let _ = send(&mut window, press(), at(bar));
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(bar),
    );
    assert_ne!(window.focused(), Some(widget::Id::new(ID)));
    assert!(chosen.borrow().is_empty(), "nothing chosen");
    Ok(())
}

/// With the focus, Up, Down, Home, End, Page Up and Page Down choose, on
/// repeats too, and stop at the ends; given the focus with nothing chosen,
/// the first row is current, unselected, and a key moves from it (K271):
/// Down chooses the second, End the last, Page Down a page down (every row
/// in view: the last), and Up, Home and Page Up, which stay on it, change
/// nothing, though the view takes the key.
#[test]
fn arrows_home_and_end_move_the_selection() -> TestResult {
    let r = kde();
    let key = |named| key_event(keyboard::Key::Named(named), None, true);
    let (mut window, chosen) = rows_of(&r, 5, Some(1), Length::Shrink)?;
    window.focus(ID);
    for named in [
        key::Named::ArrowDown,
        key::Named::ArrowUp,
        key::Named::End,
        key::Named::Home,
    ] {
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
    }
    assert_eq!(*chosen.borrow(), vec![2, 0, 4, 0]);
    for (named, want) in [
        (key::Named::ArrowUp, vec![]),
        (key::Named::ArrowDown, vec![1]),
        (key::Named::Home, vec![]),
        (key::Named::End, vec![4]),
        (key::Named::PageUp, vec![]),
        (key::Named::PageDown, vec![4]),
    ] {
        let (mut window, chosen) = rows_of(&r, 5, None, Length::Shrink)?;
        window.focus(ID);
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
        assert_eq!(*chosen.borrow(), want, "{named:?}");
    }
    let (mut window, chosen) = rows_of(&r, 5, Some(4), Length::Shrink)?;
    window.focus(ID);
    let _ = send(
        &mut window,
        key(key::Named::ArrowDown),
        mouse::Cursor::Unavailable,
    );
    assert!(chosen.borrow().is_empty(), "the end");
    Ok(())
}

/// A theme that states no item view model (`list.interaction` unstated,
/// kde-breeze's other data kept) binds no key: with the focus, Up, Down,
/// Home, End, the page keys, Space and Ctrl+Space choose nothing and pass
/// on; a press on a row still chooses it.
#[test]
fn a_list_with_no_interaction_stated_is_press_only() -> TestResult {
    let mut r = kde();
    r.list.interaction = None;
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let (mut window, chosen) = rows_of(&r, 5, Some(1), Length::Shrink)?;
    window.focus(ID);
    for named in [
        key::Named::ArrowDown,
        key::Named::ArrowUp,
        key::Named::End,
        key::Named::Home,
        key::Named::PageDown,
        key::Named::PageUp,
        key::Named::Space,
    ] {
        assert!(
            !send(&mut window, key(named), mouse::Cursor::Unavailable),
            "{named:?} taken"
        );
    }
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    let (_, nodes) = nodes(&window);
    let row = nodes.get(3).ok_or("no row")?.bounds();
    let _ = send(&mut window, press(), at(row.center()));
    assert_eq!(*chosen.borrow(), vec![3]);
    Ok(())
}

/// A theme that states no item view model takes a press as iced's own
/// widgets take one (iced_widget 0.14.2 `src/button.rs`: the left button
/// and a finger) and pairs presses over the view alone, as iced's click is
/// made (iced_core 0.14.0 `mouse::click`): a right or a middle press on a
/// row chooses nothing, a Ctrl+click on the chosen row clears nothing, with
/// `on_deselect` too, and a press beside the view, a few pixels from a row,
/// pairs with nothing: of the two left presses on that row 100 ms after
/// it, the first chooses the row and the second is a double click, which
/// sends nothing (Qt's pairing would spend the pair on the press beside
/// the view, and the second would choose the row again).
#[test]
fn a_list_with_no_interaction_stated_takes_left_presses_over_it_alone() -> TestResult {
    let mut r = kde();
    r.list.interaction = None;
    let row_of = |window: &Window<'_>, i: usize| -> Result<Rectangle, Box<dyn std::error::Error>> {
        Ok(nodes(window).1.get(i).ok_or("no row")?.bounds())
    };
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(deselecting(&r, 3, Some(2), &chosen, true)?, SIZE)?;
    let one = row_of(&window, 1)?.center();
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        window.a_while_later();
        assert_eq!(press_at(&mut window, one, button), 0, "{button:?}");
        assert_eq!(release_at(&mut window, one, button), 0, "{button:?}");
    }
    let control = |held: bool| {
        let modifiers = if held {
            keyboard::Modifiers::CTRL
        } else {
            keyboard::Modifiers::default()
        };
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
    };
    let _ = send(&mut window, control(true), mouse::Cursor::Unavailable);
    let two = row_of(&window, 2)?.center();
    let left = mouse::Button::Left;
    window.a_while_later();
    let ctrl_click = [
        press_at(&mut window, two, left),
        release_at(&mut window, two, left),
    ];
    assert_eq!(ctrl_click, [0, 0], "Ctrl+click on the chosen row");
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());

    let (mut window, chosen) = rows_of(&r, 5, None, Length::Shrink)?;
    let (list, _) = nodes(&window);
    let last = row_of(&window, 4)?;
    let on_row = Point::new(last.center_x(), last.y + last.height - 1.0);
    let beside = Point::new(on_row.x, list.y + list.height + 1.0);
    assert!(
        on_row.distance(beside) < 6.0,
        "{on_row:?} and {beside:?}: as near as iced's click distance"
    );
    let start = Instant::now() + Duration::from_secs(60);
    let gap = Duration::from_millis(100);
    let (_, sent) = clicked_in_turn(
        &mut window,
        (start, gap),
        &[(beside, left), (on_row, left), (on_row, left)],
    );
    assert_eq!(sent, [[0, 0], [1, 0], [0, 0]]);
    assert_eq!(*chosen.borrow(), vec![4]);
    Ok(())
}

/// Under a theme that states no item view model presses on a row pair
/// as iced_core 0.14.0's `mouse::click` kinds them, as iced_widget 0.14.2
/// `mouse_area.rs` reads them: in a list told of no choice (each plain
/// press chooses its row anew), a `Kind::Single` chooses the row, a
/// `Kind::Double` is a double click and sends nothing, the `Kind::Triple`
/// after it chooses the row as a plain press, and the next is a
/// `Kind::Double` again; a press 300 ms after the last is still a double
/// click (`as_millis() <= 300`), 301 ms after it a single one, the frames
/// drawn at the interval's end where nothing else draws one; and a
/// finger's press pairs with a left button's.
#[test]
fn with_no_interaction_stated_presses_pair_as_iced_s_click_kinds() -> TestResult {
    let silent = |context: &ThemeContext| {
        let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(context);
        r.list.interaction = None;
        r.list.selects_at_press = None;
        r
    };
    let r = silent(&ThemeContext::light());
    let left = mouse::Button::Left;
    let start = Instant::now() + Duration::from_secs(60);
    for (gap, want) in [
        (100, vec![[1, 0], [0, 0], [1, 0], [0, 0], [1, 0]]),
        (300, vec![[1, 0], [0, 0], [1, 0], [0, 0], [1, 0]]),
        (301, vec![[1, 0], [1, 0], [1, 0], [1, 0], [1, 0]]),
    ] {
        let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
        let one = nodes(&window).1.get(1).ok_or("no row")?.bounds().center();
        let gap = Duration::from_millis(gap);
        let (_, sent) = clicked_in_turn(&mut window, (start, gap), &[(one, left); 5]);
        assert_eq!(sent, want, "{gap:?} apart");
        assert_eq!(
            chosen.borrow().len(),
            want.iter().filter(|s| s[0] == 1).count()
        );
    }

    let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
    let one = nodes(&window).1.get(1).ok_or("no row")?.bounds().center();
    let finger = iced_core::touch::Finger(0);
    let when = start + Duration::from_millis(100);
    let _ = window.redraw_at(when);
    let touched = Event::Touch(iced_core::touch::Event::FingerPressed {
        id: finger,
        position: one,
    });
    assert_eq!(
        send_told(&mut window, touched, at(one)).1,
        1,
        "a finger's press"
    );
    let lifted = Event::Touch(iced_core::touch::Event::FingerLifted {
        id: finger,
        position: one,
    });
    let _ = send_told(&mut window, lifted, at(one));
    let _ = window.redraw_at(when);
    let (_, sent) = clicked_in_turn(
        &mut window,
        (when, Duration::from_millis(100)),
        &[(one, left)],
    );
    assert_eq!(sent, [[0, 0]], "a left press after it: a double click");
    assert_eq!(*chosen.borrow(), vec![1]);

    // With no fade asking for every frame, the list asks for the frame at
    // the interval's end once the press is drawn.
    let still = silent(&ThemeContext::light().with_motion(MotionPreference::None));
    let (mut window, _) = rows_of(&still, 3, None, Length::Shrink)?;
    let _ = window.redraw_at(start);
    let _ = press_at(&mut window, one, left);
    let _ = release_at(&mut window, one, left);
    let tick = Duration::from_millis(1);
    let asked = [start, start + tick].map(|now| window.redraw_at(now).asked);
    let end = RedrawRequest::At(start + Duration::from_millis(301));
    assert!(asked.contains(&end), "{asked:?}");
    Ok(())
}

/// The pairing of presses and the wait after a press are kde-breeze's only
/// where its item view model is stated (K267, K503): with
/// `list.interaction` unstated a double click is iced's own click's, at
/// most 300 whole ms, so less than 301 (iced_core 0.14.0 `mouse::click`),
/// at iced's distance, and no wait follows a press.
#[test]
fn a_view_with_no_interaction_stated_pairs_as_iceds_click_and_waits_not() -> TestResult {
    let r = kde();
    let interval = r.timings.double_click_ms.ok_or("no interval")?;
    let stated = Duration::from_millis(u64::from(interval));
    assert_eq!(
        crate::widgets::rows::pairing(&r, true),
        (Some(stated), r.timings.double_click_distance_px)
    );
    assert!(crate::widgets::rows::reveal_wait(&r, true).is_some());
    assert_eq!(
        crate::widgets::rows::pairing(&r, false),
        (Some(Duration::from_millis(301)), None)
    );
    assert_eq!(crate::widgets::rows::reveal_wait(&r, false), None);
    let mut plain = kde();
    plain.list.interaction = None;
    let look = list_look(&plain, true)?;
    assert!(!look.qt);
    assert_eq!(look.double_click, Some(Duration::from_millis(301)));
    assert_eq!(look.reveal_wait, None);
    Ok(())
}

/// K275 (3): a page is the whole rows the view holds less one. In
/// kde-breeze's list of 12 rows of 24, a list `3 * 24 + 4` to `9 * 24 + 4`
/// high (3 to 9 rows in view, the frame's line and padding 2 a side), Page
/// Up from row 8 chooses row 6 down to row 0; at 160 high (6.5 rows) row
/// 3, and Page Down row 11. In a view 166 high (6.9 rows, the table's of
/// K274 (1)) Page Down from row 0 chooses row 5, which is wholly in view:
/// nothing scrolls.
#[test]
fn a_page_is_the_rows_in_view_less_one() -> TestResult {
    let r = kde();
    let page = |height: f32, from: usize, named| -> Result<_, Box<dyn std::error::Error>> {
        let chosen: Chosen = Rc::default();
        let push = Rc::clone(&chosen);
        let rows = (0..12).map(|_| ListRow::new(label("Row")));
        let list = List::new(&r, rows, Some(from), move |i| push.borrow_mut().push(i))?
            .height(Length::Fixed(height))
            .id(widget::Id::new(ID));
        let mut window = Window::new(list.into(), Size::new(300.0, 300.0))?;
        window.focus(ID);
        let key = key_event(keyboard::Key::Named(named), None, false);
        assert!(send(&mut window, key, mouse::Cursor::Unavailable));
        let got = chosen.borrow().first().copied();
        Ok((got, window))
    };
    for (rows, want) in (3..=9).zip([6, 5, 4, 3, 2, 1, 0]) {
        let height = 24.0 * rows as f32 + 4.0;
        let (got, _) = page(height, 8, key::Named::PageUp)?;
        assert_eq!(got, Some(want), "{rows} rows in view");
    }
    assert_eq!(page(160.0, 8, key::Named::PageUp)?.0, Some(3), "6.5 rows");
    assert_eq!(
        page(160.0, 8, key::Named::PageDown)?.0,
        Some(11),
        "6.5 rows"
    );
    let (got, window) = page(170.0, 0, key::Named::PageDown)?;
    assert_eq!(got, Some(5), "166 high");
    let area = window.tree.children.first().ok_or("no area")?;
    let offset = crate::widgets::scroll::offset_of(area).ok_or("no scroll")?;
    assert_eq!(offset.y, 0.0, "row 5 already in view");
    Ok(())
}

/// Probe Q1, K472: a page from a list of 12 rows of 24 in a view 156
/// high (6.5 rows) scrolled 7 px, part of row 0: Page Down reaches the row
/// a whole-row scroll gives, the whole rows less one (from row 0 row 5,
/// from 1 row 6, from 3 row 8), and the list then scrolls the least that
/// shows it whole (7 kept for row 5 at 113 to 137, 12 for row 6); Page Up
/// from rows 1 and 3 reaches row 0, scrolled to 0; Page Up on the cut top
/// row 0 moves nothing and scrolls nothing, the row left cut.
#[test]
fn a_page_from_a_list_scrolled_part_of_a_row() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    for (from, named, to, scrolled) in [
        (0, key::Named::PageDown, Some(5), 7.0),
        (1, key::Named::PageDown, Some(6), 12.0),
        (3, key::Named::PageDown, Some(8), 8.0 * 24.0 + 24.0 - 156.0),
        (1, key::Named::PageUp, Some(0), 0.0),
        (3, key::Named::PageUp, Some(0), 0.0),
        (0, key::Named::PageUp, None, 7.0),
    ] {
        let what = format!("{named:?} from row {from}");
        let (mut window, chosen) = rows_of(&r, 12, Some(from), Length::Fixed(160.0))?;
        let (list, _) = nodes(&window);
        let _ = send(&mut window, wheel_by(-7.0), at(list.center()));
        let _ = window.redraw_at(Instant::now());
        assert_eq!(scrolled_y(&window)?, 7.0, "{what}: before");
        window.focus(ID);
        let key = key_event(keyboard::Key::Named(named), None, false);
        let _ = send(&mut window, key, away);
        assert_eq!(
            *chosen.borrow(),
            to.into_iter().collect::<Vec<_>>(),
            "{what}"
        );
        assert_eq!(scrolled_y(&window)?, scrolled, "{what}: after");
    }
    Ok(())
}

/// Page Down and Page Up go a page from the chosen row, else to the last
/// and the first; the row is scrolled into view. In a view 96 high, four
/// rows, a page is three (K275 (3)).
#[test]
fn page_keys_move_by_the_view() -> TestResult {
    let r = kde();
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    // 2 + 4 rows of 24 + 2: the view is 96 high, four rows.
    let height = Length::Fixed(100.0);
    let (mut window, chosen) = rows_of(&r, 20, Some(0), height)?;
    window.focus(ID);
    assert!(send(
        &mut window,
        key(key::Named::PageDown),
        mouse::Cursor::Unavailable
    ));
    assert_eq!(*chosen.borrow(), vec![3]);
    let (mut window, chosen) = rows_of(&r, 20, Some(10), height)?;
    window.focus(ID);
    assert!(send(
        &mut window,
        key(key::Named::PageUp),
        mouse::Cursor::Unavailable
    ));
    assert_eq!(*chosen.borrow(), vec![7]);
    let (mut window, chosen) = rows_of(&r, 20, Some(18), height)?;
    window.focus(ID);
    assert!(send(
        &mut window,
        key(key::Named::PageDown),
        mouse::Cursor::Unavailable
    ));
    assert_eq!(*chosen.borrow(), vec![19]);
    // The last row was brought into view: a press at the view's foot
    // chooses it.
    let (list, nodes) = nodes(&window);
    let first = nodes.first().ok_or("no row")?.bounds();
    let foot = Point::new(first.center_x(), list.y + list.height - 4.0);
    let _ = send(&mut window, press(), at(foot));
    assert_eq!(*chosen.borrow(), vec![19, 19]);
    Ok(())
}

/// Asserts that the view in `window` keeps what it draws inside its frame's
/// rounded corners, with the pointer away and over its middle, as `what`
/// names it: at scale 4, each pixel of the box of a corner's arc that the
/// arc leaves out whole is as the frame, `looks` (the first two states of
/// [`super::super::rows::FRAME`]), alone draws it.
pub(crate) fn assert_kept_in_the_corners(
    window: &mut Window<'_>,
    looks: &[Look],
    what: &str,
) -> TestResult {
    use iced::advanced::renderer::Headless as _;
    use iced_core::Renderer as _;
    const SCALE: f32 = 4.0;
    let physical = Size::new(
        (window.size.width * SCALE) as u32,
        (window.size.height * SCALE) as u32,
    );
    let bounds = window.node.bounds();
    let cursors = [mouse::Cursor::Unavailable, at(bounds.center())];
    for (cursor, look) in cursors.into_iter().zip(looks) {
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: bounds.center(),
        });
        let _ = window.event(moved, cursor);
        let drawn = window.shot_under(SCALE, cursor);
        window.renderer.reset(Rectangle::with_size(window.size));
        paint_part(&mut window.renderer, bounds, look);
        let alone = window.renderer.screenshot(physical, SCALE, Color::WHITE);
        let [top, right, bottom, left] = look.line_sides();
        let radius = look.radius() - top.max(left);
        let edge = (radius * SCALE).floor().max(0.0) as u32;
        let (x1, y1) = (bounds.x + left, bounds.y + top);
        let x2 = bounds.x + bounds.width - right;
        let y2 = bounds.y + bounds.height - bottom;
        for (x, y, sx, sy) in [
            (x1, y1, 1.0, 1.0),
            (x2, y1, -1.0, 1.0),
            (x1, y2, 1.0, -1.0),
            (x2, y2, -1.0, -1.0),
        ] {
            for i in 0..edge {
                for j in 0..edge {
                    let (dx, dy) = ((i as f32 + 0.5) / SCALE, (j as f32 + 0.5) / SCALE);
                    // Half a pixel's diagonal, and as much for the edge's
                    // softening.
                    if (radius - dx).hypot(radius - dy) < radius + 1.42 / SCALE {
                        continue;
                    }
                    let (px, py) = ((x + sx * dx) * SCALE, (y + sy * dy) * SCALE);
                    let of = |shot: &[u8]| window.pixel(shot, SCALE, px as u32, py as u32);
                    let (got, want) = (of(&drawn).ok_or("no pixel")?, of(&alone));
                    assert!(
                        want.is_some_and(|want| got
                            .iter()
                            .zip(want)
                            .all(|(a, b)| a.abs_diff(b) <= 2)),
                        "{what}, {cursor:?}: {got:?} for {want:?}, {dx} and {dy} in from \
                         ({x}, {y}), the arc {radius}"
                    );
                }
            }
        }
    }
    Ok(())
}

/// A list's frame stated as adwaita's line under `Contrast::High`, the window
/// text at 50 %, #00000666 light and #ffffff80 dark, is kept translucent and
/// drawn over the list's fill, as GN-46's high-contrast dumps draw a frame; the pane grid's line at rest
/// is the splitter's translucent line too, handed to iced as stated.
#[test]
fn a_translucent_high_contrast_list_frame_is_drawn_translucent() -> TestResult {
    let high = |ctx: ThemeContext| ctx.with_contrast(native_theme::Contrast::High);
    for (ctx, line) in [
        (high(ThemeContext::light()), "#00000666"),
        (high(ThemeContext::dark()), "#ffffff80"),
    ] {
        let stroke = native_theme::Stroke::uniform(1.0, native_theme::Color::from_hex(line)?);
        let frame = native_theme::PartPatch::new().stroke(stroke);
        let frame = native_theme::ListRule::new().container(frame);
        let r = native_theme::Theme::preset(Preset::Adwaita)
            .with_patch(native_theme::ThemePatch::new().list(frame))
            .resolve(&ctx);
        let line = crate::to_color(native_theme::Color::from_hex(line)?);
        let ground = r.list.container(WidgetState::NONE);
        let ground = crate::fill_of(&ground, "list.container")?.ok_or("no list fill")?;
        let drawn = over(ground, line);
        let at = format!("{ctx:?}");
        let look = list_look(&r, true)?;
        assert_eq!(look.frame.rest().border().color, line, "{at}");
        let split = crate::widgets::pane_grid_line(&r, false)?;
        assert_eq!(split, Some(line), "{at}");
        let (mut window, _) = rows_of(&r, 3, None, Length::Fixed(100.0))?;
        let (list, _) = nodes(&window);
        let shot = window.shot(1.0);
        let edge = px(&window, &shot, list.x, list.center_y());
        assert!(near(edge, drawn, 2.0), "{at}: the frame drawn {edge:?}");
    }
    Ok(())
}

/// Every preset's list keeps its rows and its bar inside its frame's
/// rounded corners, the first row selected and the last, the second scrolled
/// part of the way into the corners, the bar beside the rows and over them.
#[test]
fn every_list_keeps_inside_its_frames_corners() -> TestResult {
    for preset in Preset::ALL {
        for overlay in [false, true] {
            let mut r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
            r.scrollbar.overlay_mode = overlay;
            let look = list_look(&r, true)?;
            for (rows, selected, scrolled, height) in [
                (20, 0, 0.0, Length::Fixed(100.0)),
                (20, 1, 4.0, Length::Fixed(100.0)),
                (2, 1, 0.0, Length::Shrink),
            ] {
                // iced clips a text to a rectangle alone: no text.
                let blank = (0..rows).map(|_| ListRow::new(label(" "))).collect();
                let (mut window, _) = list_of(&r, blank, Some(selected), height)?;
                let (_, laid) = nodes(&window);
                let row = laid.first().ok_or("no row")?.bounds().height;
                let down = if scrolled > 0.0 { scrolled - row } else { 0.0 };
                let wheel = Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: 0.0, y: down },
                });
                let middle = window.node.bounds().center();
                let _ = send(&mut window, wheel, at(middle));
                let what = format!("{preset:?}, overlay {overlay}, {rows} rows, at {down}");
                assert_kept_in_the_corners(&mut window, &look.frame.looks, &what)?;
            }
        }
    }
    Ok(())
}

/// A highlight with no corners of its own is rounded where it meets a
/// corner of the frame's inside and nowhere else: not beside a scroll bar,
/// which stands between it and the frame, nor where what holds the list
/// cuts it. material-3's list, its bar beside the rows and its frame 12 round.
#[test]
fn a_highlight_is_rounded_only_at_the_frames_corners() -> TestResult {
    let frame = native_theme::PartPatch::new()
        .corners(native_theme::Corners::uniform(12.0))
        .stroke(native_theme::Stroke::uniform(
            1.0,
            native_theme::Color::BLACK,
        ))
        .padding(native_theme::Edges::all(0.0));
    let mut r = native_theme::Theme::preset(Preset::Material3)
        .with_patch(native_theme::ThemePatch::new().list(ListRule::new().container(frame)))
        .resolve(&ThemeContext::light());
    r.scrollbar.overlay_mode = false;
    let highlight = r
        .list
        .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW);
    assert_eq!(
        crate::mapping::radius_of(&highlight),
        None,
        "its own corners"
    );
    let selected = over(
        fill(&r.list.container(WidgetState::UNFOCUSED_VIEW))?,
        fill(&highlight)?,
    );
    let (mut window, _) = rows_of(&r, 20, Some(0), Length::Fixed(100.0))?;
    let (list, rows) = nodes(&window);
    let row = rows.first().ok_or("no row")?.bounds();
    assert!(row.width < list.width - 2.0, "a bar beside the rows");
    let right = row.x + row.width - 1.0;
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(!near(px(&window, &shot, row.x, row.y), selected, 2.0));
    assert!(near(px(&window, &shot, right, row.y), selected, 2.0));
    // What holds the list shows it from under the frame's corner.
    assert!(row.height > 14.0);
    let cut = Rectangle {
        y: row.y + 13.0,
        ..Rectangle::with_size(SIZE)
    };
    let shot = shot_within(&mut window, mouse::Cursor::Unavailable, cut);
    assert!(near(px(&window, &shot, row.x, cut.y), selected, 2.0));
    Ok(())
}

/// Rows past the view's end scroll; a row half in view is cut by the view,
/// none of its highlight drawn past the frame's inside.
#[test]
fn a_half_scrolled_row_is_cut_by_the_view() -> TestResult {
    let r = kde();
    let (mut window, _) = rows_of(&r, 20, Some(0), Length::Fixed(100.0))?;
    let (list, _) = nodes(&window);
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -12.0 },
        }),
        at(list.center()),
    );
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let frame = fill(&r.list.container(WidgetState::NONE))?;
    // The selected row 0 stands 12 px up: its lower half in view, from the
    // view's top; the frame's padding row above it stays the frame's.
    let selected = fill(
        &r.list
            .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
    )?;
    assert!(near(
        px(&window, &shot, list.center_x(), list.y + 1.0),
        frame,
        2.0
    ));
    assert!(near(
        px(&window, &shot, list.center_x(), list.y + 4.0),
        selected,
        2.0
    ));
    Ok(())
}

/// An ios-13 list's selected first row, stated to have no padding, its top
/// at the view's, the frame's, as high as its label's line, 18, under the
/// frame's corners of 9.5, is filled in a layer of its own and shows its
/// label over the fill: the label's rows past the corner's arc are not the
/// fill alone.
#[test]
fn a_row_filled_in_a_layer_of_its_own_shows_its_label() -> TestResult {
    let bare = native_theme::PartPatch::new().padding(native_theme::Edges::all(0.0));
    let bare = native_theme::ThemePatch::new().list(native_theme::ListRule::new().row(bare));
    let r = native_theme::Theme::preset(Preset::Ios13)
        .with_patch(bare)
        .resolve(&ThemeContext::light());
    let look = list_look(&r, true)?;
    // The list holds no focus: a selected row in a view without it.
    let paint = (crate::widgets::rows::index_of(true, 0, 1))
        .and_then(|i| look.rows.get(i))
        .ok_or("no selected row")?;
    assert!(
        paint.under.is_none() && paint.look.fills_alone(),
        "the selected row a fill alone, no corners, line or shadow of its own: {paint:?}"
    );
    let rows = (0..20).map(|_| ListRow::new(label("Typography"))).collect();
    let (mut window, _) = list_of(&r, rows, Some(0), Length::Fixed(100.0))?;
    let list = Layout::new(&window.node);
    let view = (list.children().next())
        .and_then(|frame| frame.children().next())
        .ok_or("no view")?
        .bounds();
    let (_, laid) = nodes(&window);
    let first = laid.first().ok_or("no row")?;
    let row = first.bounds();
    // Lower than its two rounded corners need: iced draws a corner no
    // rounder than half the shorter side, so the fill is drawn in a layer
    // of its own (`row::paint_square`).
    assert_eq!(row.y, view.y, "the first row's top at the view's");
    assert!(
        row.height < 2.0 * look.inner_radius,
        "the row {row:?} under corners of {}",
        look.inner_radius
    );
    let title = first.children().next().ok_or("no label")?.bounds();
    let shot = window.shot(1.0);
    let xs = (view.x + look.inner_radius).ceil() as u32..(title.x + title.width).floor() as u32;
    let ys = title.y.ceil() as u32..(title.y + title.height).floor() as u32;
    let pixels: Vec<[u8; 3]> = ys
        .flat_map(|y| xs.clone().map(move |x| (x, y)))
        .filter_map(|(x, y)| window.pixel(&shot, 1.0, x, y))
        .collect();
    assert!(
        pixels.iter().any(|pixel| Some(pixel) != pixels.first()),
        "the fill alone in {title:?}: {:?}",
        pixels.first()
    );
    Ok(())
}

/// The parity run of 0.8.3: under material-3 the disabled last row of a list,
/// at the frame's rounded foot, showed no label on wgpu. Its row and the
/// first one state no fill, and the layer each opened for the fill it lacks
/// was the one iced moved the labels into, which cut the last row's to the
/// first row. Under every preset, light and dark, whole and cut by a view of
/// a fractional height, every row's label, icon and highlight keeps its own
/// clip.
#[test]
fn no_row_of_a_list_is_cut_by_anothers_layer() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for (selected, height, scale) in [
                (Some(1), Length::Shrink, 1.0),
                (Some(0), Length::Shrink, 1.25),
                (Some(2), Length::Shrink, 0.75),
                (None, Length::Shrink, 1.5),
                (Some(1), Length::Fixed(43.3), 1.0),
                (Some(1), Length::Fixed(43.3), 1.25),
            ] {
                let rows = ["Item 1", "Item 2", "Item 3"]
                    .iter()
                    .enumerate()
                    .map(|(i, text)| ListRow::new(label(text)).enabled(i < 2))
                    .collect();
                let (mut window, _) = list_of(&r, rows, selected, height)?;
                let moved = window.moved_clips(scale)?;
                if !moved.is_empty() {
                    faults.push(format!(
                        "{preset:?} {:?}, {selected:?} selected, {height:?} at {scale}: {moved:?}",
                        r.context.scheme
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// The same with the pointer on the first row in view and on the last, a few
/// pixels of either shown: under the macOS presets the row's hovered fill is
/// a clear one, which draws nothing.
#[test]
fn no_row_of_a_list_is_cut_by_a_hovered_rows_layer() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for shown in [3.0, 6.0] {
                let height = Length::Fixed(103.0);
                let (mut window, _) = rows_of(&r, 20, Some(1), height)?;
                let (list, rows) = nodes(&window);
                let row = rows.first().ok_or("no row")?.bounds();
                let wheel = wheel_by(shown - row.height);
                let _ = send(&mut window, wheel, at(list.center()));
                let view = (Layout::new(&window.node).children().next())
                    .and_then(|frame| frame.children().next())
                    .ok_or("no view")?
                    .bounds();
                for y in [view.y + shown / 2.0, view.y + view.height - 1.0] {
                    let pointer = at(Point::new(view.center_x(), y));
                    let moved = window.moved_clips_under(1.0, pointer)?;
                    if !moved.is_empty() {
                        faults.push(format!(
                            "{preset:?} {:?}, {shown} of the first row, the pointer at {y}: \
                             {moved:?}",
                            r.context.scheme
                        ));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// The focus rectangle's line in kde-breeze dark, and the view's Base it
/// stands on (K267: #23262a on #141618).
const FOCUS_LINE: Color = Color::from_rgb8(0x23, 0x26, 0x2a);
const DARK_BASE: Color = Color::from_rgb8(0x14, 0x16, 0x18);

/// kde-breeze dark, from left to right or right to left.
fn kde_dark(direction: Direction) -> ResolvedTheme {
    native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::dark().with_direction(direction))
}

/// A Tab press reaching the window, then the focus moved on as iced's
/// runtime moves it for Tab: the list's focus is one a key gave.
fn tab_in(window: &mut Window<'_>) {
    let tab = key_event(keyboard::Key::Named(key::Named::Tab), None, false);
    let _ = send(window, tab, mouse::Cursor::Unavailable);
    window.operate_chained(iced_core::widget::operation::focusable::focus_next());
}

/// Whether the shot holds the focus rectangle's line at `(x, y)`.
fn lined_at(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> bool {
    near(px(window, shot, x, y), FOCUS_LINE, 1.0)
}

/// K267: Tab into a list with no row chosen makes its first row current,
/// unselected, and kde-breeze dark rings it in #23262a, 2 inside the row's
/// sides and 1 inside its top and bottom, the Base inside the line; the
/// second row is not ringed.
#[test]
fn tab_into_a_list_rings_its_first_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
    tab_in(&mut window);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let (_, nodes) = nodes(&window);
    let (Some(first), Some(second)) = (nodes.first(), nodes.get(1)) else {
        return Err("no rows".into());
    };
    let (row, next) = (first.bounds(), second.bounds());
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    let (middle, right) = (row.center_y(), row.x + row.width);
    assert!(lined_at(&window, &shot, row.x + 2.0, middle), "left");
    assert!(lined_at(&window, &shot, right - 3.0, middle), "right");
    assert!(lined_at(&window, &shot, row.center_x(), row.y + 1.0), "top");
    assert!(
        lined_at(&window, &shot, row.center_x(), row.y + row.height - 2.0),
        "bottom"
    );
    for (x, y, what) in [
        (row.x + 1.0, middle, "outside the left"),
        (row.x + 3.0, middle, "inside the left"),
        (right - 4.0, middle, "inside the right"),
        (row.center_x(), row.y + 2.0, "inside the top"),
        (next.x + 2.0, next.center_y(), "the second row"),
    ] {
        assert!(near(px(&window, &shot, x, y), DARK_BASE, 1.0), "{what}");
    }
    assert!(chosen.borrow().is_empty(), "nothing chosen");
    Ok(())
}

/// Asserts that the focus the application gives the list of `window`, drawn at
/// `scale`, leaves every pixel it changes in the box `current` as it is
/// while the pointer rests at `beside`, a place of another row: a hovered
/// row's line and fill lie over nothing of the focus frame. Each look is
/// taken once its fades are over.
fn assert_ring_kept_beside_a_hover(
    window: &mut Window<'_>,
    scale: f32,
    (current, beside): (Rectangle, Point),
    what: &str,
) {
    // One clock, its end before the time-out of a focus frame (4 s).
    let now = Instant::now();
    let settled = |window: &mut Window<'_>, cursor: mouse::Cursor, from: u64| {
        for ms in [0, 500, 1000] {
            let _ = window.frame(now + Duration::from_millis(from + ms), cursor);
        }
        window.shot_under(scale, cursor)
    };
    let away = mouse::Cursor::Unavailable;
    let plain = settled(window, away, 0);
    window.focus(ID);
    let ringed = settled(window, away, 1000);
    let hovered = settled(window, at(beside), 2000);
    assert_ne!(ringed, hovered, "{what}: the hover shows");
    let mut lined = 0;
    for y in 0..(window.size.height * scale).round() as u32 {
        for x in 0..(window.size.width * scale).round() as u32 {
            let middle = Point::new((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
            let pixel = |shot: &[u8]| window.pixel(shot, scale, x, y);
            let with = pixel(&ringed);
            if current.contains(middle) && with != pixel(&plain) {
                lined += 1;
                assert_eq!(pixel(&hovered), with, "{what}: ({x}, {y})");
            }
        }
    }
    assert!(lined > 0, "{what}: no focus frame");
}

/// Pending (526): a row hovered under the current one, whose box begins
/// inside a device pixel at 1.25 and 1.5, lays nothing of its own line over
/// the current row's focus frame. In dark alone: in light kde-breeze states
/// the frame white on white (kde-more.md K267), where nothing shows.
#[test]
fn a_hovered_row_leaves_its_neighbours_focus_frame_whole() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let rows = (0..3).map(|_| ListRow::new(label("Row")));
        let list = List::new(&r, rows, None, |_| ())?.id(widget::Id::new(ID));
        let element = crate::widgets::window_scale(Some(scale), list);
        let mut window = Window::new(element, SIZE)?;
        let (_, rows) = nodes(&window);
        let [first, second, ..] = rows.as_slice() else {
            return Err("no rows".into());
        };
        let places = (first.bounds(), second.bounds().center());
        let what = format!("at {scale}");
        assert_ring_kept_beside_a_hover(&mut window, scale, places, &what);
    }
    Ok(())
}

/// No rectangle on a selected current row, in a list whose focus a press
/// under its rows gave (no row is current then, K271), or in a list
/// without the focus or in a window without the OS's (K267); the focus the
/// application gives rings the first row as Tab does (K271).
#[test]
fn no_ring_when_selected_unfocused_or_focused_by_the_pointer() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let left = |window: &Window<'_>| -> Result<(f32, f32), Box<dyn std::error::Error>> {
        let row = nodes(window).1.first().ok_or("no row")?.bounds();
        Ok((row.x + 2.0, row.center_y()))
    };
    let (mut window, _) = rows_of(&r, 3, Some(0), Length::Shrink)?;
    tab_in(&mut window);
    let (x, y) = left(&window)?;
    let shot = shot_at(&mut window, away);
    let selected = px(&window, &shot, x + 3.0, y);
    assert!(!lined_at(&window, &shot, x, y), "selected");
    assert_eq!(px(&window, &shot, x, y), selected, "the selected fill");
    let (mut window, _) = rows_of(&r, 3, None, Length::Shrink)?;
    let (x, y) = left(&window)?;
    let shot = shot_at(&mut window, away);
    assert!(near(px(&window, &shot, x, y), DARK_BASE, 1.0), "unfocused");
    window.focus(ID);
    let shot = shot_at(&mut window, away);
    assert!(
        lined_at(&window, &shot, x, y),
        "a focus the application gave"
    );
    let (mut window, chosen) = under_the_rows(&r)?;
    let shot = shot_at(&mut window, away);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert!(chosen.borrow().is_empty(), "nothing chosen");
    assert!(
        near(px(&window, &shot, x, y), DARK_BASE, 1.0),
        "a focus a press under the rows gave"
    );
    let (mut window, _) = rows_of(&r, 3, None, Length::Shrink)?;
    tab_in(&mut window);
    let _ = send(
        &mut window,
        Event::Window(iced_core::window::Event::Unfocused),
        away,
    );
    let shot = shot_at(&mut window, away);
    assert!(
        near(px(&window, &shot, x, y), DARK_BASE, 1.0),
        "the window without the OS's focus"
    );
    Ok(())
}

/// K267: after Tab made the first row current, Down chooses the second.
#[test]
fn down_after_tab_chooses_the_second_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
    tab_in(&mut window);
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![1]);
    Ok(())
}

/// A list of three rows in kde-breeze dark filling the window, given the
/// focus by a press and a release under its rows, where no row is.
fn under_the_rows(
    r: &ResolvedTheme,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let (mut window, chosen) = rows_of(r, 3, None, Length::Fill)?;
    let (list, rows) = nodes(&window);
    let last = rows.last().ok_or("no row")?.bounds();
    let point = Point::new(last.center_x(), last.y + last.height + 10.0);
    if !list.contains(point) {
        return Err("no room under the rows".into());
    }
    let _ = send(&mut window, press(), at(point));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, release, at(point));
    Ok((window, chosen))
}

/// K271 (6): given the focus by a press under its rows, a list has no
/// current row; then Down, Up, Home, End, Page Down and Page Up each make
/// the first row current and choose it, and Space does nothing and is
/// left to what is round the list.
#[test]
fn from_no_current_row_a_key_chooses_the_first() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    for named in [
        key::Named::ArrowDown,
        key::Named::ArrowUp,
        key::Named::Home,
        key::Named::End,
        key::Named::PageDown,
        key::Named::PageUp,
    ] {
        let (mut window, chosen) = under_the_rows(&r)?;
        let key = key_event(keyboard::Key::Named(named), None, false);
        assert!(
            send(&mut window, key, mouse::Cursor::Unavailable),
            "{named:?}"
        );
        assert_eq!(*chosen.borrow(), vec![0], "{named:?}");
    }
    let (mut window, chosen) = under_the_rows(&r)?;
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    assert!(
        !send(&mut window, space, mouse::Cursor::Unavailable),
        "Space"
    );
    assert!(chosen.borrow().is_empty(), "Space");
    Ok(())
}

/// Review 64 minor 4: the Menu key taken by a list with no current row and
/// no context menu round it states the point and the hook for a menu that
/// is not there; the next event clears both.
#[test]
fn a_menu_key_hook_no_menu_takes_is_cleared_at_the_next_event() -> TestResult {
    let (mut window, _) = under_the_rows(&kde_dark(Direction::Ltr))?;
    let menu_key = key_event(keyboard::Key::Named(key::Named::ContextMenu), None, false);
    let _ = send(&mut window, menu_key, mouse::Cursor::Unavailable);
    let stated = crate::scale::take_menu_key_closing();
    assert!(stated.is_some(), "stated at the Menu key");
    crate::scale::menu_key_closing(stated.ok_or("no hook")?);
    crate::scale::menu_key_at(Point::ORIGIN);
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    });
    let _ = send(&mut window, moved, mouse::Cursor::Unavailable);
    assert!(crate::scale::take_menu_key_closing().is_none(), "the hook");
    assert!(crate::scale::take_menu_key_at().is_none(), "the point");
    Ok(())
}

/// K293 (M20): given the focus by a press under its rows, a list with no
/// current row takes Left and Right, with Control and without (K349), as
/// the other keys: each makes the first row current and
/// chooses it; with a row current the list passes them on, with Control
/// and without, and nothing changes: the row, its choice, the focus and the
/// scroll (probe Q1, K468: 64 of 64 steps; probe Q35, K790).
#[test]
fn from_no_current_row_left_and_right_choose_the_first() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    for named in [key::Named::ArrowLeft, key::Named::ArrowRight] {
        let plain = key_event(keyboard::Key::Named(named), None, false);
        for (key, what) in [(plain.clone(), "plain"), (control_key(named), "Control")] {
            let (mut window, chosen) = under_the_rows(&r)?;
            assert!(send(&mut window, key, away), "{named:?}, {what}");
            assert_eq!(*chosen.borrow(), vec![0], "{named:?}, {what}");
        }
        for (key, what) in [(plain.clone(), "plain"), (control_key(named), "Control")] {
            let (mut window, chosen) = rows_of(&r, 3, Some(1), Length::Fill)?;
            window.focus(ID);
            assert!(
                !send(&mut window, key, away),
                "{named:?}, {what}: passed on"
            );
            assert!(chosen.borrow().is_empty(), "{named:?}, {what}: chosen");
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
            assert_eq!(scrolled_y(&window)?, 0.0, "{named:?}, {what}: scrolled");
        }
    }
    Ok(())
}

/// The wheel over a disabled list goes on to what is round it and the list
/// does not scroll, as over a disabled Qt view (probe Q1, K470); an
/// enabled list scrolls and keeps it.
#[test]
fn a_disabled_lists_wheel_goes_on_to_what_is_round_it() -> TestResult {
    let r = kde();
    for enabled in [true, false] {
        let list = List::new(
            &r,
            (0..12).map(|_| ListRow::new(label("Row"))),
            None,
            |_| (),
        )?
        .height(Length::Fixed(100.0))
        .enabled(enabled);
        let mut window = Window::new(list.into(), SIZE)?;
        let center = window.node.bounds().center();
        let captured = send(&mut window, wheel_by(-30.0), at(center));
        let _ = window.redraw_at(Instant::now());
        assert_eq!(captured, enabled, "enabled {enabled}: kept");
        assert_eq!(scrolled_y(&window)? > 0.0, enabled, "enabled {enabled}");
    }
    Ok(())
}

/// K293, K300 (M20): a press of the right or the middle button acts as
/// the left one: on row 2 it gives the list the focus and chooses the row;
/// under the rows it gives the focus and makes no row current, and Down
/// then chooses the first. The list keeps neither press from what is round
/// it, and one outside the list takes no focus away (not measured), where
/// a left one there takes it.
#[test]
fn the_right_and_middle_buttons_press_as_the_left() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        let (mut window, chosen) = rows_of(&r, 3, None, Length::Fill)?;
        let (list, rows) = nodes(&window);
        let (row, last) = (
            rows.get(2).ok_or("no row")?.bounds(),
            rows.last().ok_or("no row")?.bounds(),
        );
        let under = Point::new(last.center_x(), last.y + last.height + 10.0);
        if !list.contains(under) {
            return Err("no room under the rows".into());
        }
        // The press goes on to what is round the list (K300).
        assert!(
            !send(&mut window, pressed.clone(), at(row.center())),
            "{button:?}"
        );
        assert!(!send(&mut window, released.clone(), at(row.center())));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
        assert_eq!(*chosen.borrow(), vec![2], "{button:?} on row 2");

        let (mut window, chosen) = rows_of(&r, 3, None, Length::Fill)?;
        assert!(
            !send(&mut window, pressed.clone(), at(under)),
            "{button:?} under"
        );
        let _ = send(&mut window, released.clone(), at(under));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
        assert!(chosen.borrow().is_empty(), "{button:?} under the rows");
        let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
        assert!(send(&mut window, down, away));
        assert_eq!(*chosen.borrow(), vec![0], "{button:?}, then Down");

        let (mut window, _) = rows_of(&r, 3, None, Length::Fixed(120.0))?;
        let (list, _) = nodes(&window);
        let outside = Point::new(list.center_x(), list.y + list.height + 20.0);
        if list.contains(outside) || outside.y >= SIZE.height {
            return Err("no room under the list".into());
        }
        tab_in(&mut window);
        let _ = send(&mut window, pressed, at(outside));
        let _ = send(&mut window, released, at(outside));
        assert_eq!(
            window.focused(),
            Some(widget::Id::new(ID)),
            "{button:?} outside"
        );
        let _ = send(&mut window, press(), at(outside));
        assert_eq!(window.focused(), None, "the left button outside");
    }
    Ok(())
}

/// The design triage's S1 of review 24: a `mouse_area` round a list still
/// has the right press on a row, as KDE's view sends its context menu
/// event after choosing the row (K300): the row is chosen, the list holds
/// the focus, and the area's message is published too.
#[test]
fn a_mouse_area_round_a_list_has_its_right_press() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (window, _) = rows_of(&r, 3, None, Length::Fill)?;
    let (_, rows) = nodes(&window);
    let row = rows.get(2).ok_or("no row")?.bounds().center();
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let rows: Vec<ListRow<'static, (), iced::Renderer>> =
        (0..3).map(|_| ListRow::new(label("Row"))).collect();
    let list = List::new(&r, rows, None, move |i| push.borrow_mut().push(i))?
        .height(Length::Fill)
        .id(widget::Id::new(ID));
    let area = iced_widget::mouse_area(list).on_right_press(());
    let element: Element<'static, (), Theme, iced::Renderer> = area.into();
    let mut window = Window::new(element, SIZE)?;
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::CursorMoved { position: row }),
        at(row),
    );
    let (_, told) = send_told(&mut window, right, at(row));
    assert_eq!(*chosen.borrow(), vec![2]);
    assert_eq!(told, 2, "the choice and the area's message");
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    Ok(())
}

/// K380, for a list of one choice: a right press on the chosen row
/// leaves the choice and makes the row current; one on another row makes
/// it current and chooses it alone; the release changes nothing and the
/// list keeps the focus. A middle press is taken as the right one (not
/// measured).
#[test]
fn a_right_press_on_the_chosen_row_keeps_the_choice() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let down = || key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        for (row, sent) in [(2, vec![]), (4, vec![4])] {
            let (mut window, chosen) = rows_of(&r, 6, Some(2), Length::Fill)?;
            let (_, rows) = nodes(&window);
            let point = rows.get(row).ok_or("no row")?.bounds().center();
            let _ = send(&mut window, pressed.clone(), at(point));
            assert_eq!(*chosen.borrow(), sent, "{button:?} on row {row}");
            let _ = send(&mut window, released.clone(), at(point));
            assert_eq!(*chosen.borrow(), sent, "{button:?}'s release on row {row}");
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
            // The application shows the row it was told is chosen.
            let (mut next, chosen) = rows_of(&r, 6, Some(row), Length::Fill)?;
            std::mem::swap(&mut window.element, &mut next.element);
            window.tree.diff(window.element.as_widget());
            window.relayout();
            assert!(send(&mut window, down(), away));
            assert_eq!(
                *chosen.borrow(),
                vec![row + 1],
                "{button:?} on row {row}, then Down"
            );
        }
    }
    Ok(())
}

/// K381: Escape on a focused list, twice, leaves it the focus, its
/// current row and its choice, and the list never keeps it, so a dialog
/// round it closes (probe G5, K445: 27 of 27).
#[test]
fn escape_leaves_a_list_as_it_is() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let (mut window, chosen) = rows_of(&r, 6, Some(2), Length::Fill)?;
    tab_in(&mut window);
    let escape = key_event(keyboard::Key::Named(key::Named::Escape), None, false);
    for _ in 0..2 {
        assert!(!send(&mut window, escape.clone(), away), "Escape kept");
        assert!(
            chosen.borrow().is_empty(),
            "Escape chose {:?}",
            chosen.borrow()
        );
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    }
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, away));
    assert_eq!(*chosen.borrow(), vec![3], "the current row kept");
    Ok(())
}

/// K271: the row Tab made current stays current after the focus goes away
/// and a press under the rows gives it back, ringed then, though no key
/// gave that focus.
#[test]
fn the_current_row_stays_across_a_pointer_focus() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (mut window, chosen) = rows_of(&r, 3, None, Length::Fill)?;
    tab_in(&mut window);
    window.operate_chained(iced_core::widget::operation::focusable::unfocus());
    let (list, rows) = nodes(&window);
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
        return Err("no rows".into());
    };
    let (first, last) = (first.bounds(), last.bounds());
    let point = Point::new(last.center_x(), last.y + last.height + 10.0);
    if !list.contains(point) {
        return Err("no room under the rows".into());
    }
    let _ = send(&mut window, press(), at(point));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, release, at(point));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(lined_at(&window, &shot, first.x + 2.0, first.center_y()));
    assert!(chosen.borrow().is_empty());
    Ok(())
}

/// K271: Shift+Tab into a list makes its first row current, as Tab does,
/// and the window's activation makes it current in a list a press under
/// its rows left with none.
#[test]
fn shift_tab_and_the_windows_activation_make_the_first_row_current() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let first_lined = |window: &mut Window<'_>| -> Result<bool, Box<dyn std::error::Error>> {
        let row = nodes(window).1.first().ok_or("no row")?.bounds();
        let shot = shot_at(window, away);
        Ok(lined_at(window, &shot, row.x + 2.0, row.center_y()))
    };
    let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
    let shift_tab = crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(key::Named::Tab),
        None,
        false,
        keyboard::Modifiers::SHIFT,
    );
    let _ = send(&mut window, shift_tab, away);
    window.operate_chained(iced_core::widget::operation::focusable::focus_previous());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert!(first_lined(&mut window)?, "Shift+Tab");
    let (mut window, _) = under_the_rows(&r)?;
    assert!(!first_lined(&mut window)?, "after the press");
    for event in [
        iced_core::window::Event::Unfocused,
        iced_core::window::Event::Focused,
    ] {
        let _ = send(&mut window, Event::Window(event), away);
    }
    assert!(first_lined(&mut window)?, "after the window's activation");
    assert!(chosen.borrow().is_empty());
    Ok(())
}

/// K271: Space chooses the current row; Tab makes the first current, Space
/// chooses it.
#[test]
fn space_chooses_the_current_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (mut window, chosen) = rows_of(&r, 3, None, Length::Shrink)?;
    tab_in(&mut window);
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    assert!(send(&mut window, space, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![0]);
    Ok(())
}

/// K271: the row chosen stays current once the application clears the
/// choice, ringed while the list holds the focus, and Down moves on from
/// it; it stays current across the focus going away and coming back.
#[test]
fn a_cleared_choice_leaves_its_row_current() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let push2 = Rc::clone(&chosen);
    let rows = || {
        (0..3)
            .map(|_| ListRow::new(label("Row")))
            .collect::<Vec<_>>()
    };
    let list =
        List::new(&r, rows(), Some(1), move |i| push.borrow_mut().push(i))?.id(widget::Id::new(ID));
    let mut window = Window::new(list.into(), SIZE)?;
    tab_in(&mut window);
    let cleared =
        List::new(&r, rows(), None, move |i| push2.borrow_mut().push(i))?.id(widget::Id::new(ID));
    window.rebuild(cleared.into());
    let (_, nodes) = nodes(&window);
    let (Some(first), Some(second)) = (nodes.first(), nodes.get(1)) else {
        return Err("no rows".into());
    };
    let (first, second) = (first.bounds(), second.bounds());
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(
        lined_at(&window, &shot, second.x + 2.0, second.center_y()),
        "the second ringed"
    );
    assert!(
        !lined_at(&window, &shot, first.x + 2.0, first.center_y()),
        "the first not"
    );
    window.operate_chained(iced_core::widget::operation::focusable::unfocus());
    assert_eq!(window.focused(), None);
    window.focus(ID);
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert!(
        lined_at(&window, &shot, second.x + 2.0, second.center_y()),
        "focus back"
    );
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![2]);
    Ok(())
}

/// K267: hovered as well, the rectangle stands over the hover box, inside
/// the hover's line, which stays as on a row not current.
#[test]
fn the_ring_stands_over_the_hover_box() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let mut shots = Vec::new();
    for current in [false, true] {
        let (mut window, _) = rows_of(&r, 3, None, Length::Shrink)?;
        tab_in(&mut window);
        let hovered = if current { 0 } else { 1 };
        let row = nodes(&window).1.get(hovered).ok_or("no row")?.bounds();
        let over = at(row.center());
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::CursorMoved {
                position: row.center(),
            }),
            over,
        );
        let shot = shot_at(&mut window, over);
        let y = row.center_y();
        let line = px(&window, &shot, row.x + 1.0, y);
        let fill = px(&window, &shot, row.x + 3.0, y);
        assert_ne!(line, fill, "the hover's line");
        assert_eq!(lined_at(&window, &shot, row.x + 2.0, y), current);
        shots.push((line, fill));
    }
    assert_eq!(shots.first(), shots.get(1), "the hover box kept");
    Ok(())
}

/// K267: with a 16 px leading icon the rectangle's leading line stands 24
/// inside the row, the icon outside it, its other sides as without one;
/// from right to left mirrored.
#[test]
fn with_an_icon_the_ring_begins_after_it() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = kde_dark(direction);
        let rows = (0..2)
            .map(|_| ListRow::new(label("Icon")).icon(Icon::in_text_color(square())))
            .collect();
        let (mut window, _) = list_of(&r, rows, None, Length::Shrink)?;
        tab_in(&mut window);
        let row = nodes(&window).1.first().ok_or("no row")?.bounds();
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let y = row.center_y();
        let right = row.x + row.width;
        let (lead, lead_out, trail) = if direction == Direction::Rtl {
            (right - 25.0, right - 24.0, row.x + 2.0)
        } else {
            (row.x + 24.0, row.x + 23.0, right - 3.0)
        };
        assert!(lined_at(&window, &shot, lead, y), "{direction:?}: lead");
        assert!(
            !lined_at(&window, &shot, lead_out, y),
            "{direction:?}: before the lead"
        );
        assert!(lined_at(&window, &shot, trail, y), "{direction:?}: trail");
    }
    Ok(())
}

/// Every frame the list reads is `list.item_focus` asked with the row's
/// flags and `FOCUSED`, `FOCUS_VISIBLE` too for a focus a key gave; the
/// disabled look, which draws a disabled row of an enabled list, asks each
/// with `DISABLED` too (F4).
#[test]
fn the_frames_are_asked_with_the_rows_flags() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let l = &r.list;
    for (enabled, always) in [(true, WidgetState::NONE), (false, WidgetState::DISABLED)] {
        let look = list_look(&r, enabled)?;
        for (selected, chosen) in [(false, WidgetState::NONE), (true, WidgetState::SELECTED)] {
            for (pointer, at) in POINTER.iter().enumerate() {
                for (key, focus) in [false, true].into_iter().zip(FOCUS) {
                    let i =
                        super::super::rows::focus_index(selected, pointer, key).ok_or("index")?;
                    let want = focus_frame(&l.item_focus(chosen | *at | focus | always), "")?;
                    assert_eq!(
                        look.focus.get(i),
                        Some(&want),
                        "{enabled} {chosen:?} {at:?} {focus:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

/// A list of `count` rows of kde-breeze dark, the one at `selected` chosen,
/// each choice pushed to `chosen`, its cleared choice a message of its own
/// where `deselect`.
fn deselecting(
    r: &ResolvedTheme,
    count: usize,
    selected: Option<usize>,
    chosen: &Chosen,
    deselect: bool,
) -> Mapped<El<'static>> {
    let push = Rc::clone(chosen);
    let rows = (0..count).map(|_| ListRow::new(label("Row")));
    let list = List::new(r, rows, selected, move |i| push.borrow_mut().push(i))?
        .height(Length::Fill)
        .id(widget::Id::new(ID));
    Ok(if deselect { list.on_deselect(()) } else { list }.into())
}

/// The press of Space with Control.
fn control_space() -> Event {
    crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(key::Named::Space),
        Some(" "),
        false,
        keyboard::Modifiers::CTRL,
    )
}

/// Whether the shot of `window` rings row `i`.
fn ringed_row(window: &mut Window<'_>, i: usize) -> Result<bool, Box<dyn std::error::Error>> {
    let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
    let shot = shot_at(window, mouse::Cursor::Unavailable);
    Ok(lined_at(window, &shot, row.x + 2.0, row.center_y()))
}

/// K271 (2), K273 (4): Ctrl+Space chooses the current row Tab made current,
/// and on the chosen row sends the cleared choice, the row staying current
/// and ringed again once the application clears it; a second Ctrl+Space
/// chooses it again. Without `on_deselect` Ctrl+Space on the chosen row
/// sends nothing, though the list takes the key.
#[test]
fn control_space_toggles_the_current_rows_choice() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(deselecting(&r, 3, None, &chosen, true)?, SIZE)?;
    tab_in(&mut window);
    assert_eq!(send_told(&mut window, control_space(), away), (true, 1));
    assert_eq!(*chosen.borrow(), vec![0], "chosen");
    window.rebuild(deselecting(&r, 3, Some(0), &chosen, true)?);
    assert!(!ringed_row(&mut window, 0)?, "the chosen row");
    assert_eq!(send_told(&mut window, control_space(), away), (true, 1));
    assert_eq!(
        *chosen.borrow(),
        vec![0],
        "the choice cleared, nothing chosen"
    );
    window.rebuild(deselecting(&r, 3, None, &chosen, true)?);
    assert!(ringed_row(&mut window, 0)?, "current, ringed again");
    assert_eq!(send_told(&mut window, control_space(), away), (true, 1));
    assert_eq!(*chosen.borrow(), vec![0, 0], "chosen again");
    let mut window = Window::new(deselecting(&r, 3, Some(1), &chosen, false)?, SIZE)?;
    tab_in(&mut window);
    assert_eq!(send_told(&mut window, control_space(), away), (true, 0));
    Ok(())
}

/// K271 (3): Ctrl+click on the chosen row sends the cleared choice at its
/// release (K447: the list chooses one row, SingleSelection), not at its
/// press, and leaves it current, ringed once the application clears it,
/// also where the application builds its view again between the press of
/// Ctrl and the click; with Ctrl released a click on another row chooses
/// it, at the press, and a plain click on the chosen row sends nothing.
/// Without `on_deselect` Ctrl+click on the chosen row sends nothing.
#[test]
fn control_click_on_the_chosen_row_clears_the_choice() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let chosen: Chosen = Rc::default();
    let control = |held: bool| {
        let modifiers = if held {
            keyboard::Modifiers::CTRL
        } else {
            keyboard::Modifiers::default()
        };
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
    };
    let left = mouse::Button::Left;
    let click =
        |window: &mut Window<'_>, i: usize| -> Result<[usize; 2], Box<dyn std::error::Error>> {
            let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
            window.a_while_later();
            let pressed = press_at(window, row.center(), left);
            Ok([pressed, release_at(window, row.center(), left)])
        };
    for rebuilt in [false, true] {
        chosen.borrow_mut().clear();
        let mut window = Window::new(deselecting(&r, 3, Some(2), &chosen, true)?, SIZE)?;
        let plain = click(&mut window, 2)?;
        assert_eq!(plain, [0, 0], "a plain click on the chosen row");
        let _ = send(&mut window, control(true), mouse::Cursor::Unavailable);
        if rebuilt {
            window.rebuild(deselecting(&r, 3, Some(2), &chosen, true)?);
        }
        let what = format!("Ctrl+click on the chosen row, rebuilt {rebuilt}");
        assert_eq!(click(&mut window, 2)?, [0, 1], "{what}");
        assert!(chosen.borrow().is_empty(), "{what}: nothing chosen");
        window.rebuild(deselecting(&r, 3, None, &chosen, true)?);
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
        assert!(ringed_row(&mut window, 2)?, "{what}: current, ringed");
        let _ = send(&mut window, control(false), mouse::Cursor::Unavailable);
        assert_eq!(click(&mut window, 1)?, [1, 0], "a click on another row");
        assert_eq!(*chosen.borrow(), vec![1], "chosen");
    }
    let mut window = Window::new(deselecting(&r, 3, Some(2), &chosen, false)?, SIZE)?;
    let _ = send(&mut window, control(true), mouse::Cursor::Unavailable);
    assert_eq!(click(&mut window, 2)?, [0, 0], "without on_deselect");
    Ok(())
}

/// K271 (3) with a finger, a cancelled touch no release (not measured):
/// Ctrl held, a finger pressed on the chosen row sends nothing, and lost
/// there clears no choice; lifted there, as a left button's release, it
/// sends the cleared choice.
#[test]
fn a_lost_finger_with_control_clears_no_choice() -> TestResult {
    use iced_core::touch;
    let r = kde_dark(Direction::Ltr);
    let id = touch::Finger(0);
    let control = Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL));
    for (lost, want) in [(true, 0), (false, 1)] {
        let chosen: Chosen = Rc::default();
        let mut window = Window::new(deselecting(&r, 3, Some(2), &chosen, true)?, SIZE)?;
        let _ = send(&mut window, control.clone(), mouse::Cursor::Unavailable);
        let position = nodes(&window).1.get(2).ok_or("no row")?.bounds().center();
        window.a_while_later();
        let touched = Event::Touch(touch::Event::FingerPressed { id, position });
        let (_, told) = send_told(&mut window, touched, at(position));
        assert_eq!(told, 0, "lost {lost}: the press");
        let ended = if lost {
            touch::Event::FingerLost { id, position }
        } else {
            touch::Event::FingerLifted { id, position }
        };
        let (_, told) = send_told(&mut window, Event::Touch(ended), at(position));
        assert_eq!(told, want, "lost {lost}");
        assert!(chosen.borrow().is_empty(), "lost {lost}: nothing chosen");
    }
    Ok(())
}

/// K273 (2): a press on the scroll bar of a list with no current row gives
/// it the focus with none current: Down then chooses the first, not the
/// second.
#[test]
fn a_press_on_the_bar_makes_no_row_current() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (mut window, chosen) = rows_of(&r, 20, None, Length::Fixed(100.0))?;
    let (list, _) = nodes(&window);
    let bar = Point::new(list.x + list.width - 4.0, list.center_y());
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    assert!(
        send(&mut window, press(), at(bar)),
        "the bar takes the press"
    );
    let _ = send(&mut window, release, at(bar));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![0]);
    Ok(())
}

/// A list of `r` of a row for each of `keys`, keyed by it where `keyed`,
/// those whose key is in `off` disabled, filling the window, the one at
/// `selected` chosen, each choice pushed to `chosen`, its cleared choice a
/// message of its own.
fn keyed(
    r: &ResolvedTheme,
    (keys, off, keyed): (&[u32], &[u32], bool),
    selected: Option<usize>,
    chosen: &Chosen,
) -> Mapped<El<'static>> {
    Ok(keyed_list(r, (keys, off, keyed), selected, chosen)?.into())
}

/// The list of [`keyed`], to be set further.
fn keyed_list(
    r: &ResolvedTheme,
    (keys, off, keyed): (&[u32], &[u32], bool),
    selected: Option<usize>,
    chosen: &Chosen,
) -> Mapped<List<'static, (), iced::Renderer>> {
    let push = Rc::clone(chosen);
    let rows = keys.iter().map(|key| {
        let row = ListRow::new(label("Row")).enabled(!off.contains(key));
        if keyed { row.key(*key) } else { row }
    });
    Ok(
        List::new(r, rows, selected, move |i| push.borrow_mut().push(i))?
            .height(Length::Fill)
            .on_deselect(())
            .id(widget::Id::new(ID)),
    )
}

/// The press of `named` with Control.
fn control_key(named: key::Named) -> Event {
    crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(named),
        None,
        false,
        keyboard::Modifiers::CTRL,
    )
}

/// The list of [`keyed`] with `keys` and `off`, keyed, given the focus by
/// Tab with the row at `current` chosen, then its choice cleared by
/// Ctrl+Space where `cleared`: `current` current, chosen or not.
fn current_at(
    r: &ResolvedTheme,
    (keys, off): (&[u32], &[u32]),
    current: usize,
    cleared: bool,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(keyed(r, (keys, off, true), Some(current), &chosen)?, SIZE)?;
    tab_in(&mut window);
    if cleared {
        let _ = send(&mut window, control_space(), mouse::Cursor::Unavailable);
        window.rebuild(keyed(r, (keys, off, true), None, &chosen)?);
    }
    Ok((window, chosen))
}

/// K273 (5): where the application replaces the rows, none of their keys
/// kept, no row is current, none ringed, whether one was chosen or Tab made
/// the first current, and none comes back while the list keeps the focus;
/// Down then chooses the first.
#[test]
fn replaced_rows_have_no_current_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    for selected in [None, Some(2)] {
        let chosen: Chosen = Rc::default();
        let mut window = Window::new(keyed(&r, (&[0, 1, 2], &[], true), selected, &chosen)?, SIZE)?;
        tab_in(&mut window);
        let replaced = keyed(&r, (&[10, 11, 12, 13], &[], true), None, &chosen)?;
        window.rebuild(replaced);
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
        for i in 0..4 {
            assert!(!ringed_row(&mut window, i)?, "{selected:?}: row {i}");
        }
        let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
        assert!(send(&mut window, down, away), "{selected:?}");
        assert_eq!(*chosen.borrow(), vec![0], "{selected:?}");
    }
    Ok(())
}

/// Without keys the current row keeps its number where the rows change:
/// Tab made row 0 current, and with a row added it stays ringed, Down then
/// choosing row 1; a chosen row 2 whose number lies past the last of two
/// rows leaves none current and none ringed while the list keeps the
/// focus, and Down then chooses the first.
#[test]
fn without_keys_the_current_row_keeps_its_number() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let down = || key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(keyed(&r, (&[0, 1, 2], &[], false), None, &chosen)?, SIZE)?;
    tab_in(&mut window);
    window.rebuild(keyed(&r, (&[9, 0, 1, 2], &[], false), None, &chosen)?);
    assert!(ringed_row(&mut window, 0)?, "row 0 kept");
    assert!(send(&mut window, down(), away));
    assert_eq!(*chosen.borrow(), vec![1], "Down from row 0");
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(keyed(&r, (&[0, 1, 2], &[], false), Some(2), &chosen)?, SIZE)?;
    tab_in(&mut window);
    window.rebuild(keyed(&r, (&[0, 1], &[], false), None, &chosen)?);
    for i in 0..2 {
        assert!(!ringed_row(&mut window, i)?, "row {i}");
    }
    assert!(send(&mut window, down(), away));
    assert_eq!(*chosen.borrow(), vec![0], "Down from none");
    Ok(())
}

/// K275 (7): with keys, the current row, unselected after Ctrl+Space,
/// moves with its row where rows are added or removed before it and stays
/// where one is added after it, ringed in its place; nothing is chosen;
/// Down then chooses the row after it.
#[test]
fn with_keys_the_current_row_moves_with_its_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3, 4, 5], &[]), 3, true)?;
    assert!(ringed_row(&mut window, 3)?, "row 3 current");
    for (keys, at) in [
        (&[0, 9, 1, 2, 3, 4, 5][..], 4),
        (&[1, 2, 3, 4, 5][..], 2),
        (&[1, 2, 3, 8, 4, 5][..], 2),
    ] {
        window.rebuild(keyed(&r, (keys, &[], true), None, &chosen)?);
        let _ = window.redraw_at(iced_core::time::Instant::now());
        for i in 0..keys.len() {
            assert_eq!(ringed_row(&mut window, i)?, i == at, "{keys:?}: row {i}");
        }
    }
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, away));
    assert_eq!(*chosen.borrow(), vec![3], "Down");
    Ok(())
}

/// K275 (7), K277: with keys, removing the current row makes the first row
/// not disabled after it current and chooses it, chosen or not before;
/// where no row follows, the new last row; where every row after it is
/// disabled, the nearest enabled row before it (K777); where the application
/// names a chosen row of its own, that one is current and nothing is sent.
#[test]
fn removing_the_current_row_chooses_the_next() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let now = iced_core::time::Instant::now;
    for cleared in [false, true] {
        let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3, 4], &[]), 2, cleared)?;
        window.rebuild(keyed(&r, (&[0, 1, 3, 4], &[3], true), None, &chosen)?);
        let _ = window.redraw_at(now());
        assert_eq!(*chosen.borrow(), vec![3], "past disabled row 2, {cleared}");
        let _ = window.redraw_at(now());
        assert_eq!(*chosen.borrow(), vec![3], "once, {cleared}");
    }
    let (mut window, chosen) = current_at(&r, (&[0, 1, 2], &[]), 2, true)?;
    window.rebuild(keyed(&r, (&[0, 1], &[], true), None, &chosen)?);
    let _ = window.redraw_at(now());
    assert_eq!(*chosen.borrow(), vec![1], "the new last row");
    let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3, 4], &[]), 2, true)?;
    window.rebuild(keyed(&r, (&[0, 1, 3, 4], &[3, 4], true), None, &chosen)?);
    let _ = window.redraw_at(now());
    assert_eq!(*chosen.borrow(), vec![1], "every row after it disabled");
    let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3, 4], &[]), 2, false)?;
    window.rebuild(keyed(&r, (&[0, 1, 3, 4], &[], true), Some(0), &chosen)?);
    let _ = window.redraw_at(now());
    assert!(chosen.borrow().is_empty(), "the application's choice");
    Ok(())
}

/// kde-more.md K285 (M10): several rows removed or inserted at once follow
/// the rules of one. Of rows 0 to 11, row 5 current, chosen or not: rows 2
/// and 3 removed move it to row 3, unchosen still where it was, nothing
/// sent; a block holding it (rows 5 and 6, rows 4 to 6) makes the first
/// row after the block current and chooses it, rows 5 and 4; no row after
/// the block (rows 5 to 11, rows 3 to 11) the new last row, 4 and 2; two
/// rows inserted at 5 move it to row 7, three at 2 to row 8.
#[test]
fn several_rows_at_once_follow_the_rules_of_one() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let now = iced_core::time::Instant::now;
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    let without = |gone: std::ops::Range<u32>| -> Vec<u32> {
        keys.iter().copied().filter(|k| !gone.contains(k)).collect()
    };
    let with = |at: usize, new: &[u32]| -> Vec<u32> {
        let mut all = keys.clone();
        all.splice(at..at, new.iter().copied());
        all
    };
    for cleared in [false, true] {
        for (rows, made) in [
            (without(5..7), 5_usize),
            (without(4..7), 4),
            (without(5..12), 4),
            (without(3..12), 2),
        ] {
            let what = format!("{rows:?}, cleared: {cleared}");
            let (mut window, chosen) = current_at(&r, (&keys, &[]), 5, cleared)?;
            chosen.borrow_mut().clear();
            window.rebuild(keyed(&r, (&rows, &[], true), None, &chosen)?);
            let _ = window.redraw_at(now());
            assert_eq!(*chosen.borrow(), vec![made], "{what}");
        }
        for (rows, moved) in [
            (without(2..4), 3_usize),
            (with(5, &[20, 21]), 7),
            (with(2, &[20, 21, 22]), 8),
        ] {
            let what = format!("{rows:?}, cleared: {cleared}");
            let (mut window, chosen) = current_at(&r, (&keys, &[]), 5, cleared)?;
            chosen.borrow_mut().clear();
            let selected = (!cleared).then_some(moved);
            window.rebuild(keyed(&r, (&rows, &[], true), selected, &chosen)?);
            let _ = window.redraw_at(now());
            assert!(chosen.borrow().is_empty(), "{what}: nothing sent");
            let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
            assert!(send(&mut window, down, away), "{what}");
            assert_eq!(*chosen.borrow(), vec![moved + 1], "{what}: Down");
        }
    }
    Ok(())
}

/// kde-more.md K290 (M16): a list's Control with Home, End, Page Down and
/// Page Up goes and chooses as without Control, from row 5 of 12, chosen
/// or not.
#[test]
fn control_with_home_end_and_the_page_keys_goes_as_without() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    for named in [
        key::Named::Home,
        key::Named::End,
        key::Named::PageDown,
        key::Named::PageUp,
    ] {
        for cleared in [false, true] {
            let mut reached = Vec::new();
            for event in [
                key_event(keyboard::Key::Named(named), None, false),
                control_key(named),
            ] {
                let (mut window, chosen) = current_at(&r, (&keys, &[]), 5, cleared)?;
                chosen.borrow_mut().clear();
                assert!(send(&mut window, event, away), "{named:?}");
                reached.push(chosen.borrow().clone());
            }
            let [plain, control] = reached.as_slice() else {
                return Err("two runs".into());
            };
            assert_eq!(plain.len(), 1, "{named:?}, cleared: {cleared}");
            assert_eq!(plain, control, "{named:?}, cleared: {cleared}");
        }
    }
    Ok(())
}

/// The vertical scroll of the list in `window`.
fn scrolled_y(window: &Window<'_>) -> Result<f32, Box<dyn std::error::Error>> {
    let area = window.tree.children.first().ok_or("no area")?;
    Ok(crate::widgets::scroll::offset_of(area)
        .ok_or("no scroll")?
        .y)
}

/// How far the list in `window` must scroll to show row `i` wholly.
fn needed_for(window: &Window<'_>, i: usize) -> Result<f32, Box<dyn std::error::Error>> {
    let list = Layout::new(&window.node);
    let view = (list.children().next())
        .and_then(|area| area.children().next())
        .ok_or("no view")?
        .bounds();
    let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
    Ok(row.y + row.height - (view.y + view.height))
}

/// K277 (M5), the ruling's Addendum 2: in a list 160 high (6.5 rows in
/// view), removing the chosen row 5 where row 6 is disabled chooses the old
/// row 7, now row 6, and scrolls just so far that it is wholly in view at
/// the place it held before the removal, one row lower, farther than its
/// new place needs (KDE: 2 rows, where its new place needs 1); removing row
/// 1 chooses the old row 2, in view at both places, and nothing scrolls.
/// Removing row 5 where row 6 is enabled chooses the old row 6 and scrolls
/// 12 to show the place it held, where its new place is in view (K275 (7):
/// KDE scrolls 1 row). Where the application names its own chosen row,
/// nothing is chosen and nothing scrolls. A disabled list does the same as
/// an enabled one (K288).
#[test]
fn removing_the_current_row_scrolls_its_successor_into_view() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..12).collect();
    let without = |gone: u32| -> Vec<u32> { keys.iter().copied().filter(|k| *k != gone).collect() };
    let high = Length::Fixed(160.0);
    for (gone, off, renamed, enabled, want) in [
        (5, &[6][..], None, true, Some(6_usize)),
        (1, &[6], None, true, Some(1)),
        (5, &[6], Some(0), true, None),
        (5, &[6], None, false, Some(6)),
        (1, &[6], None, false, Some(1)),
        (5, &[], None, true, Some(5)),
    ] {
        let what = format!("row {gone}, off {off:?}, named {renamed:?}, enabled {enabled}");
        let chosen: Chosen = Rc::default();
        let current = usize::try_from(gone)?;
        let list = |keys: &[u32], selected| -> Mapped<El<'static>> {
            let list = keyed_list(&r, (keys, off, true), selected, &chosen)?;
            Ok(list.height(high).enabled(enabled).into())
        };
        let mut window = Window::new(list(&keys, Some(current))?, SIZE)?;
        tab_in(&mut window);
        let _ = window.redraw_at(now());
        // The successor's place before the removal: one row lower.
        let needed = match want {
            Some(row) => needed_for(&window, row.saturating_add(1))?.max(0.0),
            None => 0.0,
        };
        window.rebuild(list(&without(gone), renamed)?);
        let _ = window.redraw_at(now());
        assert_eq!(chosen.borrow().first().copied(), want, "{what}");
        assert_eq!(scrolled_y(&window)?, needed, "{what}");
        if gone == 5
            && let Some(row) = want
        {
            let new = needed_for(&window, row)?;
            if off.is_empty() {
                assert_eq!(needed, 12.0, "{what}");
                assert!(new <= 0.0, "{what}: row 5 in view at its new place");
            } else {
                assert!(new > 0.0, "{what}: row 6 partly out of view");
                assert!(needed > new, "{what}: {needed} past {new}");
            }
        }
    }
    Ok(())
}

/// X1, K298: where the current row is removed outside the view, the view
/// scrolls to the place its successor held before the removal, clamped. In
/// a list of 12 rows whose view holds 6, as K298's: row 2 current, the
/// view scrolled to row 6, row 2 removed: the view at row 3, the new
/// current row 2 one row above it; row 11 current, the view at row 0, row
/// 11 removed: the view at row 5, its successor row 10 at its foot; row 9
/// current with row 10 disabled, the view at row 0, row 9 removed: the
/// view at row 5 (6, clamped), its successor row 10 (old 11) at its foot.
#[test]
fn a_current_row_removed_outside_the_view_scrolls_to_its_successors_old_place() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..12).collect();
    let without = |gone: u32| -> Vec<u32> { keys.iter().copied().filter(|k| *k != gone).collect() };
    // The list's height that leaves a view of 6 rows: the rows' pitch, and
    // what the frame takes round the view.
    let probe: Chosen = Rc::default();
    let window = Window::new(keyed(&r, (&keys, &[], true), None, &probe)?, SIZE)?;
    let (list, rows) = nodes(&window);
    let row_at = |i: usize| rows.get(i).map(Layout::bounds).ok_or("no row");
    let (first, second) = (row_at(0)?, row_at(1)?);
    let pitch = second.y - first.y;
    assert_eq!(first.height, pitch, "rows that meet");
    let view = (Layout::new(&window.node).children().next())
        .and_then(|area| area.children().next())
        .ok_or("no view")?
        .bounds();
    assert_eq!(view.y, first.y, "the rows start at the view's top");
    let high = Length::Fixed(6.0 * pitch + list.height - view.height);
    for (gone, off, top, want, made) in [
        (2_u32, &[][..], 6.0_f32, 3.0_f32, 2_usize),
        (11, &[][..], 0.0, 5.0, 10),
        (9, &[10][..], 0.0, 5.0, 10),
    ] {
        let what = format!("row {gone} removed, the view at row {top}");
        let chosen: Chosen = Rc::default();
        let list = |keys: &[u32], off: &[u32], selected| -> Mapped<El<'static>> {
            let list = keyed_list(&r, (keys, off, true), selected, &chosen)?;
            Ok(list.height(high).into())
        };
        let current = usize::try_from(gone)?;
        let mut window = Window::new(list(&keys, off, Some(current))?, SIZE)?;
        tab_in(&mut window);
        let (bounds, _) = nodes(&window);
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -top * pitch,
            },
        });
        let _ = send(&mut window, wheel, at(bounds.center()));
        let _ = window.redraw_at(now());
        assert_eq!(scrolled_y(&window)?, top * pitch, "{what}: before");
        let below = needed_for(&window, current)? - top * pitch;
        let above = (current as f32 + 1.0) * pitch <= top * pitch;
        assert!(below > 0.0 || above, "{what}: out of view");
        window.rebuild(list(&without(gone), off, None)?);
        let _ = window.redraw_at(now());
        assert_eq!(*chosen.borrow(), vec![made], "{what}: chosen");
        assert_eq!(scrolled_y(&window)?, want * pitch, "{what}: the view");
        if top > 0.0 {
            let (_, rows) = nodes(&window);
            let (row, first) = (
                rows.get(made).ok_or("no row")?.bounds(),
                rows.first().ok_or("no row")?.bounds(),
            );
            assert_eq!(
                row.y + row.height - first.y,
                want * pitch,
                "{what}: one row above"
            );
        } else {
            assert_eq!(
                needed_for(&window, made)?,
                want * pitch,
                "{what}: at the foot"
            );
        }
    }
    Ok(())
}

/// Review 24's minor 1: where the rows change twice with no frame drawn
/// between, an event reaching the list after the first change, the spans
/// of the last frame drawn are not those of the rows before the removal,
/// and the successor is revealed at its new place. In a list whose view
/// holds 6 rows of 12, row 11 current, a row three lines high is added
/// first, and an event comes; then row 11 is removed: row 10 is chosen
/// and scrolled just into view at the foot, below the tall row, not where
/// the last frame drew row 11.
#[test]
fn two_changes_with_no_frame_between_reveal_the_new_place() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..12).collect();
    let probe: Chosen = Rc::default();
    let window = Window::new(keyed(&r, (&keys, &[], true), None, &probe)?, SIZE)?;
    let (list, rows) = nodes(&window);
    let row_at = |i: usize| rows.get(i).map(Layout::bounds).ok_or("no row");
    let pitch = row_at(1)?.y - row_at(0)?.y;
    let view = (Layout::new(&window.node).children().next())
        .and_then(|area| area.children().next())
        .ok_or("no view")?
        .bounds();
    let high = Length::Fixed(6.0 * pitch + list.height - view.height);
    let chosen: Chosen = Rc::default();
    let list = |keys: &[u32], selected| -> Mapped<El<'static>> {
        let push = Rc::clone(&chosen);
        let rows = keys.iter().map(|key| {
            let line = if *key == 100 { 54.0 } else { 18.0 };
            let text = iced_widget::text("Row")
                .size(Pixels(14.0))
                .line_height(LineHeight::Absolute(Pixels(line)));
            ListRow::new(text).key(*key)
        });
        Ok(
            List::new(&r, rows, selected, move |i| push.borrow_mut().push(i))?
                .height(high)
                .on_deselect(())
                .id(widget::Id::new(ID))
                .into(),
        )
    };
    let mut window = Window::new(list(&keys, Some(11))?, SIZE)?;
    tab_in(&mut window);
    let _ = window.redraw_at(now());
    assert_eq!(scrolled_y(&window)?, 0.0, "before");
    let added: Vec<u32> = std::iter::once(100).chain(keys.iter().copied()).collect();
    window.rebuild(list(&added, Some(12))?);
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    });
    let _ = send(&mut window, moved, mouse::Cursor::Unavailable);
    let removed: Vec<u32> = added.iter().copied().filter(|key| *key != 11).collect();
    window.rebuild(list(&removed, None)?);
    let _ = window.redraw_at(now());
    assert_eq!(*chosen.borrow(), vec![11], "the old row 10 chosen");
    let needed = needed_for(&window, 11)?;
    assert!(
        needed > 5.0 * pitch + 1.0,
        "the tall row moves row 10 down: {needed}"
    );
    assert_eq!(scrolled_y(&window)?, needed, "at the foot");
    Ok(())
}

/// K277 (M3): from a current row disabled later (row 5, its choice cleared
/// by Ctrl+Space) in a list 160 high (6.5 rows in view), Home chooses row
/// 0, End row 11, Page Down row 10 and Page Up row 0, as from an enabled
/// row.
#[test]
fn keys_from_a_disabled_current_row_go_to_their_targets() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    for (named, want) in [
        (key::Named::Home, 0),
        (key::Named::End, 11),
        (key::Named::PageDown, 10),
        (key::Named::PageUp, 0),
    ] {
        let chosen: Chosen = Rc::default();
        let list = |off: &[u32], selected| -> Mapped<El<'static>> {
            let list = keyed_list(&r, (&keys, off, true), selected, &chosen)?;
            Ok(list.height(Length::Fixed(160.0)).into())
        };
        let mut window = Window::new(list(&[], Some(5))?, SIZE)?;
        tab_in(&mut window);
        let _ = send(&mut window, control_space(), away);
        window.rebuild(list(&[5], None)?);
        let row = nodes(&window).1.get(5).ok_or("no row")?.bounds();
        let shot = shot_at(&mut window, away);
        let ring = px(&window, &shot, row.x + 2.0, row.center_y());
        assert!(near(ring, DISABLED_FOCUS_DARK, 1.0), "{named:?}: {ring:?}");
        let key = key_event(keyboard::Key::Named(named), None, false);
        assert!(send(&mut window, key, away), "{named:?}");
        assert_eq!(chosen.borrow().last().copied(), Some(want), "{named:?}");
    }
    Ok(())
}

/// kde-more.md K292 (M19): Up from a current row disabled later goes to the
/// nearest enabled row above, chosen, from a chosen and an unchosen start:
/// row 5 current, then disabled: Up chooses row 4; with row 4 disabled too,
/// row 3; Down chooses row 6.
#[test]
fn up_from_a_disabled_current_row_goes_to_the_nearest_enabled_above() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let keys: Vec<u32> = (0..12).collect();
    for (named, off, want) in [
        (key::Named::ArrowUp, &[5_u32][..], 4_usize),
        (key::Named::ArrowUp, &[4, 5][..], 3),
        (key::Named::ArrowDown, &[5][..], 6),
    ] {
        for cleared in [false, true] {
            let what = format!("{named:?} past {off:?}, cleared: {cleared}");
            let chosen: Chosen = Rc::default();
            let list = |off: &[u32], selected| keyed(&r, (&keys, off, true), selected, &chosen);
            let mut window = Window::new(list(&[], Some(5))?, SIZE)?;
            tab_in(&mut window);
            if cleared {
                let _ = send(&mut window, control_space(), away);
            }
            window.rebuild(list(off, None)?);
            chosen.borrow_mut().clear();
            let key = key_event(keyboard::Key::Named(named), None, false);
            assert!(send(&mut window, key, away), "{what}");
            assert_eq!(*chosen.borrow(), vec![want], "{what}");
        }
    }
    Ok(())
}

/// The ruling's B11 on keys: where two rows have one key, or a row has
/// none, the current row keeps its number as without keys: row 2, current
/// and unchosen, stays ringed at row 2 where rows come in before it.
#[test]
fn keys_not_one_a_row_keep_the_current_rows_number() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    for twice in [true, false] {
        let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3], &[]), 2, true)?;
        let next = if twice {
            keyed(&r, (&[9, 9, 0, 1, 2, 3], &[], true), None, &chosen)?
        } else {
            let push = Rc::clone(&chosen);
            let rows = [Some(8), None, Some(0), Some(1), Some(2), Some(3)]
                .into_iter()
                .map(|key| {
                    let row = ListRow::new(label("Row"));
                    if let Some(key) = key {
                        row.key(key)
                    } else {
                        row
                    }
                });
            List::new(&r, rows, None, move |i| push.borrow_mut().push(i))?
                .height(Length::Fill)
                .on_deselect(())
                .id(widget::Id::new(ID))
                .into()
        };
        window.rebuild(next);
        let _ = window.redraw_at(iced_core::time::Instant::now());
        for i in 0..6 {
            assert_eq!(
                ringed_row(&mut window, i)?,
                i == 2,
                "twice {twice}: row {i}"
            );
        }
        assert!(chosen.borrow().is_empty(), "twice {twice}");
    }
    Ok(())
}

/// With keys a reorder keeps the current row on its row (K289):
/// row 2, current and unchosen, is ringed at row 1 where the keys turn
/// round, and Down then chooses row 2.
#[test]
fn with_keys_the_current_row_follows_a_reorder() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3], &[]), 2, true)?;
    window.rebuild(keyed(&r, (&[3, 2, 1, 0], &[], true), None, &chosen)?);
    let _ = window.redraw_at(iced_core::time::Instant::now());
    for i in 0..4 {
        assert_eq!(ringed_row(&mut window, i)?, i == 1, "row {i}");
    }
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![2]);
    Ok(())
}

/// The review's minor 1: a press that comes before any redraw after rows
/// were added before the row pressed makes that row current, its number
/// the new rows': with keys 0 to 2 turned into 9, 0, 1, 2, a press on row 2
/// chooses it, and Down then chooses row 3.
#[test]
fn a_press_after_a_change_takes_the_new_rows_number() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(keyed(&r, (&[0, 1, 2], &[], true), None, &chosen)?, SIZE)?;
    tab_in(&mut window);
    window.rebuild(keyed(&r, (&[9, 0, 1, 2], &[], true), None, &chosen)?);
    let row = nodes(&window).1.get(2).ok_or("no row")?.bounds().center();
    let _ = send(&mut window, press(), at(row));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, release, at(row));
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![2, 3]);
    Ok(())
}

/// The colour of kde-breeze's ring round a disabled current item:
/// `list.item_focus` asked with `FOCUSED` and `DISABLED`, the Disabled
/// group's Window lightened by 110 (kde-more.md K275 (1), (5)).
const DISABLED_FOCUS_DARK: Color = Color::from_rgb8(0x22, 0x25, 0x28);
const DISABLED_FOCUS_LIGHT: Color = Color::from_rgb8(0xfa, 0xfc, 0xfe);

/// K275 (5): a current row disabled later stays current, ringed in
/// `list.item_focus` asked with `DISABLED` (kde-breeze #222528 dark,
/// #fafcfe light), whether it was chosen or its choice cleared; Space and
/// Ctrl+Space on it send nothing, the list taking them, and Down chooses
/// the row after it.
#[test]
fn a_current_row_disabled_later_stays_current() -> TestResult {
    let light = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let away = mouse::Cursor::Unavailable;
    let keys = [0, 1, 2, 3, 4];
    for (r, ring) in [
        (kde_dark(Direction::Ltr), DISABLED_FOCUS_DARK),
        (light, DISABLED_FOCUS_LIGHT),
    ] {
        for cleared in [false, true] {
            let what = format!("{ring:?}, cleared {cleared}");
            let (mut window, chosen) = current_at(&r, (&keys, &[]), 2, cleared)?;
            let selected = (!cleared).then_some(2);
            window.rebuild(keyed(&r, (&keys, &[2], true), selected, &chosen)?);
            let row = nodes(&window).1.get(2).ok_or("no row")?.bounds();
            let shot = shot_at(&mut window, away);
            let at = px(&window, &shot, row.x + 2.0, row.center_y());
            assert!(near(at, ring, 1.0), "{what}: {at:?}");
            assert_eq!(
                send_told(&mut window, press_space(), away),
                (true, 0),
                "{what}"
            );
            assert_eq!(
                send_told(&mut window, control_space(), away),
                (true, 0),
                "{what}"
            );
            let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
            assert!(send(&mut window, down, away), "{what}");
            assert_eq!(*chosen.borrow(), vec![3], "{what}");
        }
    }
    Ok(())
}

/// The press of Space.
fn press_space() -> Event {
    key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false)
}

/// K275 (1): a disabled row named as chosen is neither drawn chosen nor
/// made current: Tab makes row 0 current and rings it, and row 1 is drawn
/// as with nothing chosen.
#[test]
fn a_disabled_row_named_chosen_is_not_drawn_so() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let mut pixels = Vec::new();
    for selected in [Some(1), None] {
        let chosen: Chosen = Rc::default();
        let el = keyed(&r, (&[0, 1, 2], &[1], true), selected, &chosen)?;
        let mut window = Window::new(el, SIZE)?;
        tab_in(&mut window);
        assert!(ringed_row(&mut window, 0)?, "{selected:?}");
        let row = nodes(&window).1.get(1).ok_or("no row")?.bounds();
        let shot = shot_at(&mut window, away);
        pixels.push(px(&window, &shot, row.x + 6.0, row.center_y()));
    }
    assert_eq!(pixels.first(), pixels.get(1));
    Ok(())
}

/// K275 (2), the ruling's L2 (KDE's list does nothing here, a defect not
/// copied): with rows 0 to 3 and 11 disabled, from row 8 in a list 160
/// high (6.5 rows in view), Page Up and Home choose row 4, the nearest row
/// not disabled from their target back toward row 8, End and Page Down row
/// 10.
#[test]
fn home_end_and_page_keys_stop_short_of_disabled_rows() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let keys: Vec<u32> = (0..12).collect();
    let off = [0, 1, 2, 3, 11];
    for (named, want) in [
        (key::Named::PageUp, 4),
        (key::Named::Home, 4),
        (key::Named::End, 10),
        (key::Named::PageDown, 10),
    ] {
        let chosen: Chosen = Rc::default();
        let push = Rc::clone(&chosen);
        let rows = keys
            .iter()
            .map(|key| ListRow::new(label("Row")).enabled(!off.contains(key)));
        let list = List::new(&r, rows, Some(8), move |i| push.borrow_mut().push(i))?
            .height(Length::Fixed(160.0))
            .id(widget::Id::new(ID));
        let mut window = Window::new(list.into(), SIZE)?;
        window.focus(ID);
        let key = key_event(keyboard::Key::Named(named), None, false);
        assert!(
            send(&mut window, key, mouse::Cursor::Unavailable),
            "{named:?}"
        );
        assert_eq!(*chosen.borrow(), vec![want], "{named:?}");
    }
    Ok(())
}

/// K277: after a press on a disabled row 0 with no row current, Down, Up
/// and Home each make row 1, the first not disabled, current and choose
/// it.
#[test]
fn from_no_current_row_a_key_skips_a_disabled_first_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    for named in [key::Named::ArrowDown, key::Named::ArrowUp, key::Named::Home] {
        let chosen: Chosen = Rc::default();
        let mut window = Window::new(keyed(&r, (&[0, 1, 2], &[0], true), None, &chosen)?, SIZE)?;
        let row = nodes(&window).1.first().ok_or("no row")?.bounds().center();
        let _ = send(&mut window, press(), at(row));
        let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let _ = send(&mut window, release, at(row));
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{named:?}");
        let key = key_event(keyboard::Key::Named(named), None, false);
        assert!(
            send(&mut window, key, mouse::Cursor::Unavailable),
            "{named:?}"
        );
        assert_eq!(*chosen.borrow(), vec![1], "{named:?}");
    }
    Ok(())
}

/// K349 (the ruling on the probes P1 to P8, section 2.2): with no row
/// current, Left, Right, Ctrl+Page Up, Ctrl+Page Down, Page Up, Page Down,
/// Down and Ctrl+Down each make the first enabled row current and choose
/// it: row 0, and row 1 where row 0 is disabled.
#[test]
fn from_no_current_row_the_eight_keys_choose_the_first_enabled() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let plain = |named| key_event(keyboard::Key::Named(named), None, false);
    let keys = [
        ("Left", plain(key::Named::ArrowLeft)),
        ("Right", plain(key::Named::ArrowRight)),
        ("Ctrl+Page Up", control_key(key::Named::PageUp)),
        ("Ctrl+Page Down", control_key(key::Named::PageDown)),
        ("Page Up", plain(key::Named::PageUp)),
        ("Page Down", plain(key::Named::PageDown)),
        ("Down", plain(key::Named::ArrowDown)),
        ("Ctrl+Down", control_key(key::Named::ArrowDown)),
    ];
    for (off, first) in [(&[][..], 0_usize), (&[0][..], 1)] {
        for (what, key) in &keys {
            let chosen: Chosen = Rc::default();
            let list = keyed(&r, (&[0, 1, 2], off, true), None, &chosen)?;
            let mut window = Window::new(list, SIZE)?;
            let (bounds, rows) = nodes(&window);
            let last = rows.last().ok_or("no row")?.bounds();
            let point = Point::new(last.center_x(), last.y + last.height + 10.0);
            if !bounds.contains(point) {
                return Err("no room under the rows".into());
            }
            let _ = send(&mut window, press(), at(point));
            let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            let _ = send(&mut window, release, at(point));
            assert!(send(&mut window, key.clone(), away), "{what}, off {off:?}");
            assert_eq!(*chosen.borrow(), vec![first], "{what}, off {off:?}");
        }
    }
    Ok(())
}

/// K276 (3) to (5): with row 1 current, chosen or not, a press on a
/// disabled row, on the scroll bar or under the rows changes nothing: no
/// message, the unchosen row still ringed where in view, and Down then
/// chooses row 2.
#[test]
fn a_press_on_no_row_keeps_the_current_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let down = || key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    let many: Vec<u32> = (0..20).collect();
    for place in ["disabled row", "bar", "under the rows"] {
        for cleared in [false, true] {
            let what = format!("{place}, cleared {cleared}");
            let keys: &[u32] = if place == "under the rows" {
                &[0, 1, 2]
            } else {
                &many
            };
            let (mut window, chosen) = current_at(&r, (keys, &[3]), 1, cleared)?;
            let (list, rows) = nodes(&window);
            let point = match place {
                "disabled row" => rows.get(3).ok_or("no row")?.bounds().center(),
                "bar" => Point::new(list.x + list.width - 4.0, list.center_y()),
                _ => {
                    let last = rows.get(2).ok_or("no row")?.bounds();
                    Point::new(last.center_x(), last.y + last.height + 10.0)
                }
            };
            assert_eq!(send_told(&mut window, press(), at(point)).1, 0, "{what}");
            let _ = send(&mut window, release.clone(), at(point));
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
            assert!(chosen.borrow().is_empty(), "{what}");
            // The bar's jump scrolls row 1 out of view (K276 (4)).
            if cleared && place != "bar" {
                assert!(ringed_row(&mut window, 1)?, "{what}: ringed");
            }
            assert!(send(&mut window, down(), away), "{what}");
            assert_eq!(*chosen.borrow(), vec![2], "{what}");
        }
    }
    Ok(())
}

/// K277: Control with Down or Up chooses the row it reaches, as without
/// (the ruling's L4).
#[test]
fn control_with_down_or_up_chooses_the_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    for (named, want) in [(key::Named::ArrowDown, 3), (key::Named::ArrowUp, 1)] {
        let (mut window, chosen) = current_at(&r, (&[0, 1, 2, 3], &[]), 2, false)?;
        let away = mouse::Cursor::Unavailable;
        assert_eq!(send_told(&mut window, control_key(named), away), (true, 1));
        assert_eq!(*chosen.borrow(), vec![want], "{named:?}");
    }
    Ok(())
}

/// A list of five rows of `r`, row 1 disabled, the one at `selected`
/// chosen, each choice pushed to `chosen`; the whole list disabled where
/// not `enabled`, and no row disabled where not `off`.
fn row_1_disabled(
    r: &ResolvedTheme,
    selected: Option<usize>,
    chosen: &Chosen,
    (enabled, off): (bool, bool),
) -> Mapped<El<'static>> {
    let push = Rc::clone(chosen);
    let rows = (0..5).map(|i| ListRow::new(label("Row")).enabled(!(off && i == 1)));
    Ok(
        List::new(r, rows, selected, move |i| push.borrow_mut().push(i))?
            .height(Length::Fill)
            .enabled(enabled)
            .id(widget::Id::new(ID))
            .into(),
    )
}

/// K274 (7): in a list whose row 1 is disabled, after Tab made row 0
/// current, Down chooses row 2, past row 1, and Up from there row 0; after
/// a press on row 2, Up chooses row 0 and a second Up does nothing, the
/// list taking it.
#[test]
fn the_keys_pass_over_a_disabled_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let (up, down) = (key::Named::ArrowUp, key::Named::ArrowDown);
    let on = (true, true);
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(row_1_disabled(&r, None, &chosen, on)?, SIZE)?;
    tab_in(&mut window);
    assert!(ringed_row(&mut window, 0)?, "row 0 current");
    assert!(send(&mut window, key(down), away), "Down");
    assert_eq!(*chosen.borrow(), vec![2], "Down");
    window.rebuild(row_1_disabled(&r, Some(2), &chosen, on)?);
    assert!(send(&mut window, key(up), away), "Up");
    assert_eq!(*chosen.borrow(), vec![2, 0], "Up");
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(row_1_disabled(&r, None, &chosen, on)?, SIZE)?;
    let row = nodes(&window).1.get(2).ok_or("no row")?.bounds().center();
    let _ = send(&mut window, press(), at(row));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, release, at(row));
    assert_eq!(*chosen.borrow(), vec![2], "the press");
    window.rebuild(row_1_disabled(&r, Some(2), &chosen, on)?);
    assert!(send(&mut window, key(up), away), "Up after the press");
    assert_eq!(*chosen.borrow(), vec![2, 0], "Up after the press");
    window.rebuild(row_1_disabled(&r, Some(0), &chosen, on)?);
    assert!(send(&mut window, key(up), away), "a second Up");
    assert_eq!(*chosen.borrow(), vec![2, 0], "a second Up");
    Ok(())
}

/// K274 (7): a press on a disabled row gives the list the focus with no
/// row current and chooses nothing: kde-breeze dark rings no row.
#[test]
fn a_press_on_a_disabled_row_chooses_nothing() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(row_1_disabled(&r, None, &chosen, (true, true))?, SIZE)?;
    let row = nodes(&window).1.get(1).ok_or("no row")?.bounds().center();
    let _ = send(&mut window, press(), at(row));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, release, at(row));
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    for i in 0..5 {
        assert!(!ringed_row(&mut window, i)?, "row {i}");
    }
    Ok(())
}

/// Under every preset that states no `list.interaction` and no
/// `sidebar.interaction`, row 1 of a list, a list selecting several, a side
/// bar, a table and a table selecting several rows or columns, disabled, is
/// chosen by no press of the left button or a finger, and no key chooses it
/// or another row after it: those views bind none. A press on row 2 is
/// taken, so the presses reach the rows.
#[test]
fn a_disabled_row_is_chosen_by_nothing_with_no_interaction_stated() -> TestResult {
    use crate::widgets::{Column, SideBar, Table};
    type Push = Rc<dyn Fn(usize)>;
    type Make = fn(&ResolvedTheme, Push) -> Mapped<El<'static>>;
    fn items() -> impl Iterator<Item = ListRow<'static, (), iced::Renderer>> {
        (0..4).map(|i| ListRow::new(Element::new(Swatch(16.0))).enabled(i != 1))
    }
    fn table(r: &ResolvedTheme, push: Push) -> Mapped<Table<'static, (), iced::Renderer>> {
        let rows: Vec<Vec<El<'static>>> =
            (0..4).map(|_| vec![Element::new(Swatch(16.0))]).collect();
        let columns = vec![Column::new(label("Name"))];
        Ok(Table::new(r, columns, rows, None, move |i| push(i))?
            .disabled_rows([1])
            .id(widget::Id::new(ID)))
    }
    let views: [(&str, Make); 6] = [
        ("list", |r, push| {
            let list = List::new(r, items(), None, move |i| push(i))?;
            Ok(list.id(widget::Id::new(ID)).into())
        }),
        ("list of several", |r, push| {
            let list = List::new(r, items(), None, |_| ())?;
            let list = list.selection([], move |rows| rows.into_iter().for_each(|i| push(i)));
            Ok(list.id(widget::Id::new(ID)).into())
        }),
        ("side bar", |r, push| {
            let bar = SideBar::new(r, items(), 0, move |i| push(i))?;
            Ok(bar.id(widget::Id::new(ID)).into())
        }),
        ("table", |r, push| Ok(table(r, push)?.into())),
        ("table of several", |r, push| {
            let table = table(r, Rc::clone(&push))?;
            let changed = move |rows: Vec<usize>| rows.into_iter().for_each(|i| push(i));
            Ok(table.selection([], changed).into())
        }),
        ("table of columns", |r, push| {
            let table = table(r, Rc::clone(&push))?;
            let changed = move |rows: Vec<usize>| rows.into_iter().for_each(|i| push(i));
            Ok(table.column_selection([], true, changed).into())
        }),
    ];
    fn swatches(layout: Layout<'_>, found: &mut Vec<Point>) {
        if layout.children().next().is_none() && layout.bounds().size() == Size::new(16.0, 16.0) {
            found.push(layout.bounds().center());
        }
        layout.children().for_each(|child| swatches(child, found));
    }
    let finger = iced_core::touch::Finger(0);
    let mut seen = 0;
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        if r.list.interaction.is_some() || r.sidebar.interaction.is_some() {
            continue;
        }
        seen += 1;
        for (view, make) in views {
            let what = format!("{preset:?}: {view}");
            let chosen: Chosen = Rc::default();
            let push = Rc::clone(&chosen);
            let element = make(&r, Rc::new(move |i| push.borrow_mut().push(i)))?;
            let mut window = Window::new(element, SIZE)?;
            let mut rows = Vec::new();
            swatches(Layout::new(&window.node), &mut rows);
            let off = *rows.get(1).ok_or("no row 1")?;
            let on = *rows.get(2).ok_or("no row 2")?;
            let presses = |point: Point| {
                let release = mouse::Event::ButtonReleased(mouse::Button::Left);
                [
                    press(),
                    Event::Mouse(release),
                    Event::Touch(iced_core::touch::Event::FingerPressed {
                        id: finger,
                        position: point,
                    }),
                    Event::Touch(iced_core::touch::Event::FingerLifted {
                        id: finger,
                        position: point,
                    }),
                ]
            };
            for event in presses(off) {
                let _ = send(&mut window, event, at(off));
            }
            window.focus(ID);
            for named in [
                key::Named::ArrowDown,
                key::Named::ArrowUp,
                key::Named::Home,
                key::Named::End,
                key::Named::PageDown,
                key::Named::PageUp,
                key::Named::Space,
                key::Named::Enter,
            ] {
                let event = key_event(keyboard::Key::Named(named), None, false);
                let _ = send(&mut window, event, mouse::Cursor::Unavailable);
            }
            assert!(chosen.borrow().is_empty(), "{what}: {:?}", chosen.borrow());
            for event in presses(on) {
                let _ = send(&mut window, event, at(on));
            }
            assert!(!chosen.borrow().is_empty(), "{what}: row 2 not chosen");
        }
    }
    assert!(seen > 0, "every preset states an interaction");
    Ok(())
}

/// A disabled row is drawn as a disabled list's rows are, its part,
/// highlight and label asked with `DISABLED`: in kde-breeze dark the
/// pixels inside row 1, 1 in from each side, are those of row 1 of the
/// same list made `enabled(false)`, and not those of a list whose rows are
/// all enabled.
#[test]
fn a_disabled_row_is_drawn_as_a_disabled_lists() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let away = mouse::Cursor::Unavailable;
    let mut seen = Vec::new();
    for looks in [(true, true), (false, true), (true, false)] {
        let chosen: Chosen = Rc::default();
        let mut window = Window::new(row_1_disabled(&r, None, &chosen, looks)?, SIZE)?;
        let row = nodes(&window).1.get(1).ok_or("no row")?.bounds();
        let shot = shot_at(&mut window, away);
        let (x0, y0) = (row.x.ceil() as u32 + 1, row.y.ceil() as u32 + 1);
        let (x1, y1) = (
            (row.x + row.width).floor() as u32,
            (row.y + row.height).floor() as u32,
        );
        let mut pixels = Vec::new();
        for y in y0..y1.saturating_sub(1) {
            for x in x0..x1.saturating_sub(1) {
                pixels.push(px(&window, &shot, x as f32, y as f32));
            }
        }
        seen.push(pixels);
    }
    let [off, disabled, enabled] = seen.as_slice() else {
        return Err("three lists".into());
    };
    assert_same_ink(off, disabled, enabled)
}

/// kde-more.md K304 (M27): the icon of a disabled row is the icon in Qt's
/// `Disabled` mode, whose farthest colour, a themed icon's full ink at
/// rest, is #88898a on dark's #141618 and #929292 on light's #ffffff
/// (K224's grey with its alpha halved): row 1 of three, disabled, a 16 px
/// square in the text's colour, its centre within 1 a channel.
#[test]
fn a_disabled_rows_icon_is_qts_disabled_icon() -> TestResult {
    for (what, context, ground, want) in [
        (
            "dark",
            ThemeContext::dark(),
            [0x14, 0x16, 0x18],
            [0x88, 0x89, 0x8a],
        ),
        ("light", ThemeContext::light(), [0xff; 3], [0x92; 3]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let rows = (0..3).map(|i| {
            ListRow::new(label("Icon"))
                .icon(Icon::in_text_color(square()))
                .enabled(i != 1)
        });
        let list = List::new(&r, rows, None, |_| ())?;
        let mut window = Window::new(list.into(), SIZE)?;
        let row = *nodes(&window).1.get(1).ok_or("no row")?;
        let icon = row.children().last().ok_or("no icon")?.bounds();
        let row = row.bounds();
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let got = px(&window, &shot, row.x + 3.0, row.center_y());
        assert!(apart(got, Some(ground)) <= 1, "{what}: the ground {got:?}");
        let got = px(&window, &shot, icon.center_x(), icon.center_y());
        assert!(apart(got, Some(want)) <= 1, "{what}: the icon {got:?}");
    }
    Ok(())
}

/// The themes a disabled row is looked at under, each named, in light and
/// dark, with what dims its text: adwaita's `colors.disabled_opacity`, its
/// disabled text the colour at rest (platform-facts.md §2.1.6), nothing under
/// kde-breeze and material-3, whose disabled text has a colour of its own.
pub(crate) fn dimming() -> Vec<(String, ResolvedTheme, Option<f32>)> {
    let mut themes = Vec::new();
    for (preset, by_opacity) in [
        (Preset::Adwaita, true),
        (Preset::KdeBreeze, false),
        (Preset::Material3, false),
    ] {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let dim = by_opacity.then_some(r.colors.disabled_opacity);
            assert!(dim.is_none_or(|dim| dim < 1.0), "{preset:?} dims");
            themes.push((format!("{preset:?} {:?}", r.context.scheme), r, dim));
        }
    }
    themes
}

/// The colour a disabled label takes where nothing else tells it from an
/// enabled one: `colors.disabled_text`, `dim` being none and `label` stating
/// no colour for `DISABLED` (a selected one's is stated for its selection).
pub(crate) fn unstated_disabled(
    r: &ResolvedTheme,
    dim: Option<f32>,
    label: impl Fn(WidgetState) -> native_theme::TextStyle,
) -> Option<Color> {
    let [rest, off] = [WidgetState::NONE, WidgetState::DISABLED].map(label);
    let color = native_theme::TextStated::COLOR;
    let stated = off.from_state.contains(color) && !rest.from_state.contains(color);
    let alike = crate::text_color_of(&off) == crate::text_color_of(&rest);
    (dim.is_none() && alike && !stated).then(|| crate::to_color(r.colors.disabled_text))
}

/// The window's background of `r`, over which the text of a disabled view is
/// faded as one with the view's own opaque fill (adwaita's list and table).
pub(crate) fn window_under(r: &ResolvedTheme, enabled: bool) -> Option<Color> {
    let window = r.colors.window.background.map(crate::to_color);
    window.filter(|_| !enabled)
}

/// That the middle of `at` in `shot` is `color`, dimmed by `dim` once, over
/// the row's ground two pixels before `first`, the row's leading part; or
/// over `under` where that is what lies under the fill it is dimmed with.
pub(crate) fn assert_dimmed_once(
    (window, shot): (&Window<'_>, &[u8]),
    (first, at): (Rectangle, Rectangle),
    (color, dim, under): (Color, Option<f32>, Option<Color>),
    what: &str,
) -> TestResult {
    let [r, g, b] = px(window, shot, first.x - 2.0, at.center_y()).ok_or("no ground")?;
    let shown = Color::from_rgb8(r, g, b);
    let want = match (under, dim) {
        // The fill whole, from the one shown at `dim` over `under`, with the
        // colour on it, both at `dim` over `under`.
        (Some(under), Some(dim)) => {
            let whole = |shown: f32, under: f32| (under + (shown - under) / dim).clamp(0.0, 1.0);
            let fill = Color::from_rgb(
                whole(shown.r, under.r),
                whole(shown.g, under.g),
                whole(shown.b, under.b),
            );
            over(under, over(fill, color).scale_alpha(dim))
        }
        _ => over(shown, dim.map_or(color, |dim| color.scale_alpha(dim))),
    };
    let got = px(window, shot, at.center_x(), at.center_y());
    assert!(near(got, want, 2.0), "{what}: {got:?}, not {want:?}");
    Ok(())
}

/// How far in from its first row's leading and top edge the first label of
/// a list of `r` starts, and that row's height.
fn first_label_at(r: &ResolvedTheme) -> Result<(f32, f32, f32), Box<dyn std::error::Error>> {
    let (window, _) = rows_of(r, 1, None, Length::Shrink)?;
    let row = *nodes(&window).1.first().ok_or("no row")?;
    let label = row.children().next().ok_or("no label")?.bounds();
    let row = row.bounds();
    Ok((label.x - row.x, label.y - row.y, row.height))
}

/// Where the theme states no padding of a row, ios-13, its text starts
/// 5 in from the row's edge, as `iced_aw` pads the rows of a list built
/// without one (iced_aw 0.14.1 `src/widget/selection_list.rs`,
/// `SelectionList::new`, `padding: 5.0.into()`), iced having no list.
#[test]
fn a_row_the_theme_does_not_pad_is_padded_as_iced_aws() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Ios13).resolve(&ThemeContext::light());
    let row = r.list.row(WidgetState::NONE);
    assert_eq!(crate::padding_of(&row), [None; 4], "the preset states it");
    let (left, top, height) = first_label_at(&r)?;
    assert_eq!(left, 5.0);
    assert!(top >= 5.0, "the label {top} from the row's top");
    assert!(height >= 5.0 + 18.0 + 5.0, "a row of {height}");
    Ok(())
}

/// Where the theme states it, windows-11's 16, the text starts there.
#[test]
fn a_row_the_theme_pads_starts_at_its_padding() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let [_, _, _, left] = crate::padding_of(&r.list.row(WidgetState::NONE));
    assert_eq!(left, Some(16.0));
    assert_eq!(first_label_at(&r)?.0, 16.0);
    Ok(())
}

/// A disabled row's label and its icon are dimmed once: by the opacity
/// under adwaita, whose disabled label and icon have their looks at rest,
/// and by their colours alone, no opacity on top, under kde-breeze and
/// material-3; a row of a disabled list, the selected one too, as a disabled
/// row of an enabled list. The icon, in its own colours, is looked at where
/// the theme states no look for it, 16 px and 8 from its label where the
/// theme states no size and gap for it.
#[test]
fn a_disabled_row_is_dimmed_once() -> TestResult {
    let off = WidgetState::DISABLED;
    for (what, mut r, dim) in dimming() {
        r.list.icon_size.get_or_insert(16.0);
        r.list.icon_text_gap.get_or_insert(8.0);
        for enabled in [true, false] {
            let rows = (0..3).map(|i| {
                ListRow::new(Element::new(Swatch(16.0)))
                    .icon(Icon::in_own_colors(square()))
                    .enabled(i != 1)
            });
            let list = List::new(&r, rows, Some(0), |_| ())?.enabled(enabled);
            let mut window = Window::new(list.into(), SIZE)?;
            let places: Vec<Vec<Rectangle>> = (nodes(&window).1.iter())
                .map(|row| row.children().map(|part| part.bounds()).collect())
                .collect();
            let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
            for (i, parts) in places.iter().enumerate() {
                let what = format!("{what}, the list enabled {enabled}, row {i}");
                let mut flags = WidgetState::UNFOCUSED_VIEW;
                if i == 0 {
                    flags |= WidgetState::SELECTED;
                }
                let disabled = !enabled || i == 1;
                if disabled {
                    flags |= off;
                }
                let dim = dim.filter(|_| disabled);
                let [label, icon] = parts.as_slice() else {
                    return Err("no label or icon".into());
                };
                let color =
                    crate::text_color_of(&r.list.item_label(flags)).ok_or("no label colour")?;
                let drawn = (&window, shot.as_slice());
                let text = (*icon, *label);
                let paint = (color, dim, window_under(&r, enabled));
                assert_dimmed_once(drawn, text, paint, &format!("{what}: label"))?;
                if MarkPaint::of(&r.list.item_icon(flags)) == MarkPaint::default() {
                    let paint = (Color::BLACK, dim, None);
                    assert_dimmed_once(drawn, (*icon, *icon), paint, &format!("{what}: icon"))?;
                }
            }
        }
    }
    Ok(())
}

/// The label and the icon are each dimmed as the theme states them: under
/// adwaita with a colour of its own for the disabled label alone, the label
/// is that colour and an icon in the label's colour too, neither at the
/// opacity, an icon in its own colours at the opacity; with an opacity of its
/// own for the disabled icon alone, the icon is at that one and the label at
/// the theme's.
#[test]
fn a_disabled_label_and_icon_are_dimmed_each_on_its_own() {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let off = WidgetState::DISABLED;
    let theme = Some(r.colors.disabled_opacity);
    let label = |state| r.list.item_label(state);
    let icon = |state| r.list.item_icon(state);
    let colored = |state: WidgetState| {
        let mut style = label(state);
        if state.contains(off) {
            style.color = native_theme::Color::rgb(1.0, 0.0, 0.0);
        }
        style
    };
    let pale = |state: WidgetState| {
        let mut style = icon(state);
        if state.contains(off) {
            style.opacity = 0.25;
            style.stated |= native_theme::IconStated::OPACITY;
        }
        style
    };
    let opacity =
        |dim: Dim, own_colors: bool, at: &dyn Fn(WidgetState) -> native_theme::IconStyle| {
            let text = (!own_colors).then_some(Color::BLACK);
            dim.icon(MarkPaint::of(&at(off)), text).opacity
        };
    let plain = Dim::of(&r, off, label, icon);
    let faint = theme.map(crate::toolkit::styles::Faint::Opacity);
    assert_eq!(plain.label, faint);
    assert_eq!(opacity(plain, true, &icon), theme);
    assert_eq!(opacity(plain, false, &icon), theme);
    let by_color = Dim::of(&r, off, colored, icon);
    assert_eq!(by_color.label, None);
    assert_eq!(opacity(by_color, false, &icon), None);
    assert_eq!(opacity(by_color, true, &icon), theme);
    let own = Dim::of(&r, off, label, pale);
    assert_eq!(own.label, faint);
    assert_eq!(opacity(own, true, &pale), Some(0.25));
    assert_eq!(opacity(own, false, &pale), Some(0.25));
    assert_eq!(
        Dim::of(&r, WidgetState::NONE, label, icon),
        Dim::default(),
        "enabled"
    );
}

/// The largest difference of a channel between two pixels.
fn apart(a: Option<[u8; 3]>, b: Option<[u8; 3]>) -> u8 {
    match (a, b) {
        (Some(a), Some(b)) => (a.iter().zip(b))
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or_default(),
        _ => u8::MAX,
    }
}

/// That `off`'s ink, its pixels more than 24 off its first pixel (the
/// view's ground behind the row), is `disabled`'s within 2 a channel, the
/// ground a disabled view's own, and that `enabled`'s differs from it.
pub(crate) fn assert_same_ink(
    off: &[Option<[u8; 3]>],
    disabled: &[Option<[u8; 3]>],
    enabled: &[Option<[u8; 3]>],
) -> TestResult {
    let ground = off.first().copied().flatten();
    let ink: Vec<usize> = (0..off.len())
        .filter(|i| apart(off.get(*i).copied().flatten(), ground) > 24)
        .collect();
    assert!(!ink.is_empty(), "no ink");
    let pixel = |of: &[Option<[u8; 3]>], i: usize| of.get(i).copied().flatten();
    let unlike: Vec<usize> = (ink.iter().copied())
        .filter(|i| apart(pixel(off, *i), pixel(disabled, *i)) > 2)
        .collect();
    assert!(
        unlike.is_empty(),
        "as a disabled view's: {} of {}",
        unlike.len(),
        ink.len()
    );
    assert!(
        ink.iter()
            .any(|i| apart(pixel(off, *i), pixel(enabled, *i)) > 2),
        "not as an enabled row's"
    );
    Ok(())
}

/// A control in a row the application disables later loses the focus at
/// the next frame, as a control in a disabled list does: a field focused in
/// row 0 asks for the input method no more once its row is disabled, nor
/// once the row is enabled again.
#[test]
fn a_control_in_a_row_disabled_later_loses_the_focus() -> TestResult {
    use crate::widgets::text_field::tests::InputMethodShown;
    const FIELD: &str = "field";
    let r = kde();
    let view = |enabled: bool| -> Mapped<El<'static>> {
        let field = iced_widget::text_input("", "").id(FIELD).on_input(|_| ());
        let rows = vec![
            ListRow::new(field).enabled(enabled),
            ListRow::new(label("Row")),
        ];
        Ok(List::new(&r, rows, None, |_| ())?
            .id(widget::Id::new(ID))
            .into())
    };
    let shown = |window: &mut Window<'_>| {
        window
            .redraw_at(iced_core::time::Instant::now())
            .input_method
    };
    let mut window = Window::new(view(true)?, SIZE)?;
    window.focus(FIELD);
    assert_eq!(shown(&mut window), InputMethodShown::Enabled, "focused");
    window.rebuild(view(false)?);
    assert_eq!(shown(&mut window), InputMethodShown::Disabled, "disabled");
    window.rebuild(view(true)?);
    assert_eq!(shown(&mut window), InputMethodShown::Disabled, "again");
    Ok(())
}

/// K354: where a block of rows holding the current row is removed, the view
/// scrolls the least that shows wholly the place the new current row
/// itself held before the removal, none where it was wholly shown, then as
/// far as the rows left allow. In a list of 40 rows whose view holds 6, the
/// view at row 20, row 5 current: rows 5 to 14 removed, the view at row 15,
/// the new current row 5 ten rows above it; rows 3 to 12, at row 13; rows
/// 5 to 22, at the new end, row 16. Row 25 current with the view at row 0,
/// rows 20 to 29 removed: the place 30 shown at the foot, row 25, then the
/// end, row 24, the new current row 20 above the view. In the view left at
/// half a row, row 20.5: row 19 current and removed, the place of row 20,
/// cut at the top, brought to the top; rows 22 and 23 with row 22 current,
/// the place of row 24 wholly shown, nothing; rows 30 and 31 with row 30
/// current, the place of row 32, below, its foot at the view's.
#[test]
fn a_removed_block_scrolls_to_the_new_current_rows_old_place() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let now = iced_core::time::Instant::now;
    let keys: Vec<u32> = (0..40).collect();
    let probe: Chosen = Rc::default();
    let window = Window::new(keyed(&r, (&keys, &[], true), None, &probe)?, SIZE)?;
    let (list, rows) = nodes(&window);
    let row_at = |i: usize| rows.get(i).map(Layout::bounds).ok_or("no row");
    let pitch = row_at(1)?.y - row_at(0)?.y;
    let view = (Layout::new(&window.node).children().next())
        .and_then(|area| area.children().next())
        .ok_or("no view")?
        .bounds();
    let high = Length::Fixed(6.0 * pitch + list.height - view.height);
    let half = 20.5_f32;
    for (current, top, block, want, made) in [
        (5_usize, 20.0_f32, 5..=14_u32, 15.0_f32, 5_usize),
        (5, 20.0, 3..=12, 13.0, 3),
        (5, 20.0, 5..=22, 16.0, 5),
        (25, 0.0, 20..=29, 24.0, 20),
        (19, half, 19..=19, 20.0, 19),
        (22, half, 22..=23, half, 22),
        (30, half, 30..=31, 27.0, 30),
    ] {
        let what = format!("row {current} current, rows {block:?} removed, the view at {top}");
        let chosen: Chosen = Rc::default();
        let list = |keys: &[u32], selected| -> Mapped<El<'static>> {
            Ok(keyed_list(&r, (keys, &[], true), selected, &chosen)?
                .height(high)
                .into())
        };
        let mut window = Window::new(list(&keys, Some(current))?, SIZE)?;
        tab_in(&mut window);
        let (bounds, _) = nodes(&window);
        let wheel = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: 0.0,
                y: -top * pitch,
            },
        });
        let _ = send(&mut window, wheel, at(bounds.center()));
        let _ = window.redraw_at(now());
        assert_eq!(scrolled_y(&window)?, top * pitch, "{what}: before");
        let left: Vec<u32> = keys
            .iter()
            .copied()
            .filter(|k| !block.contains(k))
            .collect();
        window.rebuild(list(&left, None)?);
        let _ = window.redraw_at(now());
        assert_eq!(*chosen.borrow(), vec![made], "{what}: chosen");
        let offset = scrolled_y(&window)?;
        assert!(
            (offset - want * pitch).abs() < 0.01,
            "{what}: the view at {offset}, not {}",
            want * pitch
        );
    }
    Ok(())
}

/// A list of 12 keyed rows of `r` whose view holds 6.5 of them, as
/// [`keyed_list`], each choice pushed to `chosen`: the list's height.
fn six_and_a_half(r: &ResolvedTheme) -> Result<Length, Box<dyn std::error::Error>> {
    let keys: Vec<u32> = (0..12).collect();
    let probe: Chosen = Rc::default();
    let window = Window::new(keyed(r, (&keys, &[], true), None, &probe)?, SIZE)?;
    let (list, rows) = nodes(&window);
    let row_at = |i: usize| rows.get(i).map(Layout::bounds).ok_or("no row");
    let pitch = row_at(1)?.y - row_at(0)?.y;
    let view = (Layout::new(&window.node).children().next())
        .and_then(|area| area.children().next())
        .ok_or("no view")?
        .bounds();
    Ok(Length::Fixed(6.5 * pitch + list.height - view.height))
}

/// A left press and its release on row `i` of the list in `window`, at
/// the row's top, which is in view where any of it is in a view at the
/// rows' top, as the view is scrolled now.
fn click_row(window: &mut Window<'_>, i: usize) -> TestResult {
    click_row_with(window, i, Vector::ZERO, mouse::Button::Left)
}

/// [`click_row`] by `button`, moved by `by` logical pixels from the row's
/// middle at its top.
fn click_row_with(
    window: &mut Window<'_>,
    i: usize,
    by: Vector,
    button: mouse::Button,
) -> TestResult {
    let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
    let point = Point::new(row.center_x(), row.y - scrolled_y(window)? + 1.0) + by;
    let press = Event::Mouse(mouse::Event::ButtonPressed(button));
    let _ = send(window, press, at(point));
    let release = Event::Mouse(mouse::Event::ButtonReleased(button));
    let _ = send(window, release, at(point));
    Ok(())
}

/// The wait a press on a row starts: the double-click interval `interval`
/// and 100 ms (probe Q6, K503: 475 to 527 ms at 400).
pub(crate) fn wait_of(interval: Duration) -> Duration {
    interval + Duration::from_millis(100)
}

/// K348, R1 (the ruling on the probes P1 to P8, section 2.1): a press on
/// row 6, shown in part, chooses it and scrolls nothing; the double-click
/// interval and 100 ms later (`timings.double_click_ms`, kde-breeze's
/// 400 ms, K83; probe Q6, K503), counted from the first frame after the
/// press, the view scrolls the least that shows it whole, and not a frame
/// before. A press on another row while the wait runs starts it anew; a
/// second press on the same row less than the interval after the first,
/// a double click, ends it with nothing shown (probe Q1, K465; K500,
/// K501). Rows inserted above the current row before the end, which
/// move it out of view, scroll nothing then, and at the end the view
/// follows it to its new place (K303); rows inserted after the end scroll
/// nothing. A theme that states no interval never scrolls at a press. Once
/// the press is drawn, the list asks iced for the frame at the interval's
/// end, where a second press stops making a double click, then for the
/// frame at the wait's, and for no timed frame after it.
#[test]
fn a_press_shows_the_current_row_one_double_click_later() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let double = Duration::from_millis(u64::from(ms));
    let wait = wait_of(double);
    let tick = Duration::from_millis(1);
    let before_end = wait.checked_sub(tick).ok_or("no interval")?;
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let chosen: Chosen = Rc::default();
    let list = |r: &ResolvedTheme, keys: &[u32], selected| -> Mapped<El<'static>> {
        let list = keyed_list(r, (keys, &[], true), selected, &chosen)?;
        Ok(list.height(high).into())
    };
    let start = Instant::now();

    let mut window = Window::new(list(&r, &keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    let needed = needed_for(&window, 6)?;
    assert!(needed > 0.0, "row 6 shown in part");
    click_row(&mut window, 6)?;
    assert_eq!(*chosen.borrow(), vec![6]);
    window.rebuild(list(&r, &keys, Some(6))?);
    let _ = window.redraw_at(start);
    assert_eq!(scrolled_y(&window)?, 0.0, "at the press");
    let _ = window.redraw_at(start + double);
    assert_eq!(scrolled_y(&window)?, 0.0, "at the interval's end");
    let _ = window.redraw_at(start + before_end);
    assert_eq!(scrolled_y(&window)?, 0.0, "just before the end");
    let _ = window.redraw_at(start + wait);
    assert_eq!(scrolled_y(&window)?, needed, "at the end");

    // With no fade asking for every frame, the frames at the interval's end
    // and at the wait's are the ones the list asks for once the press is
    // drawn, and none after them.
    let still = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::dark().with_motion(MotionPreference::None));
    let mut window = Window::new(list(&still, &keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 6)?;
    window.rebuild(list(&still, &keys, Some(6))?);
    let double_end = RedrawRequest::At(start + double);
    let end = RedrawRequest::At(start + wait);
    // The first frame draws the press's own change and asks for the next.
    let first = window.redraw_at(start);
    assert_eq!(first.asked, RedrawRequest::NextFrame, "the press's frame");
    let next = window.redraw_at(start + tick);
    assert_eq!(
        next.asked, double_end,
        "the interval's end at the next frame"
    );
    let then = window.redraw_at(start + double);
    assert_eq!(then.asked, end, "the end asked for at the interval's");
    let last = window.redraw_at(start + before_end);
    assert_eq!(last.asked, end, "the end asked for just before it");
    let _ = window.redraw_at(start + wait);
    assert_eq!(scrolled_y(&window)?, needed, "at the end, still");
    let after = window.redraw_at(start + wait + tick);
    assert_eq!(
        after.asked,
        RedrawRequest::Wait,
        "a frame asked for after the end"
    );

    // K465 "firstup": the first press on row 5, wholly shown, the
    // second on row 6 while the wait runs.
    let mut window = Window::new(list(&r, &keys, Some(5))?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 5)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 6)?;
    window.rebuild(list(&r, &keys, Some(6))?);
    let again = start + before_end;
    let _ = window.redraw_at(again);
    let _ = window.redraw_at(start + wait);
    assert_eq!(scrolled_y(&window)?, 0.0, "the wait started anew");
    let _ = window.redraw_at(again + wait);
    assert_eq!(scrolled_y(&window)?, needed, "at the second end");

    // A double click on row 6 ends the wait: nothing is shown, then or
    // later (K465: up to 2.4 s after the second press).
    let mut window = Window::new(list(&r, &keys, Some(6))?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 6)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 6)?;
    for when in [before_end, wait, wait + wait, wait * 6] {
        let _ = window.redraw_at(start + when);
        assert_eq!(scrolled_y(&window)?, 0.0, "a double click, at {when:?}");
    }
    // A press after the double click starts a wait again.
    click_row(&mut window, 6)?;
    let late = start + wait * 7;
    let _ = window.redraw_at(late);
    let _ = window.redraw_at(late + wait);
    assert_eq!(scrolled_y(&window)?, needed, "a press after it");

    let mut window = Window::new(list(&r, &keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 2)?;
    window.rebuild(list(&r, &keys, Some(2))?);
    let _ = window.redraw_at(start);
    let inserted: Vec<u32> = (100..108).chain(keys.iter().copied()).collect();
    window.rebuild(list(&r, &inserted, Some(10))?);
    let _ = window.redraw_at(start + tick);
    assert_eq!(scrolled_y(&window)?, 0.0, "at the insert");
    let _ = window.redraw_at(start + wait);
    let followed = needed_for(&window, 10)?;
    assert!(followed > 0.0, "row 10 below the view at the end");
    assert_eq!(scrolled_y(&window)?, followed, "followed at the end");
    let more: Vec<u32> = (200..203).chain(inserted.iter().copied()).collect();
    window.rebuild(list(&r, &more, Some(13))?);
    let _ = window.redraw_at(start + wait + wait);
    assert_eq!(scrolled_y(&window)?, followed, "an insert after the end");

    let mut plain = r.clone();
    plain.timings.double_click_ms = None;
    let mut window = Window::new(list(&plain, &keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 6)?;
    window.rebuild(list(&plain, &keys, Some(6))?);
    for when in [start, start + wait, start + wait + wait] {
        let _ = window.redraw_at(when);
    }
    assert_eq!(scrolled_y(&window)?, 0.0, "no interval stated");
    Ok(())
}

/// A second press makes a double click within the theme's
/// `timings.double_click_distance_px` of the first along each axis (12:
/// 12 px right one, 13 none), and where the theme states none within iced's
/// own click's distance, less than 6 px away (4 right and 4 down one, 5 and
/// 4 none, 5 down one).
#[test]
fn the_double_click_distance_is_the_themes() -> TestResult {
    let mut r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(Duration::from_millis(u64::from(ms)));
    let tick = Duration::from_millis(1);
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let chosen: Chosen = Rc::default();
    let start = Instant::now();
    // The theme's distance; how far right and down the second press lies;
    // whether it makes a double click: per axis where stated, iced's own
    // click's less than 6 px where not.
    for (distance, (dx, dy), doubles) in [
        (Some(12.0), (12.0, 0.0), true),
        (Some(12.0), (13.0, 0.0), false),
        (None, (4.0, 4.0), true),
        (None, (5.0, 4.0), false),
        (None, (0.0, 5.0), true),
    ] {
        let what = format!("{distance:?}: {dx} px right, {dy} down");
        r.timings.double_click_distance_px = distance;
        let list = keyed_list(&r, (&keys, &[], true), Some(6), &chosen)?;
        let mut window = Window::new(list.height(high).into(), SIZE)?;
        let _ = window.redraw_at(start);
        let needed = needed_for(&window, 6)?;
        click_row(&mut window, 6)?;
        let _ = window.redraw_at(start);
        let second = start + tick;
        let _ = window.redraw_at(second);
        click_row_with(&mut window, 6, Vector::new(dx, dy), mouse::Button::Left)?;
        let _ = window.redraw_at(second);
        let _ = window.redraw_at(second + wait);
        let want = if doubles { 0.0 } else { needed };
        assert_eq!(scrolled_y(&window)?, want, "{what}");
    }
    Ok(())
}

/// Probe Q6: a second press on row 6, shown in part, makes a double click
/// with the first where it comes less than the double-click interval after
/// it (K500: at the interval none) and within 5 logical pixels of it
/// along each axis (K505: 5 px a double click, 6 none; probe Q10,
/// K541: 4 right and 4 down one, 6 down none); one that makes none chooses
/// nothing new and starts the wait anew from itself, at whose end the row
/// is shown (K501), and a double click sends nothing and shows nothing.
/// A key that moves the current row during the wait ends it, and a second
/// press on the first press's row within the interval is a double click
/// still: the current row stays where the key put it, nothing is sent and
/// no wait starts (K504).
#[test]
fn a_second_press_is_a_double_click_within_the_interval_and_five_pixels() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let double = Duration::from_millis(u64::from(ms));
    let wait = wait_of(double);
    let tick = Duration::from_millis(1);
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let chosen: Chosen = Rc::default();
    let list = |keys: &[u32], selected| -> Mapped<El<'static>> {
        let list = keyed_list(&r, (keys, &[], true), selected, &chosen)?;
        Ok(list.height(high).into())
    };
    let start = Instant::now();
    // The second press: how long after the first press's frame, how far
    // right and down of the first; whether it makes a double click.
    for (after, (dx, dy), doubles) in [
        (double - tick, (0.0, 0.0), true),
        (double, (0.0, 0.0), false),
        (tick, (5.0, 0.0), true),
        (tick, (6.0, 0.0), false),
        (tick, (4.0, 4.0), true),
        (tick, (0.0, 5.0), true),
        (tick, (0.0, 6.0), false),
    ] {
        let what = format!("{after:?} later, {dx} px right, {dy} down");
        chosen.borrow_mut().clear();
        let mut window = Window::new(list(&keys, Some(6))?, SIZE)?;
        let _ = window.redraw_at(start);
        let needed = needed_for(&window, 6)?;
        assert!(needed > 0.0, "row 6 shown in part");
        click_row(&mut window, 6)?;
        let _ = window.redraw_at(start);
        let second = start + after;
        let _ = window.redraw_at(second);
        click_row_with(&mut window, 6, Vector::new(dx, dy), mouse::Button::Left)?;
        let _ = window.redraw_at(second);
        assert!(chosen.borrow().is_empty(), "{what}: nothing sent");
        let _ = window.redraw_at(second + wait - tick);
        assert_eq!(scrolled_y(&window)?, 0.0, "{what}: before the end");
        let _ = window.redraw_at(second + wait);
        let want = if doubles { 0.0 } else { needed };
        assert_eq!(scrolled_y(&window)?, want, "{what}: at the end");
    }

    let up = key_event(keyboard::Key::Named(key::Named::ArrowUp), None, false);
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, false);
    chosen.borrow_mut().clear();
    let mut window = Window::new(list(&keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 6)?;
    window.rebuild(list(&keys, Some(6))?);
    let _ = window.redraw_at(start);
    assert!(send(&mut window, up.clone(), mouse::Cursor::Unavailable));
    window.rebuild(list(&keys, Some(5))?);
    let _ = window.redraw_at(start + tick);
    assert_eq!(*chosen.borrow(), vec![6, 5], "the press, then Up");
    click_row(&mut window, 6)?;
    assert_eq!(
        *chosen.borrow(),
        vec![6, 5],
        "the double click sends nothing"
    );
    for when in [double, wait, wait + wait] {
        let _ = window.redraw_at(start + when);
        assert_eq!(scrolled_y(&window)?, 0.0, "after Up, at {when:?}");
    }
    assert!(send(&mut window, down, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![6, 5, 6], "row 5 current: Down to 6");
    Ok(())
}

/// Probe Q10, K540: a row taller than the view is shown with its top
/// at the view's top, by a key from above (Down from row 3 to row 4, 300
/// high in a view 6.5 rows high), from below (Up from row 5) and where it
/// covers the view (Down from row 3 again, the view scrolled into row 4).
#[test]
fn a_row_taller_than_the_view_is_shown_from_its_top() -> TestResult {
    let r = kde();
    let high = six_and_a_half(&r)?;
    let rows = || -> Vec<ListRow<'static, (), iced::Renderer>> {
        (0..8)
            .map(|i| {
                let label = iced_widget::container(label("Row"));
                let label: El<'static> = if i == 4 { label.height(300.0) } else { label }.into();
                ListRow::new(label)
            })
            .collect()
    };
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let row_top = |window: &Window<'_>| -> Result<f32, Box<dyn std::error::Error>> {
        let (_, rows) = nodes(window);
        let first = rows.first().ok_or("no row")?.bounds().y;
        Ok(rows.get(4).ok_or("no row")?.bounds().y - first)
    };
    for (from, named, scrolled) in [
        (3, key::Named::ArrowDown, None),
        (5, key::Named::ArrowUp, None),
        (3, key::Named::ArrowDown, Some(30.0)),
    ] {
        let (mut window, _) = list_of(&r, rows(), Some(from), high)?;
        window.focus(ID);
        let top = row_top(&window)?;
        let start = match scrolled {
            Some(into) => top + into,
            None if from > 4 => needed_for(&window, from)?,
            None => 0.0,
        };
        window.operate(&mut ScrollTo(start));
        assert_eq!(scrolled_y(&window)?, start, "from row {from}: set up");
        assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
        assert_eq!(
            scrolled_y(&window)?,
            top,
            "from row {from}, scrolled {start}: the row's top at the view's"
        );
    }
    Ok(())
}

/// A press by `button` at `point`: the messages sent.
pub(crate) fn press_at(window: &mut Window<'_>, point: Point, button: mouse::Button) -> usize {
    let press = Event::Mouse(mouse::Event::ButtonPressed(button));
    send_told(window, press, at(point)).1
}

/// A release of `button` at `point`: the messages sent.
pub(crate) fn release_at(window: &mut Window<'_>, point: Point, button: mouse::Button) -> usize {
    let release = Event::Mouse(mouse::Event::ButtonReleased(button));
    send_told(window, release, at(point)).1
}

/// Clicks at the given points by the given buttons, the first `gap` after
/// `start` and each `gap` after the last, the window drawn at each: the
/// time of the last and the messages each press and each release sent.
pub(crate) fn clicked_in_turn(
    window: &mut Window<'_>,
    (start, gap): (Instant, Duration),
    clicks: &[(Point, mouse::Button)],
) -> (Instant, Vec<[usize; 2]>) {
    let mut when = start;
    let mut sent = Vec::new();
    for (point, button) in clicks {
        when += gap;
        let _ = window.redraw_at(when);
        let pressed = press_at(window, *point, *button);
        let released = release_at(window, *point, *button);
        sent.push([pressed, released]);
        let _ = window.redraw_at(when);
    }
    (when, sent)
}

/// Probe Q11 (amendment 7): presses pair as Qt pairs them, whatever row
/// they fall on, a pair spent by its double-click press, and the view
/// acts on a double-click press by its button and row. In a list 6.5 rows
/// high, no row chosen (the application not told of choices, so each
/// plain press on a row chooses it anew), presses 100 ms apart, within 3
/// px of each other:
/// K549: left on row 5, left on row 6 (a double-click press on another
/// row: a plain press there), left on row 6 again: a plain press, the wait
/// started anew by it; K550: left on row 5, left on a disabled row 6
/// (a double-click press doing nothing), left on row 5: a plain press;
/// K552: right twice (middle twice) on row 6: the second chooses
/// nothing and leaves the first press's wait running; K553: right on
/// row 3, left twice on row 6: the second left a double click, ending the
/// wait the first left started; K554: Control and two left presses on
/// the chosen row 5: nothing at the first press, its choice cleared at the
/// first release (the list chooses one row: SingleSelection), nothing at
/// the second press, the double click's, nor at its release; and a Control
/// press on row 5 released on row 3 clears nothing. The cases K550 and
/// K553 pass on amendment 6's pairing too (`pressed_elsewhere`, review
/// 33): they pin what it did.
#[test]
fn presses_pair_as_qts_and_the_view_acts_by_button_and_row() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(Duration::from_millis(u64::from(ms)));
    let tick = Duration::from_millis(1);
    let gap = Duration::from_millis(100);
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let chosen: Chosen = Rc::default();
    let start = Instant::now();
    let list = |off: &[u32], selected| -> Result<Window<'static>, Box<dyn std::error::Error>> {
        chosen.borrow_mut().clear();
        let list = keyed_list(&r, (&keys, off, true), selected, &chosen)?;
        let mut window = Window::new(list.height(high).into(), SIZE)?;
        let _ = window.redraw_at(start);
        Ok(window)
    };
    let (left, right, middle) = (
        mouse::Button::Left,
        mouse::Button::Right,
        mouse::Button::Middle,
    );
    let run = |window: &mut Window<'_>, clicks: &[(Point, mouse::Button)]| {
        clicked_in_turn(window, (start, gap), clicks)
    };
    let window = list(&[], None)?;
    let row_top = |i: usize| -> Result<f32, Box<dyn std::error::Error>> {
        Ok(nodes(&window).1.get(i).ok_or("no row")?.bounds().y)
    };
    let x = nodes(&window)
        .1
        .first()
        .ok_or("no row")?
        .bounds()
        .center_x();
    // Row 5 at 2 above row 6's top, row 6 at 1 below it: 3 px apart.
    let (five, six) = (
        Point::new(x, row_top(6)? - 2.0),
        Point::new(x, row_top(6)? + 1.0),
    );
    let three = Point::new(x, row_top(3)? + 1.0);
    let needed = needed_for(&window, 6)?;
    assert!(needed > 0.0, "row 6 shown in part");

    let mut window = list(&[], None)?;
    let (last, _) = run(&mut window, &[(five, left), (six, left), (six, left)]);
    assert_eq!(*chosen.borrow(), vec![5, 6, 6], "K549: the third plain");
    let _ = window.redraw_at(last + wait - tick);
    assert_eq!(scrolled_y(&window)?, 0.0, "K549: before the third's wait");
    let _ = window.redraw_at(last + wait);
    assert_eq!(scrolled_y(&window)?, needed, "K549: the third's wait");

    let mut window = list(&[6], None)?;
    let (_, sent) = run(&mut window, &[(five, left), (six, left), (five, left)]);
    assert_eq!(*chosen.borrow(), vec![5, 5], "K550: the third plain");
    assert_eq!(
        sent.get(1),
        Some(&[0, 0]),
        "K550: the disabled row: nothing"
    );

    for button in [right, middle] {
        let mut window = list(&[], None)?;
        let first = start + gap;
        let _ = run(&mut window, &[(six, button), (six, button)]);
        assert_eq!(*chosen.borrow(), vec![6], "K552, {button:?}");
        let _ = window.redraw_at(first + wait - tick);
        assert_eq!(scrolled_y(&window)?, 0.0, "K552, {button:?}: before");
        let _ = window.redraw_at(first + wait);
        assert_eq!(
            scrolled_y(&window)?,
            needed,
            "K552, {button:?}: the first press's wait runs on"
        );
    }

    let mut window = list(&[], None)?;
    let (last, _) = run(&mut window, &[(three, right), (six, left), (six, left)]);
    assert_eq!(
        *chosen.borrow(),
        vec![3, 6],
        "K553: the second left a double click"
    );
    for when in [last - gap + wait, last + wait] {
        let _ = window.redraw_at(when);
        assert_eq!(scrolled_y(&window)?, 0.0, "K553: no wait at {when:?}");
    }

    let control = keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL);
    let mut window = list(&[], Some(5))?;
    let _ = send(&mut window, Event::Keyboard(control.clone()), at(five));
    let (_, sent) = run(&mut window, &[(five, left), (five, left)]);
    assert_eq!(
        sent,
        vec![[0, 1], [0, 0]],
        "K554: cleared at the first release alone"
    );
    assert!(chosen.borrow().is_empty(), "K554: nothing chosen");

    let mut window = list(&[], Some(5))?;
    let _ = send(&mut window, Event::Keyboard(control), at(five));
    let _ = window.redraw_at(start + gap);
    assert_eq!(press_at(&mut window, five, left), 0, "Control, row 5");
    assert_eq!(release_at(&mut window, three, left), 0, "released on row 3");
    assert!(chosen.borrow().is_empty(), "nothing chosen");
    Ok(())
}

/// Probe Q10, K537: left, right, left (and left, middle, left) at one
/// point on row 6, shown in part, each 100 ms after the last, well within
/// the interval, make no double click: each press is a press on the row
/// and starts the wait anew, and the row is shown a wait after the third.
/// A left press on the scroll bar between, which moves nothing, makes none
/// either: no press may come between.
#[test]
fn a_press_between_makes_no_double_click() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(Duration::from_millis(u64::from(ms)));
    let tick = Duration::from_millis(1);
    let gap = Duration::from_millis(100);
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let chosen: Chosen = Rc::default();
    let start = Instant::now();
    // The press between: by another button on the row, or on the bar.
    for between in [
        Some(mouse::Button::Right),
        Some(mouse::Button::Middle),
        None,
    ] {
        chosen.borrow_mut().clear();
        let list = keyed_list(&r, (&keys, &[], true), Some(6), &chosen)?;
        let mut window = Window::new(list.height(high).into(), SIZE)?;
        let _ = window.redraw_at(start);
        let needed = needed_for(&window, 6)?;
        assert!(needed > 0.0, "row 6 shown in part");
        let mut when = start;
        for (i, by) in [
            Some(mouse::Button::Left),
            between,
            Some(mouse::Button::Left),
        ]
        .into_iter()
        .enumerate()
        {
            when += gap;
            let _ = window.redraw_at(when);
            match by {
                Some(button) => click_row_with(&mut window, 6, Vector::ZERO, button)?,
                None => {
                    // The handle's middle column, near its top (as in
                    // `a_key_or_a_scroll_ends_the_wait_and_the_rows_changing_does_not`).
                    let (bounds, _) = nodes(&window);
                    let point = Point::new(bounds.x + bounds.width - 10.0, bounds.y + 20.0);
                    let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
                    let _ = send(&mut window, moved, at(point));
                    assert!(send(&mut window, press(), at(point)), "the bar takes it");
                    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
                    let _ = send(&mut window, release, at(point));
                    assert_eq!(scrolled_y(&window)?, 0.0, "press {i}: on the bar");
                }
            }
            let _ = window.redraw_at(when);
        }
        let at = when;
        assert!(chosen.borrow().is_empty(), "{between:?}: nothing sent");
        let _ = window.redraw_at(at + wait - tick);
        assert_eq!(scrolled_y(&window)?, 0.0, "{between:?}: before the end");
        let _ = window.redraw_at(at + wait);
        assert_eq!(
            scrolled_y(&window)?,
            needed,
            "{between:?}: shown a wait after the third press"
        );
    }
    Ok(())
}

/// iced's `Scrollable::scroll_to` as an application's operation runs it:
/// every scrollable it meets moved to `y` from the content's top, the
/// other axis kept.
pub(crate) struct ScrollTo(pub(crate) f32);

impl widget::Operation for ScrollTo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn widget::Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        _translation: iced_core::Vector,
        state: &mut dyn widget::operation::Scrollable,
    ) {
        state.scroll_to(widget::operation::scrollable::AbsoluteOffset {
            x: None,
            y: Some(self.0),
        });
    }
}

/// The wheel turned `y` pixels over the content.
pub(crate) fn wheel_by(y: f32) -> Event {
    Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y },
    })
}

/// K362, K363: any key the focused list receives, one that changes
/// nothing too (F5, a lone Shift, a Tab the list leaves to what is round
/// it while nothing takes the focus away before the next frame), or a
/// change of its scroll during the wait a press started (the wheel, a drag
/// of the handle, the application's `scroll_to` to another place) ends the
/// wait, and nothing is shown at its end; a change of the rows does not,
/// and the row current at the end is shown whole, though wholly out of
/// view; nor does the focus leaving (Tab, which the list leaves to what is
/// round it, then the focus taken away before the next frame), a key sent
/// while another widget holds the focus, a key's release alone (probe G4,
/// K444: Control, Shift and 'z' released during the wait, the scroll still
/// at its end, 5 of 5), a press and release on the scroll
/// bar's handle that moves nothing (the view scrolled by the wheel before
/// the row's press), nor `scroll_to` the place the view is at. A right
/// press on a row starts the wait as a left one. Row 2 pressed, in view;
/// then the case, before eight rows are put above the others, which move
/// the current row out of view below. Last, rows removed at the bottom of a
/// view at the rows' end, which holds the view to the rows' end, with an
/// operation run before the next frame, as iced runs a widget task right
/// after the view is rebuilt: no wait ended.
#[test]
fn a_key_or_a_scroll_ends_the_wait_and_the_rows_changing_does_not() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(Duration::from_millis(u64::from(ms)));
    let tick = Duration::from_millis(1);
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let inserted: Vec<u32> = (100..108).chain(keys.iter().copied()).collect();
    let chosen: Chosen = Rc::default();
    let list = |keys: &[u32], selected| -> Mapped<El<'static>> {
        let list = keyed_list(&r, (keys, &[], true), selected, &chosen)?;
        Ok(list.height(high).into())
    };
    let start = Instant::now();
    let away = mouse::Cursor::Unavailable;
    let named = |named| key_event(keyboard::Key::Named(named), None, false);
    let ending = [
        "Down",
        "wheel",
        "F5",
        "Shift",
        "drag",
        "Tab kept",
        "scroll_to",
    ];
    for between in [
        "nothing",
        "right",
        "Tab",
        "Tab kept",
        "handle",
        "Down",
        "wheel",
        "F5",
        "F5 elsewhere",
        "Shift",
        "release",
        "drag",
        "scroll_to",
        "scroll_to the same",
    ] {
        let mut window = Window::new(list(&keys, None)?, SIZE)?;
        let _ = window.redraw_at(start);
        let first = if between == "handle" {
            let (bounds, _) = nodes(&window);
            let _ = send(&mut window, wheel_by(-10.0), at(bounds.center()));
            let _ = window.redraw_at(start);
            10.0
        } else {
            0.0
        };
        assert_eq!(scrolled_y(&window)?, first, "{between}: before the press");
        if between == "right" {
            let row = nodes(&window).1.get(2).ok_or("no row")?.bounds();
            let point = Point::new(row.center_x(), row.y + 1.0);
            let right = |event| Event::Mouse(event);
            let _ = send(
                &mut window,
                right(mouse::Event::ButtonPressed(mouse::Button::Right)),
                at(point),
            );
            let _ = send(
                &mut window,
                right(mouse::Event::ButtonReleased(mouse::Button::Right)),
                at(point),
            );
        } else {
            click_row(&mut window, 2)?;
        }
        window.rebuild(list(&keys, Some(2))?);
        let _ = window.redraw_at(start);
        let current = match between {
            "Down" => {
                assert!(
                    send(&mut window, named(key::Named::ArrowDown), away),
                    "Down taken"
                );
                window.rebuild(list(&keys, Some(3))?);
                3
            }
            "wheel" => {
                let (bounds, _) = nodes(&window);
                let _ = send(&mut window, wheel_by(-10.0), at(bounds.center()));
                2
            }
            "F5" => {
                let _ = send(&mut window, named(key::Named::F5), away);
                2
            }
            "release" => {
                for released in [key::Named::Control, key::Named::Shift] {
                    let release = Event::Keyboard(keyboard::Event::KeyReleased {
                        key: keyboard::Key::Named(released),
                        modified_key: keyboard::Key::Named(released),
                        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                        location: keyboard::Location::Standard,
                        modifiers: keyboard::Modifiers::empty(),
                    });
                    let _ = send(&mut window, release, away);
                }
                2
            }
            "F5 elsewhere" => {
                window.operate_chained(iced_core::widget::operation::focusable::unfocus());
                assert_eq!(window.focused(), None, "the focus away");
                let _ = send(&mut window, named(key::Named::F5), away);
                2
            }
            "Shift" => {
                let _ = send(&mut window, named(key::Named::Shift), away);
                2
            }
            "Tab" | "Tab kept" => {
                assert!(!send(&mut window, named(key::Named::Tab), away), "Tab left");
                if between == "Tab" {
                    window.operate_chained(iced_core::widget::operation::focusable::unfocus());
                    assert_eq!(window.focused(), None, "the focus away");
                } else {
                    assert_eq!(
                        window.focused(),
                        Some(widget::Id::new(ID)),
                        "the focus kept"
                    );
                }
                2
            }
            "scroll_to" | "scroll_to the same" => {
                let to = if between == "scroll_to" { 10.0 } else { 0.0 };
                window.operate_chained(ScrollTo(to));
                assert_eq!(scrolled_y(&window)?, to, "{between}");
                2
            }
            "handle" | "drag" => {
                let (bounds, _) = nodes(&window);
                // The handle's middle column (scroll's tests: a groove of
                // 21 with the handle 7 to 15 in it), near its top.
                let point = Point::new(bounds.x + bounds.width - 10.0, bounds.y + 20.0);
                let moved = |position| Event::Mouse(mouse::Event::CursorMoved { position });
                let _ = send(&mut window, moved(point), at(point));
                assert!(
                    send(&mut window, press(), at(point)),
                    "the bar takes the press"
                );
                assert_eq!(
                    scrolled_y(&window)?,
                    first,
                    "{between}: the press moves nothing"
                );
                let end = if between == "drag" {
                    let down = Point::new(point.x, point.y + 30.0);
                    let _ = send(&mut window, moved(down), at(down));
                    assert!(scrolled_y(&window)? > 0.0, "the drag scrolls");
                    let _ = send(&mut window, moved(point), at(point));
                    point
                } else {
                    // A move across the bar alone moves nothing (review 27,
                    // S1).
                    let across = Point::new(point.x + 3.0, point.y);
                    let _ = send(&mut window, moved(across), at(across));
                    across
                };
                let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
                let _ = send(&mut window, release, at(end));
                2
            }
            _ => 2,
        };
        let _ = window.redraw_at(start + tick);
        let before = scrolled_y(&window)?;
        let scrolled = matches!(between, "wheel" | "handle" | "scroll_to");
        assert_eq!(before, if scrolled { 10.0 } else { 0.0 }, "{between}");
        window.rebuild(list(&inserted, Some(current + 8))?);
        let _ = window.redraw_at(start + tick + tick);
        assert_eq!(scrolled_y(&window)?, before, "{between}: at the insert");
        let _ = window.redraw_at(start + wait);
        let want = if !ending.contains(&between) {
            let needed = needed_for(&window, current + 8)?;
            assert!(needed > before, "the current row out of view below");
            needed
        } else {
            before
        };
        assert_eq!(scrolled_y(&window)?, want, "{between}: at the end");
    }

    let mut window = Window::new(list(&keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    let (bounds, _) = nodes(&window);
    let _ = send(&mut window, wheel_by(-1000.0), at(bounds.center()));
    let _ = window.redraw_at(start);
    let at_end = scrolled_y(&window)?;
    assert!(at_end > 0.0, "the view at the rows' end");
    click_row(&mut window, 10)?;
    window.rebuild(list(&keys, Some(10))?);
    let _ = window.redraw_at(start);
    let fewer: Vec<u32> = (0..11).collect();
    window.rebuild(list(&fewer, Some(10))?);
    window.operate_chained(iced_core::widget::operation::focusable::focus(
        widget::Id::new(ID),
    ));
    let _ = window.redraw_at(start + tick);
    assert!(
        scrolled_y(&window)? < at_end,
        "the view held to the rows' end"
    );
    let more: Vec<u32> = (100..108).chain(fewer.iter().copied()).collect();
    window.rebuild(list(&more, Some(18))?);
    let _ = window.redraw_at(start + tick + tick);
    let _ = window.redraw_at(start + wait);
    let needed = needed_for(&window, 18)?;
    assert!(needed > at_end, "row 18 below the view");
    assert_eq!(scrolled_y(&window)?, needed, "removed rows: at the end");
    Ok(())
}

/// R1, the end of the wait a press started: where the frame it ends at
/// also shows the row made current in place of the removed current row
/// at the place that held (K277 (M5)), the view shows that place, and then
/// the row current at the end where it stands now (K362: a change of the
/// rows ends no wait). Row 2 pressed in view; on the end's
/// frame row 2 is removed and ten rows are put above the others, so its
/// successor stands at row 12, below the view. A switch to a theme that
/// states no interval ends a wait, and back to one that does, no row is
/// shown at what would have been its end.
#[test]
fn a_waits_end_shows_the_row_current_then_after_a_removals_place() -> TestResult {
    let r = kde_dark(Direction::Ltr);
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(Duration::from_millis(u64::from(ms)));
    let high = six_and_a_half(&r)?;
    let keys: Vec<u32> = (0..12).collect();
    let chosen: Chosen = Rc::default();
    let list = |r: &ResolvedTheme, keys: &[u32], selected| -> Mapped<El<'static>> {
        let list = keyed_list(r, (keys, &[], true), selected, &chosen)?;
        Ok(list.height(high).into())
    };
    let start = Instant::now();

    let mut window = Window::new(list(&r, &keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    click_row(&mut window, 2)?;
    window.rebuild(list(&r, &keys, Some(2))?);
    let _ = window.redraw_at(start);
    let moved: Vec<u32> = (100..110)
        .chain(keys.iter().copied().filter(|k| *k != 2))
        .collect();
    window.rebuild(list(&r, &moved, None)?);
    let _ = window.redraw_at(start + wait);
    assert_eq!(chosen.borrow().last(), Some(&12), "the successor chosen");
    let needed = needed_for(&window, 12)?;
    assert!(needed > 0.0, "row 12 below the view");
    assert_eq!(
        scrolled_y(&window)?,
        needed,
        "the row current at the end shown"
    );

    let mut plain = r.clone();
    plain.timings.double_click_ms = None;
    let mut window = Window::new(list(&r, &keys, None)?, SIZE)?;
    let _ = window.redraw_at(start);
    let needed = needed_for(&window, 6)?;
    assert!(needed > 0.0, "row 6 shown in part");
    click_row(&mut window, 6)?;
    window.rebuild(list(&r, &keys, Some(6))?);
    let _ = window.redraw_at(start);
    window.rebuild(list(&plain, &keys, Some(6))?);
    let _ = window.redraw_at(start + Duration::from_millis(1));
    window.rebuild(list(&r, &keys, Some(6))?);
    for when in [start + wait, start + wait + wait] {
        let _ = window.redraw_at(when);
    }
    assert_eq!(scrolled_y(&window)?, 0.0, "the wait ended with no interval");
    Ok(())
}

/// kde-more.md K306, K461 (probe H4 (a), measured): a hovered disabled
/// row at scale 1, its hover box 1 inside a row 24 high, shows at its
/// rounded corners the pixels Qt's raster lays where two pieces of a
/// corner's curve meet, over the alternate row's ground (#1c1e20 dark,
/// #ebebeb light, which the list's ground is patched to here, as the
/// list draws no alternate rows): #1d2124 at (3, 2) and (2, 3) from the
/// row's top left corner in dark, #e5e7e9 at (3, 21) in light (the probe's
/// row at (2, 74): its pixels (5, 76), (4, 77) and (5, 95)).
/// Read as one layer of the pen's coverage, those pixels are the straight
/// sides' #1e2124 and #e4e6e8 (K461), so this fails on a box not laid as
/// Qt lays it.
#[test]
fn a_hovered_disabled_rows_corner_pixels_are_qts() -> TestResult {
    use native_theme::{Paint, PartPatch, ThemePatch};
    for (context, ground, pixels) in [
        (
            ThemeContext::dark(),
            "#1c1e20",
            &[
                ((3.0, 2.0), [0x1d, 0x21, 0x24]),
                ((2.0, 3.0), [0x1d, 0x21, 0x24]),
            ][..],
        ),
        (
            ThemeContext::light(),
            "#ebebeb",
            &[((3.0, 21.0), [0xe5, 0xe7, 0xe9])][..],
        ),
    ] {
        let fill = native_theme::Color::from_hex(ground)?;
        let patch = ThemePatch::new()
            .list(ListRule::new().container(PartPatch::new().fill(Paint::Solid(fill))));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&context);
        let chosen: Chosen = Rc::default();
        let element = row_1_disabled(&r, None, &chosen, (true, true))?;
        let element = crate::widgets::window_scale_ruled(Some(1.0), r.layout.raster_rule, element);
        let mut window = Window::new(element, SIZE)?;
        let row = nodes(&window).1.get(1).ok_or("no row")?.bounds();
        assert_eq!(
            (row.x.fract(), row.y.fract(), row.height),
            (0.0, 0.0, 24.0),
            "{ground}: the row on whole pixels, 24 high: {row:?}"
        );
        let cursor = at(row.center());
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: row.center(),
        });
        let _ = send(&mut window, moved, cursor);
        let shot = shot_at(&mut window, cursor);
        for &((dx, dy), want) in pixels {
            let got = px(&window, &shot, row.x + dx, row.y + dy);
            assert_eq!(got, Some(want), "{ground}: the row's pixel ({dx}, {dy})");
        }
    }
    Ok(())
}

/// The window of a list selecting several rows.
const MANY: Size = Size::new(300.0, 400.0);

/// The rows a selection's message would hand over, kept from the making of
/// the message till the event's end.
type Staged = Rc<RefCell<Option<Vec<usize>>>>;

/// A list of [`label`] rows selecting several ([`List::selection`]), the
/// window [`MANY`], rebuilt after each event with the rows the last change
/// the list published handed over, as an application holding them does.
struct Many {
    window: Window<'static>,
    r: ResolvedTheme,
    count: usize,
    disabled: Vec<usize>,
    selected: Chosen,
    staged: Staged,
    /// The rows' keys, where given ([`Self::keyed`]).
    keys: Option<Vec<u64>>,
}

impl Many {
    /// `count` rows of `r`, those at `disabled` disabled, those at
    /// `selected` selected.
    fn new(
        r: ResolvedTheme,
        count: usize,
        disabled: &[usize],
        selected: &[usize],
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let selected: Chosen = Rc::new(RefCell::new(selected.to_vec()));
        let staged = Staged::default();
        let element = Self::list(&r, (count, None), disabled, &selected, &staged)?;
        Ok(Self {
            window: Window::new(element, MANY)?,
            r,
            count,
            disabled: disabled.to_vec(),
            selected,
            staged,
            keys: None,
        })
    }

    /// [`Self::new`] with every row keyed by its number: the list rebuilt.
    fn keyed(mut self) -> Result<Self, Box<dyn std::error::Error>> {
        self.keys = Some((0_u64..).take(self.count).collect());
        self.rebuild()?;
        Ok(self)
    }

    /// The list rebuilt with the rows held.
    fn rebuild(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let element = Self::list(
            &self.r,
            (self.count, self.keys.as_deref()),
            &self.disabled,
            &self.selected,
            &self.staged,
        )?;
        self.window.rebuild(element);
        Ok(())
    }

    /// Row `row` of a [`Self::keyed`] list removed by an application that
    /// keeps the row numbers it held selected, and the pointer moved off
    /// the list: the messages the list published then, and the rows
    /// selected after them.
    fn remove_unfollowed(
        &mut self,
        row: usize,
    ) -> Result<(usize, Vec<usize>), Box<dyn std::error::Error>> {
        self.remove_then(row, None, moved_off())
    }

    /// Row `row` of a [`Self::keyed`] list removed by an application that
    /// then holds the rows `held` selected, or keeps the row numbers it
    /// held where `None`, and `event` sent with the pointer at `cursor`:
    /// the messages the list published then, and the rows selected after
    /// them.
    fn remove_then(
        &mut self,
        row: usize,
        held: Option<Vec<usize>>,
        (event, cursor): (Event, mouse::Cursor),
    ) -> Result<(usize, Vec<usize>), Box<dyn std::error::Error>> {
        let keys = self.keys.as_ref().ok_or("no keys")?;
        let keys: Vec<u64> = (keys.iter().enumerate())
            .filter(|(i, _)| *i != row)
            .map(|(_, key)| *key)
            .collect();
        self.count = keys.len();
        self.keys = Some(keys);
        if let Some(held) = held {
            *self.selected.borrow_mut() = held;
        }
        self.rebuild()?;
        let (_, published) = send_told(&mut self.window, event, cursor);
        if let Some(rows) = self.staged.borrow_mut().take().filter(|_| published > 0) {
            *self.selected.borrow_mut() = rows;
        }
        self.rebuild()?;
        Ok((published, self.selected.borrow().clone()))
    }

    /// Row `row`'s centre.
    fn centre(&self, row: usize) -> Result<mouse::Cursor, Box<dyn std::error::Error>> {
        let row = nodes(&self.window).1.get(row).ok_or("no row")?.bounds();
        Ok(at(row.center()))
    }

    /// The list, its rows keyed by `keys` where given, the rows `selected`
    /// holds selected, a change's rows handed to `staged`.
    fn list(
        r: &ResolvedTheme,
        (count, keys): (usize, Option<&[u64]>),
        disabled: &[usize],
        selected: &Chosen,
        staged: &Staged,
    ) -> Result<El<'static>, Box<dyn std::error::Error>> {
        let push = Rc::clone(staged);
        let rows: Vec<ListRow<'static, (), iced::Renderer>> = (0..count)
            .map(|i| {
                let row = ListRow::new(label("Row")).enabled(!disabled.contains(&i));
                match keys.and_then(|keys| keys.get(i)) {
                    Some(key) => row.key(*key),
                    None => row,
                }
            })
            .collect();
        let held = selected.borrow().clone();
        Ok(List::new(r, rows, None, |_| ())?
            .selection(held, move |rows| *push.borrow_mut() = Some(rows))
            .height(Length::Fill)
            .id(widget::Id::new(ID))
            .into())
    }

    /// `event` sent with the pointer at `cursor`, the rows of a change the
    /// list published then held and the list rebuilt: the rows selected.
    fn send(
        &mut self,
        event: Event,
        cursor: mouse::Cursor,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let (_, published) = send_told(&mut self.window, event, cursor);
        let staged = self.staged.borrow_mut().take();
        if let Some(rows) = staged.filter(|_| published > 0) {
            *self.selected.borrow_mut() = rows;
        }
        self.rebuild()?;
        Ok(self.selected.borrow().clone())
    }

    /// The press of `named` with `modifiers`: the rows selected.
    fn key(
        &mut self,
        named: key::Named,
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let event = crate::widgets::drop_down::tests::held_key(
            keyboard::Key::Named(named),
            None,
            false,
            modifiers,
        );
        self.send(event, mouse::Cursor::Unavailable)
    }

    /// Ctrl+A: the rows selected.
    fn control_a(&mut self) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let event = crate::widgets::drop_down::tests::held_key(
            keyboard::Key::Character("a".into()),
            Some("a"),
            false,
            keyboard::Modifiers::CTRL,
        );
        self.send(event, mouse::Cursor::Unavailable)
    }

    /// A press and a release of `button` on row `row` with `modifiers`
    /// held, then let go: the rows selected.
    fn click(
        &mut self,
        row: usize,
        button: mouse::Button,
        modifiers: keyboard::Modifiers,
    ) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let centre = nodes(&self.window)
            .1
            .get(row)
            .ok_or("no row")?
            .bounds()
            .center();
        let cursor = at(centre);
        let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
        let _ = self.send(held(modifiers), cursor)?;
        let _ = self.send(Event::Mouse(mouse::Event::ButtonPressed(button)), cursor)?;
        let _ = self.send(Event::Mouse(mouse::Event::ButtonReleased(button)), cursor)?;
        self.send(held(keyboard::Modifiers::empty()), cursor)
    }
}

/// The pointer moved off the window.
fn moved_off() -> (Event, mouse::Cursor) {
    let moved = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(-10.0, -10.0),
    });
    (moved, mouse::Cursor::Unavailable)
}

const NONE: keyboard::Modifiers = keyboard::Modifiers::empty();
const SHIFT: keyboard::Modifiers = keyboard::Modifiers::SHIFT;
const CTRL: keyboard::Modifiers = keyboard::Modifiers::CTRL;

/// kde-more.md K1173 (probe Q63): in a list selecting several
/// rows, from a click on row 5 Shift+Down and Shift+Up extend and shrink
/// the selection from that row: 5-6, 5-7, 5-6, 5, 4-5, 3-5; Shift+End then
/// selects from row 5 to the last, Shift+Home from the first to row 5.
#[test]
fn shift_with_a_key_extends_from_the_anchor() -> TestResult {
    use key::Named::{ArrowDown, ArrowUp, End, Home};
    let left = mouse::Button::Left;
    let mut many = Many::new(kde(), 12, &[], &[])?;
    assert_eq!(many.click(5, left, NONE)?, vec![5]);
    for (named, want) in [
        (ArrowDown, vec![5, 6]),
        (ArrowDown, vec![5, 6, 7]),
        (ArrowUp, vec![5, 6]),
        (ArrowUp, vec![5]),
        (ArrowUp, vec![4, 5]),
        (ArrowUp, vec![3, 4, 5]),
    ] {
        assert_eq!(many.key(named, SHIFT)?, want, "{named:?}");
    }
    assert_eq!(many.key(End, SHIFT)?, (5..12).collect::<Vec<_>>(), "End");
    assert_eq!(many.key(Home, SHIFT)?, (0..=5).collect::<Vec<_>>(), "Home");
    Ok(())
}

/// K1173: a Shift+click on row 9 after a click on row 5 selects 5-9;
/// Shift+Up then 5-8, Shift+Home 0-5.
#[test]
fn a_shift_press_selects_the_range_from_the_anchor() -> TestResult {
    let left = mouse::Button::Left;
    let mut many = Many::new(kde(), 12, &[], &[])?;
    many.click(5, left, NONE)?;
    assert_eq!(many.click(9, left, SHIFT)?, (5..=9).collect::<Vec<_>>());
    let up = many.key(key::Named::ArrowUp, SHIFT)?;
    assert_eq!(up, (5..=8).collect::<Vec<_>>());
    let home = many.key(key::Named::Home, SHIFT)?;
    assert_eq!(home, (0..=5).collect::<Vec<_>>());
    Ok(())
}

/// K1173, K281: a Ctrl+click adds its row (rows 5 and 8 selected), and
/// Shift then keeps row 5 beside the range from 8: Shift+Down 5, 8-9;
/// Shift+Up 5, 8; 5, 7-8; 5-8; a Ctrl+click on a selected row deselects it
/// alone; a plain click selects its row alone.
#[test]
fn a_control_press_turns_its_row_over_and_keeps_it_beside_a_range() -> TestResult {
    use key::Named::{ArrowDown, ArrowUp};
    let left = mouse::Button::Left;
    let mut many = Many::new(kde(), 12, &[], &[])?;
    many.click(5, left, NONE)?;
    assert_eq!(many.click(8, left, CTRL)?, vec![5, 8]);
    for (named, want) in [
        (ArrowDown, vec![5, 8, 9]),
        (ArrowUp, vec![5, 8]),
        (ArrowUp, vec![5, 7, 8]),
        (ArrowUp, vec![5, 6, 7, 8]),
    ] {
        assert_eq!(many.key(named, SHIFT)?, want, "{named:?}");
    }
    assert_eq!(many.click(6, left, CTRL)?, vec![5, 7, 8], "6 turned off");
    assert_eq!(many.click(3, left, NONE)?, vec![3], "a plain click");
    Ok(())
}

/// K1173, K281: rows 5-6 selected, Ctrl+Down twice moves the current row
/// to 8, the selection kept; Shift+Down then selects 8-9 alone; Ctrl+Space
/// deselects 9; Shift+Up selects 8-9, the anchor at 9; Ctrl+Shift+End and
/// Ctrl+Shift+Home move without extending; a plain Down selects its row
/// alone.
#[test]
fn control_with_a_key_moves_the_current_row_alone() -> TestResult {
    use key::Named::{ArrowDown, ArrowUp, End, Home, Space};
    let left = mouse::Button::Left;
    let mut many = Many::new(kde(), 12, &[], &[])?;
    many.click(5, left, NONE)?;
    assert_eq!(many.key(ArrowDown, SHIFT)?, vec![5, 6]);
    assert_eq!(many.key(ArrowDown, CTRL)?, vec![5, 6], "Ctrl+Down");
    assert_eq!(many.key(ArrowDown, CTRL)?, vec![5, 6], "Ctrl+Down again");
    assert_eq!(
        many.key(ArrowDown, SHIFT)?,
        vec![8, 9],
        "from the current row"
    );
    assert_eq!(many.key(Space, CTRL)?, vec![8], "Ctrl+Space");
    assert_eq!(many.key(ArrowUp, SHIFT)?, vec![8, 9], "from 9");
    let both = CTRL | SHIFT;
    assert_eq!(many.key(End, both)?, vec![8, 9], "Ctrl+Shift+End");
    assert_eq!(many.key(Home, both)?, vec![8, 9], "Ctrl+Shift+Home");
    assert_eq!(many.key(ArrowDown, NONE)?, vec![1], "a plain Down");
    Ok(())
}

/// K1173: Ctrl+A selects every row, and a plain Down then selects the next
/// row alone; after Ctrl+A Shift+Down selects the anchor's range alone
/// (6-7).
#[test]
fn control_a_selects_every_row() -> TestResult {
    let left = mouse::Button::Left;
    let every: Vec<usize> = (0..12).collect();
    let mut many = Many::new(kde(), 12, &[], &[])?;
    many.click(6, left, NONE)?;
    assert_eq!(many.control_a()?, every);
    assert_eq!(many.key(key::Named::ArrowDown, NONE)?, vec![7], "Down");
    let mut many = Many::new(kde(), 12, &[], &[])?;
    many.click(6, left, NONE)?;
    assert_eq!(many.control_a()?, every);
    let down = many.key(key::Named::ArrowDown, SHIFT)?;
    assert_eq!(down, vec![6, 7], "Shift+Down");
    Ok(())
}

/// K281 (row 5 disabled): Shift+Down from row 4 selects 4 and 6, then 4, 6
/// and 7; Ctrl+Down from 4 makes 6 current, the selection 4; Ctrl+Space
/// then selects 4 and 6, and Space keeps them; Down selects 7 alone;
/// Ctrl+A leaves row 5 out.
#[test]
fn a_disabled_row_is_never_selected() -> TestResult {
    use key::Named::{ArrowDown, Space};
    let left = mouse::Button::Left;
    let mut many = Many::new(kde(), 12, &[5], &[])?;
    many.click(4, left, NONE)?;
    assert_eq!(many.key(ArrowDown, SHIFT)?, vec![4, 6]);
    assert_eq!(many.key(ArrowDown, SHIFT)?, vec![4, 6, 7]);
    let mut many = Many::new(kde(), 12, &[5], &[])?;
    many.click(4, left, NONE)?;
    assert_eq!(many.key(ArrowDown, CTRL)?, vec![4], "Ctrl+Down");
    assert_eq!(many.key(Space, CTRL)?, vec![4, 6], "Ctrl+Space");
    assert_eq!(many.key(Space, NONE)?, vec![4, 6], "Space");
    assert_eq!(many.key(ArrowDown, NONE)?, vec![7], "Down");
    let all = many.control_a()?;
    assert_eq!(all, [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11], "Ctrl+A");
    Ok(())
}

/// K1224: a right press on a selected row keeps the selection; on
/// an unselected one it selects that row alone. K1267: the row it
/// pressed is the anchor, a Shift+click on row 1 then selecting rows 1-3
/// alone. K1263: with Shift or Control held it moves the current row
/// alone, the selection as it was, on an unselected, a selected and the
/// current row: Space then adds that row. K1261: the middle button
/// presses as a plain left one.
#[test]
fn a_right_press_keeps_a_selection_it_lands_in() -> TestResult {
    let (left, right) = (mouse::Button::Left, mouse::Button::Right);
    let rows_3_and_5 = || -> Result<Many, Box<dyn std::error::Error>> {
        let mut many = Many::new(kde(), 12, &[], &[])?;
        many.click(3, left, NONE)?;
        assert_eq!(many.click(5, left, CTRL)?, vec![3, 5]);
        Ok(many)
    };
    let mut many = rows_3_and_5()?;
    assert_eq!(many.click(3, right, NONE)?, vec![3, 5], "on a selected row");
    assert_eq!(many.click(1, left, SHIFT)?, vec![1, 2, 3], "Shift+click 1");
    assert_eq!(many.click(6, right, NONE)?, vec![6], "on another");
    for modifiers in [SHIFT, CTRL] {
        for row in [8, 3, 5] {
            let mut many = rows_3_and_5()?;
            let kept = many.click(row, right, modifiers)?;
            assert_eq!(kept, vec![3, 5], "{modifiers:?} on {row}");
            let mut added = vec![3, 5, row];
            added.sort_unstable();
            added.dedup();
            let space = many.key(key::Named::Space, NONE)?;
            assert_eq!(space, added, "{modifiers:?} on {row}: Space");
        }
    }
    let mut many = rows_3_and_5()?;
    assert_eq!(
        many.click(8, mouse::Button::Middle, NONE)?,
        vec![8],
        "middle"
    );
    Ok(())
}

/// K446, K474, K1261: rows 3 and 5 selected, a plain press of
/// the left or the middle button on selected row 3 sends nothing; its
/// release there selects row 3 alone. Released on row 7 instead it
/// changes nothing (not measured).
#[test]
fn a_plain_press_on_a_selected_row_selects_it_alone_at_its_release() -> TestResult {
    for button in [mouse::Button::Left, mouse::Button::Middle] {
        let rows_3_and_5 = || -> Result<Many, Box<dyn std::error::Error>> {
            let mut many = Many::new(kde(), 12, &[], &[])?;
            many.click(3, mouse::Button::Left, NONE)?;
            assert_eq!(many.click(5, mouse::Button::Left, CTRL)?, vec![3, 5]);
            Ok(many)
        };
        let mut many = rows_3_and_5()?;
        let centre = |many: &Many, row: usize| {
            (nodes(&many.window).1.get(row))
                .map(|node| at(node.bounds().center()))
                .ok_or("no row")
        };
        let on_3 = centre(&many, 3)?;
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        let (_, told) = send_told(&mut many.window, pressed.clone(), on_3);
        assert_eq!(told, 0, "{button:?}: the press sends nothing");
        many.rebuild()?;
        assert_eq!(many.send(released.clone(), on_3)?, vec![3], "{button:?}");
        let mut many = rows_3_and_5()?;
        let on_7 = centre(&many, 7)?;
        let _ = many.send(pressed, on_3)?;
        let elsewhere = many.send(released, on_7)?;
        assert_eq!(elsewhere, vec![3, 5], "{button:?}: released on row 7");
    }
    Ok(())
}

/// K1262 in a list of keyed rows: rows 2, 8 and 5 selected in that
/// order, 5 current, row 5 removed by an application that keeps the row
/// numbers it held: the list sends one message, rows 2 and 7, and Down
/// then selects row 5 alone, row 4 having been made current.
#[test]
fn a_removed_current_row_hands_over_the_rows_then_selected() -> TestResult {
    let left = mouse::Button::Left;
    let mut many = Many::new(kde(), 12, &[], &[])?.keyed()?;
    many.click(2, left, NONE)?;
    many.click(8, left, CTRL)?;
    assert_eq!(many.click(5, left, CTRL)?, vec![2, 5, 8]);
    assert_eq!(many.remove_unfollowed(5)?, (1, vec![2, 7]), "row 5 removed");
    assert_eq!(many.key(key::Named::ArrowDown, NONE)?, vec![5], "Down");
    Ok(())
}

/// A lost finger, a cancelled touch, is no release (not measured): rows 3
/// and 5 selected, a finger pressed on selected row 3 sends nothing, and
/// lost there leaves rows 3 and 5 selected; lifted there, as a left
/// button's release, it selects row 3 alone (K446, K474).
#[test]
fn a_lost_finger_selects_nothing() -> TestResult {
    use iced_core::touch;
    let left = mouse::Button::Left;
    let id = touch::Finger(0);
    for (lost, want) in [(true, vec![3, 5]), (false, vec![3])] {
        let mut many = Many::new(kde(), 12, &[], &[])?;
        many.click(3, left, NONE)?;
        assert_eq!(many.click(5, left, CTRL)?, vec![3, 5]);
        let position = nodes(&many.window)
            .1
            .get(3)
            .ok_or("no row")?
            .bounds()
            .center();
        let touched = Event::Touch(touch::Event::FingerPressed { id, position });
        assert_eq!(
            many.send(touched, at(position))?,
            vec![3, 5],
            "lost {lost}: the press"
        );
        let ended = if lost {
            touch::Event::FingerLost { id, position }
        } else {
            touch::Event::FingerLifted { id, position }
        };
        assert_eq!(
            many.send(Event::Touch(ended), at(position))?,
            want,
            "lost {lost}"
        );
    }
    Ok(())
}

/// K1262 against the application's own selection: rows 2, 5 and 8
/// selected in a list of keyed rows, 5 current, row 5 removed by an
/// application that in the same update clears its selection, selects row
/// 0, or follows its rows by their keys (rows 2 and 7): the list sends
/// nothing, then or at the next event, the application's rows standing.
#[test]
fn a_removal_leaves_the_applications_own_selection_standing() -> TestResult {
    let left = mouse::Button::Left;
    for held in [vec![], vec![0], vec![2, 7]] {
        let mut many = Many::new(kde(), 12, &[], &[])?.keyed()?;
        many.click(2, left, NONE)?;
        many.click(8, left, CTRL)?;
        assert_eq!(many.click(5, left, CTRL)?, vec![2, 5, 8]);
        let removed = many.remove_then(5, Some(held.clone()), moved_off())?;
        assert_eq!(removed, (0, held.clone()), "held {held:?}");
        let (moved, cursor) = moved_off();
        let (_, told) = send_told(&mut many.window, moved, cursor);
        assert_eq!(told, 0, "held {held:?}: the next event");
    }
    Ok(())
}

/// K1262 with a press as the first event after the removal: rows 2, 5
/// and 8 selected in a list of keyed rows, 5 current, row 5 removed by an
/// application that keeps the row numbers it held; a Ctrl+press on row 0
/// then turns row 0 over among the rows the removal hands over, 2 and 7,
/// in one message, rows 0, 2 and 7; a plain press on row 8, selected
/// before the removal and not after it, selects it alone in one message
/// (row 5, pressed just before, would make it a double click); a plain
/// press on row 7, selected after the removal and not before it, sends
/// rows 2 and 7 in one message, and its release there selects row 7 alone
/// (K446, K474).
#[test]
fn a_press_after_a_removal_acts_on_the_rows_it_hands_over() -> TestResult {
    let left = mouse::Button::Left;
    let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let released = Event::Mouse(mouse::Event::ButtonReleased(left));
    let rows_2_5_8 = || -> Result<Many, Box<dyn std::error::Error>> {
        let mut many = Many::new(kde(), 12, &[], &[])?.keyed()?;
        many.click(2, left, NONE)?;
        many.click(8, left, CTRL)?;
        assert_eq!(many.click(5, left, CTRL)?, vec![2, 5, 8]);
        Ok(many)
    };
    let mut many = rows_2_5_8()?;
    let on_0 = many.centre(0)?;
    let _ = many.send(held(CTRL), on_0)?;
    let pressed = many.remove_then(5, None, (press(), on_0))?;
    assert_eq!(pressed, (1, vec![0, 2, 7]), "Ctrl+press on row 0");
    let _ = many.send(released.clone(), on_0)?;
    assert_eq!(many.send(held(NONE), on_0)?, vec![0, 2, 7], "released");
    let mut many = rows_2_5_8()?;
    let on_8 = many.centre(8)?;
    let pressed = many.remove_then(5, None, (press(), on_8))?;
    assert_eq!(pressed, (1, vec![8]), "press on row 8");
    assert_eq!(many.send(released.clone(), on_8)?, vec![8], "released");
    let mut many = rows_2_5_8()?;
    let on_7 = many.centre(7)?;
    let pressed = many.remove_then(5, None, (press(), on_7))?;
    assert_eq!(pressed, (1, vec![2, 7]), "press on row 7");
    assert_eq!(many.send(released, on_7)?, vec![7], "released on row 7");
    Ok(())
}

/// K1260: Space on an unselected current row adds it, a second Space
/// keeps it, and Ctrl+Space turns it over: row 3 clicked, Ctrl+Down to
/// row 4, Space selects rows 3 and 4, Space again keeps them, Ctrl+Space
/// leaves row 3, and again adds row 4.
#[test]
fn space_adds_the_current_row_and_control_space_turns_it_over() -> TestResult {
    use key::Named::{ArrowDown, Space};
    let mut many = Many::new(kde(), 12, &[], &[])?;
    many.click(3, mouse::Button::Left, NONE)?;
    assert_eq!(many.key(ArrowDown, CTRL)?, vec![3], "Ctrl+Down");
    assert_eq!(many.key(Space, NONE)?, vec![3, 4], "Space");
    assert_eq!(many.key(Space, NONE)?, vec![3, 4], "Space again");
    assert_eq!(many.key(Space, CTRL)?, vec![3], "Ctrl+Space");
    assert_eq!(many.key(Space, CTRL)?, vec![3, 4], "Ctrl+Space again");
    Ok(())
}

/// K1266: with no row current a Shift+click selects from the row at the
/// view's top: scrolled 200 px down a list of 40 rows, a Shift+click on
/// the row at the view's middle selects from the first row the view shows,
/// not from row 0.
#[test]
fn a_range_with_none_current_runs_from_the_row_at_the_views_top() -> TestResult {
    let mut many = Many::new(kde(), 40, &[], &[])?;
    let y = MANY.height / 2.0;
    let middle = at(Point::new(MANY.width / 2.0, y));
    let _ = many.send(wheel_by(-200.0), middle)?;
    let scrolled = scrolled_y(&many.window)?;
    assert!(scrolled > 0.0, "scrolled");
    let list = Layout::new(&many.window.node);
    let view = (list.children().next())
        .and_then(|area| area.children().next())
        .ok_or("no view")?
        .bounds();
    let rows: Vec<Rectangle> = (nodes(&many.window).1.iter())
        .map(|row| row.bounds())
        .collect();
    let top = (rows.iter())
        .position(|row| row.y + row.height - scrolled > view.y)
        .ok_or("no row at the top")?;
    assert!(top > 0, "the top row {top}");
    let pressed = (rows.iter())
        .position(|row| (row.y - scrolled..row.y + row.height - scrolled).contains(&y))
        .ok_or("no row pressed")?;
    let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let _ = many.send(held(SHIFT), middle)?;
    let _ = many.send(press(), middle)?;
    let left = mouse::Button::Left;
    let _ = many.send(Event::Mouse(mouse::Event::ButtonReleased(left)), middle)?;
    let range = many.send(held(NONE), middle)?;
    assert_eq!(range, (top..=pressed).collect::<Vec<_>>());
    Ok(())
}

/// Where the theme states no `list.interaction` Shift and Control count for
/// nothing: a press selects its row alone.
#[test]
fn without_the_item_views_rule_a_press_selects_its_row_alone() -> TestResult {
    let left = mouse::Button::Left;
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.list.interaction = None;
    let mut many = Many::new(r, 12, &[], &[])?;
    assert_eq!(many.click(2, left, NONE)?, vec![2]);
    assert_eq!(many.click(4, left, SHIFT)?, vec![4], "Shift");
    assert_eq!(many.click(6, left, CTRL)?, vec![6], "Control");
    Ok(())
}

/// K1172: several selected rows are each drawn as a lone selected row: in
/// the list without the focus rows 1, 2 and 4 take
/// `list.highlight(SELECTED|UNFOCUSED_VIEW)`'s fill and row 3 not, and row
/// 2's edges, by row 1 selected and not, are as with row 2 selected alone:
/// two adjacent selected rows are not joined.
#[test]
fn several_selected_rows_are_each_drawn_as_a_lone_one() -> TestResult {
    let r = kde();
    let away = mouse::Cursor::Unavailable;
    let unfocused = fill(
        &r.list
            .highlight(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
    )?;
    let mut many = Many::new(r.clone(), 6, &[], &[1, 2, 4])?;
    let rows: Vec<Rectangle> = nodes(&many.window)
        .1
        .iter()
        .map(|row| row.bounds())
        .collect();
    let shot = shot_at(&mut many.window, away);
    for (i, selected) in [(1, true), (2, true), (3, false), (4, true)] {
        let row = rows.get(i).ok_or("no row")?;
        let got = px(&many.window, &shot, row.center_x(), row.center_y());
        assert_eq!(near(got, unfocused, 2.0), selected, "row {i}");
    }
    let mut lone = Many::new(r, 6, &[], &[2])?;
    let alone = shot_at(&mut lone.window, away);
    let row = rows.get(2).ok_or("no row")?;
    for y in [
        row.y,
        row.y + 1.0,
        row.y + row.height - 2.0,
        row.y + row.height - 1.0,
    ] {
        for x in [row.x + 1.0, row.x + 4.0, row.center_x()] {
            assert_eq!(
                px(&many.window, &shot, x, y),
                px(&lone.window, &alone, x, y),
                "({x}, {y})"
            );
        }
    }
    Ok(())
}
