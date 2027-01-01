//! A bar as thick as the theme states it for the pointer's place, as GNOME's
//! floating one: 11 and its handle 3 at rest, 24 and 8 under the pointer
//! (gnome-rows.md GN-84.19).

use native_theme::{Corners, PartPatch, ScrollbarRule, Timing, Transition};

use super::*;

const GROOVE: [u8; 3] = [0, 255, 0];
const HANDLE: [u8; 3] = [255, 0, 0];

/// adwaita with a floating bar that shows while the pointer is over the
/// area, of a green groove and a red handle, 11 and 3 wide off the bar, 24 and 8 on the groove, on the handle and held, going
/// from one to the other by `transition`.
fn theme(transition: Option<Transition>) -> ResolvedTheme {
    let part = |color, width| {
        PartPatch::new()
            .fill(Paint::Solid(color))
            .stroke(Stroke::None)
            .corners(Corners::uniform(0.0))
            .shadows(None)
            .min_size([Some(width); 2])
            .max_size([Some(width); 2])
            .transition(transition)
    };
    let rule = |groove, handle| {
        ScrollbarRule::new()
            .track(part(native_theme::Color::rgb(0.0, 1.0, 0.0), groove))
            .thumb(part(native_theme::Color::rgb(1.0, 0.0, 0.0), handle))
    };
    let under_the_pointer = [
        WidgetState::HOVER_WITHIN,
        WidgetState::HOVER,
        WidgetState::PRESSED,
    ];
    let patch = under_the_pointer.into_iter().fold(
        ThemePatch::new().scrollbar(rule(11.0, 3.0)),
        |patch, state| patch.scrollbar(rule(24.0, 8.0).states(state)),
    );
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light().with_motion(MotionPreference::Full));
    r.scrollbar.overlay_mode = true;
    r.scrollbar.reveal = None;
    r.scrollbar.track_painted_width = None;
    r
}

/// An area of `r` 200 by 200 over a content 1000 high: its handle is 40 long.
fn followed(r: &ResolvedTheme) -> Result<Timed<'static>, Box<dyn std::error::Error>> {
    let content = Size::new(100.0, 1000.0);
    let area = area(r, WidgetState::NONE, Scroll::Vertical, content)?;
    Ok(Timed::new(area, WINDOW)?)
}

/// The columns beside the area's right edge that are the groove's at row 150,
/// and the handle's at row 20.
fn drawn(s: &Timed<'_>) -> [Vec<u32>; 2] {
    [(GROOVE, 150), (HANDLE, 20)].map(|(color, row)| {
        (165..205)
            .filter(|x| same(Some(s.px((*x, row))), Some(color)))
            .collect()
    })
}

fn at_rest() -> [Vec<u32>; 2] {
    [(189..200).collect(), (193..196).collect()]
}

fn widened() -> [Vec<u32>; 2] {
    [(176..200).collect(), (184..192).collect()]
}

/// The bar widens from the area's edge as the pointer comes on its groove,
/// stays wide on all of the wide one, on the handle and while the handle is
/// held, and is narrow again where the pointer has left it. Read at rest
/// alone it is 11 and 3 in every frame.
#[test]
fn a_bar_is_as_wide_as_stated_under_the_pointer() -> TestResult {
    let mut s = followed(&theme(None))?;
    let off = at(50.0, 50.0);
    assert_eq!(drawn(s.at(0, off)), at_rest());
    assert_eq!(drawn(s.at(10, at(180.0, 150.0))), at_rest(), "beside it");
    assert_eq!(drawn(s.at(20, at(195.0, 150.0))), widened(), "its groove");
    assert_eq!(
        drawn(s.at(30, at(180.0, 150.0))),
        widened(),
        "its wide part"
    );
    assert_eq!(drawn(s.at(40, at(186.0, 20.0))), widened(), "its handle");
    let _ = press(&mut s.window, 186.0, 20.0);
    assert_eq!(drawn(s.at(50, off)), widened(), "held");
    release(&mut s.window, 50.0, 50.0);
    assert_eq!(drawn(s.at(60, off)), at_rest());
    Ok(())
}

/// Each width is gone to by the part's transition, and the handle's margin
/// by the handle's: half-way through it the
/// groove reaches 17.5 into the area and the handle, 5.5 wide, stands 6 from
/// its edge, 4 off the bar and 8 on it. Without it the bar is 24 wide in the
/// first frame, and the handle ends 8 from the edge.
#[test]
fn a_bar_widens_over_the_stated_transition() -> TestResult {
    let mut s = followed(&theme(Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    })))?;
    let on = at(195.0, 150.0);
    assert_eq!(drawn(s.at(0, at(50.0, 50.0))), at_rest());
    assert_eq!(drawn(s.at(100, on)), at_rest(), "its start");
    assert!(s.redraw);
    let _ = s.at(200, on);
    assert!(same(Some(s.px((184, 150))), Some(GROOVE)));
    assert!(same(Some(s.px((181, 150))), Some([255; 3])));
    assert!(same(Some(s.px((193, 20))), Some(HANDLE)));
    assert!(same(Some(s.px((194, 20))), Some(GROOVE)));
    assert_eq!(drawn(s.at(300, on)), widened());
    assert!(!s.redraw, "nothing to draw further");
    Ok(())
}

/// A bar beside the content takes the room it has at rest, so the content
/// stays where it is while the bar is wide over it.
#[test]
fn a_wide_bar_moves_no_content() -> TestResult {
    let mut r = theme(None);
    r.scrollbar.overlay_mode = false;
    let mut s = followed(&r)?;
    for cursor in [at(50.0, 50.0), at(195.0, 150.0)] {
        let _ = s.at(0, cursor);
        s.window.relayout();
        let view = Layout::new(&s.window.node)
            .children()
            .next()
            .ok_or("no view")?
            .bounds();
        assert_eq!(view.size(), Size::new(189.0, 200.0));
    }
    assert_eq!(drawn(&s), widened());
    Ok(())
}

/// With a bar each way, a wide one leaves the other its length and place and
/// the square between them its size; from right to left it grows from the
/// left edge.
#[test]
fn a_wide_bar_leaves_the_other_as_it_is() -> TestResult {
    let mut ours =
        scroll::<(), iced::Renderer>(&theme(None), WidgetState::NONE, Scroll::Both, Space::new())?;
    let area = Rectangle::new(Point::ORIGIN, Size::new(200.0, 200.0));
    let wide = [[24.0, 8.0, 8.0], [11.0, 3.0, 4.0]];
    for (rtl, left, start, corner) in [(false, 176.0, 0.0, 189.0), (true, 0.0, 11.0, 0.0)] {
        ours.look.rtl = rtl;
        let bars = ours.bars(area, area, Size::new(1000.0, 1000.0), Vector::ZERO, wide);
        let [vertical, horizontal] =
            [bars.vertical, bars.horizontal].map(|bar| bar.map(|bar| bar.groove));
        let rectangle =
            |x, y, width, height| Some(Rectangle::new(Point::new(x, y), Size::new(width, height)));
        assert_eq!(vertical, rectangle(left, 0.0, 24.0, 189.0), "{rtl}");
        assert_eq!(horizontal, rectangle(start, 189.0, 189.0, 11.0), "{rtl}");
        assert_eq!(bars.corner, rectangle(corner, 189.0, 11.0, 11.0), "{rtl}");
    }
    Ok(())
}

/// kde-breeze states one width for its groove and one for its handle, which
/// both keep wherever the pointer is.
#[test]
fn kde_s_bar_has_one_width() -> TestResult {
    let r = kde();
    for view in [
        WidgetState::NONE,
        WidgetState::UNFOCUSED_VIEW,
        DISABLED_VIEW,
    ] {
        for bar in &*scroll_look(&r, view)?.bars {
            assert_eq!(bar.grooves.map(|groove| groove.across), [21.0; 4]);
            assert_eq!(bar.handles.map(|handle| handle.across), [8.0; 4]);
        }
    }
    Ok(())
}
