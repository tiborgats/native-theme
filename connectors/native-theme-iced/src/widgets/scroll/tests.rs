use iced_core::time::Instant;
use iced_widget::Space;
use native_theme::{MotionPreference, Preset, StrokeAlign, ThemeContext, ThemePatch};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Timed, Window, assert_between, kde};

const ID: &str = "area";
const WINDOW: Size = Size::new(300.0, 300.0);

mod ends;
mod floating;
mod painted_width;
mod reveal;
mod shadow;
mod widths;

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
    // The handle 194 × 200 / 1000 = 38.8 long, 3 from the top of the groove
    // (kde-more.md K300), 179 to 200 across; held 20 down it and moved 100
    // lower: 100 of its 155.2 of travel, 515 of the 800 to scroll.
    assert_eq!(press(&mut window, 190.0, 20.0), 0);
    assert_eq!(move_to(&mut window, 190.0, 120.0), 0);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 515.0)));
    assert_eq!(redraw(&mut window, at(190.0, 120.0)), 1);
    assert_eq!(redraw(&mut window, at(190.0, 120.0)), 0);
    Ok(())
}

/// A handle pressed and moved across the bar alone keeps the content's
/// offset as it was at each of 400 offsets, as Qt's bar takes its value
/// from the place along it alone (review 27, S1). A guard: iced reports the
/// translation rounded to whole pixels and the handle is placed from it,
/// so the offset worked out again from the handle's place comes back
/// within a hair of that whole number and is shown at it; the arithmetic
/// before S1 passes this too.
#[test]
fn a_move_across_a_held_handle_keeps_the_offset() -> TestResult {
    use iced_core::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
    let r = kde();
    let content = Size::new(100.0, 1237.0);
    let mut window = Window::new(
        area(&r, WidgetState::UNFOCUSED_VIEW, Scroll::Vertical, content)?,
        WINDOW,
    )?;
    let _ = redraw(&mut window, mouse::Cursor::Unavailable);
    let (reach, length) = (content.height - 200.0, 200.0 * 200.0 / content.height);
    for k in 0..400_u16 {
        let y = f32::from(k) + 0.5;
        window.operate(&mut scroll_to(
            widget::Id::new(ID),
            AbsoluteOffset {
                x: None,
                y: Some(y),
            },
        ));
        let _ = redraw(&mut window, mouse::Cursor::Unavailable);
        let before = offset(&mut window, ID).ok_or("no offset")?;
        let middle = (200.0 - length) * y / reach + length / 2.0;
        let _ = press(&mut window, 190.0, middle);
        let _ = move_to(&mut window, 187.0, middle);
        release(&mut window, 187.0, middle);
        assert_eq!(offset(&mut window, ID), Some(before), "at {y}");
    }
    Ok(())
}

/// kde-breeze's handle (U38 to U40): its share of the 200 px groove but 3
/// at either end (kde-more.md K300), the view a quarter, a half and nine
/// tenths of the content, and at least 20 (`scrollbar.min_thumb_length`)
/// for content 100 times the view; at the first offset at the start of
/// those 194, at the last at their end; 8 wide, 7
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
        (800.0, 48.5),
        (400.0, 97.0),
        (2000.0 / 9.0, 174.6),
        (20_000.0, 20.0),
    ] {
        let size = Size::new(200.0, content);
        for (offset, start) in [(0.0, 3.0), (content - 200.0, 197.0 - length)] {
            let widths = ours.look.at_rest();
            let bars = ours.bars(area, view, size, Vector::new(0.0, offset), widths);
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
    // On the groove at 150: the middle of the handle, 38.8 long, there, its
    // start 127.6 of 155.2 on its way.
    let _ = press(&mut window, 190.0, 150.0);
    assert_eq!(offset(&mut window, ID), Some(Vector::new(0.0, 658.0)));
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

/// In a disabled view the groove, its line and the handle are the theme's
/// answers for `DISABLED`, the handle's with `HOVER_WITHIN` and `HOVER`
/// under the pointer; no press, drag or turn of the wheel moves it, and
/// each goes on to what lies round it.
#[test]
fn a_disabled_views_bars_are_asked_so() -> TestResult {
    use crate::widgets::drop_down::tests::{near, over};
    let r = kde();
    let disabled = WidgetState::DISABLED;
    let handle = |flags: WidgetState| {
        let query = StyleQuery::new(flags).orientation(Orientation::Vertical);
        crate::fill_of(&r.scrollbar.thumb(query), "fill")
    };
    let track = r
        .scrollbar
        .track(StyleQuery::new(disabled).orientation(Orientation::Vertical));
    let groove = over(
        Color::WHITE,
        crate::fill_of(&track, "fill")?.unwrap_or(Color::TRANSPARENT),
    );
    for (cursor, flags) in [
        ((50.0, 50.0), disabled),
        ((190.0, 150.0), disabled | WidgetState::HOVER_WITHIN),
        (
            (190.0, 20.0),
            disabled | WidgetState::HOVER_WITHIN | WidgetState::HOVER,
        ),
    ] {
        let mut window = Window::new(
            area(&r, disabled, Scroll::Vertical, Size::new(100.0, 1000.0))?,
            WINDOW,
        )?;
        let _ = press(&mut window, cursor.0, cursor.1);
        let _ = move_to(&mut window, cursor.0, cursor.1);
        let _ = redraw(&mut window, at(cursor.0, cursor.1));
        let shot = window.shot(1.0);
        let want = over(groove, handle(flags)?.ok_or("no handle")?);
        let got = window.pixel(&shot, 1.0, 190, 20);
        assert!(near(got, want, 1.0), "{flags:?}: {got:?} not {want:?}");
        let turned = window.event(
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, y: -3.0 },
            }),
            at(cursor.0, cursor.1),
        );
        assert!(!turned.captured);
        let _ = move_to(&mut window, 190.0, 150.0);
        assert_eq!(offset(&mut window, ID), Some(Vector::ZERO));
    }
    Ok(())
}

/// A list, a table and a side bar of `r`, `enabled` or not, of `rows` rows
/// of what `row` gives, each with its name and the part its frame is.
fn views(
    r: &ResolvedTheme,
    enabled: bool,
    rows: usize,
    row: impl Fn() -> El<'static>,
) -> Result<[(&'static str, El<'static>, native_theme::PartStyle); 3], crate::Unmapped> {
    use crate::widgets::{Column, List, ListRow, SideBar, Table};
    let flags = asked(enabled);
    let listed = || (0..rows).map(|_| ListRow::new(row()));
    Ok([
        (
            "list",
            List::new(r, listed(), None, |_| ())?
                .height(Length::Fixed(200.0))
                .enabled(enabled)
                .into(),
            r.list.container(flags),
        ),
        (
            "table",
            Table::new(
                r,
                vec![Column::new(row()).width(Length::Fixed(150.0))],
                (0..rows).map(|_| vec![row()]).collect(),
                None,
                |_| (),
            )?
            .height(Length::Fixed(200.0))
            .enabled(enabled)
            .into(),
            r.list
                .container(crate::widgets::table::table_query(flags, false)),
        ),
        (
            "side bar",
            SideBar::new(r, listed(), rows, |_| ())?
                .width(Length::Fixed(200.0))
                .enabled(enabled)
                .into(),
            r.sidebar.container(flags),
        ),
    ])
}

/// What an operation meets: the view and the translation of the first
/// scrollable, the containers' ids and how many widgets take the focus.
#[derive(Default)]
struct Met {
    area: Option<(Rectangle, Vector)>,
    ids: Vec<widget::Id>,
    stops: usize,
}

impl Operation for Met {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&widget::Id>, _bounds: Rectangle) {
        self.ids.extend(id.cloned());
    }

    fn scrollable(
        &mut self,
        _id: Option<&widget::Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrolled,
    ) {
        self.area.get_or_insert((bounds, translation));
    }

    fn focusable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        _state: &mut dyn Focusable,
    ) {
        self.stops += 1;
    }
}

fn met(window: &mut Window<'_>) -> Met {
    let mut met = Met::default();
    window.operate(&mut met);
    met
}

/// A disabled list, table and side bar whose rows overflow draw the groove
/// and the handle as the theme answers for `DISABLED`, the handle's not what
/// it answers in an enabled view, and no turn of the wheel over them moves
/// the rows or is kept from what lies round them.
#[test]
fn a_disabled_view_s_bar_is_the_disabled_one() -> TestResult {
    use crate::widgets::drop_down::tests::{near, over};
    let r = kde();
    let vertical = |flags| StyleQuery::new(flags).orientation(Orientation::Vertical);
    let fill = |part: native_theme::PartStyle| crate::fill_of(&part, "fill");
    let disabled = WidgetState::DISABLED;
    let handle = fill(r.scrollbar.thumb(vertical(disabled)))?.ok_or("no handle")?;
    for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
        assert_ne!(fill(r.scrollbar.thumb(vertical(view)))?, Some(handle));
    }
    let row = || Space::new().width(100.0).height(20.0).into();
    for (name, view, frame) in views(&r, false, 40, row)? {
        let mut window = Window::new(view, WINDOW)?;
        let _ = redraw(&mut window, mouse::Cursor::Unavailable);
        let (area, _) = met(&mut window).area.ok_or("no scroll area")?;
        let x = (area.x + area.width + 10.0) as u32;
        let shot = window.shot(1.0);
        let under = over(Color::WHITE, fill(frame)?.unwrap_or(Color::TRANSPARENT));
        let track = fill(r.scrollbar.track(vertical(disabled)))?;
        let groove = over(under, track.unwrap_or(Color::TRANSPARENT));
        let foot = (area.y + area.height - 20.0) as u32;
        let got = window.pixel(&shot, 1.0, x, foot);
        assert!(near(got, groove, 1.0), "{name}: the groove {got:?}");
        let got = window.pixel(&shot, 1.0, x, (area.y + 20.0) as u32);
        let want = over(groove, handle);
        assert!(near(got, want, 1.0), "{name}: {got:?} not {want:?}");
        for over in [area.center(), Point::new(x as f32, area.center_y())] {
            let turned = window.event(
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x: 0.0, y: -3.0 },
                }),
                mouse::Cursor::Available(over),
            );
            assert!(!turned.captured, "{name}");
        }
        assert_eq!(met(&mut window).area, Some((area, Vector::ZERO)), "{name}");
    }
    Ok(())
}

/// The controls in a disabled list, table and side bar are no Tab stops and
/// take no focus; one that held it loses it with the next frame. An
/// operation that is not about the focus still reaches them: their ids and
/// the view's scroll position.
#[test]
fn a_disabled_view_s_controls_are_no_tab_stops() -> TestResult {
    use crate::widgets::TextField;
    use iced_core::widget::operation::focusable::focus_next;
    let r = kde();
    let field = || -> El<'static> {
        match TextField::new(&kde(), "", "") {
            Ok(field) => iced_widget::container(field.on_input(|_| ()).id("field").width(100.0))
                .id("round")
                .into(),
            Err(error) => iced_widget::text(format!("{error:?}")).into(),
        }
    };
    for ((name, enabled, _), (_, disabled, _)) in views(&r, true, 1, field)?
        .into_iter()
        .zip(views(&r, false, 1, field)?)
    {
        let mut window = Window::new(enabled, WINDOW)?;
        window.focus("field");
        assert_eq!(window.focused(), Some("field".into()), "{name}");
        window.rebuild(disabled);
        let _ = redraw(&mut window, mouse::Cursor::Unavailable);
        assert_eq!(window.focused(), None, "{name}: it keeps the focus");
        window.focus("field");
        window.operate_chained(focus_next());
        assert_eq!(window.focused(), None, "{name}: it takes the focus");
        let met = met(&mut window);
        assert_eq!(met.stops, 0, "{name}");
        assert!(met.area.is_some(), "{name}");
        assert!(met.ids.contains(&"round".into()), "{name}");
    }
    Ok(())
}

/// Disabling a list, a table or a side bar moves nothing in it, also where
/// the theme's disabled frame has another line.
#[test]
fn disabling_a_view_moves_nothing() -> TestResult {
    use native_theme::{ListRule, PartPatch, SidebarRule};
    let wide = || {
        let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
        PartPatch::new().stroke(Stroke::uniform_aligned(5.0, red, StrokeAlign::Inside))
    };
    let disabled = WidgetState::DISABLED;
    let patch = ThemePatch::new()
        .list(ListRule::new().states(disabled).container(wide()))
        .sidebar(SidebarRule::new().states(disabled).container(wide()));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    for (part, rest) in [
        (
            r.list.container(WidgetState::DISABLED),
            r.list.container(WidgetState::NONE),
        ),
        (
            r.sidebar.container(WidgetState::DISABLED),
            r.sidebar.container(WidgetState::NONE),
        ),
    ] {
        let lines = |part| Look::of(&part, "container", None).map(|look| look.line_sides());
        assert_ne!(lines(part)?, lines(rest)?, "the patch states another line");
    }
    let row = || Space::new().width(100.0).height(20.0).into();
    for ((name, enabled, _), (_, disabled, _)) in views(&r, true, 40, row)?
        .into_iter()
        .zip(views(&r, false, 40, row)?)
    {
        let area = |view| -> Result<_, Box<dyn std::error::Error>> {
            Ok(met(&mut Window::new(view, WINDOW)?).area)
        };
        assert_eq!(area(enabled)?, area(disabled)?, "{name}");
    }
    Ok(())
}

/// K199, K202 and K206 on the drawn handle: its fill fades over 100 ms as
/// the pointer enters the bar, as it goes on to the handle and as it
/// leaves; held, the handle keeps its look wherever the pointer is, and
/// fades off at the release; under less motion each change is at once.
#[test]
fn the_handle_fades_with_the_pointer() -> TestResult {
    let followed = |motion: MotionPreference| -> Result<Timed<'static>, _> {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        let inner = area(
            &r,
            WidgetState::UNFOCUSED_VIEW,
            Scroll::Vertical,
            Size::new(100.0, 1000.0),
        )?;
        Ok::<_, Box<dyn std::error::Error>>(Timed::new(inner, WINDOW)?)
    };
    let (off, groove, handle) = (at(50.0, 50.0), at(190.0, 150.0), at(190.0, 20.0));
    let px = (190, 20);
    let mut s = followed(MotionPreference::Full)?;
    let rest = s.at(0, off).px(px);
    assert_eq!(s.at(100, groove).px(px), rest, "the fade's start");
    assert!(s.redraw);
    let within = s.at(200, groove).px(px);
    assert!(!s.redraw, "nothing to draw further");
    let _ = s.at(300, handle);
    let hovered = s.at(400, handle).px(px);
    assert!(rest != within && within != hovered && rest != hovered);
    let _ = s.at(500, groove);
    assert_between(s.at(550, groove).px(px), hovered, within, 0.5, "to the bar");
    let _ = s.at(600, off);
    assert_between(s.at(650, off).px(px), within, rest, 0.5, "off the bar");

    let _ = s.at(700, handle);
    let _ = s.at(800, handle);
    let _ = press(&mut s.window, 190.0, 20.0);
    assert_eq!(s.at(900, handle).px(px), hovered, "held, its hovered fill");
    let _ = s.at(1000, off);
    assert_eq!(s.at(1100, off).px(px), hovered, "held, the pointer away");
    release(&mut s.window, 50.0, 50.0);
    assert_eq!(s.at(1200, off).px(px), hovered, "the fade's start");
    assert_eq!(s.at(1300, off).px(px), rest);

    for motion in [MotionPreference::None, MotionPreference::Reduced] {
        let mut s = followed(motion)?;
        assert_eq!(s.at(0, off).px(px), rest);
        assert_eq!(s.at(100, handle).px(px), hovered, "{motion:?}");
        assert!(!s.redraw);
        assert_eq!(s.at(200, off).px(px), rest, "{motion:?}");
    }
    Ok(())
}

/// K199: the handle's looks half-way through each of its fades, as
/// [`ScrollLook::thumb`] gives them: the fill between the two states the
/// fade goes between, straight onto the handle the mean of the four
/// corners of the pointer's two flags; the line of an unfocused view on
/// the way to the hovered one weighing `scrollbar.idle_line_weight` of its
/// share.
#[test]
fn the_handle_fades_on_its_three_flags() -> TestResult {
    let r = kde();
    let focused = scroll_look(&r, WidgetState::NONE)?;
    let unfocused = scroll_look(&r, WidgetState::UNFOCUSED_VIEW)?;
    let vertical = |flags| StyleQuery::new(flags).orientation(Orientation::Vertical);
    let fill = |flags| match r.scrollbar.thumb(vertical(flags)).fill {
        Paint::Solid(color) => Ok(color),
        _ => Err("no solid fill"),
    };
    let line = |flags| match r.scrollbar.thumb(vertical(flags)).stroke {
        Stroke::Uniform { color, .. } => Ok(color),
        _ => Err("no uniform line"),
    };
    let mix = native_theme::Color::mix_weighted_srgb;
    let start = Instant::now();
    // The look half-way from `from` to `to`, each a look and the pointer's
    // index.
    let half = |from: (&ScrollLook, usize), to: (&ScrollLook, usize)| {
        let (bar, part) = match &to.0.bars[0] {
            bar @ BarLook {
                fades: Some(part), ..
            } => (bar, part),
            _ => return Err("no fades"),
        };
        let mut fades = Fades::default();
        let _ = fades.frame(&part.runs, from.0.thumb_state(from.1), start);
        let later = start + std::time::Duration::from_millis(200);
        for ms in [0, 50] {
            let now = later + std::time::Duration::from_millis(ms);
            let _ = fades.frame(&part.runs, to.0.thumb_state(to.1), now);
        }
        let ways = (&fades, &PartFade::default());
        to.0.thumb(bar, to.1, ways).ok_or("no handle")
    };
    let close = |got: Option<Color>, want: native_theme::Color, what: &str| {
        let got = got.map(|c| [c.r, c.g, c.b, c.a]);
        assert!(
            got.is_some_and(|got| got
                .into_iter()
                .zip([want.r, want.g, want.b, want.a])
                .all(|(got, want)| (got - want).abs() < 1e-3)),
            "{what}: {got:?}, expected {want:?}"
        );
    };
    let line_of = |look: &Look| match look.border() {
        border if border.width > 0.0 => Some(border.color),
        _ => None,
    };
    let (none, within, hover, idle) = (
        WidgetState::NONE,
        WidgetState::HOVER_WITHIN,
        WidgetState::HOVER,
        WidgetState::UNFOCUSED_VIEW,
    );

    let groove = half((&focused, 0), (&focused, 1))?;
    let want = mix(&[(fill(none)?, 0.5), (fill(within)?, 0.5)]);
    close(groove.fill(), want, "onto the bar");
    close(line_of(&groove), line(none)?, "its line stays");

    let handle = half((&focused, 0), (&focused, 2))?;
    let want = mix(&[
        (fill(none)?, 0.25),
        (fill(within)?, 0.25),
        (fill(hover)?, 0.25),
        (fill(hover | within)?, 0.25),
    ]);
    close(handle.fill(), want, "straight onto the handle");

    let view = half((&unfocused, 1), (&focused, 1))?;
    let want = mix(&[(fill(within | idle)?, 0.5), (fill(within)?, 0.5)]);
    close(view.fill(), want, "the view takes the focus");

    let k = r.scrollbar.idle_line_weight.ok_or("no weight")?;
    let handle = half((&unfocused, 0), (&unfocused, 2))?;
    let want = mix(&[
        (line(idle)?, k / (1.0 + k)),
        (line(hover | within | idle)?, 1.0 / (1.0 + k)),
    ]);
    close(line_of(&handle), want, "the idle line weighs less");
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
    let [groove, ..] = scroll_look(&r, WidgetState::UNFOCUSED_VIEW)?.bars[0].at_rest();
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

/// The handle, 8 wide in the groove's 21 and of no stated margin, keeps off
/// the groove's line: one on the vertical groove's left side moves it half a
/// pixel right, to 6 from the right side, whose corners round or not (a line
/// that ends in a round one is drawn where the window's scale is stated), and
/// one of no width by nothing.
#[test]
fn the_handle_keeps_off_only_a_drawn_line() -> TestResult {
    let left = |width| native_theme::StrokeSide {
        width,
        paint: Paint::Solid(native_theme::Color::new(0.2, 0.3, 0.9, 1.0)),
    };
    let none = || native_theme::StrokeSide {
        width: 0.0,
        paint: Paint::None,
    };
    for (corners, width, margin) in [
        (None, 1.0, 6.0),
        (Some(4.0), 1.0, 6.0),
        (None, 0.0, 6.5),
        (Some(4.0), 0.0, 6.5),
    ] {
        let line = Stroke::sides(none(), none(), none(), left(width), StrokeAlign::Inside);
        let mut part = native_theme::PartPatch::new().stroke(line);
        if let Some(radius) = corners {
            part = part.corners(native_theme::Corners::uniform(radius));
        }
        let patch = ThemePatch::new().scrollbar(native_theme::ScrollbarRule::new().track(part));
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let look = scroll_look(&r, WidgetState::UNFOCUSED_VIEW)?;
        let what = format!("corners {corners:?}, a line of {width}");
        assert_eq!(look.bars[0].at_rest(), [21.0, 8.0, margin], "{what}");
        for track in &look.bars[0].tracks {
            assert_eq!(track.line_width(), width, "{what}");
        }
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

/// A handle of no stated fill (none of the presets') is in iced's own
/// scroller's colour while the pointer is over the area and off its bar.
#[test]
fn an_unstated_handle_is_iceds_own() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert!(r.scrollbar.overlay_mode);
    r.scrollbar.reveal = None;
    let mut look = scroll_look(&r, WidgetState::NONE)?;
    let unstated = Look::of(&PartStyle::default(), "scrollbar.thumb(NONE)", None)?;
    assert_eq!(unstated.fill(), None);
    for bar in look.bars.iter_mut() {
        bar.thumbs = std::array::from_fn(|_| unstated.clone());
    }
    let [_, handle, margin] = look.bars[0].at_rest();
    let area = scroll_with(
        look,
        Scroll::Vertical,
        Space::new().width(100.0).height(1000.0),
    )
    .width(200.0)
    .height(200.0);
    let mut window = Window::new(area.into(), WINDOW)?;
    let over = at(50.0, 50.0);
    let _ = redraw(&mut window, over);
    let shot = window.shot_under(1.0, over);
    let x = (200.0 - margin - handle / 2.0) as u32;
    let own = Theme::Light.extended_palette().background.strongest.color;
    let [red, green, blue, _] = own.into_rgba8();
    assert!(same(
        window.pixel(&shot, 1.0, x, 20),
        Some([red, green, blue])
    ));
    Ok(())
}

/// The floating bar of an inner area partly scrolled out of an outer one is
/// drawn in what the outer one shows of it alone: over the outer area,
/// where the inner one's upper part would stand, nothing is.
#[test]
fn a_nested_floating_bar_ends_at_the_outer_area() -> TestResult {
    let mut r = kde();
    r.scrollbar.overlay_mode = true;
    let framed = iced_widget::container(nested(&r)?).padding(40.0);
    let mut window = Window::new(framed.into(), WINDOW)?;
    let _ = window.event(
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -120.0 },
        }),
        at(50.0, 50.0),
    );
    assert_eq!(
        offset(&mut window, "outer"),
        Some(Vector::new(0.0, 120.0)),
        "the inner area's upper 20 are out of view"
    );
    let over_inner = at(60.0, 60.0);
    let _ = redraw(&mut window, over_inner);
    let shot = window.shot_under(1.0, over_inner);
    // The bar lies along the inner area's right edge, 40 + 150.
    let row = |y: u32| -> Vec<_> { (175..190).map(|x| window.pixel(&shot, 1.0, x, y)).collect() };
    let white = vec![Some([255; 3]); 15];
    assert_ne!(row(45), white, "the bar in the outer area's view");
    assert_eq!(row(30), white, "over the outer area");
    Ok(())
}

/// A list in an outer area, its head and its handle there out of the outer
/// one's view, and a table with both bars at their ends, its foot out of
/// it: nothing of the bars, of the square between them or of the frame is
/// drawn past the outer area, with standing bars and with floating ones, by
/// every preset, whether the frame is rounded (each part then cut to its
/// corners in a layer of its own) or square.
#[test]
fn a_nested_framed_views_bars_end_at_the_outer_area() -> TestResult {
    use crate::widgets::{Column, List, ListRow, Table};
    const OUTER: f32 = 120.0;
    const EDGE: f32 = 40.0;
    let mut rounded = 0;
    for preset in Preset::ALL {
        for overlay in [false, true] {
            let mut r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
            r.scrollbar.overlay_mode = overlay;
            r.scrollbar.reveal = None;
            for (head, turned) in [(true, -20.0), (false, 0.0)] {
                let what = format!("{preset:?}, overlay {overlay}, head {head}");
                let cell = || Space::new().width(20.0).height(20.0);
                let view: El<'_> = if head {
                    List::new(&r, (0..40).map(|_| ListRow::new(cell())), None, |_| ())?
                        .height(Length::Fixed(200.0))
                        .into()
                } else {
                    Table::new(
                        &r,
                        (0..2)
                            .map(|_| Column::new(cell()).width(Length::Fixed(200.0)))
                            .collect(),
                        (0..40)
                            .map(|_| vec![cell().into(), cell().into()])
                            .collect(),
                        None,
                        |_| (),
                    )?
                    .height(Length::Fixed(OUTER + 10.0))
                    .into()
                };
                let view = iced_widget::container(view).width(180.0);
                rounded += usize::from(
                    Look::of(
                        &r.list.container(crate::widgets::table::table_query(
                            WidgetState::NONE,
                            false,
                        )),
                        "list.container",
                        None,
                    )?
                    .radius()
                        > 0.0,
                );
                let outer = scroll(
                    &r,
                    WidgetState::UNFOCUSED_VIEW,
                    Scroll::Vertical,
                    iced_widget::column![view, Space::new().width(100.0).height(300.0)],
                )?
                .width(220.0)
                .height(OUTER)
                .id("outer");
                let framed = iced_widget::container(outer).padding(EDGE);
                let mut window = Window::new(framed.into(), WINDOW)?;
                let over = at(EDGE + 60.0, EDGE + 60.0);
                // Over the outer area alone, beside the list; the table to
                // its end both ways.
                let (delta, by) = if head {
                    ((0.0, turned), at(EDGE + 190.0, EDGE + 60.0))
                } else {
                    ((-9000.0, -9000.0), over)
                };
                let _ = window.event(
                    Event::Mouse(mouse::Event::WheelScrolled {
                        delta: mouse::ScrollDelta::Pixels {
                            x: delta.0,
                            y: delta.1,
                        },
                    }),
                    by,
                );
                assert_eq!(
                    offset(&mut window, "outer"),
                    Some(Vector::new(0.0, -turned)),
                    "{what}"
                );
                let _ = redraw(&mut window, over);
                let shot = window.shot_under(1.0, over);
                let row = |y: f32| -> Vec<_> {
                    (0..WINDOW.width as u32)
                        .map(|x| window.pixel(&shot, 1.0, x, y as u32))
                        .collect()
                };
                let white = vec![Some([255; 3]); WINDOW.width as usize];
                for past in 0..EDGE as u32 {
                    let past = past as f32;
                    assert_eq!(row(past), white, "{what}: {past}, over the outer area");
                    let under = EDGE + OUTER + past;
                    assert_eq!(row(under), white, "{what}: {under}, under it");
                }
                let seen = (0..OUTER as u32).any(|y| row(EDGE + y as f32) != white);
                assert!(seen, "{what}: the view");
            }
        }
    }
    assert!(rounded > 0, "no preset rounds the table's frame");
    Ok(())
}

/// Under the pointer, an area whose content fits it has no floating bar to
/// draw and makes no layer for one, which would stay empty and cut away
/// what the window draws after the area ([`Look::draws`]).
#[test]
fn no_floating_bar_makes_no_layer() -> TestResult {
    let mut r = kde();
    r.scrollbar.overlay_mode = true;
    let content = crate::widgets::text_field::tests::Swatch(100.0);
    let area = scroll(&r, WidgetState::NONE, Scroll::Vertical, El::new(content))?
        .width(200.0)
        .height(200.0);
    let mut window = Window::new(area.into(), WINDOW)?;
    let _ = redraw(&mut window, at(50.0, 50.0));
    assert_eq!(window.empty_clips(1.0)?, []);
    Ok(())
}

/// Every bundled preset's scroll area maps, in either view.
#[test]
fn every_preset_maps_its_scroll_area() -> TestResult {
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            for view in [
                WidgetState::NONE,
                WidgetState::UNFOCUSED_VIEW,
                WidgetState::DISABLED,
            ] {
                if let Err(error) = scroll_look(&r, view) {
                    return Err(format!("{preset:?}: {error:?}").into());
                }
            }
        }
    }
    Ok(())
}
