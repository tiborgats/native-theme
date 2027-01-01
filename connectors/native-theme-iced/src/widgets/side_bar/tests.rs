use std::cell::RefCell;
use std::rc::Rc;

use iced_core::keyboard::key;
use iced_core::layout::Layout;
use iced_core::text::LineHeight;
use iced_core::{Color, Event, Pixels, Point, Rectangle, Size, keyboard, mouse, renderer};
use native_theme::{Preset, Stroke, ThemeContext};

use super::*;
use crate::widgets::Icon;
use crate::widgets::drop_down::tests::{key_event, near, over, send, send_told};
use crate::widgets::list::tests::{
    assert_dimmed_once, clicked_in_turn, dimming, press_at, release_at, unstated_disabled, wait_of,
    window_under,
};
use crate::widgets::scroll::scroll_look;
use crate::widgets::text_field::tests::{El, Swatch, TestResult, Window, kde};

const SIZE: Size = Size::new(400.0, 200.0);
const ID: &str = "side";
const LABELS: [&str; 3] = ["General", "Appearance", "Advanced"];

type Chosen = Rc<RefCell<Vec<usize>>>;

/// A label of 14 px on a line of 18, as a 10 pt Noto Sans line is.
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

/// The side bar of `r` of `rows` at the window's top-left corner, the one
/// at `selected` chosen, each choice pushed to the list returned.
fn bar_of(
    r: &ResolvedTheme,
    rows: Vec<ListRow<'static, (), iced::Renderer>>,
    selected: usize,
    width: Option<Length>,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let mut bar = SideBar::new(r, rows, selected, move |i| {
        push.borrow_mut().push(i);
    })?
    .id(widget::Id::new(ID));
    if let Some(width) = width {
        bar = bar.width(width);
    }
    Ok((Window::new(bar.into(), SIZE)?, chosen))
}

/// [`bar_of`] of [`LABELS`] with no icons.
fn three(
    r: &ResolvedTheme,
    selected: usize,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    bar_of(
        r,
        LABELS.iter().map(|t| ListRow::new(label(t))).collect(),
        selected,
        None,
    )
}

/// Under every preset, light and dark, every row's label of a side bar keeps
/// its own clip on wgpu, as a list's rows do
/// (`no_row_of_a_list_is_cut_by_anothers_layer`).
#[test]
fn no_row_of_a_side_bar_is_cut_by_anothers_layer() -> TestResult {
    let mut faults = Vec::new();
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for (selected, scale) in [(0, 1.0), (1, 1.25), (2, 0.75)] {
                let (mut window, _) = three(&r, selected)?;
                let moved = window.moved_clips(scale)?;
                if !moved.is_empty() {
                    faults.push(format!(
                        "{preset:?} {:?}, {selected} selected at {scale}: {moved:?}",
                        r.context.scheme
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    Ok(())
}

/// The side bar's box and each node of its rows and headers.
fn nodes<'w>(window: &'w Window<'_>) -> (Rectangle, Vec<Layout<'w>>) {
    let bar = Layout::new(&window.node);
    (
        bar.bounds(),
        content(bar)
            .map(|rows| rows.children().collect())
            .unwrap_or_default(),
    )
}

/// The pixel at logical `(x, y)` of a scale 1 shot.
fn px(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> Option<[u8; 3]> {
    window.pixel(shot, 1.0, x as u32, y as u32)
}

fn at(point: Point) -> mouse::Cursor {
    mouse::Cursor::Available(point)
}

/// The window drawn at scale 1 over white with the pointer at `cursor`.
fn shot_at(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    use iced::advanced::renderer::Headless as _;
    use iced_core::Renderer as _;
    let viewport = Rectangle::with_size(window.size);
    window.renderer.reset(viewport);
    window.element.as_widget().draw(
        &window.tree,
        &mut window.renderer,
        &Theme::Light,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(&window.node),
        cursor,
        &viewport,
    );
    let physical = Size::new(window.size.width as u32, window.size.height as u32);
    window.renderer.screenshot(physical, 1.0, Color::WHITE)
}

/// A part's colour on the side `pick` takes of its per-side stroke.
fn side_color(
    part: &native_theme::PartStyle,
    pick: impl Fn(&native_theme::StrokeSide) -> bool,
) -> Option<Color> {
    match &part.stroke {
        Stroke::Complex(sides) => [&sides.top, &sides.right, &sides.bottom, &sides.left]
            .into_iter()
            .find(|side| pick(side))
            .and_then(|side| match side.paint {
                native_theme::Paint::Solid(color) => Some(crate::to_color(color)),
                _ => None,
            }),
        _ => None,
    }
}

/// kde-breeze's side bar draws one line, 1 px, on the edge towards the
/// content, the right one, the left one from right to left, in the frame's
/// colour, the same with the focus (K167).
#[test]
fn the_side_bar_draws_one_line_on_its_content_edge() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let line = side_color(&r.sidebar.container(WidgetState::NONE), |side| {
            side.width > 0.0
        })
        .ok_or("no line")?;
        let (mut window, _) = three(&r, 0)?;
        let (bar, _) = nodes(&window);
        let (edge, other) = match direction {
            Direction::Rtl => (bar.x, bar.x + bar.width - 1.0),
            _ => (bar.x + bar.width - 1.0, bar.x),
        };
        let y = bar.y + bar.height - 5.0;
        for focused in [false, true] {
            if focused {
                window.focus(ID);
            }
            let shot = window.shot(1.0);
            assert!(
                near(px(&window, &shot, edge, y), line, 2.0),
                "{direction:?}, focused {focused}: the line"
            );
            assert!(
                !near(px(&window, &shot, other, y), line, 2.0),
                "{direction:?}, focused {focused}: one line"
            );
            assert!(
                !near(px(&window, &shot, bar.center_x(), bar.y), line, 2.0),
                "{direction:?}, focused {focused}: none on the top"
            );
        }
    }
    Ok(())
}

/// Under every preset, light and dark, in both reading directions, at rest,
/// focused, hovered and disabled, a line stated for every side alike, the
/// preset's own or a patch's, is drawn on the edge towards the content
/// alone, and one stated by sides as stated; the rows keep the room of the
/// line as stated on every side.
#[test]
fn a_line_stated_for_every_side_alike_is_drawn_on_the_contents_edge() -> TestResult {
    let black = native_theme::Color::BLACK;
    let wide = |width| StrokeSide {
        width,
        paint: Paint::Solid(black),
    };
    let align = native_theme::StrokeAlign::default();
    let by_sides = Stroke::sides(wide(1.0), wide(2.0), wide(3.0), wide(4.0), align);
    let mut uniform = 0;
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let own = native_theme::Theme::preset(*preset)
                    .resolve(&context.clone().with_direction(direction));
                let patched = |stroke: Stroke| {
                    let mut r = own.clone();
                    let panel = native_theme::PartPatch::new().stroke(stroke);
                    r.apply_patch(
                        &native_theme::ThemePatch::new()
                            .sidebar(native_theme::SidebarRule::new().container(panel)),
                    );
                    r
                };
                for (named, r) in [
                    ("its own", own.clone()),
                    ("a uniform", patched(Stroke::uniform(2.0, black))),
                    ("a sided", patched(by_sides.clone())),
                ] {
                    let what = format!("{preset:?} {:?} {direction:?}, {named}", r.context.scheme);
                    let rest = r.sidebar.container(WidgetState::NONE);
                    let stated = crate::paint::Look::of(&rest, "sidebar.container(NONE)", None)?
                        .line_sides();
                    let drawn = match (&rest.stroke, direction) {
                        (Stroke::Uniform { width, .. }, Direction::Rtl) => [0.0, 0.0, 0.0, *width],
                        (Stroke::Uniform { width, .. }, _) => [0.0, *width, 0.0, 0.0],
                        _ => stated,
                    };
                    if drawn != stated && named == "its own" {
                        uniform += 1;
                    }
                    let mut inset = stated;
                    for (side, pad) in inset.iter_mut().zip(crate::padding_of(&rest)) {
                        *side += pad.unwrap_or_default();
                    }
                    for enabled in [true, false] {
                        let look = side_bar_look(&r, enabled)?.view;
                        for state in &look.frame.looks {
                            assert_eq!(state.line_sides(), drawn, "{what}, enabled {enabled}");
                        }
                        assert_eq!(
                            look.inset, inset,
                            "{what}, enabled {enabled}: the rows' room"
                        );
                    }
                    let (window, _) = three(&r, 0)?;
                    let (bar, rows) = nodes(&window);
                    let first = rows.first().ok_or("no row")?.bounds();
                    // Off a line narrower than a pixel by a whole one.
                    let [top, right, _, left] = crate::widgets::row::off_the_line(inset, drawn);
                    assert!(
                        (first.y - bar.y - top).abs() < 0.01
                            && (first.x - bar.x - left).abs() < 0.01
                            && (bar.x + bar.width - first.x - first.width - right).abs() < 0.01,
                        "{what}: the first row at {first:?} in {bar:?}, inset {inset:?}"
                    );
                }
            }
        }
    }
    assert!(uniform > 0, "no preset states a line for every side alike");
    Ok(())
}

/// adwaita's side bar, whose line the theme states for every side alike,
/// paints it on the edge towards the content, the right one, the left one
/// from right to left, and its own fill on the other three.
#[test]
fn a_line_stated_for_every_side_alike_is_painted_on_one_edge() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::Adwaita)
            .resolve(&ThemeContext::light().with_direction(direction));
        let (mut window, _) = three(&r, 0)?;
        let (bar, _) = nodes(&window);
        let shot = window.shot(1.0);
        let (right, bottom) = (bar.x + bar.width - 1.0, bar.y + bar.height - 1.0);
        let (edge, other) = match direction {
            Direction::Rtl => (bar.x, right),
            _ => (right, bar.x),
        };
        // Two pixels in from the bottom, under the rows and clear of the line.
        let fill = px(&window, &shot, bar.center_x(), bottom - 2.0);
        assert!(fill.is_some(), "{direction:?}: no fill");
        assert_ne!(
            px(&window, &shot, edge, bar.center_y()),
            fill,
            "{direction:?}: the line"
        );
        for (x, y, side) in [
            (other, bar.center_y(), "other side"),
            (bar.center_x(), bar.y, "top"),
            (bar.center_x(), bottom, "bottom"),
        ] {
            assert_eq!(px(&window, &shot, x, y), fill, "{direction:?}: the {side}");
        }
    }
    Ok(())
}

/// The side bar's frame and its rows' boxes are rounded by the corners the
/// theme states (backlog 3606, the receiver iced round 47 left untraced):
/// kde-breeze with `sidebar.container` grey, lined black on each side and 12
/// round, and `sidebar.item` 8 round, the middle row chosen. Over white,
/// the frame's corner pixel is white and its left edge black halfway down;
/// the chosen row's box, away from the frame's corners, holds its fill in
/// its middle and not at its corner pixel.
#[test]
fn the_side_bars_frame_and_rows_are_rounded_as_stated() -> TestResult {
    let grey = native_theme::Color::rgb(0.5, 0.5, 0.5);
    let line = || StrokeSide {
        width: 1.0,
        paint: Paint::Solid(native_theme::Color::BLACK),
    };
    let align = native_theme::StrokeAlign::default();
    let frame = native_theme::PartPatch::new()
        .fill(Paint::solid(grey))
        .stroke(Stroke::sides(line(), line(), line(), line(), align))
        .corners(native_theme::Corners::uniform(12.0));
    let item = native_theme::PartPatch::new().corners(native_theme::Corners::uniform(8.0));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(
            native_theme::ThemePatch::new()
                .sidebar(native_theme::SidebarRule::new().container(frame).item(item)),
        )
        .resolve(&ThemeContext::light());
    let (mut window, _) = three(&r, 1)?;
    let (bar, row) = {
        let (bar, rows) = nodes(&window);
        (bar, rows.get(1).ok_or("no row")?.bounds())
    };
    let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
    assert_eq!(
        px(&window, &shot, bar.x + 1.0, bar.y + 1.0),
        Some([255, 255, 255]),
        "the frame's corner"
    );
    assert_eq!(
        px(&window, &shot, bar.x, bar.center_y()),
        Some([0, 0, 0]),
        "the frame's edge"
    );
    let m = r.sidebar.item(WidgetState::NONE).margin;
    let item_box = Rectangle {
        x: row.x + m.left,
        y: row.y + m.top,
        width: row.width - m.left - m.right,
        height: row.height - m.top - m.bottom,
    };
    let middle = px(&window, &shot, item_box.x + 3.0, item_box.center_y());
    assert_ne!(middle, Some([128, 128, 128]), "the chosen row's fill");
    assert_ne!(
        px(&window, &shot, item_box.x + 1.0, item_box.y + 1.0),
        middle,
        "the chosen row's corner"
    );
    Ok(())
}

/// kde-breeze's side bar is 300 wide (K116), `width()` sets another, and
/// a theme that states none gives the widest row's width.
#[test]
fn the_side_bar_is_the_stated_width() -> TestResult {
    let mut r = kde();
    assert_eq!(r.sidebar.width, Some(SidebarWidth::Fixed(300.0)));
    let (window, _) = three(&r, 0)?;
    assert_eq!(nodes(&window).0.width, 300.0);
    let (window, _) = bar_of(
        &r,
        LABELS.iter().map(|t| ListRow::new(label(t))).collect(),
        0,
        Some(Length::Fixed(200.0)),
    )?;
    assert_eq!(nodes(&window).0.width, 200.0);
    r.sidebar.width = None;
    let (window, _) = three(&r, 0)?;
    let (bar, rows) = nodes(&window);
    let widest = rows
        .iter()
        .filter_map(|row| row.children().next())
        .map(|label| label.bounds().x + label.bounds().width)
        .fold(0.0, f32::max);
    assert!(bar.width < 300.0, "{}", bar.width);
    assert!(bar.width >= widest, "{} {widest}", bar.width);
    Ok(())
}

/// GNOME's side bar is a quarter of the window, no less than 180 and no
/// more than 280 wide (measured/gnome.md R10); macOS' 15 %, no less than
/// 140. Under a [`crate::window_scale`] it is that part of the window,
/// wherever it stands, else of its room; `width()` sets another. Without
/// the reader the bar is its widest row's width in every case.
#[test]
fn the_side_bar_is_a_part_of_the_window_wide() -> TestResult {
    let share = |of_window, min, max| native_theme::SidebarWidth::Fraction {
        of_window,
        min,
        max,
    };
    let bar =
        |r: &ResolvedTheme| SideBar::new(r, LABELS.map(|t| ListRow::new(label(t))), 0, |_| ());
    let gnome = share(0.25, 180.0, Some(280.0));
    let mac = share(0.15, 140.0, None);
    for (stated, window, want) in [
        (gnome, 600.0, 180.0),
        (gnome, 1000.0, 250.0),
        (gnome, 1280.0, 280.0),
        (mac, 800.0, 140.0),
        (mac, 2000.0, 300.0),
    ] {
        let mut r = kde();
        r.sidebar.width = Some(stated);
        let size = Size::new(window, 200.0);
        // Beside 100 of other content the window's width still holds.
        let row: El<'_> = iced_widget::row![
            iced_widget::Space::new().width(100.0),
            Element::from(bar(&r)?)
        ]
        .into();
        let scaled = Window::new(crate::window_scale(Some(1.0), row), size)?;
        let widths = |window: &Window<'_>| -> Vec<f32> {
            (Layout::new(&window.node).children())
                .map(|child| child.bounds().width)
                .collect()
        };
        assert_eq!(widths(&scaled), vec![100.0, want], "{stated:?} {window}");
        let bare = Window::new(bar(&r)?.into(), size)?;
        assert_eq!(nodes(&bare).0.width, want, "{stated:?} {window}, its room");
        let set = Window::new(bar(&r)?.width(200.0).into(), size)?;
        assert_eq!(nodes(&set).0.width, 200.0, "width()");
    }
    Ok(())
}

/// K167's row in kde-breeze's side bar, 300 wide: a row (0, 0, 299, 26)
/// with a 16 px icon and a 10 pt label, its fill (1, 1) to (297, 24), the
/// icon x 5..=20, y 5..=20, the text from x 28; a row with no icon 24
/// high, its text from x 6; rows touch.
#[test]
fn a_row_is_laid_as_breeze_lays_a_page_list_row() -> TestResult {
    let r = kde();
    let rows = vec![
        ListRow::new(label("General")).icon(Icon::in_text_color(square())),
        ListRow::new(label("Advanced")),
    ];
    let (mut window, _) = bar_of(&r, rows, 1, None)?;
    let (_, nodes) = nodes(&window);
    let (Some(first), Some(second)) = (nodes.first(), nodes.get(1)) else {
        return Err("no rows".into());
    };
    assert_eq!(
        first.bounds(),
        Rectangle::new(Point::ORIGIN, Size::new(299.0, 26.0))
    );
    let parts: Vec<Rectangle> = first.children().map(|n| n.bounds()).collect();
    let (Some(text), Some(icon)) = (parts.first(), parts.get(1)) else {
        return Err("no label or icon".into());
    };
    assert_eq!(
        *icon,
        Rectangle::new(Point::new(5.0, 5.0), Size::new(16.0, 16.0))
    );
    assert_eq!(text.x, 28.0);
    assert_eq!(second.bounds().y, 26.0, "rows touch");
    assert_eq!(second.bounds().height, 24.0);
    let text = second.children().next().ok_or("no label")?.bounds();
    assert_eq!(text.x, 6.0);
    let hovered = crate::fill_of(
        &r.sidebar
            .item(WidgetState::HOVER | WidgetState::UNFOCUSED_VIEW),
        "fill",
    )?
    .ok_or("no hover fill")?;
    let shot = shot_at(&mut window, at(Point::new(150.0, 13.0)));
    let inside = |x: f32, y: f32| px(&window, &shot, x, y);
    for (x, y) in [(1.0, 12.0), (297.0, 12.0), (150.0, 1.0), (150.0, 24.0)] {
        assert!(
            !near(inside(x, y), Color::WHITE, 2.0),
            "({x}, {y}) in the fill"
        );
    }
    for (x, y) in [(0.0, 12.0), (298.0, 12.0), (150.0, 0.0), (150.0, 25.0)] {
        assert_ne!(
            inside(x, y),
            inside(150.0, 12.0),
            "({x}, {y}) outside the fill"
        );
    }
    assert!(hovered.a > 0.0);
    Ok(())
}

/// A hovered row is filled and outlined (U21): its inside differs from a
/// resting row's, and its edge from its inside.
#[test]
fn a_hovered_row_is_filled_and_outlined() -> TestResult {
    let r = kde();
    let (mut window, _) = three(&r, 0)?;
    let (_, nodes) = nodes(&window);
    let row = nodes.get(1).ok_or("no row")?.bounds();
    let rest = window.shot(1.0);
    let on = shot_at(&mut window, at(Point::new(row.center_x(), row.center_y())));
    let middle = (row.x + 3.0, row.center_y());
    assert_ne!(
        px(&window, &rest, middle.0, middle.1),
        px(&window, &on, middle.0, middle.1),
        "filled"
    );
    let edge = (row.x + 1.0, row.center_y());
    assert_ne!(
        px(&window, &on, edge.0, edge.1),
        px(&window, &on, middle.0, middle.1),
        "outlined"
    );
    Ok(())
}

/// A selected row under the pointer takes `sidebar.item` selected and
/// hovered together, so the theme's rules decide (3622's side bar half):
/// in kde-breeze the selection's fill, made lighter as a list's selected
/// row under the pointer is (the list's L3), never the plain hover look.
#[test]
fn a_selected_row_under_the_pointer_follows_the_rules() -> TestResult {
    let r = kde();
    let (mut window, _) = three(&r, 1)?;
    let (_, nodes) = nodes(&window);
    let row = nodes.get(1).ok_or("no row")?.bounds();
    let on = shot_at(&mut window, at(Point::new(row.center_x(), row.center_y())));
    let panel =
        crate::fill_of(&r.sidebar.container(WidgetState::NONE), "fill")?.ok_or("no panel fill")?;
    let fill = |flags: WidgetState| -> Result<Color, Box<dyn std::error::Error>> {
        let top = crate::fill_of(&r.sidebar.item(flags | WidgetState::UNFOCUSED_VIEW), "fill")?
            .ok_or("no row fill")?;
        let mix = |a: f32, b: f32| a * top.a + b * (1.0 - top.a);
        Ok(Color::from_rgb(
            mix(top.r, panel.r),
            mix(top.g, panel.g),
            mix(top.b, panel.b),
        ))
    };
    let want = fill(WidgetState::SELECTED | WidgetState::HOVER)?;
    let plain = fill(WidgetState::HOVER)?;
    assert_ne!(want, plain);
    for (x, y) in [
        (row.x + 3.0, row.center_y()),
        (row.x + row.width - 3.0, row.center_y()),
    ] {
        let got = px(&window, &on, x, y);
        assert!(near(got, want, 2.0), "({x}, {y}): {got:?} not {want:?}");
    }
    Ok(())
}

/// A press chooses a row and gives the side bar the focus; then Up, Down,
/// Home and End choose, on repeats too, and stop at the ends.
#[test]
fn a_press_chooses_and_keys_move_the_selection() -> TestResult {
    let r = kde();
    let (mut window, chosen) = three(&r, 1)?;
    let (_, nodes) = nodes(&window);
    let first = nodes.first().ok_or("no row")?.bounds();
    let (_, published) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(first.center()),
    );
    assert_eq!(published, 1);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let key = |named| key_event(keyboard::Key::Named(named), None, true);
    for named in [
        key::Named::ArrowUp,
        key::Named::ArrowDown,
        key::Named::Home,
        key::Named::End,
    ] {
        assert!(
            send(&mut window, key(named), mouse::Cursor::Unavailable),
            "{named:?}"
        );
    }
    assert_eq!(*chosen.borrow(), vec![0, 0, 2, 0, 2]);
    let (mut window, chosen) = three(&r, 2)?;
    window.focus(ID);
    let _ = send(
        &mut window,
        key(key::Named::ArrowDown),
        mouse::Cursor::Unavailable,
    );
    assert!(chosen.borrow().is_empty(), "the end");
    Ok(())
}

/// A theme that states no page list model (`sidebar.interaction` unstated,
/// kde-breeze's other data kept) binds no key: a press still chooses a row
/// and gives the side bar the focus, and then Up, Down, Home and End choose
/// nothing and pass on; a press on a row shown in part shows it at once,
/// no wait stated; a right or a middle press chooses nothing, and a
/// Ctrl+click leaves the chosen row selected.
#[test]
fn a_side_bar_with_no_interaction_stated_is_press_only() -> TestResult {
    let mut r = kde();
    r.sidebar.interaction = None;
    assert_eq!(side_bar_look(&r, true)?.view.reveal_wait, None);
    let (mut window, chosen) = three(&r, 1)?;
    let (_, nodes) = nodes(&window);
    let first = nodes.first().ok_or("no row")?.bounds();
    let (_, published) = send_told(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(first.center()),
    );
    assert_eq!(published, 1);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    for named in [
        key::Named::ArrowUp,
        key::Named::ArrowDown,
        key::Named::Home,
        key::Named::End,
    ] {
        assert!(
            !send(&mut window, key(named), mouse::Cursor::Unavailable),
            "{named:?}"
        );
    }
    assert_eq!(*chosen.borrow(), vec![0]);
    // A right or a middle press chooses nothing, as iced's own widgets take
    // the left button and a finger alone (iced_widget 0.14.2
    // `src/button.rs`); a Ctrl+click on the chosen row leaves it selected.
    let (mut window, chosen) = three(&r, 1)?;
    let second = super::tests::nodes(&window)
        .1
        .get(2)
        .ok_or("no row")?
        .bounds();
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        window.a_while_later();
        let press = Event::Mouse(mouse::Event::ButtonPressed(button));
        assert_eq!(send_told(&mut window, press, at(second.center())).1, 0);
        let release = Event::Mouse(mouse::Event::ButtonReleased(button));
        let _ = send(&mut window, release, at(second.center()));
    }
    assert_eq!(click(&mut window, 1)?, 0, "a click on the chosen row");
    let selected = inside(&mut window, 1)?;
    let _ = send(&mut window, control(true), mouse::Cursor::Unavailable);
    assert_eq!(click(&mut window, 1)?, 0, "a Ctrl+click");
    assert_eq!(inside(&mut window, 1)?, selected, "still drawn selected");
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    Ok(())
}

/// A press of the right or the middle button on a row acts as a list's
/// and as KDE's page list's (kde-more.md K300; probe Q1, K467): it
/// chooses the row and gives the side bar the focus at the press, its
/// release changing nothing, and goes on to what is round the side bar;
/// under the rows and on the frame's column beside them, which are no item
/// (probe Q10, K538), a press of any of the three gives the focus and
/// changes nothing else: the chosen row stays chosen and current, so Down
/// chooses the next (K539).
#[test]
fn the_right_and_middle_buttons_press_as_a_lists() -> TestResult {
    let r = kde();
    for button in [mouse::Button::Right, mouse::Button::Middle] {
        let (mut window, chosen) = three(&r, 1)?;
        let (_, nodes) = nodes(&window);
        let first = nodes.first().ok_or("no row")?.bounds().center();
        let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
        let (captured, published) = send_told(&mut window, pressed, at(first));
        assert!(!captured, "{button:?}: kept");
        assert_eq!(published, 1, "{button:?}");
        let released = Event::Mouse(mouse::Event::ButtonReleased(button));
        assert!(!send(&mut window, released, at(first)), "{button:?}");
        assert_eq!(*chosen.borrow(), vec![0], "{button:?}");
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
    }
    let down = crate::widgets::drop_down::tests::held_key(
        keyboard::Key::Named(key::Named::ArrowDown),
        None,
        false,
        keyboard::Modifiers::default(),
    );
    for button in [
        mouse::Button::Left,
        mouse::Button::Right,
        mouse::Button::Middle,
    ] {
        for place in ["under the rows", "on the frame's column"] {
            let what = format!("{button:?}, {place}");
            let (mut window, chosen) = three(&r, 1)?;
            let (bar, nodes) = nodes(&window);
            let last = nodes.last().ok_or("no row")?.bounds();
            let first = nodes.first().ok_or("no row")?.bounds();
            let point = if place == "under the rows" {
                Point::new(last.center_x(), last.y + last.height + 10.0)
            } else {
                Point::new(bar.x + bar.width - 0.5, first.center_y())
            };
            assert!(bar.contains(point), "{what}: in the side bar");
            assert!(
                !nodes.iter().any(|row| row.bounds().contains(point)),
                "{what}: on no row"
            );
            let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
            let _ = send(&mut window, pressed, at(point));
            let released = Event::Mouse(mouse::Event::ButtonReleased(button));
            let _ = send(&mut window, released, at(point));
            assert!(chosen.borrow().is_empty(), "{what}");
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
            assert!(send(&mut window, down.clone(), mouse::Cursor::Unavailable));
            assert_eq!(*chosen.borrow(), vec![2], "{what}: Down from row 1");
        }
    }
    Ok(())
}

/// A press on a row the panel shows in part chooses it and scrolls
/// nothing; the double-click interval and 100 ms later the side bar
/// scrolls the least that shows it whole, as KDE's page list does (probe
/// Q1, K466: 477 to 529 ms after the press at 400, as a list's; probe
/// Q6, K503), and not a frame before; a second press on the same row, a
/// double click, ends that wait with nothing shown and sends nothing
/// (K465, K501).
#[test]
fn a_press_on_a_row_shown_in_part_shows_it_one_double_click_later() -> TestResult {
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let tick = iced_core::time::Duration::from_millis(1);
    let start = iced_core::time::Instant::now();
    let offset = |window: &Window<'_>| {
        (window.tree.children.first())
            .and_then(crate::widgets::scroll::offset_of)
            .map(|offset| offset.y)
    };
    for double in [false, true] {
        let (mut window, chosen) = twenty(&r)?;
        let _ = window.redraw_at(start);
        let (bar, nodes) = nodes(&window);
        let [_, _, bottom, _] = side_bar_look(&r, true)?.view.inset;
        let foot = bar.y + bar.height - bottom;
        let (i, row) = (nodes.iter().map(Layout::bounds).enumerate())
            .find(|(_, row)| row.y < foot && row.y + row.height > foot)
            .ok_or("no row shown in part")?;
        let needed = row.y + row.height - foot;
        let point = Point::new(row.center_x(), row.y + 1.0);
        let presses = if double { 2 } else { 1 };
        for _ in 0..presses {
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                at(point),
            );
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                at(point),
            );
        }
        assert_eq!(*chosen.borrow(), vec![i], "{double}");
        let rows: Vec<_> = (0..20).map(|_| ListRow::new(label("Row"))).collect();
        window.rebuild(
            SideBar::new(&r, rows, i, |_| ())?
                .id(widget::Id::new(ID))
                .into(),
        );
        let _ = window.redraw_at(start);
        assert_eq!(offset(&window), Some(0.0), "{double}: at the press");
        let _ = window.redraw_at(start + wait - tick);
        assert_eq!(offset(&window), Some(0.0), "{double}: just before the end");
        let _ = window.redraw_at(start + wait);
        let want = if double { 0.0 } else { needed };
        assert_eq!(offset(&window), Some(want), "{double}: at the end");
        let _ = window.redraw_at(start + wait + wait);
        assert_eq!(offset(&window), Some(want), "{double}: later");
    }
    Ok(())
}

/// Probe Q11 (amendment 7) on the side bar, KDE's page list, its row i
/// shown in part, presses 100 ms apart within 3 px of each other, the
/// application told of each choice before the next press, as a side bar's
/// current row is its chosen one: K549: left on row i - 1, left on row
/// i (a double-click press on another row: a plain press there), left on
/// row i again: a plain press, the row shown a wait after it and not
/// before; K552: right twice (middle twice) on row i: the second
/// chooses nothing and leaves the first press's wait running.
#[test]
fn presses_pair_as_qts_in_the_side_bar() -> TestResult {
    let r = kde();
    let ms = r.timings.double_click_ms.ok_or("no interval")?;
    let wait = wait_of(iced_core::time::Duration::from_millis(u64::from(ms)));
    let tick = iced_core::time::Duration::from_millis(1);
    let gap = iced_core::time::Duration::from_millis(100);
    let start = iced_core::time::Instant::now();
    let offset = |window: &Window<'_>| {
        (window.tree.children.first())
            .and_then(crate::widgets::scroll::offset_of)
            .map(|offset| offset.y)
    };
    let made = || -> Result<_, Box<dyn std::error::Error>> {
        let (mut window, chosen) = twenty(&r)?;
        let _ = window.redraw_at(start);
        Ok((window, chosen))
    };
    // The clicks, the side bar built again after each with the last row
    // chosen: the time of the last.
    let told = |window: &mut Window<'static>,
                chosen: &Chosen,
                clicks: &[(Point, mouse::Button)]|
     -> Result<iced_core::time::Instant, Box<dyn std::error::Error>> {
        let mut last = start;
        for click in clicks {
            let (when, _) = clicked_in_turn(window, (last, gap), &[*click]);
            last = when;
            // Row 0, [`twenty`]'s chosen row, while none was sent.
            let selected = chosen.borrow().last().copied().unwrap_or_default();
            let push = Rc::clone(chosen);
            let rows = (0..20).map(|_| ListRow::new(label("Row")));
            window.rebuild(
                SideBar::new(&r, rows, selected, move |i| push.borrow_mut().push(i))?
                    .id(widget::Id::new(ID))
                    .into(),
            );
            let _ = window.redraw_at(last);
        }
        Ok(last)
    };
    let (window, _) = made()?;
    let (bar, rows) = nodes(&window);
    let [_, _, bottom, _] = side_bar_look(&r, true)?.view.inset;
    let foot = bar.y + bar.height - bottom;
    let (i, row) = (rows.iter().map(Layout::bounds).enumerate())
        .find(|(_, row)| row.y < foot && row.y + row.height > foot)
        .ok_or("no row shown in part")?;
    let needed = row.y + row.height - foot;
    let (above, on) = (
        Point::new(row.center_x(), row.y - 2.0),
        Point::new(row.center_x(), row.y + 1.0),
    );
    let (left, right, middle) = (
        mouse::Button::Left,
        mouse::Button::Right,
        mouse::Button::Middle,
    );

    let (mut window, chosen) = made()?;
    let clicks = [(above, left), (on, left), (on, left)];
    let last = told(&mut window, &chosen, &clicks)?;
    assert_eq!(*chosen.borrow(), vec![i - 1, i], "K549");
    let _ = window.redraw_at(last + wait - tick);
    assert_eq!(offset(&window), Some(0.0), "K549: before the third's wait");
    let _ = window.redraw_at(last + wait);
    assert_eq!(offset(&window), Some(needed), "K549: the third's wait");

    for button in [right, middle] {
        let (mut window, chosen) = made()?;
        let first = start + gap;
        let clicks = [(on, button), (on, button)];
        let _ = told(&mut window, &chosen, &clicks)?;
        assert_eq!(*chosen.borrow(), vec![i], "K552, {button:?}");
        let _ = window.redraw_at(first + wait - tick);
        assert_eq!(offset(&window), Some(0.0), "K552, {button:?}: before");
        let _ = window.redraw_at(first + wait);
        assert_eq!(
            offset(&window),
            Some(needed),
            "K552, {button:?}: the first press's wait runs on"
        );
    }
    Ok(())
}

/// Probe Q14 (K562, K563) on KDE's page list, with the left, the
/// middle and the right button alike, presses about 100 ms apart: a press
/// on row 1, Down, a second press on row 1 within the double-click
/// interval: the second is a double click and changes nothing, row 2
/// stays chosen; Down from row 0, then two presses on row 3: the first
/// chooses row 3, the second changes nothing.
#[test]
fn a_key_between_two_presses_leaves_the_keys_row_chosen() -> TestResult {
    let r = kde();
    let gap = iced_core::time::Duration::from_millis(100);
    let start = iced_core::time::Instant::now();
    let down = key_event(keyboard::Key::Named(key::Named::ArrowDown), None, true);
    for button in [
        mouse::Button::Left,
        mouse::Button::Middle,
        mouse::Button::Right,
    ] {
        for (presses, want) in [([1, 1], vec![1, 2]), ([3, 3], vec![1, 3])] {
            let what = format!("{button:?}, {presses:?}");
            let (mut window, chosen) = twenty(&r)?;
            let _ = window.redraw_at(start);
            let (_, rows) = nodes(&window);
            let centre = |i: usize| -> Result<Point, String> {
                Ok(rows.get(i).ok_or(format!("no row {i}"))?.bounds().center())
            };
            let points = [centre(presses[0])?, centre(presses[1])?];
            let rebuilt = |window: &mut Window<'static>| -> TestResult {
                let selected = chosen.borrow().last().copied().unwrap_or_default();
                let push = Rc::clone(&chosen);
                let rows = (0..20).map(|_| ListRow::new(label("Row")));
                window.rebuild(
                    SideBar::new(&r, rows, selected, move |i| push.borrow_mut().push(i))?
                        .id(widget::Id::new(ID))
                        .into(),
                );
                Ok(())
            };
            let click = |window: &mut Window<'static>, point: Point| {
                let pressed = Event::Mouse(mouse::Event::ButtonPressed(button));
                let _ = send(window, pressed, at(point));
                let released = Event::Mouse(mouse::Event::ButtonReleased(button));
                let _ = send(window, released, at(point));
            };
            let mut when = start;
            if presses[0] == 1 {
                click(&mut window, points[0]);
                rebuilt(&mut window)?;
                when += gap;
                let _ = window.redraw_at(when);
            } else {
                window.focus(ID);
            }
            assert!(
                send(&mut window, down.clone(), mouse::Cursor::Unavailable),
                "{what}: Down"
            );
            rebuilt(&mut window)?;
            when += gap;
            let _ = window.redraw_at(when);
            if presses[0] == 3 {
                click(&mut window, points[0]);
                rebuilt(&mut window)?;
                when += gap;
                let _ = window.redraw_at(when);
            }
            click(&mut window, points[1]);
            rebuilt(&mut window)?;
            let _ = window.redraw_at(when + gap);
            assert_eq!(*chosen.borrow(), want, "{what}");
        }
    }
    Ok(())
}

/// Page Down and Page Up choose the row a page down or up, a page being
/// the whole rows the panel shows less one, as a list's, and the side bar
/// scrolls the least that shows it whole; Control changes nothing (probe
/// Q1, K469: FlatList 0, 5, 10, 11 and back 6, 1, 0 in a view of 6.2
/// rows, the scroll the least that shows each).
#[test]
fn page_keys_move_by_the_whole_rows_shown_less_one() -> TestResult {
    let r = kde();
    let chosen: Chosen = Rc::default();
    let bar = |at: usize| -> crate::Mapped<El<'static>> {
        let push = Rc::clone(&chosen);
        let rows: Vec<_> = (0..20).map(|_| ListRow::new(label("Row"))).collect();
        let bar = SideBar::new(&r, rows, at, move |i| push.borrow_mut().push(i))?;
        Ok(bar.id(widget::Id::new(ID)).into())
    };
    let offset = |window: &Window<'_>| {
        (window.tree.children.first())
            .and_then(crate::widgets::scroll::offset_of)
            .map(|offset| offset.y)
    };
    for control in [false, true] {
        chosen.borrow_mut().clear();
        let mut window = Window::new(bar(0)?, SIZE)?;
        window.focus(ID);
        let (bounds, nodes) = nodes(&window);
        let rows: Vec<Rectangle> = nodes.iter().map(Layout::bounds).collect();
        let [top, _, bottom, _] = side_bar_look(&r, true)?.view.inset;
        let (head, foot) = (bounds.y + top, bounds.y + bounds.height - bottom);
        let first = rows.first().ok_or("no row")?;
        let pitch = rows.get(1).ok_or("no row 1")?.y - first.y;
        let shown = ((foot - head) / pitch).floor() as usize;
        assert!(shown >= 2 && rows.len() > 2 * shown, "{shown} rows shown");
        let page = shown.saturating_sub(1);
        let modifiers = if control {
            keyboard::Modifiers::CTRL
        } else {
            keyboard::Modifiers::default()
        };
        let key = |named| {
            crate::widgets::drop_down::tests::held_key(
                keyboard::Key::Named(named),
                None,
                false,
                modifiers,
            )
        };
        let (mut at, mut scrolled) = (0_usize, 0.0_f32);
        let mut want = vec![];
        for named in [
            key::Named::PageDown,
            key::Named::PageDown,
            key::Named::PageUp,
            key::Named::PageUp,
        ] {
            assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
            at = if named == key::Named::PageDown {
                at.saturating_add(page).min(rows.len().saturating_sub(1))
            } else {
                at.saturating_sub(page)
            };
            want.push(at);
            let row = rows.get(at).ok_or("no row")?;
            scrolled = scrolled
                .max(row.y + row.height - foot)
                .min(row.y - head)
                .max(0.0);
            assert_eq!(offset(&window), Some(scrolled), "{named:?} to {at}");
            window.rebuild(bar(at)?);
        }
        assert_eq!(*chosen.borrow(), want, "Control {control}");
        assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    }
    Ok(())
}

/// Probe Q6, K506, K507: a side bar showing less than one whole row,
/// or exactly one, moves one row at Page Down and Page Up, the row's top
/// scrolled to the view's top; one whole row and a part, nothing; two whole
/// rows and a part, one row. Control changes nothing.
#[test]
fn a_short_side_bars_page_keys_move_one_row_or_none() -> TestResult {
    let r = kde();
    let chosen: Chosen = Rc::default();
    let bar = |at: usize| -> crate::Mapped<El<'static>> {
        let push = Rc::clone(&chosen);
        let rows: Vec<_> = (0..20).map(|_| ListRow::new(label("Row"))).collect();
        let bar = SideBar::new(&r, rows, at, move |i| push.borrow_mut().push(i))?;
        Ok(bar.id(widget::Id::new(ID)).into())
    };
    let offset = |window: &Window<'_>| {
        (window.tree.children.first())
            .and_then(crate::widgets::scroll::offset_of)
            .map(|offset| offset.y)
    };
    let window = Window::new(bar(5)?, SIZE)?;
    let (bounds, nodes) = nodes(&window);
    let rows: Vec<Rectangle> = nodes.iter().map(Layout::bounds).collect();
    let [top, _, bottom, _] = side_bar_look(&r, true)?.view.inset;
    let head = bounds.y + top;
    let rest = SIZE.height - (bounds.height - top - bottom);
    let high = rows.first().ok_or("no row")?.height;
    for (rows_shown, moves) in [(0.6, true), (1.0, true), (1.5, false), (2.5, true)] {
        for control in [false, true] {
            let what = format!("{rows_shown} rows shown, Control {control}");
            chosen.borrow_mut().clear();
            let size = Size::new(SIZE.width, rest + rows_shown * high);
            let mut window = Window::new(bar(5)?, size)?;
            window.focus(ID);
            let modifiers = if control {
                keyboard::Modifiers::CTRL
            } else {
                keyboard::Modifiers::default()
            };
            let key = |named| {
                crate::widgets::drop_down::tests::held_key(
                    keyboard::Key::Named(named),
                    None,
                    false,
                    modifiers,
                )
            };
            let mut want = vec![];
            for (named, to) in [(key::Named::PageDown, 6), (key::Named::PageUp, 5)] {
                assert!(send(&mut window, key(named), mouse::Cursor::Unavailable));
                if moves {
                    want.push(to);
                    if rows_shown <= 1.0 {
                        let row = rows.get(to).ok_or("no row")?;
                        let scrolled = Some(row.y - head);
                        assert_eq!(offset(&window), scrolled, "{what}: {named:?}");
                    }
                    window.rebuild(bar(to)?);
                }
            }
            assert_eq!(*chosen.borrow(), want, "{what}");
        }
    }
    Ok(())
}

/// Twenty rows of [`label`] in [`SIZE`]'s side bar.
fn twenty(r: &ResolvedTheme) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    bar_of(
        r,
        (0..20).map(|_| ListRow::new(label("Row"))).collect(),
        0,
        None,
    )
}

/// Rows past the panel's end scroll (K167): the wheel over them moves them
/// up, so a press where the first row stood chooses a later one; End, with
/// the focus, chooses the last row and scrolls it into view at the
/// panel's foot.
#[test]
fn rows_past_the_end_scroll() -> TestResult {
    let r = kde();
    let (mut window, chosen) = twenty(&r)?;
    let (bar, nodes) = nodes(&window);
    let first = nodes.first().ok_or("no row")?.bounds();
    let last = nodes.get(19).ok_or("no row 19")?.bounds();
    assert!(last.y + last.height > bar.height, "the rows overflow");
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -60.0 },
        }),
        at(first.center()),
    );
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(first.center()),
    );
    let after_wheel = chosen.borrow().last().copied().ok_or("nothing chosen")?;
    assert!(after_wheel > 0, "a later row: {after_wheel}");
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(first.center()),
    );

    let (mut window, chosen) = twenty(&r)?;
    window.focus(ID);
    let end = key_event(keyboard::Key::Named(key::Named::End), None, false);
    assert!(send(&mut window, end, mouse::Cursor::Unavailable));
    assert_eq!(*chosen.borrow(), vec![19]);
    let [_, _, bottom, _] = side_bar_look(&r, true)?.view.inset;
    let foot = Point::new(first.center_x(), bar.y + bar.height - bottom - 2.0);
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(foot),
    );
    assert_eq!(*chosen.borrow(), vec![19, 19], "the last row at the foot");
    Ok(())
}

/// A press on the side bar's scroll bar, of the left button and of the
/// right one, gives the side bar the focus as a press on a list's bar
/// gives the list its own, and chooses nothing.
#[test]
fn a_press_on_the_bar_gives_the_side_bar_the_focus() -> TestResult {
    let r = kde();
    for button in [mouse::Button::Left, mouse::Button::Right] {
        let (mut window, chosen) = twenty(&r)?;
        let (bar, _) = nodes(&window);
        let on = Point::new(bar.x + bar.width - 4.0, bar.center_y());
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::CursorMoved { position: on }),
            at(on),
        );
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            at(on),
        );
        let _ = send(
            &mut window,
            Event::Mouse(mouse::Event::ButtonReleased(button)),
            at(on),
        );
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{button:?}");
        assert!(chosen.borrow().is_empty(), "nothing chosen: {button:?}");
    }
    Ok(())
}

/// The side bar's scroll bars take a view's look without the focus while
/// it lacks the focus, as a list's do: it holds both looks, and kde-breeze's
/// differ.
#[test]
fn the_bars_follow_the_side_bars_focus() -> TestResult {
    let r = kde();
    let bar: SideBar<'_, (), iced::Renderer> =
        SideBar::new(&r, vec![ListRow::new(label("Row"))], 0, |_| ())?;
    let [focused, unfocused] = &bar.scroll;
    assert_eq!(*focused, scroll_look(&r, WidgetState::NONE)?);
    assert_eq!(*unfocused, scroll_look(&r, WidgetState::UNFOCUSED_VIEW)?);
    assert_ne!(focused, unfocused, "kde-breeze's bars differ by the focus");
    Ok(())
}

/// A section header lies between the rows it is put between, laid as a row
/// without an icon, and a press on it chooses nothing.
#[test]
fn a_section_header_lies_between_rows() -> TestResult {
    let r = kde();
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let bar = SideBar::new(
        &r,
        LABELS.iter().map(|t| ListRow::new(label(t))),
        0,
        move |i| push.borrow_mut().push(i),
    )?
    .section(1, label("Header"))
    .id(widget::Id::new(ID));
    let mut window = Window::new(bar.into(), SIZE)?;
    let (_, nodes) = nodes(&window);
    let (Some(first), Some(second), Some(header)) = (nodes.first(), nodes.get(1), nodes.get(3))
    else {
        return Err("no rows or header".into());
    };
    let (first, second, header) = (first.bounds(), second.bounds(), header.bounds());
    assert_eq!(header.y, first.y + first.height, "after the first row");
    assert_eq!(second.y, header.y + header.height, "before the second");
    let text = nodes
        .get(3)
        .and_then(|header| header.children().next())
        .ok_or("no header label")?
        .bounds();
    assert_eq!(text.x, 6.0, "laid as a row without an icon");
    let _ = send(
        &mut window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        at(header.center()),
    );
    assert!(chosen.borrow().is_empty(), "the header chooses nothing");
    Ok(())
}

/// A section header's text is lettered in `sidebar.section_header(NONE)`
/// where the theme states one (adwaita's, bolder than a row's label), what
/// it leaves unstated as the body, and as a row's label where the theme
/// states none (macos-tahoe); it lies between the rows as a header of the
/// caller's does.
#[test]
fn a_section_header_s_text_is_lettered_as_the_theme_states_it() -> TestResult {
    let light =
        |preset: Preset| native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
    let r = light(Preset::Adwaita);
    let (own, row) = (
        r.sidebar.section_header(WidgetState::NONE),
        r.sidebar.item_label(WidgetState::NONE),
    );
    let text = header_text(&r);
    assert!(own.weight > row.weight, "precondition: adwaita's is bolder");
    assert_eq!((text.weight, text.size_px), (own.weight, own.size_px));
    let silent = light(Preset::MacosTahoe);
    assert!(
        (silent.sidebar.section_header(WidgetState::NONE).stated).is_empty(),
        "precondition: macos-tahoe states none"
    );
    assert_eq!(
        header_text(&silent),
        silent.sidebar.item_label(WidgetState::NONE)
    );
    for r in [r, silent] {
        let rows = LABELS.iter().map(|t| ListRow::new(label(t)));
        let bar: SideBar<'_, (), iced::Renderer> =
            SideBar::new(&r, rows, 0, |_| ())?.section_text(1, "Header");
        let window = Window::new(bar.into(), SIZE)?;
        let (_, nodes) = nodes(&window);
        let (Some(first), Some(second), Some(header)) = (nodes.first(), nodes.get(1), nodes.get(3))
        else {
            return Err("no rows or header".into());
        };
        let (first, second, header) = (first.bounds(), second.bounds(), header.bounds());
        assert!(header.y >= first.y + first.height, "after the first row");
        assert!(second.y >= header.y + header.height, "before the second");
    }
    Ok(())
}

/// Each part of a disabled side bar is the theme's answer with `DISABLED`
/// (kde-breeze, K222, K224): the panel, the rows, their labels and icons,
/// a section header's, hovered and selected rows too; it answers no press
/// and no key and is no Tab stop.
#[test]
fn a_disabled_side_bar_asks_every_part_so() -> TestResult {
    let r = kde();
    let s = &r.sidebar;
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
    let bar = SideBar::new(&r, (0..3).map(|_| row()), 1, move |i| {
        push.borrow_mut().push(i);
    })?
    .section(1, Element::new(Swatch(16.0)))
    .id(widget::Id::new(ID))
    .enabled(false);
    let mut window = Window::new(bar.into(), SIZE)?;
    let (bounds, rows) = nodes(&window);
    let rows: Vec<(Rectangle, Vec<Rectangle>)> = rows
        .iter()
        .map(|row| (row.bounds(), row.children().map(|n| n.bounds()).collect()))
        .collect();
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
        let panel = layer(Color::WHITE, &s.container(held))?;
        let foot = bounds.y + bounds.height - 3.0;
        let got = px(&window, &shot, bounds.center_x(), foot);
        assert!(near(got, panel, 1.0), "the panel {held:?}: {got:?}");
        for (i, (row, parts)) in rows.iter().enumerate() {
            let (label, icon) = match parts.as_slice() {
                [label] => (label, None),
                [label, icon] => (label, Some(icon)),
                _ => return Err("no label".into()),
            };
            let mut flags = disabled | WidgetState::UNFOCUSED_VIEW;
            if i == 1 {
                flags |= WidgetState::SELECTED;
            }
            if cursor.is_over(*row) {
                flags |= WidgetState::HOVER;
            }
            let (inside, color) = if icon.is_some() {
                let color = crate::text_color_of(&s.item_label(flags));
                (layer(panel, &s.item(flags))?, color)
            } else {
                // kde-breeze states a header no disabled look (K1298): it
                // takes the theme's disabled text.
                let [rest, off] = [WidgetState::NONE, disabled].map(|q| s.section_header(q));
                assert_eq!(rest.color, off.color);
                (panel, Some(crate::to_color(r.colors.disabled_text)))
            };
            let color = color.ok_or("no label colour")?;
            let got = px(&window, &shot, row.x + 3.0, row.center_y());
            assert!(near(got, inside, 1.0), "row {flags:?}: {got:?}");
            let got = px(&window, &shot, label.center_x(), label.center_y());
            assert!(near(got, over(inside, color), 1.0), "label: {got:?}");
            if let Some(icon) = icon {
                let paint = MarkPaint::of(&s.item_icon(flags));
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
    }
    for event in [
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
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

/// A disabled row's label is dimmed once, as a list's
/// (`list::tests::a_disabled_row_is_dimmed_once`), in an enabled side bar
/// and in a disabled one, the selected row too; an icon in its own colours
/// likewise, where the theme states no look for it.
#[test]
fn a_disabled_row_is_dimmed_once() -> TestResult {
    for (what, r, dim) in dimming() {
        for enabled in [true, false] {
            let rows = (0..3).map(|i| {
                ListRow::new(Element::new(Swatch(16.0)))
                    .icon(Icon::in_own_colors(square()))
                    .enabled(i != 1)
            });
            let bar = SideBar::new(&r, rows, 0, |_| ())?.enabled(enabled);
            let mut window = Window::new(bar.into(), SIZE)?;
            let places: Vec<Vec<Rectangle>> = (nodes(&window).1.iter())
                .map(|row| row.children().map(|part| part.bounds()).collect())
                .collect();
            let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
            for (i, parts) in places.iter().enumerate() {
                let what = format!("{what}, the side bar enabled {enabled}, row {i}");
                let mut flags = WidgetState::UNFOCUSED_VIEW;
                if i == 0 {
                    flags |= WidgetState::SELECTED;
                }
                let disabled = !enabled || i == 1;
                if disabled {
                    flags |= WidgetState::DISABLED;
                }
                let label = |state| r.sidebar.item_label(state);
                let ground = r.sidebar.container(WidgetState::DISABLED);
                let layers = |state| [ground.clone(), r.sidebar.item(state)];
                let own = unstated_disabled(&r, dim, label)
                    .filter(|_| !crate::styles::keeps_chosen_label(&r, flags, layers));
                let dim = dim.filter(|_| disabled);
                let [label, icon] = parts.as_slice() else {
                    return Err("no label or icon".into());
                };
                let color = own
                    .filter(|_| disabled)
                    .or_else(|| crate::text_color_of(&r.sidebar.item_label(flags)))
                    .ok_or("no label colour")?;
                let drawn = (&window, shot.as_slice());
                let text = (*icon, *label);
                let paint = (color, dim, window_under(&r, enabled));
                assert_dimmed_once(drawn, text, paint, &format!("{what}: label"))?;
                if MarkPaint::of(&r.sidebar.item_icon(flags)) == MarkPaint::default() {
                    let paint = (Color::BLACK, dim, None);
                    assert_dimmed_once(drawn, (*icon, *icon), paint, &format!("{what}: icon"))?;
                }
            }
        }
    }
    Ok(())
}

/// A section header of a disabled side bar is dimmed once, as its rows are,
/// and one of an enabled side bar is not.
#[test]
fn a_disabled_side_bars_header_is_dimmed_once() -> TestResult {
    for (what, r, dim) in dimming() {
        for enabled in [true, false] {
            let rows = (0..2).map(|_| ListRow::new(Element::new(Swatch(16.0))));
            let bar = SideBar::new(&r, rows, 1, |_| ())?
                .section(0, Element::new(Swatch(16.0)))
                .enabled(enabled);
            let mut window = Window::new(bar.into(), SIZE)?;
            let title = (nodes(&window).1.get(2))
                .and_then(|header| header.children().next())
                .ok_or("no header")?
                .bounds();
            let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
            let mut flags = WidgetState::UNFOCUSED_VIEW;
            if !enabled {
                flags |= WidgetState::DISABLED;
            }
            let label = |state| {
                let own = r.sidebar.section_header(state);
                match crate::text_color_of(&own) {
                    Some(_) => own,
                    None => r.sidebar.item_label(state),
                }
            };
            let color = unstated_disabled(&r, dim, label)
                .filter(|_| !enabled)
                .or_else(|| crate::text_color_of(&label(flags)))
                .ok_or("no header colour")?;
            let dim = dim.filter(|_| !enabled);
            let what = format!("{what}, the side bar enabled {enabled}: its header");
            let paint = (color, dim, window_under(&r, enabled));
            assert_dimmed_once((&window, &shot), (title, title), paint, &what)?;
        }
    }
    Ok(())
}

/// From right to left a row's icon and label are mirrored: the icon 5 from
/// the row's right edge, the text ending 28 from it (K167's row mirrored).
#[test]
fn a_row_from_right_to_left_is_mirrored() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let rows = vec![ListRow::new(label("General")).icon(Icon::in_text_color(square()))];
    let (window, _) = bar_of(&r, rows, 0, None)?;
    let (_, nodes) = nodes(&window);
    let row = nodes.first().ok_or("no row")?;
    let bounds = row.bounds();
    let parts: Vec<Rectangle> = row.children().map(|n| n.bounds()).collect();
    let (Some(text), Some(icon)) = (parts.first(), parts.get(1)) else {
        return Err("no label or icon".into());
    };
    let right = bounds.x + bounds.width;
    assert_eq!(right - (icon.x + icon.width), 5.0, "the icon");
    assert_eq!(right - (text.x + text.width), 28.0, "the text");
    Ok(())
}

/// Every frame the side bar reads is `sidebar.item_focus` asked with the
/// row's flags and `FOCUSED`, `FOCUS_VISIBLE` too for a focus a key gave;
/// the disabled look, which draws a disabled row of an enabled side bar,
/// asks each with `DISABLED` too, as a list's (F4).
#[test]
fn the_frames_are_asked_with_the_rows_flags() -> TestResult {
    use crate::widgets::rows::{FOCUS, focus_frame, focus_index};
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let s = &r.sidebar;
    for (enabled, always) in [(true, WidgetState::NONE), (false, WidgetState::DISABLED)] {
        let look = side_bar_look(&r, enabled)?.view;
        for (selected, chosen) in [(false, WidgetState::NONE), (true, WidgetState::SELECTED)] {
            for (pointer, at) in POINTER.iter().enumerate() {
                for (key, focus) in [false, true].into_iter().zip(FOCUS) {
                    let i = focus_index(selected, pointer, key).ok_or("index")?;
                    let want = focus_frame(&s.item_focus(chosen | *at | focus | always), "")?;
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

/// K278, K275 (5): a focused kde-breeze side bar frames its current row,
/// the chosen one, where it is unselected: a disabled chosen row, drawn
/// unselected, takes `sidebar.item_focus` asked with `DISABLED`, 1 px
/// #222528 in dark and #fafcfe in light, its leading line at the row's x 24
/// past the 16 px icon and its trailing one at x 296 (the page list's
/// `FlatList` rectangle, x 24 to 296, y 1 to 24 of a row 299 by 26); an
/// enabled chosen row, selected, takes none, nor does a side bar without
/// the focus.
#[test]
fn the_current_row_is_framed_where_it_is_unselected() -> TestResult {
    let light = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let dark = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let away = mouse::Cursor::Unavailable;
    let ring = |window: &Window<'_>, shot: &[u8], color| {
        [(24.0, 12.0), (296.0, 12.0), (150.0, 1.0), (150.0, 24.0)]
            .into_iter()
            .all(|(x, y)| near(px(window, shot, x, y), color, 1.0))
    };
    for (r, color) in [
        (dark, Color::from_rgb8(0x22, 0x25, 0x28)),
        (light, Color::from_rgb8(0xfa, 0xfc, 0xfe)),
    ] {
        for (enabled, focused) in [(false, true), (true, true), (false, false)] {
            let what = format!("{color:?}, row enabled {enabled}, focused {focused}");
            let rows = vec![
                ListRow::new(label("General"))
                    .icon(Icon::in_text_color(square()))
                    .enabled(enabled),
                ListRow::new(label("Advanced")),
            ];
            let (mut window, _) = bar_of(&r, rows, 0, None)?;
            if focused {
                window.focus(ID);
            }
            let shot = shot_at(&mut window, away);
            let framed = ring(&window, &shot, color);
            assert_eq!(framed, !enabled && focused, "{what}");
            if !enabled && focused {
                for (x, y) in [(22.0, 12.0), (150.0, 12.0)] {
                    let inside = px(&window, &shot, x, y);
                    assert!(!near(inside, color, 1.0), "{what}: ({x}, {y}) {inside:?}");
                }
            }
        }
    }
    Ok(())
}

/// A side bar's rows go along their item's transition. Without the code the
/// row under the pointer is red in its first frame.
#[test]
fn the_rows_go_along_their_transition() -> TestResult {
    use crate::widgets::text_field::tests::{Timed, assert_between, reddened};

    let hover = WidgetState::HOVER;
    let r = reddened(Preset::KdeBreeze, hover, |patch, states, part| {
        patch.sidebar(native_theme::SidebarRule::new().states(states).item(part))
    });
    let rows = LABELS.iter().map(|t| ListRow::new(label(t))).collect();
    let bar = SideBar::new(&r, rows, 0, |_| ())?;
    let mut t = Timed::new(bar.into(), SIZE)?;
    let row = nodes(&t.window).1.get(1).ok_or("no row")?.bounds();
    // Near the row's end, off its label.
    let inside = ((row.x + row.width) as u32 - 8, row.center_y() as u32);
    let over = at(row.center());
    let (white, red) = ([255; 3], [255, 0, 0]);
    for (ms, part) in [(100, 0.0), (150, 0.5), (200, 1.0)] {
        assert_between(
            t.at(ms, over).px(inside),
            white,
            red,
            part,
            &format!("{ms}"),
        );
    }
    Ok(())
}

/// The focus rectangle's line in kde-breeze dark (K267, K278: #23262a), and
/// on a disabled row (K275 (5): #222528).
const FOCUS_LINE: Color = Color::from_rgb8(0x23, 0x26, 0x2a);
const DISABLED_FOCUS_DARK: Color = Color::from_rgb8(0x22, 0x25, 0x28);

/// The side bar of kde-breeze dark of three rows with a 16 px icon each,
/// the one at `selected` chosen, each choice pushed to `chosen`.
fn icons(selected: usize, chosen: &Chosen) -> Mapped<El<'static>> {
    icons_off(selected, None, chosen)
}

/// [`icons`] with the row at `off` disabled, where given.
fn icons_off(selected: usize, off: Option<usize>, chosen: &Chosen) -> Mapped<El<'static>> {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let push = Rc::clone(chosen);
    let rows = LABELS.iter().enumerate().map(|(i, t)| {
        ListRow::new(label(t))
            .icon(Icon::in_text_color(square()))
            .enabled(off != Some(i))
    });
    Ok(
        SideBar::new(&r, rows, selected, move |i| push.borrow_mut().push(i))?
            .id(widget::Id::new(ID))
            .into(),
    )
}

/// Whether the shot of `window` frames row `i` in `color` as K278's
/// `FlatList` rectangle lies in a row 299 by 26 with an icon: x 24 to 296,
/// y 1 to 24.
fn framed_in(
    window: &mut Window<'_>,
    i: usize,
    color: Color,
) -> Result<bool, Box<dyn std::error::Error>> {
    let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
    let shot = shot_at(window, mouse::Cursor::Unavailable);
    Ok([(24.0, 12.0), (296.0, 12.0), (150.0, 1.0), (150.0, 24.0)]
        .into_iter()
        .all(|(x, y)| near(px(window, &shot, row.x + x, row.y + y), color, 1.0)))
}

/// [`framed_in`] [`FOCUS_LINE`].
fn framed(window: &mut Window<'_>, i: usize) -> Result<bool, Box<dyn std::error::Error>> {
    framed_in(window, i, FOCUS_LINE)
}

/// K275 (5), the review's minor 1: a focused side bar's chosen row,
/// selected and unframed, then disabled by the application, stays the
/// current row, drawn unselected and framed in #222528; enabled again it
/// is drawn selected and unframed.
#[test]
fn a_chosen_row_disabled_later_is_framed() -> TestResult {
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    window.focus(ID);
    assert!(!framed_in(&mut window, 1, DISABLED_FOCUS_DARK)?, "enabled");
    window.rebuild(icons_off(1, Some(1), &chosen)?);
    assert!(framed_in(&mut window, 1, DISABLED_FOCUS_DARK)?, "disabled");
    window.rebuild(icons(1, &chosen)?);
    assert!(!framed_in(&mut window, 1, DISABLED_FOCUS_DARK)?, "again");
    assert!(!framed(&mut window, 1)?, "selected again");
    assert!(chosen.borrow().is_empty());
    Ok(())
}

/// The pixel inside row `i` of the shot of `window`, on its fill.
fn inside(
    window: &mut Window<'_>,
    i: usize,
) -> Result<Option<[u8; 3]>, Box<dyn std::error::Error>> {
    let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
    let shot = shot_at(window, mouse::Cursor::Unavailable);
    Ok(px(window, &shot, row.x + 150.0, row.y + 12.0))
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

/// Control held where `held`, else released.
fn control(held: bool) -> Event {
    let modifiers = if held {
        keyboard::Modifiers::CTRL
    } else {
        keyboard::Modifiers::default()
    };
    Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
}

/// A click on row `i` of `window`, a while after the last, so that it makes
/// no double click: how many messages it sent.
fn click(window: &mut Window<'_>, i: usize) -> Result<usize, Box<dyn std::error::Error>> {
    let row = nodes(window).1.get(i).ok_or("no row")?.bounds();
    window.a_while_later();
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let (_, published) = send_told(window, press, at(row.center()));
    let _ = send(window, release, at(row.center()));
    Ok(published)
}

/// K278, the ruling's Addendum 2: in a focused kde-breeze dark side bar
/// Ctrl+Space leaves the chosen row current and unselected and sends
/// nothing, the page unchanged: the row is drawn unselected and framed by
/// `sidebar.item_focus` in #23262a at K278's place; a second Ctrl+Space
/// selects it again. A Ctrl+click on the chosen row does the same at its
/// release, the row selected while the press is held (KDE's page list
/// chooses one row: SingleSelection, probe Q11, K554), and a plain
/// click on it selects it again, sending nothing either. A Ctrl+click
/// released on another row leaves the row selected. A Control double
/// click on the chosen row leaves it unselected, the first release
/// turning it off, the double click's press and release nothing (K554).
#[test]
fn control_space_and_control_click_deselect_the_chosen_row() -> TestResult {
    let away = mouse::Cursor::Unavailable;
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(icons(0, &chosen)?, SIZE)?;
    window.focus(ID);
    let selected = inside(&mut window, 0)?;
    assert!(!framed(&mut window, 0)?, "the selected row");
    assert_eq!(send_told(&mut window, control_space(), away), (true, 0));
    assert!(framed(&mut window, 0)?, "Ctrl+Space: framed");
    assert_ne!(inside(&mut window, 0)?, selected, "Ctrl+Space: unselected");
    assert_eq!(send_told(&mut window, control_space(), away), (true, 0));
    assert!(!framed(&mut window, 0)?, "a second Ctrl+Space");
    assert_eq!(inside(&mut window, 0)?, selected, "selected again");

    let left = mouse::Button::Left;
    let centre = |window: &Window<'_>, i: usize| -> Result<Point, Box<dyn std::error::Error>> {
        Ok(nodes(window).1.get(i).ok_or("no row")?.bounds().center())
    };
    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    let _ = send(&mut window, control(true), away);
    window.a_while_later();
    let one = centre(&window, 1)?;
    assert_eq!(press_at(&mut window, one, left), 0, "Ctrl+press");
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    assert!(!framed(&mut window, 1)?, "Ctrl+press: selected");
    assert_eq!(release_at(&mut window, one, left), 0, "its release");
    assert!(framed(&mut window, 1)?, "Ctrl+click: framed");
    let _ = send(&mut window, control(false), away);
    assert_eq!(click(&mut window, 1)?, 0, "a plain click on it");
    assert!(!framed(&mut window, 1)?, "a plain click: selected again");
    assert!(chosen.borrow().is_empty(), "nothing sent");

    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    window.focus(ID);
    let _ = send(&mut window, control(true), away);
    window.a_while_later();
    let two = centre(&window, 2)?;
    let _ = press_at(&mut window, one, left);
    let _ = release_at(&mut window, two, left);
    assert!(!framed(&mut window, 1)?, "released on row 2: selected");

    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    window.focus(ID);
    let _ = send(&mut window, control(true), away);
    let start = iced_core::time::Instant::now();
    let gap = iced_core::time::Duration::from_millis(200);
    let (_, sent) = clicked_in_turn(&mut window, (start, gap), &[(one, left), (one, left)]);
    assert_eq!(sent, vec![[0, 0], [0, 0]], "K554: nothing sent");
    assert!(framed(&mut window, 1)?, "K554: unselected");
    assert!(chosen.borrow().is_empty(), "K554: nothing chosen");
    Ok(())
}

/// The ruling's Addendum 2: a key that moves from a row Ctrl+Space left
/// unselected chooses the row it reaches and selects the row it left, which
/// the application has not yet changed, the reached row drawn selected,
/// as is the deselected row once chosen again; a change of the chosen row
/// by the application selects too, and so does plain Space, sending the
/// same row's choice (K360). A key that cannot move leaves the row
/// unselected and sends
/// nothing: Up, Home or Page Up on the first row, Down or End on the
/// last, each twice (K301).
#[test]
fn a_deselected_row_is_selected_again_by_a_key_or_a_new_choice() -> TestResult {
    let away = mouse::Cursor::Unavailable;
    let chosen: Chosen = Rc::default();
    let key = |named| key_event(keyboard::Key::Named(named), None, false);
    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    window.focus(ID);
    let _ = send(&mut window, control_space(), away);
    assert!(framed(&mut window, 1)?, "deselected");
    assert!(send(&mut window, key(key::Named::ArrowDown), away));
    assert_eq!(*chosen.borrow(), vec![2], "Down chooses row 2");
    assert!(!framed(&mut window, 1)?, "Down selects row 1 again");
    window.rebuild(icons(2, &chosen)?);
    assert!(!framed(&mut window, 2)?, "row 2 selected");
    window.rebuild(icons(1, &chosen)?);
    assert!(!framed(&mut window, 1)?, "row 1 selected again");

    let _ = send(&mut window, control_space(), away);
    assert!(framed(&mut window, 1)?, "deselected again");
    window.rebuild(icons(0, &chosen)?);
    window.rebuild(icons(1, &chosen)?);
    assert!(!framed(&mut window, 1)?, "the application's new choice");

    let _ = send(&mut window, control_space(), away);
    assert!(framed(&mut window, 1)?, "deselected once more");
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    chosen.borrow_mut().clear();
    assert_eq!(send_told(&mut window, space, away), (true, 1), "Space");
    assert_eq!(*chosen.borrow(), vec![1], "Space sends the same page");
    assert!(!framed(&mut window, 1)?, "Space selects");

    chosen.borrow_mut().clear();
    for (selected, keys) in [
        (
            0,
            &[key::Named::ArrowUp, key::Named::Home, key::Named::PageUp][..],
        ),
        (2, &[key::Named::ArrowDown, key::Named::End][..]),
    ] {
        for &named in keys {
            let mut window = Window::new(icons(selected, &chosen)?, SIZE)?;
            window.focus(ID);
            let _ = send(&mut window, control_space(), away);
            for _ in 0..2 {
                let _ = send(&mut window, key(named), away);
                assert!(
                    framed(&mut window, selected)?,
                    "{named:?} on row {selected}"
                );
            }
        }
    }
    assert!(chosen.borrow().is_empty(), "{:?}", chosen.borrow());
    Ok(())
}

/// K360: on the current row Ctrl+Space left unselected, Enter, the
/// keypad's Enter and Return leave it unselected and send nothing, the
/// page unchanged; they go on to what is round the side bar (K364: to the
/// dialog's default button), which sends no activation of its own; Space selects it again and sends its choice,
/// the same page, and a second Space does nothing.
#[test]
fn on_an_unselected_row_enter_changes_nothing_and_space_selects() -> TestResult {
    let away = mouse::Cursor::Unavailable;
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    window.focus(ID);
    let _ = send(&mut window, control_space(), away);
    assert!(framed(&mut window, 1)?, "unselected");
    let enter = key_event(keyboard::Key::Named(key::Named::Enter), None, false);
    let keypad = Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(key::Named::Enter),
        modified_key: keyboard::Key::Named(key::Named::Enter),
        physical_key: key::Physical::Code(key::Code::NumpadEnter),
        location: keyboard::Location::Numpad,
        modifiers: keyboard::Modifiers::default(),
        text: None,
        repeat: false,
    });
    let ret = Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(key::Named::Enter),
        modified_key: keyboard::Key::Named(key::Named::Enter),
        physical_key: key::Physical::Code(key::Code::Enter),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::default(),
        text: Some("\r".into()),
        repeat: false,
    });
    for (what, event) in [("Enter", enter), ("keypad Enter", keypad), ("Return", ret)] {
        assert_eq!(send_told(&mut window, event, away), (false, 0), "{what}");
        assert!(framed(&mut window, 1)?, "{what}: still unselected");
    }
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    assert_eq!(
        send_told(&mut window, space.clone(), away),
        (true, 1),
        "Space"
    );
    assert_eq!(*chosen.borrow(), vec![1], "the same page");
    assert!(!framed(&mut window, 1)?, "Space selects");
    assert_eq!(
        send_told(&mut window, space, away),
        (true, 0),
        "a second Space"
    );
    assert_eq!(*chosen.borrow(), vec![1], "nothing more sent");
    Ok(())
}

/// K278: a second Ctrl+click on the row a Ctrl+click left unselected
/// selects it again, sending nothing; the unselected row stays so while
/// the focus is away and when it comes back, framed again then.
#[test]
fn a_second_control_click_selects_and_the_state_outlives_the_focus() -> TestResult {
    let away = mouse::Cursor::Unavailable;
    let chosen: Chosen = Rc::default();
    let mut window = Window::new(icons(1, &chosen)?, SIZE)?;
    window.focus(ID);
    let selected = inside(&mut window, 1)?;
    let _ = send(&mut window, control(true), away);
    assert_eq!(click(&mut window, 1)?, 0, "a Ctrl+click");
    assert!(framed(&mut window, 1)?, "unselected");
    assert_eq!(click(&mut window, 1)?, 0, "a second Ctrl+click");
    assert!(!framed(&mut window, 1)?, "selected again");
    assert_eq!(inside(&mut window, 1)?, selected, "drawn selected");

    assert_eq!(click(&mut window, 1)?, 0, "a third Ctrl+click");
    let _ = send(&mut window, control(false), away);
    window.operate_chained(iced_core::widget::operation::focusable::unfocus());
    assert_eq!(window.focused(), None, "the focus away");
    assert!(!framed(&mut window, 1)?, "no frame without the focus");
    assert_ne!(inside(&mut window, 1)?, selected, "still unselected");
    window.focus(ID);
    assert!(framed(&mut window, 1)?, "framed again with the focus");
    assert!(chosen.borrow().is_empty(), "nothing sent");
    Ok(())
}
