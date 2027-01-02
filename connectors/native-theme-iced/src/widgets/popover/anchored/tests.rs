use iced_core::keyboard::key;
use iced_core::time::{Duration, Instant};
use iced_core::{Padding, window};
use iced_widget::{Space, button, container};
use native_theme::{
    Color as Stated, Corners, Edges, Paint, PartPatch, PopoverPatch, Preset, Stroke,
    Theme as Model, ThemeContext, ThemePatch, Timing, Transition, WidgetPatchMap,
};

use super::*;
use crate::widgets::drop_down::tests::{drawn, key_event, send_told};
use crate::widgets::text_field::tests::{El, TestResult, Window, assert_between, kde};

const WINDOW: Size = Size::new(400.0, 360.0);
const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255; 3];
const AWAY: mouse::Cursor = mouse::Cursor::Unavailable;

/// kde-breeze with a red popover on corners of 5, without line, shadow or
/// padding, that comes and goes by `motion`, and with `arrow`.
fn stated(arrow: PartPatch, motion: Option<Transition>) -> ResolvedTheme {
    let panel = PartPatch::new()
        .fill(Paint::solid(Stated::rgb(1.0, 0.0, 0.0)))
        .stroke(Stroke::None)
        .corners(Corners::uniform(5.0))
        .shadows(None)
        .padding(Edges::all(0.0))
        .transition(motion);
    let popover = PopoverPatch::new().panel(panel).arrow(arrow);
    let mut r = Model::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().widget_rules(WidgetPatchMap::new().popover(popover)))
        .resolve(&ThemeContext::light());
    r.popover.exit_transition = motion;
    r
}

/// An arrow 24 wide at the panel and 12 high.
fn arrow() -> PartPatch {
    PartPatch::new().min_size([Some(24.0), Some(12.0)])
}

/// A control `size` large that sends a message as it is pressed.
fn control<'a>(size: Size) -> El<'a> {
    button(Space::new().width(size.width).height(size.height))
        .padding(0)
        .style(|_, _| button::Style {
            background: None,
            ..button::Style::default()
        })
        .on_press(())
        .into()
}

/// A trigger at `trigger` in the window with a popover of `content`.
fn anchored<'a>(
    r: &ResolvedTheme,
    trigger: Rectangle,
    content: Size,
    position: Position,
) -> Mapped<AnchoredPopover<'a, (), iced::Renderer>> {
    AnchoredPopover::new(r, control(trigger.size()), control(content), position)
}

/// `popover` with its trigger's corner at `at`.
fn placed<'a>(popover: AnchoredPopover<'a, (), iced::Renderer>, at: Point) -> El<'a> {
    container(popover)
        .padding(Padding {
            top: at.y,
            left: at.x,
            ..Padding::ZERO
        })
        .into()
}

/// The popover's box and its panel's, as the window's overlay lays them.
fn boxes(window: &mut Window<'_>) -> Option<(Rectangle, Rectangle)> {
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
    let popover = Layout::new(&node).children().next()?;
    Some((popover.bounds(), popover.children().next()?.bounds()))
}

fn frame(window: &mut Window<'_>, now: Instant) {
    let event = Event::Window(window::Event::RedrawRequested(now));
    let _ = send_told(window, event, AWAY);
}

fn pixel(window: &mut Window<'_>, at: Point) -> Result<[u8; 3], &'static str> {
    let shot = drawn(window, AWAY);
    (window.pixel(&shot, 1.0, at.x as u32, at.y as u32)).ok_or("no pixel")
}

fn rectangle(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

/// The panel stands on the side asked for where the window has the room, on
/// the other where it has not, and on one across where neither has; the
/// arrow's tip is at the trigger's middle, on its edge. Without the code it
/// stands on the side asked for and runs out of the window.
#[test]
fn a_popover_stands_where_there_is_room() -> TestResult {
    use Position::{Bottom, Left, Right, Top};
    let r = stated(arrow(), None);
    let middle = rectangle(170.0, 165.0, 60.0, 30.0);
    let content = Size::new(100.0, 80.0);
    let tall = Size::new(100.0, 170.0);
    for (trigger, content, asked, side) in [
        (middle, content, Bottom, Bottom),
        (middle, content, Top, Top),
        (middle, content, Left, Left),
        (middle, content, Right, Right),
        (middle, content, Position::FollowCursor, Bottom),
        (rectangle(170.0, 320.0, 60.0, 30.0), content, Bottom, Top),
        (rectangle(170.0, 10.0, 60.0, 30.0), content, Top, Bottom),
        (rectangle(20.0, 165.0, 60.0, 30.0), content, Left, Right),
        (rectangle(330.0, 165.0, 60.0, 30.0), content, Right, Left),
        (middle, tall, Bottom, Right),
        (rectangle(330.0, 165.0, 60.0, 30.0), tall, Top, Left),
    ] {
        let case = format!("{asked:?} of {trigger:?}");
        let popover = anchored(&r, trigger, content, asked)?;
        let mut window = Window::new(placed(popover, trigger.position()), WINDOW)?;
        let (popover, panel) = boxes(&mut window).ok_or("no popover")?;
        assert_eq!(panel.size(), content, "{case}");
        let (x, y) = (trigger.center_x(), trigger.center_y());
        let (corner, tip) = match side {
            Bottom => (
                Point::new(x - 50.0, trigger.y + 42.0),
                Point::new(x, trigger.y + 32.0),
            ),
            Top => (
                Point::new(x - 50.0, trigger.y - 12.0 - content.height),
                Point::new(x, trigger.y - 3.0),
            ),
            Right => (
                Point::new(trigger.x + 72.0, y - content.height / 2.0),
                Point::new(trigger.x + 62.0, y),
            ),
            _ => (
                Point::new(trigger.x - 112.0, y - content.height / 2.0),
                Point::new(trigger.x - 3.0, y),
            ),
        };
        assert_eq!(panel.position(), corner, "{case}");
        assert!(!popover.intersects(&trigger), "{case}");
        assert_eq!(pixel(&mut window, tip)?, RED, "{case}: no arrow at {tip:?}");
    }
    Ok(())
}

/// A panel moved along its trigger to stay in the window has its arrow at
/// the trigger's middle all the same, as near as its round corner lets it.
#[test]
fn the_arrow_points_at_the_triggers_middle() -> TestResult {
    let r = stated(arrow(), None);
    for (x, tip) in [(50.0_f32, 70.0), (340.0, 360.0), (0.0, 20.0), (-20.0, 17.0)] {
        let trigger = rectangle(x.max(0.0), 100.0, 40.0 + x.min(0.0), 30.0);
        let popover = anchored(&r, trigger, Size::new(200.0, 80.0), Position::Bottom)?;
        let mut window = Window::new(placed(popover, trigger.position()), WINDOW)?;
        let (_, panel) = boxes(&mut window).ok_or("no popover")?;
        assert!(panel.x >= 0.0 && panel.x + panel.width <= WINDOW.width);
        for (out, want) in [(0.0, RED), (-10.0, WHITE), (10.0, WHITE)] {
            let at = Point::new(tip + out, trigger.y + 33.0);
            assert_eq!(pixel(&mut window, at)?, want, "{out} off the tip at {tip}");
        }
    }
    Ok(())
}

/// Where no side has room for the panel and its arrow, the panel stands on
/// the side with more, over the trigger as far as it must, without an arrow;
/// and beside the trigger where it has the room without one.
#[test]
fn no_arrow_is_drawn_where_the_panel_lies_over_the_trigger() -> TestResult {
    let r = stated(arrow(), None);
    for (trigger, height, y) in [
        (rectangle(10.0, 200.0, 380.0, 30.0), 250.0, 0.0),
        (rectangle(10.0, 100.0, 380.0, 30.0), 250.0, 110.0),
        (rectangle(10.0, 150.0, 380.0, 30.0), 170.0, 180.0),
    ] {
        let popover = anchored(&r, trigger, Size::new(100.0, height), Position::Bottom)?;
        let mut window = Window::new(placed(popover, trigger.position()), WINDOW)?;
        let (popover, panel) = boxes(&mut window).ok_or("no popover")?;
        assert_eq!(popover, panel, "room for an arrow");
        assert_eq!(panel, rectangle(150.0, y, 100.0, height));
        for edge in [y - 2.0, y + height + 1.0] {
            if (0.0..WINDOW.height).contains(&edge) {
                let at = Point::new(200.0, edge);
                assert_eq!(pixel(&mut window, at)?, WHITE, "an arrow at {at:?}");
            }
        }
    }
    Ok(())
}

/// The side is the same in every frame, in a window where the panel has room
/// below its trigger without the arrow alone: chosen by a size with the
/// arrow's room of the frame before in it, it would go right, below, right.
#[test]
fn the_side_does_not_change_from_frame_to_frame() -> TestResult {
    let r = stated(arrow(), None);
    let trigger = rectangle(20.0, 150.0, 60.0, 30.0);
    let view = || {
        let popover = anchored(&r, trigger, Size::new(100.0, 170.0), Position::Bottom)?;
        Mapped::Ok(placed(popover, trigger.position()))
    };
    let mut window = Window::new(view()?, WINDOW)?;
    let now = Instant::now();
    for i in 0..6 {
        frame(&mut window, now + Duration::from_millis(16 * i));
        let (_, panel) = boxes(&mut window).ok_or("no popover")?;
        assert_eq!(panel.position(), Point::new(92.0, 80.0), "frame {i}");
        // A new view between two frames, as a message brings one.
        if i % 2 == 1 {
            window.rebuild(view()?);
        }
    }
    Ok(())
}

/// It comes in and, closed, goes by the theme's motions, and takes no press
/// on its way out; gone it is laid out no more, and comes in anew.
#[test]
fn it_comes_and_goes_by_the_themes_motions() -> TestResult {
    let motion = Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let r = stated(arrow(), Some(motion));
    let trigger = rectangle(100.0, 100.0, 60.0, 30.0);
    let view = |open: bool| {
        let popover = anchored(&r, trigger, Size::new(100.0, 80.0), Position::Bottom)?;
        Mapped::Ok(placed(popover.open(open), trigger.position()))
    };
    let start = Instant::now();
    let inside = Point::new(130.0, 180.0);
    let mut window = Window::new(view(false)?, WINDOW)?;
    assert_eq!(boxes(&mut window), None);
    let press = |window: &mut Window<'_>| {
        let over = mouse::Cursor::Available(inside);
        let pressed = mouse::Event::ButtonPressed(mouse::Button::Left);
        let released = mouse::Event::ButtonReleased(mouse::Button::Left);
        let (_, before) = send_told(window, Event::Mouse(pressed), over);
        before + send_told(window, Event::Mouse(released), over).1
    };
    for (round, open) in [(0, true), (1, false), (2, true)] {
        window.rebuild(view(open)?);
        for (ms, share) in [(0, 0.0), (100, 0.5), (200, 1.0)] {
            let at = start + Duration::from_millis(1000 * round + ms);
            frame(&mut window, at);
            let share = if open { share } else { 1.0 - share };
            let got = pixel(&mut window, inside)?;
            assert_between(got, WHITE, RED, share, &format!("round {round}, {ms} ms"));
            if ms == 100 {
                assert_eq!(press(&mut window), usize::from(open), "round {round}");
            }
        }
        assert_eq!(boxes(&mut window).is_some(), open, "round {round}");
    }
    Ok(())
}

/// From a stated size of 0 the panel and its arrow grow along the panel's
/// transition, the arrow's tip where it stands, at the trigger's edge: after
/// half of 200 ms the panel of 100 × 80, its edge 12 from the tip, goes from 6
/// to 46 below it and 25 to each side, and a press below that is the
/// content's, where it will stand; closed, it shrinks back the same way.
/// Without the code it is whole in every frame and only fades.
#[test]
fn it_grows_from_its_arrows_tip() -> TestResult {
    let motion = Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let mut r = stated(arrow(), Some(motion));
    r.popover.entrance_scale = Some(0.0);
    let trigger = rectangle(100.0, 100.0, 60.0, 30.0);
    let view = |open: bool| {
        let popover = anchored(&r, trigger, Size::new(100.0, 80.0), Position::Bottom)?;
        Mapped::Ok(placed(popover.open(open), trigger.position()))
    };
    let tip = Point::new(130.0, 130.0);
    let (grown, whole) = (Point::new(tip.x, 150.0), Point::new(tip.x, 200.0));
    let start = Instant::now();
    let mut window = Window::new(view(true)?, WINDOW)?;
    for (round, open) in [(0, true), (1, false)] {
        window.rebuild(view(open)?);
        for ms in [0, 100, 200] {
            frame(
                &mut window,
                start + Duration::from_millis(1000 * round + ms),
            );
            let case = format!("open {open}, {ms} ms");
            if ms == 100 {
                for inside in [grown, Point::new(tip.x, tip.y + 4.0)] {
                    assert_between(pixel(&mut window, inside)?, WHITE, RED, 0.5, &case);
                }
                for outside in [
                    Point::new(tip.x - 28.0, grown.y),
                    Point::new(tip.x, tip.y + 48.0),
                    whole,
                ] {
                    assert_eq!(pixel(&mut window, outside)?, WHITE, "{case}: {outside:?}");
                }
            } else {
                let there = if open == (ms == 200) { RED } else { WHITE };
                assert_eq!(pixel(&mut window, whole)?, there, "{case}");
            }
            if open && ms == 100 {
                let over = mouse::Cursor::Available(whole);
                let pressed = mouse::Event::ButtonPressed(mouse::Button::Left);
                let released = mouse::Event::ButtonReleased(mouse::Button::Left);
                let _ = send_told(&mut window, Event::Mouse(pressed), over);
                let (_, sent) = send_told(&mut window, Event::Mouse(released), over);
                assert_eq!(sent, 1, "a press where it will stand");
            }
        }
    }
    Ok(())
}

/// A popover grows past its size where its curve passes its end, 1.0752 of
/// the way at 200 of this one's 266 ms; under less motion it has its size in
/// its first frame; and a size no popover can have is reported. Without the
/// code it never passes its size and no stated size is looked at.
#[test]
fn a_growing_popover_follows_its_curve() -> TestResult {
    let motion = Transition {
        duration_ms: 266,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.33, 0.71, 0.27, 1.305),
    };
    let mut r = stated(arrow(), Some(motion));
    r.popover.entrance_scale = Some(0.0);
    let trigger = rectangle(100.0, 100.0, 60.0, 30.0);
    let content = Size::new(100.0, 80.0);
    let start = Instant::now();
    // The panel ends 92 below the tip at its size, 98.9 past it.
    let (last, past) = (Point::new(130.0, 220.0), Point::new(130.0, 226.0));

    let popover = anchored(&r, trigger, content, Position::Bottom)?;
    let mut window = Window::new(placed(popover, trigger.position()), WINDOW)?;
    for (ms, want) in [(0, WHITE), (200, RED), (266, WHITE)] {
        frame(&mut window, start + Duration::from_millis(ms));
        assert_eq!(pixel(&mut window, past)?, want, "{ms} ms");
    }
    assert_eq!(pixel(&mut window, last)?, RED);

    r.context.motion = native_theme::MotionPreference::Reduced;
    let popover = anchored(&r, trigger, content, Position::Bottom)?;
    let mut window = Window::new(placed(popover, trigger.position()), WINDOW)?;
    frame(&mut window, start);
    assert_eq!(pixel(&mut window, last)?, RED, "at once");

    for scale in [-1.0, f32::NAN, f32::INFINITY] {
        r.popover.entrance_scale = Some(scale);
        let refused = anchored(&r, trigger, content, Position::Bottom).err();
        let home = crate::Unmapped("popover.entrance_scale");
        assert_eq!(refused, Some(home), "{scale}");
    }
    Ok(())
}

/// A press outside the popover and its trigger sends the message to dismiss
/// it, and Escape does, which goes no further; a press on the trigger or in
/// the popover sends none but the control's own. Closed it takes none.
#[test]
fn a_press_elsewhere_and_escape_dismiss_it() -> TestResult {
    let r = stated(arrow(), None);
    let trigger = rectangle(100.0, 100.0, 60.0, 30.0);
    let view = |open: bool, dismissed: bool| {
        let popover = anchored(&r, trigger, Size::new(100.0, 80.0), Position::Bottom)?.open(open);
        let popover = if dismissed {
            popover.on_dismiss(())
        } else {
            popover
        };
        Mapped::Ok(placed(popover, trigger.position()))
    };
    for (open, dismissed) in [(true, true), (true, false), (false, true)] {
        let sends = usize::from(open && dismissed);
        let mut window = Window::new(view(open, dismissed)?, WINDOW)?;
        for (at, want) in [
            (Point::new(300.0, 300.0), sends),
            (trigger.center(), 0),
            (Point::new(130.0, 180.0), 0),
        ] {
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let got = send_told(&mut window, press, mouse::Cursor::Available(at));
            assert_eq!(got.1, want, "{at:?}, open {open}");
        }
        let escape = || key_event(keyboard::Key::Named(key::Named::Escape), None, false);
        let got = send_told(&mut window, escape(), AWAY);
        assert_eq!(got, (sends == 1, sends), "Escape, open {open}");
    }
    Ok(())
}

/// Where the theme states no size for the arrow the panel stands at the
/// trigger's edge, no room between them, and what it draws is what a
/// [`Popover`] put there draws.
#[test]
fn a_silent_theme_has_no_arrow() -> TestResult {
    let mut r = kde();
    r.popover.arrow.min_size = [None, None];
    let trigger = rectangle(100.0, 100.0, 60.0, 30.0);
    let content = Size::new(100.0, 80.0);
    let now = Instant::now();
    let settle = |window: &mut Window<'_>| {
        frame(window, now);
        frame(window, now + Duration::from_secs(1));
    };
    let popover = anchored(&r, trigger, content, Position::Bottom)?;
    let mut window = Window::new(placed(popover, trigger.position()), WINDOW)?;
    settle(&mut window);
    let (popover, panel) = boxes(&mut window).ok_or("no popover")?;
    assert_eq!(popover, panel);
    assert_eq!(panel.y, trigger.y + trigger.height);
    let plain = Popover::new(&r, control(content))?;
    let plain = container(plain).padding(Padding {
        top: panel.y,
        left: panel.x,
        ..Padding::ZERO
    });
    let mut alone = Window::new(plain.into(), WINDOW)?;
    settle(&mut alone);
    assert!(drawn(&mut window, AWAY) == drawn(&mut alone, AWAY));
    Ok(())
}
