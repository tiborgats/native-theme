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
    let _ = window.redraw_at(start);
    let _ = window.redraw_at(start + Duration::from_secs(1));
    assert_eq!(click(&mut window), 1);
    window.rebuild(popover_at_30(&r, false)?);
    let _ = window.redraw_at(start + Duration::from_secs(2));
    let _ = window.redraw_at(start + Duration::from_millis(2100));
    assert_eq!(click(&mut window), 0);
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
