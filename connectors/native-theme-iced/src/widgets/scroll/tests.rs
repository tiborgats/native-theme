use iced_core::time::Instant;
use iced_widget::Space;
use native_theme::{Preset, ThemeContext, ThemePatch};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

const ID: &str = "area";
const WINDOW: Size = Size::new(300.0, 300.0);

/// An area of `r` 200 by 200 scrolling `direction` over content of
/// `content`, as [`ID`].
fn area(
    r: &ResolvedTheme,
    view: WidgetState,
    direction: Scroll,
    content: Size,
) -> Mapped<El<'static>> {
    Ok(scroll(
        r,
        view,
        direction,
        Space::new().width(content.width).height(content.height),
    )?
    .width(200.0)
    .height(200.0)
    .id(ID)
    .into())
}

/// The translation of each scrollable that has an id.
#[derive(Default)]
struct Offsets(Vec<(widget::Id, Vector)>);

impl Operation for Offsets {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&widget::Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrolled,
    ) {
        if let Some(id) = id {
            self.0.push((id.clone(), translation));
        }
    }
}

/// The translation of the scrollable `id` in `window`.
fn offset(window: &mut Window<'_>, id: &'static str) -> Option<Vector> {
    let mut offsets = Offsets::default();
    window.operate(&mut offsets);
    let id = widget::Id::new(id);
    offsets
        .0
        .into_iter()
        .find(|(of, _)| *of == id)
        .map(|(_, translation)| translation)
}

fn redraw(window: &mut Window<'_>, cursor: mouse::Cursor) -> usize {
    window
        .event(
            Event::Window(window::Event::RedrawRequested(Instant::now())),
            cursor,
        )
        .published
}

fn at(x: f32, y: f32) -> mouse::Cursor {
    mouse::Cursor::Available(Point::new(x, y))
}

fn press(window: &mut Window<'_>, x: f32, y: f32) -> usize {
    window
        .event(
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            at(x, y),
        )
        .published
}

fn move_to(window: &mut Window<'_>, x: f32, y: f32) -> usize {
    window
        .event(
            Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(x, y),
            }),
            at(x, y),
        )
        .published
}

fn release(window: &mut Window<'_>, x: f32, y: f32) {
    let _ = window.event(
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        at(x, y),
    );
}

/// O5: a drag moves the content through `scroll_to`, which sends no
/// message; the next frame sends one viewport, as iced's `Scrollable`
/// tells its `on_scroll` of a move made by an operation.
#[test]
fn scroll_to_then_a_frame_sends_on_scroll() -> TestResult {
    let r = kde();
    let ours = scroll(
        &r,
        WidgetState::UNFOCUSED_VIEW,
        Scroll::Vertical,
        Space::new().width(100.0).height(1000.0),
    )?
    .width(200.0)
    .height(200.0)
    .id(ID)
    .on_scroll(|_| ());
    let mut window = Window::new(ours.into(), WINDOW)?;
    let _ = redraw(&mut window, mouse::Cursor::Unavailable);
    // The handle 200 × 200 / 1000 = 40 long at the top of the groove,
    // 179 to 200 across; held 20 down it and moved 100 lower: 100 of its
    // 160 of travel, 500 of the 800 to scroll.
    assert_eq!(press(&mut window, 190.0, 20.0), 0);
    assert_eq!(move_to(&mut window, 190.0, 120.0), 0);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 500.0)));
    assert_eq!(redraw(&mut window, at(190.0, 120.0)), 1);
    assert_eq!(redraw(&mut window, at(190.0, 120.0)), 0);
    Ok(())
}

/// kde-breeze's handle (U38 to U40): its share of the 200 px groove, the
/// view a quarter, a half and nine tenths of the content, and at least 20
/// (`scrollbar.min_thumb_length`) for content 100 times the view; at the
/// first offset at the groove's start, at the last at its end; 8 wide, 7
/// in from the groove's left edge of 21 (the line 1, then (21 − 1 − 8) / 2).
#[test]
fn the_handle_is_its_share() -> TestResult {
    let r = kde();
    let ours = scroll::<(), iced::Renderer>(
        &r,
        WidgetState::UNFOCUSED_VIEW,
        Scroll::Vertical,
        Space::new(),
    )?;
    let area = Rectangle::new(Point::ORIGIN, Size::new(221.0, 200.0));
    let view = Rectangle::new(Point::ORIGIN, Size::new(200.0, 200.0));
    for (content, length) in [
        (800.0, 50.0),
        (400.0, 100.0),
        (2000.0 / 9.0, 180.0),
        (20_000.0, 20.0),
    ] {
        let size = Size::new(200.0, content);
        for (offset, start) in [(0.0, 0.0), (content - 200.0, 200.0 - length)] {
            let bars = ours.bars(area, view, size, Vector::new(0.0, offset));
            let bar = bars.vertical.ok_or("no vertical bar")?;
            assert_eq!(
                bar.groove,
                Rectangle::new(Point::new(200.0, 0.0), Size::new(21.0, 200.0))
            );
            let h = bar.handle;
            assert!((h.height - length).abs() < 1e-3, "{content}: {h:?}");
            assert!((h.y - start).abs() < 1e-3, "{content} at {offset}: {h:?}");
            assert_eq!((h.x, h.width), (207.0, 8.0));
            assert_eq!(bars.horizontal, None);
        }
    }
    Ok(())
}

/// A drag holds the handle where it was pressed and reaches both ends,
/// also with the pointer far outside the window; a press on the groove puts
/// the handle's middle there and holds it.
#[test]
fn a_drag_reaches_both_ends() -> TestResult {
    let r = kde();
    let mut window = Window::new(
        area(
            &r,
            WidgetState::UNFOCUSED_VIEW,
            Scroll::Vertical,
            Size::new(100.0, 1000.0),
        )?,
        WINDOW,
    )?;
    let _ = press(&mut window, 190.0, 20.0);
    let _ = move_to(&mut window, -1000.0, 1.0e5);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 800.0)));
    let _ = move_to(&mut window, 5000.0, -5000.0);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 0.0)));
    release(&mut window, 5000.0, -5000.0);
    let _ = move_to(&mut window, 190.0, 180.0);
    assert_eq!(
        offset(&mut window, ID),
        Some(Vector::new(0.0, 0.0)),
        "released"
    );
    // On the groove at 150: the handle's middle there, 130 of 160.
    let _ = press(&mut window, 190.0, 150.0);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 650.0)));
    let _ = move_to(&mut window, 190.0, 100.0);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 400.0)));
    Ok(())
}

/// Whether the pixels `a` and `b` are the same within 2 steps a channel.
fn same(a: Option<[u8; 3]>, b: Option<[u8; 3]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2),
        _ => false,
    }
}

/// kde-breeze's groove line (S1) lies on the bar's inner edge: a vertical
/// bar's left column from left to right, its right column from right to
/// left with the bar at the left, a horizontal bar's top row; the rest of
/// the groove is its fill, which kde-breeze states transparent, so the white
/// under the area.
#[test]
fn the_line_lies_on_the_inner_edge() -> TestResult {
    let ltr = kde();
    let mut rtl_context = ThemeContext::light();
    rtl_context.direction = Direction::Rtl;
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&rtl_context);
    // (theme, direction, content, [line, inside, far edge, outside]), each
    // a pixel (x, y) of the window.
    type Case<'r> = (&'r ResolvedTheme, Scroll, Size, [(u32, u32); 4]);
    let cases: [Case<'_>; 3] = [
        (
            &ltr,
            Scroll::Vertical,
            Size::new(100.0, 1000.0),
            [(179, 150), (185, 150), (199, 150), (200, 150)],
        ),
        (
            &rtl,
            Scroll::Vertical,
            Size::new(100.0, 1000.0),
            [(20, 150), (10, 150), (0, 150), (21, 150)],
        ),
        (
            &ltr,
            Scroll::Horizontal,
            Size::new(1000.0, 100.0),
            [(150, 179), (150, 185), (150, 199), (150, 200)],
        ),
    ];
    for (r, direction, content, [line, inside, far, outside]) in cases {
        let mut window = Window::new(
            area(r, WidgetState::UNFOCUSED_VIEW, direction, content)?,
            WINDOW,
        )?;
        let _ = redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(1.0);
        let pixel = |(x, y): (u32, u32)| window.pixel(&shot, 1.0, x, y);
        let case = format!("{direction:?} {:?}", r.context.direction);
        assert!(
            !same(pixel(line), pixel(inside)),
            "{case}: no line at {line:?}"
        );
        assert!(same(pixel(far), pixel(inside)), "{case}: a line at {far:?}");
        assert!(
            same(pixel(outside), Some([255; 3])),
            "{case}: drawn at {outside:?}"
        );
    }
    Ok(())
}

/// The handle in each state the theme states apart: off the bar, on the
/// groove (`HOVER_WITHIN`), on the handle (`HOVER`), held (`PRESSED`), and
/// at rest in a view without the focus (`UNFOCUSED_VIEW`).
#[test]
fn the_handle_by_state() -> TestResult {
    let fills = ["#102030", "#203040", "#304050", "#405060", "#506070"];
    let patch = ThemePatch::from_toml(&format!(
        "[[widgets.scrollbar.rules]]\nthumb.fill = \"{}\"\n\
         [[widgets.scrollbar.rules]]\nstates = [\"unfocused_view\"]\nthumb.fill = \"{}\"\n\
         [[widgets.scrollbar.rules]]\nstates = [\"hover_within\"]\nthumb.fill = \"{}\"\n\
         [[widgets.scrollbar.rules]]\nstates = [\"hover\"]\nthumb.fill = \"{}\"\n\
         [[widgets.scrollbar.rules]]\nstates = [\"pressed\"]\nthumb.fill = \"{}\"\n",
        fills[0], fills[1], fills[2], fills[3], fills[4]
    ))?;
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let rgb = |hex: u32| Some([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]);
    for (view, cursor, held, want) in [
        (WidgetState::NONE, (50.0, 50.0), false, 0x10_2030),
        (WidgetState::UNFOCUSED_VIEW, (50.0, 50.0), false, 0x20_3040),
        (WidgetState::NONE, (190.0, 150.0), false, 0x30_4050),
        (WidgetState::NONE, (190.0, 20.0), false, 0x40_5060),
        (WidgetState::NONE, (190.0, 20.0), true, 0x50_6070),
    ] {
        let mut window = Window::new(
            area(&r, view, Scroll::Vertical, Size::new(100.0, 1000.0))?,
            WINDOW,
        )?;
        if held {
            let _ = press(&mut window, cursor.0, cursor.1);
        }
        let _ = redraw(&mut window, at(cursor.0, cursor.1));
        let shot = window.shot(1.0);
        let centre = window.pixel(&shot, 1.0, 190, 20);
        assert!(
            same(centre, rgb(want)),
            "{view:?} at {cursor:?}, held {held}: {centre:?}"
        );
    }
    Ok(())
}

/// kde-more.md K172 (measured): at rest, the view unfocused and the
/// pointer away, the handle's line pixel at scale 1 over the window's
/// colour is #b8baba in light and #5b5d60 in dark: the line's outer half
/// over the groove, its inner half over the fill, as Breeze fills the
/// handle on the rectangle its pen strokes. Each within 2 steps a channel.
#[test]
fn the_handles_line_pixel_is_breezes() -> TestResult {
    for (ctx, want) in [
        (ThemeContext::light(), [0xb8, 0xba, 0xba]),
        (ThemeContext::dark(), [0x5b, 0x5d, 0x60]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let ground = r
            .colors
            .window
            .background
            .map(crate::to_color)
            .ok_or("kde-breeze states no window colour")?;
        let inner = area(
            &r,
            WidgetState::UNFOCUSED_VIEW,
            Scroll::Vertical,
            Size::new(100.0, 1000.0),
        )?;
        let framed: El<'static> = iced_widget::container(inner)
            .style(move |_| iced_widget::container::Style {
                background: Some(ground.into()),
                ..iced_widget::container::Style::default()
            })
            .into();
        let mut window = Window::new(framed, WINDOW)?;
        let _ = redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(1.0);
        let window_rgb = [ground.r, ground.g, ground.b].map(|c| (c * 255.0).round() as u8);
        let line = (181..200)
            .filter_map(|x| window.pixel(&shot, 1.0, x, 20))
            .find(|pixel| !same(Some(*pixel), Some(window_rgb)));
        assert!(
            same(line, Some(want)),
            "{:?}: the handle's line pixel {line:02x?}",
            ctx.scheme
        );
    }
    Ok(())
}

/// With both bars the content's view ends where the strips begin: 179 by
/// 179 of the 200 by 200 area, at its left from left to right and 21 in
/// from right to left; the square between the bars is the groove's fill.
#[test]
fn both_bars_cover_no_content() -> TestResult {
    let mut rtl_context = ThemeContext::light();
    rtl_context.direction = Direction::Rtl;
    for (r, left) in [
        (kde(), 0.0),
        (
            native_theme::Theme::preset(Preset::KdeBreeze).resolve(&rtl_context),
            21.0,
        ),
    ] {
        let mut window = Window::new(
            area(
                &r,
                WidgetState::UNFOCUSED_VIEW,
                Scroll::Both,
                Size::new(1000.0, 1000.0),
            )?,
            WINDOW,
        )?;
        let layout = Layout::new(&window.node);
        let view = layout.children().next().ok_or("no view")?.bounds();
        assert_eq!(layout.bounds().size(), Size::new(200.0, 200.0));
        assert_eq!(
            view,
            Rectangle::new(Point::new(left, 0.0), Size::new(179.0, 179.0))
        );
        let _ = redraw(&mut window, mouse::Cursor::Unavailable);
        let shot = window.shot(1.0);
        let corner = window.pixel(&shot, 1.0, (200.0 - left - 10.0) as u32, 190);
        let groove = window.pixel(&shot, 1.0, (left + 100.0) as u32, 195);
        assert!(same(corner, groove), "{corner:?} {groove:?}");
    }
    Ok(())
}

/// An inner area of 150 by 100 over content 300 tall, 100 down the
/// content of an outer area 200 by 200 over content 850 tall.
fn nested(r: &ResolvedTheme) -> Mapped<El<'static>> {
    let inner = scroll(
        r,
        WidgetState::UNFOCUSED_VIEW,
        Scroll::Vertical,
        Space::new().width(100.0).height(300.0),
    )?
    .width(150.0)
    .height(100.0)
    .id("inner");
    let column = iced_widget::column![
        Space::new().width(100.0).height(100.0),
        inner,
        Space::new().width(100.0).height(650.0),
    ];
    Ok(
        scroll(r, WidgetState::UNFOCUSED_VIEW, Scroll::Vertical, column)?
            .width(200.0)
            .height(200.0)
            .id("outer")
            .into(),
    )
}

fn wheel(window: &mut Window<'_>, delta: mouse::ScrollDelta) {
    let _ = window.event(
        Event::Mouse(mouse::Event::WheelScrolled { delta }),
        at(50.0, 150.0),
    );
}

/// K127 (`layout.scroll_chaining`): with `Some(true)` the notch after the
/// inner area's end moves the outer area at once, though iced keeps the
/// wheel there for 1.5 s; with `Some(false)` the inner area keeps it; with
/// none, iced's way, the inner area keeps it too within its 1.5 s.
#[test]
fn the_notch_after_the_inner_end_moves_the_outer() -> TestResult {
    for (chaining, outer) in [(Some(true), 60.0), (Some(false), 0.0), (None, 0.0)] {
        let mut r = kde();
        assert_eq!(r.layout.scroll_chaining, Some(true));
        r.layout.scroll_chaining = chaining;
        let mut window = Window::new(nested(&r)?, WINDOW)?;
        let _ = redraw(&mut window, at(50.0, 150.0));
        wheel(&mut window, mouse::ScrollDelta::Lines { x: 0.0, y: -10.0 });
        assert_eq!(offset(&mut window, "inner"), Some(Vector::new(0.0, 200.0)));
        assert_eq!(
            offset(&mut window, "outer"),
            Some(Vector::ZERO),
            "{chaining:?}"
        );
        wheel(&mut window, mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 });
        assert_eq!(offset(&mut window, "inner"), Some(Vector::new(0.0, 200.0)));
        assert_eq!(
            offset(&mut window, "outer"),
            Some(Vector::new(0.0, outer)),
            "{chaining:?}"
        );
    }
    Ok(())
}

/// The wheel over the inner area's bar scrolls the inner area by iced's
/// line, as over its content, and the outer area stays: a scroll bar
/// scrolls on the wheel, as Qt's.
#[test]
fn the_wheel_over_a_bar_scrolls_its_area() -> TestResult {
    let r = kde();
    let groove = scroll_look(&r, WidgetState::UNFOCUSED_VIEW)?.bars[0].groove;
    assert!(groove > 0.0);
    let mut window = Window::new(nested(&r)?, WINDOW)?;
    let on_bar = at(150.0 - groove / 2.0, 150.0);
    let _ = redraw(&mut window, on_bar);
    let _ = window.event(
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
        }),
        on_bar,
    );
    assert_eq!(offset(&mut window, "inner"), Some(Vector::new(0.0, 60.0)));
    assert_eq!(offset(&mut window, "outer"), Some(Vector::ZERO));
    Ok(())
}

/// With `layout.scroll_chaining` `Some(false)` an inner area keeps only a
/// wheel that moves the way it scrolls: a sideways notch over an area that
/// scrolls up and down goes on to the outer one, which scrolls sideways.
#[test]
fn no_chaining_keeps_only_the_wheel_along_the_area() -> TestResult {
    let mut r = kde();
    r.layout.scroll_chaining = Some(false);
    let inner = scroll(
        &r,
        WidgetState::UNFOCUSED_VIEW,
        Scroll::Vertical,
        Space::new().width(100.0).height(300.0),
    )?
    .width(150.0)
    .height(100.0)
    .id("inner");
    let row = iced_widget::row![inner, Space::new().width(700.0).height(100.0)];
    let outer: El<'static> = scroll(&r, WidgetState::UNFOCUSED_VIEW, Scroll::Horizontal, row)?
        .width(200.0)
        .height(200.0)
        .id("outer")
        .into();
    let mut window = Window::new(outer, WINDOW)?;
    let over_inner = at(50.0, 50.0);
    let _ = redraw(&mut window, over_inner);
    let _ = window.event(
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: -30.0, y: 0.0 },
        }),
        over_inner,
    );
    assert_eq!(offset(&mut window, "inner"), Some(Vector::ZERO));
    assert_eq!(offset(&mut window, "outer"), Some(Vector::new(30.0, 0.0)));
    Ok(())
}

/// The handle keeps off the groove's line only where the line is drawn:
/// a line on the vertical groove's left side moves the handle 1 px right,
/// and none where the groove's corners are rounded, on which the painter
/// draws a line of one side as none.
#[test]
fn the_handle_keeps_off_only_a_drawn_line() -> TestResult {
    let left = native_theme::StrokeSide {
        width: 1.0,
        paint: Paint::Solid(native_theme::Color::new(0.2, 0.3, 0.9, 1.0)),
    };
    let none = || native_theme::StrokeSide {
        width: 0.0,
        paint: Paint::None,
    };
    let line = Stroke::sides(none(), none(), none(), left, StrokeAlign::Inside);
    for (corners, inside) in [(None, [1.0, 0.0]), (Some(4.0), [0.0, 0.0])] {
        let mut part = native_theme::PartPatch::new().stroke(line.clone());
        if let Some(radius) = corners {
            part = part.corners(native_theme::Corners::uniform(radius));
        }
        let patch = ThemePatch::new().scrollbar(native_theme::ScrollbarRule::new().track(part));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let look = scroll_look(&r, WidgetState::UNFOCUSED_VIEW)?;
        assert_eq!(look.bars[0].inside, inside, "corners {corners:?}");
        assert_eq!(look.bars[0].track.draws_line(), corners.is_none());
    }
    Ok(())
}

/// A touch pad's steps of 0.3 px in the middle of the inner area move it,
/// below a whole pixel of its rounded translation, and never the outer
/// one.
#[test]
fn a_sub_pixel_step_inside_never_moves_the_outer() -> TestResult {
    let r = kde();
    let mut window = Window::new(nested(&r)?, WINDOW)?;
    let _ = redraw(&mut window, at(50.0, 150.0));
    wheel(&mut window, mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 });
    assert_eq!(offset(&mut window, "inner"), Some(Vector::new(0.0, 60.0)));
    for _ in 0..10 {
        wheel(&mut window, mouse::ScrollDelta::Pixels { x: 0.0, y: -0.3 });
        assert_eq!(offset(&mut window, "outer"), Some(Vector::ZERO));
    }
    assert_eq!(offset(&mut window, "inner"), Some(Vector::new(0.0, 63.0)));
    Ok(())
}

/// Floating bars (`scrollbar.overlay_mode`) leave the view the whole area
/// and are drawn only while the pointer is over the area or holds a handle.
#[test]
fn floating_bars_show_while_the_pointer_is_over() -> TestResult {
    let mut r = kde();
    r.scrollbar.overlay_mode = true;
    let mut window = Window::new(
        area(
            &r,
            WidgetState::NONE,
            Scroll::Vertical,
            Size::new(100.0, 1000.0),
        )?,
        WINDOW,
    )?;
    let view = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no view")?
        .bounds();
    assert_eq!(view.size(), Size::new(200.0, 200.0));
    let handle = |window: &mut Window<'_>, cursor| {
        let _ = redraw(window, cursor);
        let shot = window.shot(1.0);
        window.pixel(&shot, 1.0, 190, 20)
    };
    assert!(same(handle(&mut window, at(250.0, 250.0)), Some([255; 3])));
    assert!(!same(handle(&mut window, at(50.0, 50.0)), Some([255; 3])));
    let _ = press(&mut window, 190.0, 20.0);
    assert!(
        !same(handle(&mut window, at(250.0, 250.0)), Some([255; 3])),
        "held"
    );
    Ok(())
}

/// Every bundled preset's scroll area maps, in either view.
#[test]
fn every_preset_maps_its_scroll_area() -> TestResult {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
                if let Err(error) = scroll_look(&r, view) {
                    return Err(format!("{preset:?}: {error:?}").into());
                }
            }
        }
    }
    Ok(())
}
