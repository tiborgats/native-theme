//! The window's title where the theme places it (`window.title_place`).

use native_theme::{Direction, ResolvedTheme, TitleAlign};

use super::*;
use crate::widgets::TitleBar;

const BAR: &str = "the-bar";
const TITLE: &str = "the-title";
const BEFORE: &str = "before";
const AFTER: &str = "after";

/// Who draws the frame: the window manager, or the window.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Frame {
    Server,
    #[cfg(target_os = "linux")]
    Client,
}

/// Every frame the system this runs on may have.
const FRAMES: &[Frame] = &[
    Frame::Server,
    #[cfg(target_os = "linux")]
    Frame::Client,
];

/// kde-breeze in `direction`, its title placed at `place`.
fn placed(direction: Direction, place: Option<TitleAlign>) -> ResolvedTheme {
    let ctx = ThemeContext::light().with_direction(direction);
    let mut r = preset_resolved(Preset::KdeBreeze, &ctx);
    r.window.title_place = place;
    r
}

/// A window under `r` with a title bar 640 wide: a box 40 wide, the title,
/// 60 wide, and a box 100 wide; the title by [`TitleBar::title`] where
/// `titled`, else a child.
fn drawn<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    frame: Frame,
    titled: bool,
) -> &'a mut VisualTestContext {
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let sized = |name: &'static str, width: f32| {
                div()
                    .debug_selector(move || name.into())
                    .w(px(width))
                    .h(px(10.))
                    .flex_shrink_0()
            };
            let bar = TitleBar::new().child(sized(BEFORE, 40.));
            let bar = match titled {
                true => bar.title(sized(TITLE, 60.)),
                false => bar.child(sized(TITLE, 60.)),
            };
            div()
                .debug_selector(|| BAR.into())
                .w(px(640.))
                .child(bar.child(sized(AFTER, 100.)))
                .into_any_element()
        }),
    );
    #[cfg(target_os = "linux")]
    if frame == Frame::Client {
        let handle = cx.update(|window, _| window.window_handle());
        let tiling = gpui::Tiling::default();
        cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
    }
    #[cfg(not(target_os = "linux"))]
    assert_eq!(frame, Frame::Server);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    cx
}

/// At the start the title stands right after what was given before it, at
/// the end last, what was given after it before it; from right to left all
/// of it mirrored. Without the reader the title stands between the two.
#[gpui::test]
fn a_title_stands_at_the_end_the_theme_names(cx: &mut TestAppContext) {
    for &frame in FRAMES {
        for direction in [Direction::Ltr, Direction::Rtl] {
            for place in [TitleAlign::Start, TitleAlign::End] {
                let cx = drawn(cx, &placed(direction, Some(place)), frame, true);
                let case = format!("{frame:?} {direction:?} {place:?}");
                let rtl = direction == Direction::Rtl;
                let (before, title, after) =
                    (bounds(cx, BEFORE), bounds(cx, TITLE), bounds(cx, AFTER));
                let follows = |first: Bounds<Pixels>, next: Bounds<Pixels>| match rtl {
                    true => next.right() == first.left(),
                    false => first.right() == next.left(),
                };
                if place == TitleAlign::Start {
                    assert!(follows(before, title), "{case}: {before:?} {title:?}");
                    assert!(!follows(title, after), "{case}: room before {after:?}");
                } else {
                    assert!(follows(after, title), "{case}: {after:?} {title:?}");
                    assert!(!follows(before, after), "{case}: room before {after:?}");
                }
            }
        }
    }
}

/// In the middle the title stands in the middle of the whole bar, whatever
/// stands on its sides: the bar's padding, what the application gave, and
/// in a window that draws its own frame the caption buttons. gpui-component
/// draws no controls in a window the window manager frames. Without the
/// reader it stands between its neighbours, whose sides are not alike.
#[cfg(target_os = "linux")]
#[gpui::test]
fn a_title_stands_in_the_middle_of_the_bar(cx: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let cx = drawn(
            cx,
            &placed(direction, Some(TitleAlign::Center)),
            Frame::Client,
            true,
        );
        let (bar, title) = (bounds(cx, BAR), bounds(cx, TITLE));
        let off = (centre(title).x - centre(bar).x).abs();
        assert!(off <= px(0.5), "{direction:?}: {title:?} in {bar:?}");
        assert_eq!(title.size.width, px(60.), "{direction:?}: whole");
        let (before, after) = (bounds(cx, BEFORE), bounds(cx, AFTER));
        let apart = match direction == Direction::Rtl {
            true => title.right() < before.left() && after.right() < title.left(),
            false => before.right() < title.left() && title.right() < after.left(),
        };
        assert!(apart, "{direction:?}: {before:?} {title:?} {after:?}");
    }
}

/// Under a theme that states no place, every preset, the title stands where
/// a child stood before.
#[gpui::test]
fn a_title_without_a_place_is_a_child(cx: &mut TestAppContext) {
    for &preset in Preset::ALL {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(r.window.title_place, None, "{preset:?}");
        for &frame in FRAMES {
            let boxes = |cx: &mut TestAppContext, titled| {
                let cx = drawn(cx, &r, frame, titled);
                [BEFORE, TITLE, AFTER].map(|name| bounds(cx, name))
            };
            let (own, child) = (boxes(cx, true), boxes(cx, false));
            assert_eq!(own, child, "{preset:?} {frame:?}");
        }
    }
}
