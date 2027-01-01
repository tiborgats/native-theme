//! G6's tests (0.8.3 spec, the gpui part, G6, Tests): the scroll bar's
//! handle, its track's line, its looks, its room, a press on its track, and
//! the wheel at an inner area's end, read from the painted scene.

use gpui::{Hsla, MouseButton, Point, Rgba, ScrollHandle};
use std::sync::Arc;

use native_theme::{
    Color, Direction, Paint, PartPatch, ResolvedTheme, ScrollbarRule, ShadowLayer, ThemePatch,
    WidgetState,
};

use super::*;
use crate::widgets::scroll_bar::handle_span;

const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);
const YELLOW: Color = Color::new(1.0, 1.0, 0.0, 1.0);
const CYAN: Color = Color::new(0.0, 1.0, 1.0, 1.0);

/// The area's side, and its content's height: four views.
const SIDE: f32 = 200.0;
const CONTENT: f32 = 800.0;

/// Whether `a` and `b` are the same colour within a step of 255.
fn same(a: Rgba, b: Color) -> bool {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= 1.0 / 255.0)
}

/// A window under `preset` for `ctx`, `edit` applied, drawing a
/// [`crate::widgets::scroll_area`] `SIDE` square over a content
/// `content` high; its handle. Drawn three times: the bar reads the
/// handle's last frame. With less motion: the looks change at once.
fn area_window(
    cx: &mut TestAppContext,
    preset: Preset,
    ctx: ThemeContext,
    edit: impl FnOnce(&mut ResolvedTheme),
    content: f32,
    focused: bool,
) -> (&mut VisualTestContext, ScrollHandle) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        preset,
        ctx,
        edit,
        Box::new(move |_, _| {
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(
                    crate::widgets::scroll_area(
                        "area",
                        &tracked,
                        div()
                            .w_full()
                            .h(px(content))
                            .debug_selector(|| "content".into()),
                    )
                    .focused(focused)
                    .mode(gpui_base::ScrollbarMode::Always),
                )
                .into_any_element()
        }),
    );
    settle(cx);
    (cx, handle)
}

/// The frames a change asks for drawn, as a running app draws them.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        redraw(cx);
    }
}

/// The colour of the last opaque quad painted over the element tagged
/// `selector`'s box, its centre the box's: a fill under a line inside the
/// edge starts at the line's middle, its whole rows a device pixel in.
fn fill_over(cx: &mut VisualTestContext, selector: &'static str) -> Option<Rgba> {
    let b = bounds(cx, selector);
    let paths = crate::widgets::frame::take_paths();
    cx.update(|window, _| {
        let d = b.scale(window.scale_factor());
        let s = window.scale_factor();
        let near = |a: gpui::ScaledPixels, b: gpui::ScaledPixels| (a.0 - b.0).abs() <= 2.0 * s;
        let over = |bounds: gpui::Bounds<gpui::ScaledPixels>| {
            let c = bounds.center();
            let e = d.center();
            near(c.x, e.x)
                && near(c.y, e.y)
                && near(bounds.size.width, d.size.width)
                && near(bounds.size.height, d.size.height)
        };
        // A handle whose corners are quarter ellipses is filled by a path
        // (the frame's `Look::paint`), the last one painted the frame's.
        let path = paths
            .iter()
            .rev()
            .find(|(bounds, width, fill)| width.is_none() && fill.a > 0.0 && over(*bounds))
            .map(|(_, _, fill)| fill.to_rgb());
        path.or_else(|| {
            scene_quads(window)
                .into_iter()
                .rev()
                .filter(|q| over(q.bounds) && !q.background.is_transparent())
                .find_map(|q| q.background.as_solid())
                .map(Hsla::to_rgb)
        })
    })
}

/// The share of the device pixel centred on `(x, y)` that `inner` leaves of
/// `outer`, both `[left, top, right, bottom]`: their straight edges, their
/// corners not read.
#[cfg(not(feature = "gpui-fast"))]
fn pixel_band(x: f32, y: f32, outer: [f32; 4], inner: Option<[f32; 4]>) -> f32 {
    let area = |[l, t, r, b]: [f32; 4]| {
        let across = ((x + 0.5).min(r) - (x - 0.5).max(l)).max(0.0);
        let down = ((y + 0.5).min(b) - (y - 0.5).max(t)).max(0.0);
        across * down
    };
    (area(outer) - inner.map_or(0.0, area)).max(0.0)
}

/// The handle at its full share of the track (3266): no inset off its
/// ends, at least `min_thumb_length`.
#[test]
fn the_handle_is_its_full_share() {
    let track = px(SIDE);
    let least = px(20.);
    for (view, content, length) in [
        (50., 200., 50.),
        (100., 200., 100.),
        (180., 200., 180.),
        (10., 1000., 20.),
    ] {
        let (start, len) = handle_span(track, px(view), px(content), Pixels::ZERO, least);
        assert_eq!(
            (start, len),
            (Pixels::ZERO, px(length)),
            "{view} of {content}"
        );
    }
    let (start, len) = handle_span(track, px(50.), px(200.), px(150.), least);
    assert_eq!(
        (start, len),
        (px(150.), px(50.)),
        "scrolled to its end, the handle ends at the track's"
    );
}

/// `ScrollBars::on_part_bounds` hands over the vertical bar's groove and its
/// handle, each once a frame, where they are painted, while the bar shows,
/// and nothing of a bar that hides; the horizontal bar hands over none.
/// Without it nothing is handed over.
#[gpui::test]
fn the_bars_hand_over_their_vertical_groove_and_handle(cx: &mut TestAppContext) {
    use gpui::StatefulInteractiveElement as _;
    for (mode, shown) in [
        (gpui_base::ScrollbarMode::Always, true),
        (gpui_base::ScrollbarMode::Scrolling, false),
    ] {
        let seen: Rc<RefCell<Vec<(Part, Bounds<Pixels>)>>> = Rc::new(RefCell::new(Vec::new()));
        let (kept, handle) = (seen.clone(), ScrollHandle::new());
        cx.update(|cx| cx.set_reduce_motion(true));
        let cx = window_with_resolved(
            cx,
            Preset::KdeBreeze,
            ThemeContext::light(),
            |_| {},
            Box::new(move |_, _| {
                let kept = kept.clone();
                let observer: PartBounds =
                    Rc::new(move |part, bounds, _, _| kept.borrow_mut().push((part, bounds)));
                let content = div()
                    .id("scrolled")
                    .size_full()
                    .overflow_scroll()
                    .track_scroll(&handle)
                    .child(div().flex_none().w(px(CONTENT)).h(px(CONTENT)));
                div()
                    .w(px(SIDE))
                    .h(px(SIDE))
                    .child(
                        ScrollBars::new("bars", content)
                            .vertical(&handle)
                            .horizontal(&handle)
                            .mode(mode)
                            .on_part_bounds(observer),
                    )
                    .into_any_element()
            }),
        );
        settle(cx);
        seen.borrow_mut().clear();
        repaint(cx);
        let parts = seen.borrow().clone();
        if !shown {
            assert!(parts.is_empty(), "{mode:?}: a bar that hides: {parts:?}");
            continue;
        }
        let (groove, handle) = (
            bounds(cx, "native-scroll-bar-vertical-track"),
            bounds(cx, "native-scroll-bar-vertical-thumb"),
        );
        assert!(
            cx.debug_bounds("native-scroll-bar-horizontal-thumb")
                .is_some(),
            "the horizontal bar shows too"
        );
        assert_eq!(
            parts,
            [(Part::Track, groove), (Part::Thumb, handle)],
            "{mode:?}"
        );
    }
}

/// Painted, on a 21 px track (kde-breeze), one of 11 whose ground is painted
/// 8 wide (adwaita, `scrollbar.track_painted_width`) and one of 12
/// (material-3): the handle is its run's length times the view over the
/// content. The run is the view's less the 3 that kde-breeze's arrows take at
/// each end of the track (K300) and the 9 that adwaita's track ends inside
/// the view (gnome-rows.md GN-92.30). On material-3, which states no corners
/// of it, the handle is drawn 4 px shorter at each end, as far as it lies
/// from the track's sides, as gpui-base's.
#[gpui::test]
fn the_painted_handle_is_its_full_share(cx: &mut TestAppContext) {
    for (preset, [outside, kept, ends]) in [
        (Preset::KdeBreeze, [0., 3., 0.]),
        (Preset::Adwaita, [9., 0., 0.]),
        (Preset::Material3, [0., 0., 4.]),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let groove = r
            .scrollbar
            .track(
                native_theme::StyleQuery::new(WidgetState::NONE)
                    .orientation(native_theme::Orientation::Vertical),
            )
            .min_size[0];
        let (cx, _) = area_window(cx, preset, ThemeContext::light(), |_| {}, CONTENT, false);
        let track = bounds(cx, "native-scroll-bar-vertical-track");
        let thumb = bounds(cx, "native-scroll-bar-vertical-thumb");
        assert_eq!(
            Some(f32::from(track.size.width)),
            r.scrollbar.track_painted_width.or(groove),
            "{preset:?}: the track's width"
        );
        assert_eq!(
            [track.top(), track.size.height],
            [px(outside), px(SIDE - outside * 2.)],
            "{preset:?}: the track's start and length"
        );
        let run = SIDE - (outside + kept) * 2.;
        assert_eq!(
            thumb.size.height,
            px(run * SIDE / CONTENT - ends * 2.),
            "{preset:?}: the handle's length"
        );
        assert_eq!(
            thumb.top(),
            track.top() + px(kept + ends),
            "{preset:?}: the handle at the start"
        );
    }
}

/// A pill handle (kde-breeze's handle with its corners patched to a pill)
/// is painted with corners its box can take: gpui draws a quad whose
/// radius passes half its side as nothing, and the stated pill is far
/// larger than any box. Each quad over the handle has radii of at most half
/// its shorter side (within the device pixel gpui rounds the side to, which
/// gpui's quad shader draws as a pill), and one of them is the fill.
#[gpui::test]
fn a_pill_handle_takes_the_radius_its_box_can(cx: &mut TestAppContext) {
    let pill = |r: &mut ResolvedTheme| {
        r.apply_patch(&ThemePatch::new().scrollbar(
            ScrollbarRule::new().thumb(PartPatch::new().corners(native_theme::Corners::pill())),
        ));
    };
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    pill(&mut r);
    let want = crate::fill_of(
        &r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW),
        "scrollbar.thumb(UNFOCUSED_VIEW).fill",
    );
    assert!(
        matches!(want, Ok(Some(_))),
        "kde-breeze states no fill for the handle at rest: {want:?}"
    );
    let Ok(Some(want)) = want else { return };
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        pill,
        CONTENT,
        false,
    );
    for scale in [2.0, 1.0] {
        cx.simulate_scale_factor_change(scale);
        settle(cx);
        let thumb = bounds(cx, "native-scroll-bar-vertical-thumb");
        let quads: Vec<_> = cx.update(|window, _| {
            let over = thumb
                .scale(window.scale_factor())
                .dilate(gpui::ScaledPixels(2.0));
            scene_quads(window)
                .into_iter()
                .filter(|q| {
                    over.contains(&q.bounds.origin) && over.contains(&q.bounds.bottom_right())
                })
                .map(|q| (q.bounds, q.background.as_solid(), q.corner_radii))
                .collect()
        });
        assert!(
            quads.iter().any(|(_, fill, _)| *fill == Some(want)),
            "scale {scale}: no quad over the handle {thumb:?} is filled {want:?}: {quads:?}"
        );
        for (b, _, radii) in &quads {
            let half = b.size.width.min(b.size.height).0 / 2.0;
            assert!(
                [
                    radii.top_left,
                    radii.top_right,
                    radii.bottom_right,
                    radii.bottom_left
                ]
                .iter()
                .all(|radius| radius.0 <= half + 1.0),
                "scale {scale}: a quad {b:?} with radii {radii:?} over half its side, \
                     beyond the device pixel its side is rounded to"
            );
        }
    }
}

/// The device pixel at `(x, y)` as the scene composites it over `ground`:
/// every quad over the pixel's centre in paint order (official GPUI's
/// scene), its fill, then its line where the centre lies within it; a
/// straight edge, its corners not read.
#[cfg(not(feature = "gpui-fast"))]
pub(super) fn composited(cx: &mut VisualTestContext, x: f32, y: f32, ground: Hsla) -> [u8; 3] {
    composited_over(cx, x, y, ground, &[])
}

/// [`composited`], then the last fill and the last line of `paths` (the
/// frame's `take_paths`) over the pixel, each by the share of it its
/// straight edges cover.
#[cfg(not(feature = "gpui-fast"))]
fn composited_over(
    cx: &mut VisualTestContext,
    x: f32,
    y: f32,
    ground: Hsla,
    paths: &[crate::widgets::frame::PaintedPath],
) -> [u8; 3] {
    let over = |dst: Rgba, src: Hsla| {
        let s = src.to_rgb();
        let mix = |d: f32, c: f32| c * s.a + d * (1.0 - s.a);
        Rgba {
            r: mix(dst.r, s.r),
            g: mix(dst.g, s.g),
            b: mix(dst.b, s.b),
            a: 1.0,
        }
    };
    let out = cx.update(|window, _| {
        let quads = scene_quads(window)
            .into_iter()
            .fold(ground.to_rgb(), |dst, q| {
                let b = q.bounds;
                let (left, top) = (b.origin.x.0, b.origin.y.0);
                let (right, bottom) = (left + b.size.width.0, top + b.size.height.0);
                if !(left <= x && x < right && top <= y && y < bottom) {
                    return dst;
                }
                let w = q.border_widths;
                let in_line = x < left + w.left.0
                    || x >= right - w.right.0
                    || y < top + w.top.0
                    || y >= bottom - w.bottom.0;
                let dst = match q.background.as_solid() {
                    Some(fill) => over(dst, fill),
                    None => dst,
                };
                if in_line {
                    over(dst, q.border_color)
                } else {
                    dst
                }
            });
        let sides = |b: gpui::Bounds<gpui::ScaledPixels>, by: f32| {
            [
                b.origin.x.0 - by,
                b.origin.y.0 - by,
                b.origin.x.0 + b.size.width.0 + by,
                b.origin.y.0 + b.size.height.0 + by,
            ]
        };
        let shares: Vec<(Hsla, Option<f32>, f32)> = paths
            .iter()
            .map(|(b, width, colour)| {
                let share = match width {
                    None => pixel_band(x, y, sides(*b, 0.0), None),
                    Some(w) => pixel_band(x, y, sides(*b, w / 2.0), Some(sides(*b, -w / 2.0))),
                };
                (*colour, *width, share)
            })
            .collect();
        let last = |line: bool| {
            shares
                .iter()
                .rev()
                .find(|(_, width, share)| width.is_some() == line && *share > 0.0)
        };
        [last(false), last(true)]
            .into_iter()
            .flatten()
            .fold(quads, |dst, (colour, _, share)| {
                over(
                    dst,
                    Hsla {
                        a: colour.a * share,
                        ..*colour
                    },
                )
            })
    });
    [out.r, out.g, out.b].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Whether a pixel read by [`composited`] is the measured `want`
/// (0xrrggbb) within two steps of 255 a channel.
#[cfg(not(feature = "gpui-fast"))]
pub(super) fn near(got: [u8; 3], want: u32) -> bool {
    let [_, r, g, b] = want.to_be_bytes();
    got.iter().zip([r, g, b]).all(|(g, w)| g.abs_diff(w) <= 2)
}

/// kde-more.md K172 (measured): at rest, the view unfocused and the
/// pointer away, the handle's line pixels at scale 1 are #b8baba in light
/// and #5b5d60 in dark, and at scale 2 its two device pixels, outside in,
/// #c6c8c9 then #a9acac in light and #4c4e50 then #6a6c6e in dark: the
/// line's outer half over the groove, its inner half over the fill. Each
/// within two steps of 255 a channel (the preset's colours are the
/// measurement's, rounded). Official GPUI only, whose scene is in paint
/// order. The handle's fill and line are paths (its corners quarter
/// ellipses, probe FP2), each composited by the share of the pixel its
/// straight edges cover.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn the_handles_line_pixels_are_breezes(cx: &mut TestAppContext) {
    for (ctx, one, two) in [
        (ThemeContext::light(), 0xb8baba, [0xc6c8c9, 0xa9acac]),
        (ThemeContext::dark(), 0x5b5d60, [0x4c4e50, 0x6a6c6e]),
    ] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let ground = r.colors.window.background.map(crate::hsla);
        assert!(ground.is_some(), "kde-breeze states the window's colour");
        let Some(ground) = ground else { return };
        let scheme = ctx.scheme;
        let (cx, _) = area_window(cx, Preset::KdeBreeze, ctx, |_| {}, CONTENT, false);
        cx.simulate_mouse_move(point(px(0.), px(0.)), None, Modifiers::default());
        for scale in [1.0_f32, 2.0] {
            cx.simulate_scale_factor_change(scale);
            crate::widgets::frame::take_paths();
            settle(cx);
            let paths = crate::widgets::frame::take_paths();
            let thumb = bounds(cx, "native-scroll-bar-vertical-thumb").scale(scale);
            let y = thumb.origin.y.0 + thumb.size.height.0 / 2.0;
            let x = thumb.origin.x.0 + 0.5;
            if scale == 1.0 {
                let got = composited_over(cx, x, y, ground, &paths);
                assert!(near(got, one), "{scheme:?} at scale 1: {got:02x?}");
            } else {
                for (column, want) in two.into_iter().enumerate() {
                    let got = composited_over(cx, x + column as f32, y, ground, &paths);
                    assert!(
                        near(got, want),
                        "{scheme:?} at scale 2, device pixel {column}: {got:02x?}"
                    );
                }
            }
        }
    }
}

/// kde-breeze's handle at scale 1, at the scroll's start, at its share of
/// the track and at its least length: its corners are quarter ellipses
/// (probe FP2), so its fill and its line are paths; the line's path runs
/// half the line's width inside the handle's own rectangle, the line
/// 1.001 wide, so nothing lies outside the rectangle, and the fill ends on
/// the line's path, its middle (kde-more.md K172), no row between them
/// showing the track (the G5 G6 review's fixes, item 2).
#[gpui::test]
fn the_handles_fill_meets_its_line(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let want = crate::fill_of(
        &r.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW),
        "scrollbar.thumb(UNFOCUSED_VIEW).fill",
    );
    assert!(
        matches!(want, Ok(Some(_))),
        "kde-breeze states the handle's fill"
    );
    let Ok(Some(want)) = want else { return };
    for content in [CONTENT, 100.0 * CONTENT] {
        let (cx, _) = area_window(
            cx,
            Preset::KdeBreeze,
            ThemeContext::light(),
            |_| {},
            content,
            false,
        );
        cx.simulate_scale_factor_change(1.0);
        settle(cx);
        crate::widgets::frame::take_paths();
        repaint(cx);
        let paths = crate::widgets::frame::take_paths();
        let rect = bounds(cx, "native-scroll-bar-vertical-thumb");
        let sides = |b: gpui::Bounds<gpui::ScaledPixels>| {
            [
                b.origin.x.0,
                b.origin.y.0,
                b.origin.x.0 + b.size.width.0,
                b.origin.y.0 + b.size.height.0,
            ]
        };
        let rect = sides(rect.scale(1.0));
        let inset = |by: f32| [rect[0] + by, rect[1] + by, rect[2] - by, rect[3] - by];
        let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
        let fill = paths
            .iter()
            .rev()
            .find(|(_, width, colour)| width.is_none() && *colour == want);
        let line = paths.iter().rev().find(|(_, width, _)| width.is_some());
        let (Some((fill, ..)), Some((line, Some(width), _))) = (fill, line) else {
            panic!("{content}: the handle's fill and line: {paths:?}");
        };
        assert!(
            (width - 1.001).abs() < 1e-5,
            "{content}: the line {width} wide"
        );
        assert!(
            close(sides(*line), inset(width / 2.0)),
            "{content}: the line's path {line:?} lies half its width inside {rect:?}"
        );
        assert!(
            close(sides(*fill), sides(*line)),
            "{content}: the fill {fill:?} ends on the line's path {line:?}"
        );
    }
}

/// Breeze's line on the track's inner edge: a vertical bar's left side,
/// its right right to left, a horizontal bar's top.
#[gpui::test]
fn the_tracks_line_is_on_the_inner_edge(cx: &mut TestAppContext) {
    let line = |cx: &mut VisualTestContext, selector: &'static str, vertical: bool| {
        let track = bounds(cx, selector);
        cx.update(|window, _| {
            let s = window.scale_factor();
            let d = track.scale(s);
            scene_quads(window)
                .into_iter()
                .filter(|q| !q.background.is_transparent())
                .map(|q| q.bounds)
                .find(|b| {
                    if vertical {
                        b.size.height == d.size.height
                            && b.size.width < d.size.width
                            && b.origin.y == d.origin.y
                            && b.origin.x >= d.origin.x
                            && b.origin.x + b.size.width <= d.origin.x + d.size.width
                    } else {
                        b.size.width == d.size.width
                            && b.size.height < d.size.height
                            && b.origin.x == d.origin.x
                            && b.origin.y >= d.origin.y
                            && b.origin.y + b.size.height <= d.origin.y + d.size.height
                    }
                })
                .map(|b| (b, d))
        })
    };
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        CONTENT,
        false,
    );
    let (side, track) = line(cx, "native-scroll-bar-vertical-track", true).expect("a line");
    assert_eq!(
        side.origin.x, track.origin.x,
        "left to right, on the left side"
    );
    let track_bounds = bounds(cx, "native-scroll-bar-vertical-track");
    assert_eq!(
        track_bounds.right(),
        px(SIDE),
        "left to right, at the right"
    );

    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let rtl = ThemeContext::light().with_direction(Direction::Rtl);
    let r = preset_resolved(Preset::KdeBreeze, &rtl);
    cx.update(|_, cx| assert_eq!(crate::apply(&r, cx), Ok(())));
    settle(cx);
    let (side, track) = line(cx, "native-scroll-bar-vertical-track", true).expect("a line");
    assert_eq!(
        side.origin.x + side.size.width,
        track.origin.x + track.size.width,
        "right to left, on the right side"
    );
    let track_bounds = bounds(cx, "native-scroll-bar-vertical-track");
    assert_eq!(
        track_bounds.left(),
        Pixels::ZERO,
        "right to left, at the left"
    );
}

/// The horizontal bar's line on its top.
#[gpui::test]
fn a_horizontal_tracks_line_is_on_its_top(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(
                    crate::widgets::scroll_area("area", &tracked, div().h_full().w(px(CONTENT)))
                        .axis(gpui_base::ScrollbarAxis::Horizontal),
                )
                .into_any_element()
        }),
    );
    settle(cx);
    let track = bounds(cx, "native-scroll-bar-horizontal-track");
    assert_eq!(track.bottom(), px(SIDE), "below the content");
    let top = cx.update(|window, _| {
        let d = track.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            !q.background.is_transparent()
                && q.bounds.origin == d.origin
                && q.bounds.size.width == d.size.width
                && q.bounds.size.height < d.size.height
        })
    });
    assert!(top, "a line along the track's top");
}

/// `r`'s handle filled red where the view has the focus, green where it
/// has not, blue with the pointer on the bar beside it, yellow under the
/// pointer and cyan pressed.
fn five_fills(r: &mut ResolvedTheme) {
    let fill = |c| PartPatch::new().fill(Paint::Solid(c));
    let rule = |states, c| ScrollbarRule::new().states(states).thumb(fill(c));
    r.apply_patch(
        &ThemePatch::new()
            .scrollbar(ScrollbarRule::new().thumb(fill(RED)))
            .scrollbar(rule(WidgetState::UNFOCUSED_VIEW, GREEN))
            .scrollbar(rule(WidgetState::HOVER_WITHIN, BLUE))
            .scrollbar(rule(WidgetState::HOVER, YELLOW))
            .scrollbar(rule(WidgetState::PRESSED, CYAN)),
    );
}

#[gpui::test]
fn the_handle_of_a_focused_view_is_its_own(cx: &mut TestAppContext) {
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        five_fills,
        CONTENT,
        true,
    );
    let colour = fill_over(cx, "native-scroll-bar-vertical-thumb");
    assert!(colour.is_some_and(|c| same(c, RED)), "focused: {colour:?}");
}

#[gpui::test]
fn the_handle_answers_hover_within_pressed_and_focus(cx: &mut TestAppContext) {
    let thumb = "native-scroll-bar-vertical-thumb";
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        five_fills,
        CONTENT,
        false,
    );
    let colour = fill_over(cx, thumb);
    assert!(
        colour.is_some_and(|c| same(c, GREEN)),
        "unfocused: {colour:?}"
    );

    let track = bounds(cx, "native-scroll-bar-vertical-track");
    let beside = point(track.center().x, track.bottom() - px(10.));
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    settle(cx);
    let colour = fill_over(cx, thumb);
    assert!(
        colour.is_some_and(|c| same(c, BLUE)),
        "on the bar: {colour:?}"
    );

    let on = bounds(cx, thumb).center();
    cx.simulate_mouse_move(on, None, Modifiers::default());
    settle(cx);
    let colour = fill_over(cx, thumb);
    assert!(
        colour.is_some_and(|c| same(c, YELLOW)),
        "on the handle: {colour:?}"
    );

    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::default());
    settle(cx);
    let colour = fill_over(cx, thumb);
    assert!(colour.is_some_and(|c| same(c, CYAN)), "pressed: {colour:?}");
    cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::default());
}

/// A press on the track moves the handle's middle to the press and holds
/// it, whether the theme states how the bar answers or not: a move then
/// drags it, and it is drawn pressed until the release.
#[gpui::test]
fn a_press_on_the_track_then_a_move_drags_the_handle(base: &mut TestAppContext) {
    for stated in [true, false] {
        track_pressed(&mut base.clone(), stated);
    }
}

/// [`a_press_on_the_track_then_a_move_drags_the_handle`], with kde-breeze's
/// `scrollbar.interaction` where `stated`, else with none.
fn track_pressed(cx: &mut TestAppContext, stated: bool) {
    let (cx, handle) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            five_fills(r);
            if !stated {
                r.scrollbar.interaction = None;
            }
        },
        CONTENT,
        false,
    );
    let track = bounds(cx, "native-scroll-bar-vertical-track");
    let extent = CONTENT - SIDE;
    // The handle runs inside the 3 each arrow takes (K300).
    let run = SIDE - 6.;
    let length = run * SIDE / CONTENT;
    let travel = run - length;
    let at = point(track.center().x, px(150.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    let expected = |middle: f32| extent * ((middle - 3. - length / 2.) / travel);
    assert_eq!(handle.offset().y, px(-expected(150.)), "the jump");
    let colour = fill_over(cx, "native-scroll-bar-vertical-thumb");
    assert!(colour.is_some_and(|c| same(c, CYAN)), "held: {colour:?}");
    let to = point(at.x, px(160.));
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(handle.offset().y, px(-expected(160.)), "the drag");
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    settle(cx);
    let colour = fill_over(cx, "native-scroll-bar-vertical-thumb");
    assert!(
        !colour.is_some_and(|c| same(c, CYAN)),
        "released: {colour:?}"
    );
}

/// No strip while nothing scrolls: the content keeps the area's width.
#[gpui::test]
fn no_strip_while_nothing_scrolls(cx: &mut TestAppContext) {
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        SIDE / 2.,
        false,
    );
    assert!(
        cx.debug_bounds("native-scroll-bar-vertical-track")
            .is_none()
    );
    assert_eq!(bounds(cx, "content").size.width, px(SIDE));
}

/// Where the bar does not float, it stands beside the content, which is
/// laid out narrower by the groove; where it floats, it lies over it.
#[gpui::test]
fn the_bar_stands_beside_or_over_the_content(cx: &mut TestAppContext) {
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        CONTENT,
        false,
    );
    let track = bounds(cx, "native-scroll-bar-vertical-track");
    assert_eq!(bounds(cx, "content").right(), track.left(), "beside");
}

#[gpui::test]
fn a_floating_bar_lies_over_the_content(cx: &mut TestAppContext) {
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.scrollbar.overlay_mode = true,
        CONTENT,
        false,
    );
    let track = bounds(cx, "native-scroll-bar-vertical-track");
    assert_eq!(bounds(cx, "content").right(), px(SIDE), "over");
    assert_eq!(track.right(), px(SIDE), "over, at the right edge");
}

/// An inner area `INNER` high in an outer one `SIDE` high, under
/// kde-breeze with `chaining`; both handles.
fn nested_window(
    cx: &mut TestAppContext,
    chaining: Option<bool>,
    inner_content: f32,
) -> (&mut VisualTestContext, ScrollHandle, ScrollHandle) {
    let outer = ScrollHandle::new();
    let inner = ScrollHandle::new();
    let (o, i) = (outer.clone(), inner.clone());
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        move |r| r.layout.scroll_chaining = chaining,
        Box::new(move |_, _| {
            let inner_area = div().debug_selector(|| "inner-area".into()).child(
                crate::widgets::scroll_area("inner", &i, div().w_full().h(px(inner_content)))
                    .h(px(INNER)),
            );
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(crate::widgets::scroll_area(
                    "outer",
                    &o,
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .child(inner_area)
                        .child(div().w_full().h(px(CONTENT))),
                ))
                .into_any_element()
        }),
    );
    settle(cx);
    (cx, outer, inner)
}

const INNER: f32 = 100.0;

/// One notch of the wheel down over `at`, and a redraw.
fn notch(cx: &mut VisualTestContext, at: Point<Pixels>, by: f32) {
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-by))),
        modifiers: Modifiers::default(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    cx.run_until_parked();
    settle(cx);
}

/// The wheel at an inner area's end (4741): before it only the inner area
/// moves; at it, unstated, base's chain moves the page; stated `false`,
/// the page stays.
#[gpui::test]
fn the_wheel_at_an_inner_end_moves_the_page(cx: &mut TestAppContext) {
    let (cx, outer, inner) = nested_window(cx, None, 2. * INNER);
    let at = point(px(50.), px(INNER / 2.));
    notch(cx, at, 30.);
    assert_eq!(inner.offset().y, px(-30.), "the inner area moves");
    assert_eq!(outer.offset().y, Pixels::ZERO, "the page stays");
    notch(cx, at, 200.);
    notch(cx, at, 30.);
    assert_eq!(inner.offset().y, px(-INNER), "the inner area at its end");
    assert!(outer.offset().y < Pixels::ZERO, "unstated: the page moves");
}

#[gpui::test]
fn with_no_chaining_the_page_stays_at_an_inner_end(cx: &mut TestAppContext) {
    let (cx, outer, inner) = nested_window(cx, Some(false), 2. * INNER);
    let at = point(px(50.), px(INNER / 2.));
    notch(cx, at, 200.);
    notch(cx, at, 30.);
    assert_eq!(inner.offset().y, px(-INNER), "the inner area at its end");
    assert_eq!(
        outer.offset().y,
        Pixels::ZERO,
        "stated false: the page stays"
    );
}

/// The wheel over an inner area's bar moves the area, and at its end the
/// page, as KDE's bar leaves a wheel that moved nothing to the page (not
/// measured; the G5 G6 review's fixes, item 3).
#[gpui::test]
fn the_wheel_over_a_bar_at_its_end_moves_the_page(cx: &mut TestAppContext) {
    let (cx, outer, inner) = nested_window(cx, None, 2. * INNER);
    let area = bounds(cx, "inner-area");
    let on_bar = point(area.right() - px(2.), area.top() + px(INNER / 2.));
    notch(cx, on_bar, 30.);
    assert_eq!(inner.offset().y, px(-30.), "the inner area moves");
    assert_eq!(outer.offset().y, Pixels::ZERO, "the page stays");
    notch(cx, on_bar, 200.);
    let page = outer.offset().y;
    notch(cx, on_bar, 30.);
    assert_eq!(inner.offset().y, px(-INNER), "the inner area at its end");
    assert!(outer.offset().y < page, "at its end the page moves");
}

/// The wheel the bar keeps leaves the claim the areas round it made in
/// gpui-base's `ScrollOwner` (`scroll_bounce.rs`, `take_scroll` never runs
/// for them), which gpui-base keeps crate-private: it does no harm, as each
/// area clears its own claim before it claims anew (`claimed_around`). After
/// the bar kept a mouse wheel, the page and the inner area each take the
/// next by the whole of it (the G11 G10 review, item 6).
#[gpui::test]
fn the_wheel_the_bar_keeps_leaves_the_areas_round_it_working(cx: &mut TestAppContext) {
    the_bar_keeps_and_the_areas_take(cx, notch);
}

/// [`the_wheel_the_bar_keeps_leaves_the_areas_round_it_working`] with a
/// trackpad's gestures, each begun and ended.
#[gpui::test]
fn the_gesture_the_bar_keeps_leaves_the_areas_round_it_working(cx: &mut TestAppContext) {
    the_bar_keeps_and_the_areas_take(cx, gesture);
}

/// A gesture of `by` down over `at`, begun, moved and ended, and a redraw.
fn gesture(cx: &mut VisualTestContext, at: Point<Pixels>, by: f32) {
    for (phase, by) in [
        (gpui::TouchPhase::Started, 0.),
        (gpui::TouchPhase::Moved, by),
        (gpui::TouchPhase::Ended, 0.),
    ] {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-by))),
            modifiers: Modifiers::default(),
            touch_phase: phase,
            source: gpui::ScrollSource::Pointer,
        });
    }
    cx.run_until_parked();
    settle(cx);
}

/// `scroll` over the inner area's bar, then over the page, then over the
/// inner area's content: the bar keeps the first, the page and the inner
/// area take the next two whole.
fn the_bar_keeps_and_the_areas_take(
    cx: &mut TestAppContext,
    scroll: fn(&mut VisualTestContext, Point<Pixels>, f32),
) {
    let (cx, outer, inner) = nested_window(cx, None, 4. * INNER);
    let area = bounds(cx, "inner-area");
    scroll(
        cx,
        point(area.right() - px(2.), area.top() + px(INNER / 2.)),
        30.,
    );
    assert_eq!(inner.offset().y, px(-30.), "the bar keeps the wheel");
    assert_eq!(outer.offset().y, Pixels::ZERO, "the page stays");
    scroll(cx, point(px(50.), px(INNER + 50.)), 30.);
    assert_eq!(outer.offset().y, px(-30.), "then the page takes the wheel");
    let area = bounds(cx, "inner-area");
    scroll(
        cx,
        point(area.left() + px(50.), area.top() + px(INNER / 2.)),
        30.,
    );
    assert_eq!(inner.offset().y, px(-60.), "and the inner area");
}

/// Stated `false`, an area inside an inner area that stands at its end
/// still scrolls: the chain stops the wheel after the areas inside it have
/// had it (the G5 G6 review's fixes, item 4).
#[gpui::test]
fn with_no_chaining_an_area_inside_an_inner_end_scrolls(cx: &mut TestAppContext) {
    let outer = ScrollHandle::new();
    let inner = ScrollHandle::new();
    let deepest = ScrollHandle::new();
    let (o, i, d) = (outer.clone(), inner.clone(), deepest.clone());
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.layout.scroll_chaining = Some(false),
        Box::new(move |_, _| {
            let deepest_area =
                crate::widgets::scroll_area("deepest", &d, div().w_full().h(px(2. * INNER)))
                    .h(px(INNER / 2.));
            let inner_area = crate::widgets::scroll_area(
                "inner",
                &i,
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(div().w_full().h(px(INNER)))
                    .child(deepest_area),
            )
            .h(px(INNER));
            div()
                .w(px(SIDE))
                .h(px(SIDE))
                .child(crate::widgets::scroll_area(
                    "outer",
                    &o,
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .child(inner_area)
                        .child(div().w_full().h(px(CONTENT))),
                ))
                .into_any_element()
        }),
    );
    settle(cx);
    notch(cx, point(px(50.), px(INNER / 4.)), 200.);
    assert_eq!(
        inner.offset().y,
        px(-INNER / 2.),
        "the inner area at its end"
    );
    notch(cx, point(px(50.), px(3. * INNER / 4.)), 30.);
    assert_eq!(deepest.offset().y, px(-30.), "the area inside it moves");
    assert_eq!(inner.offset().y, px(-INNER / 2.), "the inner area stays");
    assert_eq!(outer.offset().y, Pixels::ZERO, "the page stays");
}

/// Where the theme's bar maps in one state the pointer gives it but not in
/// another (here the hovered handle's shadow is past the mesh's bound, as
/// in `a_shadow_past_the_meshs_bound_is_unmapped`), gpui-base's bar is
/// drawn in its place, never a bar that takes presses and draws nothing
/// (the G5 G6 review's fixes, item 6).
#[gpui::test]
fn a_bar_the_theme_maps_in_some_states_only_is_gpui_bases(cx: &mut TestAppContext) {
    let past_the_bound = |r: &mut ResolvedTheme| {
        let shadow = ShadowLayer {
            spread: 1e4,
            color: RED,
            ..ShadowLayer::default()
        };
        r.apply_patch(
            &ThemePatch::new().scrollbar(
                ScrollbarRule::new()
                    .states(WidgetState::HOVER)
                    .thumb(PartPatch::new().shadows(Some(Arc::from([shadow])))),
            ),
        );
    };
    let (cx, _) = area_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        past_the_bound,
        CONTENT,
        false,
    );
    assert!(
        cx.debug_bounds("native-scroll-bar-vertical-track")
            .is_none(),
        "the theme's bar is not drawn"
    );
    let strip = Bounds::new(
        point(px(SIDE - 30.), Pixels::ZERO),
        gpui::size(px(30.), px(SIDE)),
    );
    let drawn = cx.update(|window, _| {
        let strip = strip.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            !q.background.is_transparent()
                && strip.contains(&q.bounds.origin)
                && strip.contains(&q.bounds.bottom_right())
        })
    });
    assert!(drawn, "gpui-base's bar is drawn at the side");
}

/// Where the inner area has nothing to scroll, base passes the wheel on at
/// once (Qt Widgets does, K127): the page moves.
#[gpui::test]
fn an_inner_area_with_nothing_to_scroll_passes_the_wheel_on(cx: &mut TestAppContext) {
    let (cx, outer, _) = nested_window(cx, Some(true), INNER / 2.);
    notch(cx, point(px(50.), px(INNER / 4.)), 30.);
    assert_eq!(outer.offset().y, px(-30.), "the page moves at once");
}
