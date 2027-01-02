//! A body that states no fades changes its look by its transition.

use native_theme::{Corners, ExpanderRule};

use super::*;
use crate::widgets::text_field::tests::reddened;

/// The pixel at `at` of `timed` goes from white, the pointer away, to the red
/// it has with the pointer at `over`, evenly over 100 ms from the first frame
/// there, the widget asking for frames until it is there and no longer, and
/// back the same way.
fn assert_reddens(
    timed: &mut Timed<'_>,
    at: (u32, u32),
    over: mouse::Cursor,
    what: &str,
) -> TestResult {
    let (white, red) = ([255; 3], [255, 0, 0]);
    let none = mouse::Cursor::Unavailable;
    for (ms, cursor, share, runs) in [
        (0, none, 0.0, false),
        (1000, over, 0.0, true),
        (1050, over, 0.5, true),
        (1100, over, 1.0, false),
        (2000, none, 1.0, true),
        (2050, none, 0.5, true),
        (2100, none, 0.0, false),
    ] {
        let frame = timed.at(ms, cursor);
        assert_between(frame.px(at), white, red, share, &format!("{what}, {ms}"));
        assert_eq!(frame.redraw, runs, "{what}, {ms}");
    }
    Ok(())
}

/// A push button's body, which adwaita gives a transition and no fades, and a
/// tool button's. At once, each is red at its first frame.
#[test]
fn a_body_goes_along_its_transition() -> TestResult {
    let hover = WidgetState::HOVER;
    let push = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.button(ButtonRule::new().states(states).body(part))
    });
    let mut tool = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.toolbar(ToolbarRule::new().states(states).button(part))
    });
    // With a text it is drawn as a tool button all the same.
    tool.toolbar.text_button_as_push_button = None;
    for (r, kind) in [(push, ButtonKind::Plain), (tool, ButtonKind::Toolbar)] {
        let mut b = Followed::new(labelled(&r, kind, true)?)?;
        assert_reddens(&mut b.timed, b.fill, b.over, &format!("{kind:?}"))?;
    }
    Ok(())
}

/// An expander's header, and the box round its arrow. At once, each is red at
/// its first frame.
#[test]
fn an_expanders_header_and_its_arrows_box_go_along_their_transitions() -> TestResult {
    let hover = WidgetState::HOVER;
    let header = reddened(Preset::KdeBreeze, hover, |patch, states, part| {
        patch.expander(ExpanderRule::new().states(states).header(part))
    });
    // 32 by 32 in a header that is white.
    let boxed = reddened(Preset::KdeBreeze, hover, |patch, states, part| {
        let part = part
            .min_size([Some(32.0); 2])
            .corners(Corners::uniform(0.0));
        patch.expander(ExpanderRule::new().states(states).arrow_button(part))
    });
    let blank = || iced_widget::Space::new();
    for (r, in_box) in [(header, false), (boxed, true)] {
        let style = crate::styles::expander(&r)?;
        let header = Ours::expander_header(&r, style, blank(), blank().width(40.0), 6.0)?
            .padding(4.0)
            .on_press_maybe(Some(()));
        let mut timed = Timed::new(framed(header), SIZE)?;
        let b = bounds(&timed.window).ok_or("no header")?;
        let at = if in_box {
            let row = Layout::new(&timed.window.node)
                .children()
                .next()
                .and_then(|header| header.children().next())
                .ok_or("no row")?;
            (row.children())
                .map(|part| part.bounds())
                .find(|part| part.size() == Size::new(32.0, 32.0))
                .ok_or("no box")?
                .center()
        } else {
            b.center()
        };
        let over = mouse::Cursor::Available(b.center());
        let what = format!("in the box: {in_box}");
        assert_reddens(&mut timed, (at.x as u32, at.y as u32), over, &what)?;
    }
    Ok(())
}
