use iced_core::time::{Duration, Instant};
use iced_core::{Color, Point};
use iced_widget::{Space, button, container};
use native_theme::{MotionPreference, Preset, Theme as Model, ThemeContext, Timing};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, assert_between, kde};

const SIZE: Size = Size::new(200.0, 160.0);

/// The theme's popover round a button 80 × 40, 30 in from the window's
/// corner.
fn popover_at_30<'a>(r: &ResolvedTheme, open: bool) -> Mapped<El<'a>> {
    let content = button(Space::new().width(80.0).height(40.0))
        .padding(0)
        .style(|_, _| button::Style {
            background: None,
            ..button::Style::default()
        })
        .on_press(());
    let popover = Popover::new(r, content)?.open(open);
    Ok(container(popover).padding(30.0).into())
}

/// A pixel inside the panel, off its line and its corners.
const INSIDE: (u32, u32) = (70, 40);

fn inside(window: &mut Window<'_>) -> [u8; 3] {
    let shot = window.shot(1.0);
    let (x, y) = INSIDE;
    window.pixel(&shot, 1.0, x, y).unwrap_or_default()
}

/// kde-breeze dark's popover comes in over 200 ms from its first frame on
/// and leaves over 200 ms, each by `QuadInOut`: half its alpha at 100 ms;
/// its line and the pixels of its shadow with it.
#[test]
fn the_popover_leaves_over_its_exit() -> TestResult {
    let r = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let white = [255; 3];
    let panel = crate::fill_of(&r.popover.panel, "popover.panel")?.ok_or("no fill")?;
    let panel = [panel.r, panel.g, panel.b].map(|c| (c * 255.0).round() as u8);
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut window = Window::new(popover_at_30(&r, true)?, SIZE)?;
    let mut pixels = Vec::new();
    for (ms, share) in [(0, 0.0), (50, 0.125), (100, 0.5), (200, 1.0)] {
        let handled = window.redraw_at(at(ms));
        assert_eq!(handled.redraw, ms < 200, "{ms} ms");
        assert_between(
            inside(&mut window),
            white,
            panel,
            share,
            &format!("{ms} ms"),
        );
        pixels.push(window.shot(1.0));
    }
    let settled = window.shot(1.0);
    // Outside the panel only its shadow draws: half as dark half-way.
    let foot = Layout::new(&window.node)
        .children()
        .next()
        .map(|popover| popover.bounds())
        .map(|panel| (panel.y + panel.height) as u32 + 1)
        .ok_or("no popover")?;
    let shadow = |shot: &[u8]| {
        window
            .pixel(shot, 1.0, 70, foot)
            .map(|[r, ..]| 255.0 - f32::from(r))
    };
    let (Some(half), Some(whole)) = (pixels.get(2).and_then(|s| shadow(s)), shadow(&settled))
    else {
        return Err("no shadow's pixel".into());
    };
    assert!(whole > 4.0, "the panel has a shadow there: {whole}");
    assert!((half - whole / 2.0).abs() <= 1.5, "{half} of {whole}");

    window.rebuild(popover_at_30(&r, false)?);
    for (ms, share) in [(1000, 1.0), (1100, 0.5), (1200, 0.0)] {
        let handled = window.redraw_at(at(ms));
        assert_eq!(handled.redraw, ms < 1200, "{ms} ms");
        assert_eq!(handled.layout_invalid, ms == 1200, "{ms} ms");
        assert_between(
            inside(&mut window),
            white,
            panel,
            share,
            &format!("{ms} ms"),
        );
    }
    window.relayout();
    let gone = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no popover")?;
    assert_eq!(gone.bounds().size(), Size::ZERO);
    assert!(
        window.shot(1.0).iter().all(|c| *c == u8::MAX),
        "something is still drawn"
    );
    Ok(())
}

/// A popover that draws no arrow keeps its size on its way in and out and
/// fades alone, whatever `popover.entrance_scale` the theme states: each of
/// its frames is that of a theme that states none. Without the code it grows
/// about its middle and shrinks back.
#[test]
fn a_popover_without_an_arrow_keeps_its_size() -> TestResult {
    let mut smaller = kde();
    smaller.popover.entrance_scale = Some(0.5);
    let macos = Model::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
    assert!(
        macos
            .popover
            .entrance_scale
            .is_some_and(|scale| scale < 1.0)
    );
    for (what, r) in [("kde-breeze", smaller), ("macos-tahoe", macos)] {
        let mut fading = r.clone();
        fading.popover.entrance_scale = None;
        let start = Instant::now();
        let mut windows = Vec::new();
        for r in [&r, &fading] {
            windows.push((Window::new(popover_at_30(r, true)?, SIZE)?, r));
        }
        for (open, from) in [(true, 0), (false, 2000)] {
            let mut frames = Vec::new();
            for (window, r) in &mut windows {
                window.rebuild(popover_at_30(r, open)?);
                let mut shots = Vec::new();
                for ms in [0, 50, 100, 1000] {
                    let _ = window.redraw_at(start + Duration::from_millis(from + ms));
                    shots.push(window.shot(1.0));
                }
                frames.push(shots);
            }
            let same = frames.first() == frames.last();
            assert!(same, "{what}, open {open}");
            let drawn = (frames.iter().flatten().flatten()).any(|channel| *channel != u8::MAX);
            assert!(drawn, "{what}, open {open}: something is drawn");
        }
    }
    Ok(())
}

/// A popover on its way out takes no press and shows no pointer of its own;
/// opened again it does.
#[test]
fn a_leaving_popover_takes_no_input() -> TestResult {
    let r = kde();
    let start = Instant::now();
    let over = mouse::Cursor::Available(Point::new(70.0, 50.0));
    let mut window = Window::new(popover_at_30(&r, true)?, SIZE)?;
    let click = |window: &mut Window<'_>| {
        let mut published = 0;
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            published += window.event(Event::Mouse(event), over).published;
        }
        published
    };
    let pointer = |window: &Window<'_>| {
        window.element.as_widget().mouse_interaction(
            &window.tree,
            Layout::new(&window.node),
            over,
            &Rectangle::with_size(SIZE),
            &window.renderer,
        )
    };
    let _ = window.redraw_at(start);
    let _ = window.redraw_at(start + Duration::from_secs(1));
    assert_eq!(click(&mut window), 1);
    assert_eq!(pointer(&window), mouse::Interaction::Pointer);
    window.rebuild(popover_at_30(&r, false)?);
    let _ = window.redraw_at(start + Duration::from_secs(2));
    let _ = window.redraw_at(start + Duration::from_millis(2100));
    assert_eq!(click(&mut window), 0);
    assert_eq!(pointer(&window), mouse::Interaction::None);
    window.rebuild(popover_at_30(&r, true)?);
    assert_eq!(click(&mut window), 1);
    Ok(())
}

/// With an entrance and an exit of 0 ms, under less motion, and where no
/// curve draws either transition, the first frame is the settled one and the
/// popover is gone with the view that closes it; a broken curve costs the
/// panel nothing else.
#[test]
fn durations_of_zero_show_it_at_once() -> TestResult {
    let mut themes: Vec<ResolvedTheme> = [MotionPreference::None, MotionPreference::Reduced]
        .into_iter()
        .map(|m| Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_motion(m)))
        .collect();
    let edit = |change: &dyn Fn(&mut native_theme::Transition)| {
        let mut r = kde();
        for transition in [
            &mut r.popover.panel.transition,
            &mut r.popover.exit_transition,
        ] {
            transition.as_mut().into_iter().for_each(change);
        }
        r
    };
    themes.push(edit(&|t| t.duration_ms = 0));
    themes.push(edit(&|t| {
        t.timing = Timing::CubicBezier(-1.0, 0.0, 0.5, 1.0)
    }));
    let mut settled = Window::new(popover_at_30(&kde(), true)?, SIZE)?;
    let start = Instant::now();
    let _ = settled.redraw_at(start);
    let _ = settled.redraw_at(start + Duration::from_secs(1));
    let settled = settled.shot(1.0);
    for (i, r) in themes.iter().enumerate() {
        let mut window = Window::new(popover_at_30(r, true)?, SIZE)?;
        assert!(!window.redraw_at(start).redraw, "theme {i}");
        assert!(window.shot(1.0) == settled, "theme {i}: the first frame");
        window.rebuild(popover_at_30(r, false)?);
        assert!(
            window.shot(1.0).iter().all(|c| *c == u8::MAX),
            "theme {i}: still there"
        );
    }
    Ok(())
}

/// kde-breeze, Adwaita, and a theme that states nothing of a popover.
fn themes() -> [(&'static str, ResolvedTheme); 3] {
    let adwaita = Model::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let mut unstated = kde();
    unstated.popover.panel = native_theme::PartStyle::default();
    unstated.popover.text = native_theme::TextStyle::default();
    unstated.popover.exit_transition = None;
    [
        ("kde-breeze", kde()),
        ("adwaita", adwaita),
        ("unstated", unstated),
    ]
}

/// Under each theme the popover is there with its content once it has come
/// in, takes a press only while it is open, and is gone, its room with it,
/// once it has left.
#[test]
fn it_comes_and_goes_under_each_theme() -> TestResult {
    let over = mouse::Cursor::Available(Point::new(70.0, 50.0));
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let start = Instant::now();
    let room = |window: &Window<'_>| {
        let popover = Layout::new(&window.node).children().next();
        popover.map(|popover| popover.bounds().size())
    };
    for (name, r) in themes() {
        let mut window = Window::new(popover_at_30(&r, true)?, SIZE)?;
        let _ = window.redraw_at(start);
        let _ = window.redraw_at(start + Duration::from_secs(2));
        assert!(window.event(press.clone(), over).captured, "{name}");
        let shown = room(&window).ok_or("no popover")?;
        assert!(
            shown.width >= 80.0 && shown.height >= 40.0,
            "{name}: {shown:?}"
        );

        window.rebuild(popover_at_30(&r, false)?);
        assert!(!window.event(press.clone(), over).captured, "{name}");
        for s in [3, 5] {
            if window
                .redraw_at(start + Duration::from_secs(s))
                .layout_invalid
            {
                window.relayout();
            }
        }
        assert_eq!(room(&window), Some(Size::ZERO), "{name}");
        assert!(window.shot(1.0).iter().all(|c| *c == u8::MAX), "{name}");
    }
    Ok(())
}

/// A switch in the popover fades with it: its track and its thumb.
#[test]
fn a_switch_fades_with_the_panel() -> TestResult {
    let r = Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    for on in [false, true] {
        let switch = crate::switch(&r, on, Some(()))?;
        let element: El<'_> = container(Popover::new(&r, switch)?).padding(30.0).into();
        let mut window = Window::new(element, SIZE)?;
        let panel = Layout::new(&window.node)
            .children()
            .next()
            .map(|popover| popover.bounds())
            .ok_or("no popover")?;
        let look = crate::mapping::switch_look(&r);
        let track = Rectangle {
            x: panel.center_x() - look.track_width / 2.0,
            width: look.track_width,
            ..panel
        };
        let start = Instant::now();
        let _ = window.redraw_at(start);
        let mut shots = Vec::new();
        for ms in [100, 1000] {
            let _ = window.redraw_at(start + Duration::from_millis(ms));
            shots.push(window.shot(1.0));
        }
        let pixel = |shot: usize, x: f32| {
            let shot = shots.get(shot)?;
            window.pixel(shot, 1.0, x as u32, panel.center_y() as u32)
        };
        let (half, whole) = (0, 1);
        let end = look.track_height / 2.0;
        let (free, thumb) = if on {
            (track.x + end, track.x + track.width - end)
        } else {
            (track.x + track.width - end, track.x + end)
        };
        let fill = crate::fill_of(&r.popover.panel, "popover.panel")?.ok_or("no fill")?;
        let fill = [fill.r, fill.g, fill.b].map(|c| c * 255.0);
        let groove = pixel(whole, free).ok_or("no groove")?;
        let knob = pixel(whole, thumb).ok_or("no thumb")?;
        assert_ne!(groove, knob, "on: {on}");
        // White, and over it each layer at half its alpha.
        let over = |layers: &[[f32; 3]]| {
            layers.iter().fold([255.0; 3], |under, layer| {
                [0, 1, 2].map(|c| (under[c] + layer[c]) / 2.0)
            })
        };
        let (groove, knob) = (groove.map(f32::from), knob.map(f32::from));
        for (what, x, layers) in [
            ("the track", free, vec![fill, groove]),
            ("the thumb", thumb, vec![fill, groove, knob]),
        ] {
            let want = over(&layers).map(|c| c.round() as u8);
            let got = pixel(half, x).ok_or("no pixel")?;
            assert_between(got, want, want, 1.0, &format!("{what}, on: {on}"));
        }
    }
    Ok(())
}

/// The text in the colour the popover hands down fades with it.
#[test]
fn the_text_handed_down_fades_with_the_panel() -> TestResult {
    let r = kde();
    let square = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><rect width="20" height="20" fill="#000"/></svg>"##;
    let handle = iced_core::svg::Handle::from_memory(square.as_slice());
    let icon = crate::widgets::text_icon(handle, 20.0);
    let element: El<'_> = container(Popover::new(&r, icon)?).padding(30.0).into();
    let mut window = Window::new(element, SIZE)?;
    let at = Layout::new(&window.node)
        .children()
        .next()
        .map(|popover| popover.bounds().center())
        .ok_or("no popover")?;
    let bytes = |c: Color| [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8);
    let panel = crate::fill_of(&r.popover.panel, "popover.panel")?.ok_or("no fill")?;
    let text = crate::text_color_of(&r.popover.text).ok_or("no text colour")?;
    let start = Instant::now();
    let _ = window.redraw_at(start);
    for (ms, share) in [(100, 0.5), (1000, 1.0)] {
        let _ = window.redraw_at(start + Duration::from_millis(ms));
        let shot = window.shot(1.0);
        let drawn = window.pixel(&shot, 1.0, at.x as u32, at.y as u32);
        // The window's white, the panel over it, the icon over both.
        let under = bytes(Color::WHITE)
            .map(f32::from)
            .into_iter()
            .zip(bytes(panel))
            .map(|(a, b)| a + (f32::from(b) - a) * share)
            .map(|c| c.round() as u8)
            .collect::<Vec<_>>();
        let under = <[u8; 3]>::try_from(under).map_err(|_| "three channels")?;
        assert_between(
            drawn.unwrap_or_default(),
            under,
            bytes(text),
            share,
            &format!("{ms} ms"),
        );
    }
    Ok(())
}
