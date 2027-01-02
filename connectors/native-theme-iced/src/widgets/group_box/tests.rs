use std::cell::Cell;
use std::rc::Rc;

use iced_core::{keyboard, widget};
use iced_widget::Space;
use native_theme::{Edges, Preset, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::{held_key, key_event, near, not_static_noto_sans, over};
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

/// The title of the group box second in `window`'s column.
fn title_of(window: &Window<'_>) -> Option<Rectangle> {
    let boxed = Layout::new(&window.node).children().nth(1)?;
    Some(boxed.children().nth(1)?.bounds())
}

/// The release of `key`.
fn released(key: keyboard::Key) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        modified_key: key.clone(),
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::default(),
        key,
    })
}

/// The box of `group_box(r, title, ..)` round a content 100 x 18, the
/// content's and the title's, laid out in a wide window.
fn laid(
    r: &ResolvedTheme,
    title: Option<&'static str>,
) -> Result<(Rectangle, Rectangle, Option<Rectangle>), Box<dyn std::error::Error>> {
    let content = Space::new()
        .width(Length::Fixed(100.0))
        .height(Length::Fixed(18.0));
    let element: El<'_> = group_box(r, WidgetState::NONE, title, content)?;
    let window = Window::new(element, Size::new(400.0, 200.0))?;
    let outer = Layout::new(&window.node);
    let mut parts = outer.children().map(|part| part.bounds());
    let content = parts.next().ok_or("no content laid")?;
    Ok((outer.bounds(), content, parts.next()))
}

/// kde-breeze's group box of a content 18 high (K113, K114): 1 + 5 + 18 +
/// 10 + 18 + 7 + 1 high, the content 34 below its top and 8 in from its left.
#[test]
fn group_box_vector_60() -> TestResult {
    let (outer, content, title) = laid(&kde(), Some("Title"))?;
    let title = title.ok_or("no title laid")?;
    assert_eq!(outer.height, 60.0);
    assert_eq!((content.x, content.y), (8.0, 34.0));
    assert_eq!((title.y, title.height), (6.0, 18.0));
    Ok(())
}

/// A group box that can be checked, `checked`, of one check box named
/// "inside", enabled where the content is, between two fields of its window.
fn checkable(
    r: &ResolvedTheme,
    checked: bool,
    asked: &Rc<Cell<Option<bool>>>,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let field = |id: &'static str| -> Mapped<El<'static>> {
        Ok(crate::widgets::TextField::new(r, "", "")?
            .id(widget::Id::new(id))
            .width(80.0)
            .on_input(|_| ())
            .into())
    };
    let inside = |enabled: bool| -> Mapped<El<'static>> {
        let label = iced_widget::text("Inside");
        Ok(Checkbox::new(r, label, Checked::Off)?
            .id(widget::Id::new("inside"))
            .on_toggle_maybe(enabled.then_some(|_| ()))
            .into())
    };
    let (on, off) = (inside(true)?, inside(false)?);
    let asked = Rc::clone(asked);
    let boxed = group_box_checkable(
        r,
        "&Checkable",
        checked,
        Some(move |to| asked.set(Some(to))),
        |enabled| if enabled { on } else { off },
    )?;
    let column = iced_widget::Column::with_children(vec![field("before")?, boxed, field("after")?]);
    let scaled = crate::widgets::window_scale(Some(1.0), column);
    Ok(Window::new(scaled, Size::new(400.0, 200.0))?)
}

/// K1177: a checked box stands in the Tab order before its content and the
/// content before what follows; an unchecked one stays in it, its content
/// disabled and out of it.
#[test]
fn a_checkable_group_boxs_content_is_disabled_while_unchecked() -> TestResult {
    let asked = Rc::new(Cell::new(None));
    for (checked, stops) in [(true, 4), (false, 3)] {
        let mut window = checkable(&kde(), checked, &asked)?;
        let mut count = widget::operation::focusable::count();
        window.operate(&mut widget::operation::black_box(&mut count));
        let widget::operation::Outcome::Some(count) = Operation::finish(&count) else {
            return Err("no count".into());
        };
        assert_eq!(count.total, stops, "checked: {checked}");
        window.focus("before");
        window.operate_chained(widget::operation::focusable::focus_next());
        // The check box itself, which has no id.
        assert_eq!(window.focused(), None, "checked: {checked}");
        window.operate_chained(widget::operation::focusable::focus_next());
        let next = if checked { "inside" } else { "after" };
        assert_eq!(window.focused(), Some(widget::Id::new(next)));
    }
    Ok(())
}

/// A click on the title, Space on the focused box and Alt with the title's
/// letter (K619) each publish the message, which asks for the other state;
/// the letter gives the box the focus.
#[test]
fn a_checkable_group_box_toggles_by_its_title() -> TestResult {
    let asked = Rc::new(Cell::new(None));
    for checked in [true, false] {
        let mut window = checkable(&kde(), checked, &asked)?;
        assert_eq!(asked.take(), Some(!checked), "the message's state");
        let title = title_of(&window).ok_or("no title")?;
        let over = mouse::Cursor::Available(title.center());
        let clicked: usize = [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ]
        .into_iter()
        .map(|event| window.event(Event::Mouse(event), over).published)
        .sum();
        assert_eq!(clicked, 1, "a click");
        window.focus("after");
        let alt = held_key(
            keyboard::Key::Character("c".into()),
            None,
            false,
            keyboard::Modifiers::ALT,
        );
        let handled = window.event(alt, mouse::Cursor::Unavailable);
        assert!(handled.captured, "the letter is used up");
        assert_eq!(handled.published, 1, "the letter");
        let space = || keyboard::Key::Named(keyboard::key::Named::Space);
        let spaced: usize = [key_event(space(), None, false), released(space())]
            .into_iter()
            .map(|event| window.event(event, mouse::Cursor::Unavailable).published)
            .sum();
        assert_eq!(spaced, 1, "Space on the box");
    }
    Ok(())
}

/// kde-breeze's checkable title: the check box and the letters, together
/// centred, in the room a title without one has, 18 high and 6 below the
/// box's top (K113); a disabled box's content and check box are disabled,
/// and it takes no letter.
#[test]
fn a_checkable_title_stands_as_a_title_does() -> TestResult {
    let r = kde();
    let asked = Rc::new(Cell::new(None));
    let window = checkable(&r, true, &asked)?;
    let title = title_of(&window).ok_or("no title")?;
    let boxed = Layout::new(&window.node)
        .children()
        .nth(1)
        .ok_or("no group box")?;
    let outer = boxed.bounds();
    assert_eq!((title.y - outer.y, title.height), (6.0, 18.0));
    assert!((title.center_x() - outer.center_x()).abs() <= 0.5);
    let mut given = None;
    let none: Option<fn(bool)> = None;
    let off: El<'_> = group_box_checkable(&r, "&Off", true, none, |enabled| {
        given = Some(enabled);
        El::from(Space::new())
    })?;
    assert_eq!(given, Some(false));
    let scaled = crate::widgets::window_scale(Some(1.0), off);
    let mut window = Window::new(scaled, Size::new(400.0, 200.0))?;
    let alt = held_key(
        keyboard::Key::Character("o".into()),
        None,
        false,
        keyboard::Modifiers::ALT,
    );
    let handled = window.event(alt, mouse::Cursor::Unavailable);
    assert_eq!((handled.captured, handled.published), (false, 0));
    Ok(())
}

/// A disabled group box is kde-breeze's with `DISABLED` (K222): its fill, its
/// line and its title's colour, its parts where the enabled one's are.
#[test]
fn a_disabled_group_box_asks_every_part_so() -> TestResult {
    let r = kde();
    let state = WidgetState::DISABLED;
    let space = || Space::new().width(100.0).height(18.0);
    let element: El<'_> = group_box(&r, state, Some("HHHH"), space())?;
    let mut window = Window::new(element, Size::new(400.0, 200.0))?;
    let bounds = window.node.bounds();
    let title = Layout::new(&window.node)
        .children()
        .nth(1)
        .ok_or("no title laid")?
        .bounds();
    assert_eq!((bounds, Some(title)), {
        let enabled: El<'_> = group_box(&r, WidgetState::NONE, Some("HHHH"), space())?;
        let enabled = Window::new(enabled, Size::new(400.0, 200.0))?;
        let outer = Layout::new(&enabled.node);
        (outer.bounds(), outer.children().nth(1).map(|n| n.bounds()))
    });
    let part = r.group_box.container(state);
    let fill = crate::fill_of(&part, "fill")?.ok_or("no fill")?;
    let line = crate::stroke_color_of(&part).ok_or("no line")?;
    let ink = crate::text_color_of(&r.group_box.title(state)).ok_or("no title colour")?;
    let pixels = window.shot(1.0);
    let at = |x: f32, y: f32| window.pixel(&pixels, 1.0, x as u32, y as u32);
    let inside = over(iced_core::Color::WHITE, fill);
    assert!(near(at(4.0, bounds.center_y()), inside, 1.0), "the fill");
    let edge = at(0.0, bounds.center_y());
    assert!(near(edge, over(inside, line), 2.0), "the line: {edge:?}");
    let ink = over(inside, ink);
    let covered = (title.x as u32..(title.x + title.width) as u32)
        .flat_map(|x| (title.y as u32..(title.y + title.height) as u32).map(move |y| (x, y)))
        .any(|(x, y)| near(window.pixel(&pixels, 1.0, x, y), ink, 8.0));
    assert!(covered, "no pixel of the title in {ink:?}");
    Ok(())
}

/// Without a title kde-breeze's padding goes round all four sides: 7 inside
/// the line of 1.
#[test]
fn group_box_without_title_pads_all_four() -> TestResult {
    let (outer, content, title) = laid(&kde(), None)?;
    assert_eq!(title, None);
    assert_eq!(
        content,
        Rectangle::new(Point::new(8.0, 8.0), Size::new(100.0, 18.0))
    );
    assert_eq!(outer.size(), Size::new(116.0, 34.0));
    Ok(())
}

/// The title stands at the side the theme names, `title_padding` inside the
/// line, and mirrored from right to left, its two side paddings swapped with
/// it.
#[test]
fn group_box_title_at_three_places() -> TestResult {
    let mut r = kde();
    r.group_box.title_padding = Some(Edges {
        top: 5.0,
        right: 4.0,
        bottom: 10.0,
        left: 1.0,
    });
    for (direction, before, after) in [(Direction::Ltr, 2.0, 5.0), (Direction::Rtl, 5.0, 2.0)] {
        r.context.direction = direction;
        for align in [
            None,
            Some(TitleAlign::Start),
            Some(TitleAlign::Center),
            Some(TitleAlign::End),
        ] {
            r.group_box.title_align = align;
            let (outer, _, title) = laid(&r, Some("Title"))?;
            let title = title.ok_or("no title laid")?;
            let free = outer.width - before - after - title.width;
            let rtl = direction == Direction::Rtl;
            let x = match align {
                Some(TitleAlign::Center) => before + free / 2.0,
                Some(TitleAlign::End) if rtl => before,
                Some(TitleAlign::End) => before + free,
                _ if rtl => before + free,
                _ => before,
            };
            assert!(
                (title.x - x).abs() < 0.01,
                "{direction:?} {align:?}: {} for {x}",
                title.x
            );
            assert_eq!(title.y, 6.0, "{direction:?} {align:?}");
        }
    }
    Ok(())
}

/// Under `TitlePlacement::Above` the title stands on top of the frame,
/// `title_padding.left` from its side (the right one from right to left), and
/// the frame begins `title_padding.bottom` under it, over its foot where that
/// is negative; the frame is as high as one without a title. Unread the title
/// would stand in the frame.
#[test]
fn a_title_stands_on_top_of_the_frame() -> TestResult {
    let mut r = kde();
    r.group_box.title_align = Some(TitleAlign::Start);
    r.group_box.title_placement = Some(TitlePlacement::Above);
    let (bare, ..) = laid(&r, None)?;
    for (left, bottom) in [(13.0, 0.0), (11.0, -2.0)] {
        r.group_box.title_padding = Some(Edges {
            top: 5.0,
            right: 0.0,
            bottom,
            left,
        });
        for direction in [Direction::Ltr, Direction::Rtl] {
            r.context.direction = direction;
            let (outer, frame, title) = laid(&r, Some("Title"))?;
            let title = title.ok_or("no title laid")?;
            let what = format!("{left}, {bottom}, {direction:?}");
            assert_eq!(title.y, outer.y, "{what}");
            assert_eq!(frame.y, outer.y + title.height + bottom, "{what}");
            assert_eq!(frame.height, bare.height, "{what}");
            let from_side = match direction {
                Direction::Rtl => frame.x + frame.width - title.x - title.width,
                Direction::Ltr => title.x - frame.x,
            };
            assert!((from_side - left).abs() < 0.01, "{what}: {from_side}");
        }
    }
    Ok(())
}

/// A title the theme gives neither a side nor a padding is the first line
/// inside the container's padding, the content directly under it.
#[test]
fn a_title_without_align_or_padding() -> TestResult {
    let mut r = kde();
    r.group_box.title_align = None;
    r.group_box.title_padding = None;
    let (_, content, title) = laid(&r, Some("Title"))?;
    let title = title.ok_or("no title laid")?;
    assert_eq!((title.x, title.y), (8.0, 8.0));
    assert_eq!((content.x, content.y), (8.0, 26.0));
    Ok(())
}

const LONG: &str = "A title longer than the hundred pixels of the content under it";

/// A title wider than the content widens the box.
#[test]
fn a_long_title_widens_the_box() -> TestResult {
    let (outer, _, title) = laid(&kde(), Some(LONG))?;
    let title = title.ok_or("no title laid")?;
    assert!(title.width > 100.0, "{title:?}");
    assert!(title.x >= 2.0 && title.x + title.width <= outer.width - 2.0);
    Ok(())
}

/// A title wider than its room ends in "…" inside the line: on the line and
/// past it every pixel is the one a box of a short title draws, in both
/// reading directions, at text scale 1 and 2, in the theme's box and in
/// `iced_aw`'s frame; the theme's box's right line and past it only where
/// the face is static Noto Sans Regular.
#[test]
fn a_title_too_long_ends_inside_the_line() -> TestResult {
    let mut cases = vec![Preset::KdeBreeze];
    if cfg!(feature = "iced_aw") {
        cases.push(Preset::Ios13);
    }
    for preset in cases {
        // In Noto Sans kde-breeze's shortened title leaves the box as wide
        // as a short title's, 136 at 1; in another face it may widen it by
        // a fraction (DejaVu Sans: 138.78), and no pixel of the two boxes
        // can be compared past it.
        let face = match preset {
            Preset::KdeBreeze => not_static_noto_sans()?,
            _ => None,
        };
        for (direction, scale) in [
            (Direction::Ltr, 1.0),
            (Direction::Ltr, 2.0),
            (Direction::Rtl, 1.0),
            (Direction::Rtl, 2.0),
        ] {
            let context = ThemeContext::light()
                .with_direction(direction)
                .with_text_scale(scale);
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let size = Size::new(160.0, 100.0);
            let drawn = |title: &'static str| -> Result<_, Box<dyn std::error::Error>> {
                let content = Space::new()
                    .width(Length::Fixed(120.0))
                    .height(Length::Fixed(20.0));
                let boxed: El<'_> = group_box(&r, WidgetState::NONE, Some(title), content)?;
                // Room past the box on each side, where nothing may be drawn.
                let element = iced_widget::container(boxed).padding([0.0, 10.0]).into();
                let mut window = Window::new(element, size)?;
                let bounds = Layout::new(&window.node)
                    .children()
                    .next()
                    .map(|child| child.bounds())
                    .ok_or("no box")?;
                let shot = window.shot(1.0);
                Ok((window, shot, bounds))
            };
            let what = format!("{preset:?} {direction:?} x{scale}");
            let (long, long_shot, outer) = drawn(LONG)?;
            let (short, short_shot, short_outer) = drawn("T")?;
            assert_eq!(outer.height, short_outer.height, "{what}");
            assert!(outer.x + outer.width <= size.width, "{what}: {outer:?}");
            // iced_aw's frame stands in an outset of its own, 5 px.
            let line = if preset == Preset::KdeBreeze {
                1.0
            } else {
                8.0
            };
            let edges = [
                (false, 0, (outer.x + line) as u32, 0.0),
                (
                    true,
                    (outer.x + outer.width - line) as u32,
                    size.width as u32,
                    outer.width - short_outer.width,
                ),
            ];
            for (right, from, to, moved) in edges {
                if let Some(reason) = &face
                    && right
                {
                    println!("skipped: {what}, the right line and past it: {reason}");
                    continue;
                }
                for x in from..to {
                    for y in 0..size.height as u32 {
                        let other = (x as f32 - moved) as u32;
                        assert_eq!(
                            long.pixel(&long_shot, 1.0, x, y),
                            short.pixel(&short_shot, 1.0, other, y),
                            "{what}: {x}, {y}"
                        );
                    }
                }
            }
            let inside = (outer.x as u32 + 10..(outer.x + outer.width) as u32 - 10).any(|x| {
                (0..size.height as u32).any(|y| {
                    long.pixel(&long_shot, 1.0, x, y)
                        .is_some_and(|[red, ..]| red < 100)
                })
            });
            assert!(inside, "{what}: no title drawn");
        }
    }
    Ok(())
}

/// A content that fills its room fills the box.
#[test]
fn a_filling_content_fills_the_box() -> TestResult {
    let content = Space::new().width(Length::Fill).height(Length::Fill);
    let element: El<'_> = group_box(&kde(), WidgetState::NONE, Some("Title"), content)?;
    let window = Window::new(element, Size::new(300.0, 200.0))?;
    let outer = Layout::new(&window.node).bounds().size();
    assert_eq!(outer, Size::new(300.0, 200.0));
    Ok(())
}

/// The box of a theme that states no group box: `iced_aw`'s frame, its line
/// beside the title, with the `iced_aw` feature, and nothing drawn round the
/// content without it.
#[test]
fn an_unstated_group_box_draws_as_the_feature_gives_it() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    for title in [Some(""), None] {
        let content = Space::new()
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(40.0));
        let element: El<'_> = group_box(&r, WidgetState::NONE, title, content)?;
        let mut window = Window::new(element, Size::new(200.0, 100.0))?;
        let shot = window.shot(1.0);
        let mut colours: Vec<_> = shot.as_chunks::<4>().0.iter().collect();
        colours.sort_unstable();
        colours.dedup();
        assert_eq!(colours.len() > 1, cfg!(feature = "iced_aw"), "{title:?}");
    }
    Ok(())
}

/// A theme that states no `group_box.title` has the title, one read with
/// mnemonics too, in its body text, pixel for pixel.
#[test]
fn a_title_is_the_body_s_where_the_theme_states_none() -> TestResult {
    let shot = |element: El<'_>| -> Result<Vec<u8>, String> {
        Ok(Window::new(element, Size::new(200.0, 100.0))?.shot(1.0))
    };
    let content = || Space::new().width(100.0).height(40.0);
    for preset in [Preset::Ios13, Preset::Material3] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        let state = WidgetState::NONE;
        let body = TextLine::new(&r, &r.typography.body, "Title");
        let want = shot(titled(&r, state, Some(body.into()), content().into())?)?;
        let plain = shot(group_box(&r, state, Some("Title"), content())?)?;
        assert!(plain == want, "{preset:?}");
        let marked = shot(group_box_mnemonic(&r, state, "Title", content())?)?;
        assert!(marked == want, "{preset:?}, with mnemonics");
    }
    Ok(())
}

/// Below scale 1 a container `part_box` draws is cut to its own device
/// span (rule CHILD; review 29, S1): kde-breeze's group box without a
/// title, its line 1 wide `Center` with no margin, at x 21 at 0.75 lays
/// T's band on 15.625 to 16.625 where the span starts on r(15.75) = 16, so
/// column 15 keeps the window's white and column 16 holds the line.
#[test]
fn a_containers_pen_below_a_pixel_is_cut_to_its_span() -> TestResult {
    let content = Space::new()
        .width(Length::Fixed(60.0))
        .height(Length::Fixed(40.0));
    let r = kde();
    let boxed: El<'_> = group_box(&r, WidgetState::NONE, None, content)?;
    let framed = iced_widget::container(boxed).padding(21.0);
    let scale = 0.75;
    let mut window = Window::new(
        crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, framed),
        Size::new(160.0, 120.0),
    )?;
    let shot = window.shot(scale);
    let row = (scale * 45.0) as u32;
    assert_eq!(
        window.pixel(&shot, scale, 15, row),
        Some([255; 3]),
        "column 15"
    );
    assert_ne!(
        window.pixel(&shot, scale, 16, row),
        Some([255; 3]),
        "column 16"
    );
    Ok(())
}
