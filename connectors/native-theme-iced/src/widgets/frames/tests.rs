use std::cell::Cell;
use std::rc::Rc;

use iced_aw::date_picker::{Date, DatePicker};
use iced_core::layout::Layout;
use iced_core::{Event, Rectangle, Size, Vector, keyboard, mouse};
use iced_widget::Space;
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::{key_event, press, send};
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

/// The frame's line under kde-breeze: as wide as the theme's and in its
/// colour, where `iced_aw`'s own is of another colour.
#[test]
fn the_frame_draws_the_theme_s_line() -> TestResult {
    let r = kde();
    let frame: LabeledFrame<'static, (), Theme, iced::Renderer> = LabeledFrame::new(
        Space::new(),
        Space::new()
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(40.0)),
    );
    let native_theme::Stroke::Uniform { color, .. } =
        r.group_box.container(WidgetState::NONE).stroke
    else {
        return Err("no one line".into());
    };
    let [red, green, blue, _] = crate::mapping::to_color(color).into_rgba8();
    let mut window = Window::new(labeled_frame(&r, frame)?.into(), Size::new(160.0, 80.0))?;
    let size = Layout::new(&window.node).bounds().size();
    let shot = window.shot(1.0);
    let row = size.height as u32 / 2;
    let line: Vec<_> = (0..size.width as u32)
        .filter(|&x| window.pixel(&shot, 1.0, x, row) == Some([red, green, blue]))
        .collect();
    // Inside the frame's outset, `LabeledFrame`'s own 5.
    assert_eq!(line, [5, size.width as u32 - 6], "{size:?}");
    Ok(())
}

/// The slide bar takes the groove's fill, line and corners and the filled
/// part's fill, and its height where the application set none.
#[test]
fn the_slide_bar_is_the_groove() -> TestResult {
    let r = kde();
    let bar = || SlideBar::new(0.0..=1.0_f32, 0.5, |_| ());
    let track = r.slider.track(WidgetState::NONE);
    let ours = slide_bar(&r, bar())?;
    assert_eq!(ours.background, fill_of(&track, "track")?);
    assert_eq!(
        Some(ours.color),
        fill_of(&r.slider.active_track(WidgetState::NONE), "active")?
    );
    assert_eq!(ours.height, track.min_size[1].map(Length::Fixed));
    let (
        native_theme::Stroke::Uniform {
            width,
            color,
            align: native_theme::StrokeAlign::Center,
        },
        native_theme::CornerRadius::Uniform(radius),
    ) = (track.stroke.clone(), track.corners.radius)
    else {
        return Err("no one line or radius".into());
    };
    let fill = fill_of(&track, "track")?.ok_or("no fill")?;
    // The fill runs under half the line: the band's mean.
    let line = crate::toolkit::styles::composite_over(
        crate::mapping::to_color(color),
        fill.scale_alpha(0.5),
    );
    assert_eq!((ours.border_width, ours.border_color), (width, line));
    assert_eq!(ours.border_radius, radius);
    let ours = slide_bar(&r, bar().height(Some(Length::Fixed(30.0))))?;
    assert_eq!(ours.height, Some(Length::Fixed(30.0)));
    Ok(())
}

/// Under every preset the bar's line is the groove's, none where the theme
/// states none for it, where `iced_aw`'s own black line stood; there a line
/// the application gave the bar stays.
#[test]
fn a_groove_without_a_line_gives_the_slide_bar_none() -> TestResult {
    let mut without = 0;
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            let track = r.slider.track(WidgetState::NONE);
            let bar = slide_bar(&r, SlideBar::new(0.0..=1.0_f32, 0.5, |_| ()))?;
            if !track.stated.contains(PartStated::STROKE) {
                without += 1;
                assert_eq!(bar.border_width, 0.0, "{preset:?} {:?}", context.scheme);
                let red = Color::from_rgb(1.0, 0.0, 0.0);
                for (width, color) in [(2.0, Color::BLACK), (1.0, red)] {
                    let mut given = SlideBar::new(0.0..=1.0_f32, 0.5, |_| ());
                    (given.border_width, given.border_color) = (width, color);
                    let bar = slide_bar(&r, given)?;
                    assert_eq!((bar.border_width, bar.border_color), (width, color));
                }
            }
        }
    }
    assert!(without > 0, "a preset that states no line");
    Ok(())
}

/// The year, month and day each picker submitted last.
type Told = Rc<[Cell<Option<(i32, u32, u32)>>; 2]>;

/// Two pickers of one page, each with an underlay of its own, the one at
/// `open` shown, both first on 2024-06-15.
fn pickers(
    r: &ResolvedTheme,
    open: usize,
    told: &Told,
) -> Result<El<'static>, Box<dyn std::error::Error>> {
    let mut column = iced_widget::Column::new().spacing(20.0);
    for field in 0..2 {
        let told = Rc::clone(told);
        let underlay = Space::new()
            .width(Length::Fixed(100.0))
            .height(Length::Fixed(30.0));
        column = column.push(
            DatePicker::new(
                field == open,
                Date::from_ymd(2024, 6, 15),
                underlay,
                (),
                move |date| {
                    if let Some(told) = told.get(field) {
                        told.set(Some((date.year, date.month, date.day)));
                    }
                },
            )
            .style(aw::date_picker(r)?),
        );
    }
    Ok(column.into())
}

/// The open picker's submit button and its days, by row and column.
fn open_parts(window: &mut Window<'_>) -> Option<(Rectangle, Vec<Vec<Rectangle>>)> {
    let viewport = Rectangle::with_size(window.size);
    let mut overlay = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    )?;
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    let picker = Layout::new(&node).children().next()?;
    let mut parts = picker.children();
    let table = parts.next()?.children().nth(1)?.children().next()?;
    let submit = parts.nth(1)?.bounds();
    let days = table
        .children()
        .skip(1)
        .map(|row| row.children().map(|day| day.bounds()).collect())
        .collect();
    Some((submit, days))
}

/// Two pickers on one page each keep the date they were moved to: the one
/// shown moves by the keys and by a press on a day of another month, and
/// the other submits its own date. Left is the day before and Right the day
/// after in both reading directions, as the picker never mirrors.
#[test]
fn two_date_pickers_keep_their_own_dates() -> TestResult {
    for context in [
        ThemeContext::light(),
        ThemeContext::light().with_direction(native_theme::Direction::Rtl),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let told: Told = Rc::new([Cell::new(None), Cell::new(None)]);
        let [first, second] = &*told;
        let mut window = Window::new(pickers(&r, 0, &told)?, Size::new(600.0, 600.0))?;

        let (submit, days) = open_parts(&mut window).ok_or("no picker open")?;
        let thursday = days.get(2).and_then(|row| row.get(3)).ok_or("no day")?;
        press(&mut window, thursday.center());
        press(&mut window, submit.center());
        assert_eq!(first.take(), Some((2024, 6, 13)));
        for (named, day) in [
            (keyboard::key::Named::ArrowRight, 14),
            (keyboard::key::Named::ArrowLeft, 13),
        ] {
            let _ = send(
                &mut window,
                Event::Mouse(mouse::Event::CursorMoved {
                    position: thursday.center(),
                }),
                mouse::Cursor::Available(thursday.center()),
            );
            let key = key_event(keyboard::Key::Named(named), None, false);
            assert!(send(&mut window, key, mouse::Cursor::Unavailable));
            press(&mut window, submit.center());
            assert_eq!(first.take(), Some((2024, 6, day)), "{named:?}");
        }

        let outside = days.first().and_then(|row| row.first()).ok_or("no day")?;
        press(&mut window, outside.center());
        press(&mut window, submit.center());
        assert_eq!(first.take(), Some((2024, 5, 27)));

        window.rebuild(pickers(&r, 1, &told)?);
        let (submit, _) = open_parts(&mut window).ok_or("no picker open")?;
        press(&mut window, submit.center());
        assert_eq!(second.take(), Some((2024, 6, 15)));
        assert_eq!(first.take(), None);

        window.rebuild(pickers(&r, 0, &told)?);
        let (submit, _) = open_parts(&mut window).ok_or("no picker open")?;
        press(&mut window, submit.center());
        assert_eq!(first.take(), Some((2024, 5, 27)));
    }
    Ok(())
}

/// The shown picker draws its days on the menu's panel and the chosen day's
/// label on the list's highlight.
#[test]
fn a_shown_date_picker_stands_on_the_menu_s_panel() -> TestResult {
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let told: Told = Rc::new([Cell::new(None), Cell::new(None)]);
        let mut window = Window::new(pickers(&r, 0, &told)?, Size::new(600.0, 600.0))?;
        let (_, days) = open_parts(&mut window).ok_or("no picker open")?;
        let shot = crate::widgets::drop_down::tests::shot(&mut window);
        let rgb = |colour: Color| {
            let [red, green, blue, _] = colour.into_rgba8();
            Some([red, green, blue])
        };
        let top = |day: &Rectangle| {
            let y = (day.y + 1.0).ceil() as u32;
            window.pixel(&shot, 1.0, day.center_x() as u32, y)
        };
        let panel = fill_of(&r.menu.panel(WidgetState::NONE), "panel")?.ok_or("no panel")?;
        let chosen = fill_of(&r.list.highlight(WidgetState::SELECTED), "highlight")?
            .ok_or("no highlight")?;
        // 2024-06-15 is the Saturday of the third week shown, Monday first.
        let saturday = days.get(2).and_then(|row| row.get(5)).ok_or("no day")?;
        let friday = days.get(2).and_then(|row| row.get(4)).ok_or("no day")?;
        assert_eq!(top(friday), rgb(panel));
        assert_eq!(top(saturday), rgb(chosen));
    }
    Ok(())
}
