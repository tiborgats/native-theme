//! G1's tests (0.8.3 spec, the gpui part, G1, Tests): a part's box, its
//! looks and its marks, read from the painted scene.

use std::sync::Arc;

use gpui::{Hsla, MouseButton, Rgba};
use native_theme::{
    Color, CornerRadius, MarkShape, Paint, PartStated, PartStyle, ShadowLayer, Stroke, StrokeAlign,
    StrokeSide, Timing, Transition,
};

#[cfg(not(feature = "gpui-fast"))]
use super::scroll_bars::{composited, near};
use super::*;

const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);
const BLACK: Color = Color::new(0.0, 0.0, 0.0, 1.0);
const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);

/// A part stating only its fill, `colour`.
fn filled(colour: Color) -> PartStyle {
    let mut part = PartStyle::default();
    part.fill = Paint::Solid(colour);
    part.stated = PartStated::FILL;
    part
}

/// A shadow layer of `colour`, moved by `(x, y)`, with no blur or spread.
fn sharp(colour: Color, x: f32, y: f32) -> ShadowLayer {
    ShadowLayer {
        offset_x: x,
        offset_y: y,
        color: colour,
        ..ShadowLayer::default()
    }
}

/// `part` with the shadow list `layers` stated.
fn shadowed(mut part: PartStyle, layers: Vec<ShadowLayer>) -> PartStyle {
    part.shadows = Some(layers.into());
    part.stated |= PartStated::SHADOWS;
    part
}

/// A window drawing a frame of `part` 100 by 40, 20 px into the harness,
/// the box reported as "frame".
fn frame_window(
    cx: &mut TestAppContext,
    frame: impl Fn() -> PartFrame + 'static,
) -> &mut VisualTestContext {
    window_with(
        cx,
        None,
        Box::new(move |_, _| {
            frame()
                .m(px(20.))
                .w(px(100.))
                .h(px(40.))
                .child(div().size_full().debug_selector(|| "frame".into()))
                .into_any_element()
        }),
    )
}

/// The colour of the quad that paints the device point `(x, y)` last, in
/// paint order on official GPUI (on GPUI Fast, any quad there).
fn colour_at(cx: &mut VisualTestContext, x: f32, y: f32) -> Option<Rgba> {
    cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .rev()
            .find(|q| {
                let b = q.bounds;
                b.origin.x.0 <= x
                    && x < b.origin.x.0 + b.size.width.0
                    && b.origin.y.0 <= y
                    && y < b.origin.y.0 + b.size.height.0
                    && !q.background.is_transparent()
            })
            .and_then(|q| q.background.as_solid())
            .map(Hsla::to_rgb)
    })
}

/// Whether `a` and `b` are the same colour within a step of 255.
fn same(a: Rgba, b: Color) -> bool {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= 1.0 / 255.0)
}

/// The frame's box in device pixels.
fn device_box(cx: &mut VisualTestContext) -> Bounds<gpui::ScaledPixels> {
    let b = bounds(cx, "frame");
    cx.update(|window, _| b.scale(window.scale_factor()))
}

#[test]
fn shadows_of_tells_an_unstated_list_from_none() {
    let unstated = filled(WHITE);
    let none = shadowed(filled(WHITE), Vec::new());
    assert_eq!(
        crate::widgets::shadows_of(&unstated),
        None,
        "unstated: the toolkit's own"
    );
    assert_eq!(
        crate::widgets::shadows_of(&none),
        Some(Vec::new()),
        "stated as none"
    );
}

/// A shadow of a spread of 1e4 px, of a blur of 1e9 px, or with a number
/// not finite is `Unmapped`: its mesh would pass the bound of 8 MiB even
/// round an empty box, or cannot be counted; nothing is built, and the
/// call returns. KDE's largest, its window's (K6, a blur of 48), maps.
#[test]
fn a_shadow_past_the_meshs_bound_is_unmapped() {
    let layer = |x: f32, blur: f32, spread: f32| ShadowLayer {
        offset_x: x,
        blur,
        spread,
        color: BLACK,
        ..ShadowLayer::default()
    };
    for (what, shadow) in [
        ("spread 1e4", layer(0.0, 0.0, 1e4)),
        ("blur 1e9", layer(0.0, 1e9, 0.0)),
        ("an infinite offset", layer(f32::INFINITY, 0.0, 0.0)),
        ("an infinite blur", layer(0.0, f32::INFINITY, 0.0)),
        ("a spread not a number", layer(0.0, 0.0, f32::NAN)),
    ] {
        let part = shadowed(filled(WHITE), vec![shadow]);
        assert_eq!(
            PartFrame::new(&part, "test.part").err(),
            Some(crate::Unmapped("test.part")),
            "{what}"
        );
    }
    let k6 = shadowed(
        filled(WHITE),
        vec![
            ShadowLayer {
                offset_y: 12.0,
                ..layer(0.0, 48.0, -3.0)
            },
            ShadowLayer {
                offset_y: 6.0,
                ..layer(0.0, 24.0, -3.0)
            },
        ],
    );
    assert!(PartFrame::new(&k6, "test.part").is_ok(), "K6 maps");
}

/// A part whose corners are infinite is `Unmapped` (the G5 G6 review's
/// fixes, item 8): no box can be drawn round them.
#[test]
fn infinite_corners_are_unmapped() {
    let mut part = filled(WHITE);
    part.corners.radius = CornerRadius::Uniform(f32::INFINITY);
    part.stated |= PartStated::CORNERS;
    assert_eq!(
        PartFrame::new(&part, "test.part").err(),
        Some(crate::Unmapped("test.part"))
    );
}

/// Only what the window shows of a shadow is computed: a spread of 400 px
/// round the harness's 100 by 40 part, 20 px from the window's left and
/// top, reaches past them, and is painted up to them, not beyond; to the
/// right and below, where the window goes on, it reaches its spread.
#[gpui::test]
fn a_shadow_is_computed_only_within_the_window(cx: &mut TestAppContext) {
    let spread = 400.0;
    let part = shadowed(
        PartStyle::default(),
        vec![ShadowLayer {
            spread,
            color: RED,
            ..ShadowLayer::default()
        }],
    );
    let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
    let b = device_box(cx);
    let (s, reds) = cx.update(|window, _| {
        let reds: Vec<_> = scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.background
                    .as_solid()
                    .is_some_and(|c| same(c.to_rgb(), RED))
            })
            .map(|q| q.bounds)
            .collect();
        (window.scale_factor(), reds)
    });
    assert!(!reds.is_empty(), "the spread is painted");
    let reach = reds
        .iter()
        .fold([f32::MAX, f32::MAX, 0.0, 0.0], |[l, t, r, b], q| {
            [
                l.min(q.origin.x.0),
                t.min(q.origin.y.0),
                r.max(q.origin.x.0 + q.size.width.0),
                b.max(q.origin.y.0 + q.size.height.0),
            ]
        });
    assert_eq!(
        reach,
        [
            0.0,
            0.0,
            b.origin.x.0 + b.size.width.0 + spread * s,
            b.origin.y.0 + b.size.height.0 + spread * s
        ],
        "cut at the window's left and top"
    );
}

/// A shadow that maps, whose mesh passes the budget only where it is
/// painted, is left out there and reported ([`crate::widgets::dropped_shadows`],
/// the G5 G6 review's fixes, item 1): a spread of 700 px fits at scale 1,
/// and at scale 2 spans more pixels than the budget allows (its least
/// nine-slice 2801 px square, and within the window from its corner to
/// past the part's far edges); the part's fill is drawn all the same.
#[gpui::test]
fn a_shadow_left_out_while_painting_is_reported(cx: &mut TestAppContext) {
    let part = shadowed(
        filled(GREEN),
        vec![ShadowLayer {
            spread: 700.0,
            color: RED,
            ..ShadowLayer::default()
        }],
    );
    // Each scale draws the part at a home of its own: the report keeps
    // every home it was given.
    let home = std::rc::Rc::new(std::cell::Cell::new("test.first"));
    let drawn_at = home.clone();
    let cx = frame_window(cx, move || {
        PartFrame::new(&part, drawn_at.get()).expect("maps")
    });
    for (scale, at, dropped) in [(1.0, "test.one", false), (2.0, "test.two", true)] {
        home.set(at);
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        assert_eq!(
            crate::widgets::dropped_shadows().contains(&crate::Unmapped(at)),
            dropped,
            "scale {scale}: left out and reported"
        );
    }
    let b = device_box(cx);
    let centre = b.center();
    assert!(
        colour_at(cx, centre.x.0, centre.y.0).is_some_and(|c| same(c, GREEN)),
        "the fill is drawn"
    );
}

#[gpui::test]
fn a_part_without_shadows_paints_none_outside_its_box(cx: &mut TestAppContext) {
    for part in [filled(WHITE), shadowed(filled(WHITE), Vec::new())] {
        let cx = frame_window(cx, move || {
            PartFrame::new(&part, "test").expect("a white box maps")
        });
        let b = device_box(cx);
        let outside = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| !q.background.is_transparent())
                .filter(|q| !b.contains(&q.bounds.origin))
                .count()
        });
        assert_eq!(outside, 0, "nothing painted outside the box");
    }
}

#[gpui::test]
fn of_two_shadow_layers_the_first_lies_in_front(cx: &mut TestAppContext) {
    let part = shadowed(
        PartStyle::default(),
        vec![sharp(RED, 6.0, 6.0), sharp(BLUE, 10.0, 10.0)],
    );
    let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
    let b = device_box(cx);
    let s = cx.update(|window, _| window.scale_factor());
    let (right, bottom) = (
        b.origin.x.0 + b.size.width.0,
        b.origin.y.0 + b.size.height.0,
    );
    let both = colour_at(cx, right + 4.5 * s, bottom + 4.5 * s);
    assert!(
        both.is_some_and(|c| same(c, RED)),
        "where both lie: {both:?}"
    );
    let back = colour_at(cx, right + 8.5 * s, bottom + 8.5 * s);
    assert!(
        back.is_some_and(|c| same(c, BLUE)),
        "the back one alone: {back:?}"
    );
}

/// An opaque white part with round corners and no line, and a red shadow
/// grown round it: a device pixel the corner's arc crosses holds the whole
/// shadow under the fill, `a·(1 − c)/(1 − c·f)` at `f` = 1, so the cell is
/// cut once, by the share the box leaves (the G11 G10 review, item 1: the
/// fill's alpha was lost there and the shadow cut twice).
#[gpui::test]
fn a_filled_part_with_no_line_cuts_its_corner_shadow_once(cx: &mut TestAppContext) {
    const RADIUS: f32 = 10.0;
    let mut part = shadowed(
        filled(WHITE),
        vec![ShadowLayer {
            spread: 4.0,
            color: RED,
            ..ShadowLayer::default()
        }],
    );
    part.corners = native_theme::Corners::uniform(RADIUS);
    part.stated |= PartStated::CORNERS;
    let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
    let b = device_box(cx);
    let s = cx.update(|window, _| window.scale_factor());
    let radius = RADIUS * s;
    // The pixel on the top left corner's diagonal whose centre lies outside
    // the arc and whose inner corner inside it.
    let k = (radius * (1.0 - std::f32::consts::FRAC_1_SQRT_2)).floor();
    let reach = |d: f32| (radius - d) * std::f32::consts::SQRT_2;
    assert!(
        reach(k + 0.5) > radius && reach(k + 1.0) < radius,
        "the arc crosses the pixel at {k}"
    );
    let (x, y) = (b.origin.x.0 + k + 0.5, b.origin.y.0 + k + 0.5);
    let shadow = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                let q = q.bounds;
                q.origin.x.0 <= x
                    && x < q.origin.x.0 + q.size.width.0
                    && q.origin.y.0 <= y
                    && y < q.origin.y.0 + q.size.height.0
            })
            .filter_map(|q| q.background.as_solid())
            .map(Hsla::to_rgb)
            .find(|c| c.r > 0.5 && c.g < 0.5)
    });
    assert!(
        shadow.is_some_and(|c| c.a >= 1.0 - 1.0 / 255.0),
        "the corner's edge pixel holds the whole shadow: {shadow:?}"
    );
}

/// A white part with four sides of four colours, 1, 2, 3 and 4 px wide,
/// inside its edge, and a grey shadow below it.
fn four_sides() -> PartStyle {
    let side = |width, paint| StrokeSide { width, paint };
    let mut part = shadowed(
        filled(WHITE),
        vec![sharp(Color::new(0.5, 0.5, 0.5, 1.0), 0.0, 5.0)],
    );
    part.stroke = Stroke::sides(
        side(1.0, Paint::Solid(RED)),
        side(2.0, Paint::Solid(GREEN)),
        side(3.0, Paint::Solid(BLUE)),
        side(4.0, Paint::Solid(BLACK)),
        StrokeAlign::Inside,
    );
    part.stated |= PartStated::STROKE;
    part
}

#[gpui::test]
fn sides_of_four_colours_are_four_quads(cx: &mut TestAppContext) {
    let cx = frame_window(cx, || PartFrame::new(&four_sides(), "test").expect("maps"));
    let b = bounds(cx, "frame");
    let quads = cx.update(|window, _| {
        let s = window.scale_factor();
        let at = |l: f32, t: f32, r: f32, bt: f32| {
            gpui::Bounds::from_corners(point(px(l), px(t)), point(px(r), px(bt))).scale(s)
        };
        let [l, t, r, bt] = [b.left(), b.top(), b.right(), b.bottom()].map(f32::from);
        let expected = [
            (at(l, t, r, t + 1.0), RED),
            (at(r - 2.0, t + 1.0, r, bt - 3.0), GREEN),
            (at(l, bt - 3.0, r, bt), BLUE),
            (at(l, t + 1.0, l + 4.0, bt - 3.0), BLACK),
            (at(l, t, r, bt), WHITE),
        ];
        let painted = scene_quads(window);
        expected.map(|(bounds, colour)| {
            painted
                .iter()
                .position(|q| {
                    q.bounds == bounds
                        && q.background
                            .as_solid()
                            .is_some_and(|c| same(c.to_rgb(), colour))
                })
                .map(|index| (index, painted.len()))
        })
    });
    for (side, found) in ["top", "right", "bottom", "left", "fill"].iter().zip(quads) {
        assert!(found.is_some(), "the {side} is painted as stated");
    }
    #[cfg(not(feature = "gpui-fast"))]
    {
        let order: Vec<usize> = quads.iter().flatten().map(|(i, _)| *i).collect();
        let fill = order[4];
        assert!(
            order[..4].iter().all(|side| *side > fill),
            "the fill before the lines: {order:?}"
        );
        let grey = cx.update(|window, _| {
            scene_quads(window).iter().position(|q| {
                q.background
                    .as_solid()
                    .is_some_and(|c| same(c.to_rgb(), Color::new(0.5, 0.5, 0.5, 1.0)))
            })
        });
        assert!(
            grey.is_some_and(|shadow| shadow < fill),
            "the shadow before the fill: {grey:?}, {order:?}"
        );
    }
}

/// A part of round corners whose sides are one width, `RED` but the side
/// `odd`, which is `paint` `width` wide.
fn rounded_with_one_odd_side(odd: usize, width: f32, paint: Paint) -> PartStyle {
    let mut sides = [(); 4].map(|_| StrokeSide {
        width: 1.0,
        paint: Paint::Solid(RED),
    });
    if let Some(side) = sides.get_mut(odd) {
        *side = StrokeSide { width, paint };
    }
    let [top, right, bottom, left] = sides;
    let mut part = filled(WHITE);
    part.stroke = Stroke::sides(top, right, bottom, left, StrokeAlign::Inside);
    part.corners.radius = CornerRadius::Uniform(4.0);
    part.stated |= PartStated::STROKE | PartStated::CORNERS;
    part
}

/// Beside a round corner, three sides of one colour and a fourth of
/// another are each drawn in their own (L27, Windows' darker lower edge):
/// the `RED` line down to the last device row of the box, the `BLUE` one on
/// that row alone, so no pixel holds both. Without the edge's own colour
/// one `RED` line is drawn on all four sides.
#[gpui::test]
fn a_side_of_its_own_colour_beside_round_corners_is_drawn_on_its_edge(cx: &mut TestAppContext) {
    let part = rounded_with_one_odd_side(2, 1.0, Paint::Solid(BLUE));
    assert!(
        PartFrame::new(&part, "test.part").is_ok(),
        "three sides of one colour beside a round corner map"
    );
    let cx = frame_window(cx, move || {
        PartFrame::new(&part, "test.part").expect("maps")
    });
    let b = bounds(cx, "frame");
    let (bottom, shown) = cx.update(|window, _| {
        let quads = scene_quads(window);
        let rows = |colour: Color| {
            let of = quads
                .iter()
                .filter(|q| q.border_widths.top.0 > 0.0 && q.border_color == crate::hsla(colour))
                .map(|q| q.bounds.intersect(&q.content_mask.bounds));
            of.fold(None, |rows: Option<(f32, f32)>, q| {
                let (top, bottom) = rows.unwrap_or((f32::INFINITY, 0.0));
                Some((top.min(q.top().0), bottom.max(q.bottom().0)))
            })
        };
        let scaled = b.scale(window.scale_factor());
        (scaled.bottom().0, [rows(RED), rows(BLUE)])
    });
    let line = cx.update(|window, _| {
        super::super::frame::snapped_stroke(1.0, window.scale_factor()) * window.scale_factor()
    });
    let [Some((_, red)), Some(blue)] = shown else {
        assert_eq!(shown, [Some((0.0, 0.0)); 2], "a line of each colour");
        return;
    };
    assert_eq!(red, bottom - line, "the three sides' line ends above");
    assert_eq!(blue, (bottom - line, bottom), "the bottom's, on its edge");
}

/// The device rows, from the box's top, of each line painted in `colour` by
/// gpui's border, and the widths of the border.
fn bordered_rows(cx: &mut VisualTestContext, colour: Hsla) -> Vec<([f32; 2], [f32; 4])> {
    let b = bounds(cx, "frame");
    cx.update(|window, _| {
        let top = b.scale(window.scale_factor()).top().0;
        scene_quads(window)
            .iter()
            .filter(|q| q.border_color == colour && q.border_widths.top.0 > 0.0)
            .map(|q| {
                let shown = q.bounds.intersect(&q.content_mask.bounds);
                let w = q.border_widths;
                (
                    [shown.top().0 - top, shown.bottom().0 - top],
                    [w.top, w.right, w.bottom, w.left].map(|width| width.0),
                )
            })
            .collect()
    })
}

/// Beside a round corner a bottom side twice as thick in a colour of its
/// own, WinUI's focused field's (L28), keeps both: the `RED` line ends where
/// the `BLUE` one begins, 2 wide on the box's lower edge, at each scale on
/// whole device pixels; beside a continuous corner too, where each is the
/// area between two paths. Without its own width the prevailing line alone
/// was drawn, 1 wide and `RED` on all four sides.
#[gpui::test]
fn a_side_of_its_own_width_beside_round_corners_keeps_it(cx: &mut TestAppContext) {
    let part = rounded_with_one_odd_side(2, 2.0, Paint::Solid(BLUE));
    let round = part.clone();
    let cx = frame_window(cx, move || {
        PartFrame::new(&round, "test.part").expect("maps")
    });
    for (scale, thin, thick, high) in [
        (1.0, 1.0, 2.0, 40.0),
        (1.25, 1.0, 2.0, 50.0),
        (1.5, 1.0, 3.0, 60.0),
        (2.0, 2.0, 4.0, 80.0),
    ] {
        cx.simulate_scale_factor_change(scale);
        repaint(cx);
        let widths = [thin, thin, thick, thin];
        let red = bordered_rows(cx, crate::hsla(RED));
        assert!(
            red.iter()
                .any(|(rows, own)| rows[1] == high - thick && *own == widths),
            "x {scale}: the three sides' line {red:?}"
        );
        let blue = bordered_rows(cx, crate::hsla(BLUE));
        assert!(
            !blue.is_empty()
                && blue
                    .iter()
                    .all(|(rows, own)| *rows == [high - thick, high] && *own == widths),
            "x {scale}: the bottom's {blue:?}"
        );
    }

    let mut curved = part;
    curved.corners.curve = native_theme::CornerCurve::Continuous;
    let mut app = cx.cx.clone();
    let cx = frame_window(&mut app, move || {
        PartFrame::new(&curved, "test.part").expect("maps")
    });
    crate::widgets::frame::take_paths();
    repaint(cx);
    let paths = crate::widgets::frame::take_paths();
    let of = |colour: Color, stroked: bool| {
        paths
            .iter()
            .filter(|(_, width, c)| width.is_some() == stroked && *c == crate::hsla(colour))
            .count()
    };
    assert_eq!((of(RED, false), of(BLUE, false)), (1, 1), "{paths:?}");
    assert_eq!(of(RED, true) + of(BLUE, true), 0, "none a stroke of 1");
}

/// A part filled as `paint`, 8 round, its corners on `curve`.
fn painted(paint: Paint, curve: native_theme::CornerCurve) -> PartStyle {
    let mut part = filled(WHITE);
    part.fill = paint;
    part.corners = native_theme::Corners::uniform(8.0);
    part.corners.curve = curve;
    part.stated |= PartStated::CORNERS;
    part
}

/// A fill in a gradient of two stops is one quad of gpui's own gradient
/// (L31), and one of three stops two, each in its own rows. Without it the
/// part is `Unmapped`.
#[gpui::test]
fn a_linear_gradient_is_painted_between_its_stops(cx: &mut TestAppContext) {
    let gradient = |offsets: &[f32]| {
        let stop = |&offset: &f32| native_theme::GradientStop {
            offset,
            color: if offset < 0.5 { RED } else { BLUE },
        };
        Paint::layers(vec![native_theme::PaintLayer::LinearGradient {
            angle_deg: 180.0,
            stops: offsets.iter().map(stop).collect::<Vec<_>>().into(),
            blend: native_theme::BlendMode::Normal,
        }])
    };
    for (offsets, count) in [(&[0.0, 1.0][..], 1), (&[0.0, 0.25, 1.0][..], 2)] {
        let part = painted(gradient(offsets), native_theme::CornerCurve::Circular);
        assert!(PartFrame::new(&part, "test.part").is_ok(), "{offsets:?}");
        let mut app = cx.clone();
        let cx = frame_window(&mut app, move || {
            PartFrame::new(&part, "test.part").expect("maps")
        });
        let b = bounds(cx, "frame");
        let rows: Vec<_> = cx.update(|window, _| {
            let scaled = b.scale(window.scale_factor());
            let mut rows: Vec<_> = scene_quads(window)
                .iter()
                .filter(|q| q.bounds == scaled && !q.background.is_transparent())
                .filter(|q| q.background.as_solid().is_none())
                .map(|q| q.bounds.intersect(&q.content_mask.bounds))
                .map(|q| {
                    (
                        (q.top().0 - scaled.top().0),
                        (q.bottom().0 - scaled.top().0),
                    )
                })
                .collect();
            rows.dedup();
            rows
        });
        assert!(!rows.is_empty(), "{offsets:?}: a gradient is painted");
        let height = rows.iter().map(|(_, bottom)| *bottom).fold(0.0, f32::max);
        let upper = rows.iter().filter(|(top, _)| *top < height / 4.0).count();
        let crosses = rows
            .iter()
            .any(|(top, bottom)| *top < height / 4.0 && *bottom > height / 4.0);
        assert_eq!(crosses, count == 1, "{offsets:?}: {rows:?}");
        assert!(upper > 0, "{offsets:?}: {rows:?}");
    }
}

/// A continuous corner (L29) is drawn by a path, at the box's own place, as
/// gpui's quad has circles alone; a circular one of the same radius is no
/// path. Without it both are a quad.
#[gpui::test]
fn a_continuous_corner_is_a_path(cx: &mut TestAppContext) {
    use native_theme::CornerCurve;
    for (curve, path) in [
        (CornerCurve::Circular, false),
        (CornerCurve::Continuous, true),
    ] {
        let mut part = painted(Paint::Solid(BLUE), curve);
        part.stroke = Stroke::uniform(1.0, RED);
        part.stated |= PartStated::STROKE;
        let mut app = cx.clone();
        let cx = frame_window(&mut app, move || {
            PartFrame::new(&part, "test.part").expect("maps")
        });
        let b = bounds(cx, "frame");
        crate::widgets::frame::take_paths();
        repaint(cx);
        let paths = crate::widgets::frame::take_paths();
        let scaled = cx.update(|window, _| b.scale(window.scale_factor()));
        let fills = paths
            .iter()
            .filter(|(at, width, colour)| {
                width.is_none() && *at == scaled && *colour == crate::hsla(BLUE)
            })
            .count();
        let lines = paths
            .iter()
            .filter(|(_, width, colour)| width.is_some() && *colour == crate::hsla(RED))
            .count();
        assert_eq!(
            (fills, lines),
            if path { (1, 1) } else { (0, 0) },
            "{curve:?}: {paths:?}"
        );
    }
}

/// Beside a round corner, sides that reduce to no one line stay
/// `Unmapped`: two and two colours, sides of four widths and colours, and
/// one edge drawn alone.
#[test]
fn a_round_corner_beside_sides_of_no_one_line_is_unmapped() {
    let two_and_two = {
        let mut part = rounded_with_one_odd_side(2, 1.0, Paint::Solid(BLUE));
        if let Stroke::Complex(sides) = &part.stroke {
            let mut sides = (**sides).clone();
            sides.left.paint = Paint::Solid(BLUE);
            part.stroke = Stroke::Complex(std::sync::Arc::new(sides));
        }
        part
    };
    let mut four = four_sides();
    four.corners.radius = CornerRadius::Uniform(4.0);
    four.stated |= PartStated::CORNERS;
    let one_edge = {
        let mut part = rounded_with_one_odd_side(0, 1.0, Paint::Solid(RED));
        if let Stroke::Complex(sides) = &part.stroke {
            let mut sides = (**sides).clone();
            for side in [&mut sides.right, &mut sides.bottom, &mut sides.left] {
                *side = StrokeSide::default();
            }
            part.stroke = Stroke::Complex(std::sync::Arc::new(sides));
        }
        part
    };
    for (what, part) in [
        ("two and two", two_and_two),
        ("four widths", four),
        ("one edge alone", one_edge),
    ] {
        assert_eq!(
            PartFrame::new(&part, "test.part").err(),
            Some(crate::Unmapped("test.part")),
            "{what}"
        );
    }
}

/// windows-11's button body, combo box and text field state one side beside
/// round corners in a colour of its own, the bottom one or, in dark, the
/// button's and the combo box's top; each maps, and is drawn with that
/// colour on its edge's row and its other three sides' on the rest (L27).
/// Without the side's own colour the prevailing one was drawn on all four.
#[gpui::test]
fn windows_11s_rounded_fields_keep_their_odd_edge(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::Windows11, &ctx);
        for (home, part) in [
            ("button.body", r.button.body(WidgetState::NONE)),
            ("combo_box.field", r.combo_box.field(WidgetState::NONE)),
            ("input.field", r.input.field(WidgetState::NONE)),
        ] {
            assert!(
                matches!(part.stroke, Stroke::Complex(_))
                    && !matches!(part.stroke.prevailing(), Stroke::Complex(_)),
                "{home} {:?}: no per-side line that reduces to one, so this proves nothing: {:?}",
                ctx.scheme,
                part.stroke
            );
            assert!(
                PartFrame::new(&part, home).is_ok(),
                "{home} {:?} does not map",
                ctx.scheme
            );
            let what = format!("{home} {:?}", ctx.scheme);
            let sides = crate::widgets::stroke_sides_of(&part, home).expect("one colour a side");
            let [Some(top), Some(side), Some(bottom), Some(_)] = sides else {
                panic!("{what}: a line on every side: {sides:?}");
            };
            // The button's and the combo box's in dark is their upper one.
            let (edge, at_top) = if top == side {
                (bottom, false)
            } else {
                (top, true)
            };
            assert!(
                edge.0 != side.0 && edge.1 == 1.0 && side.1 == 1.0,
                "{what}: one edge of 1 in a colour of its own: {sides:?}"
            );
            let mut app = cx.clone();
            let cx = frame_window(&mut app, move || {
                PartFrame::new(&part, "test.part").expect("maps")
            });
            repaint(cx);
            let high = 40.0 * cx.update(|window, _| window.scale_factor());
            let wide = cx.update(|window, _| {
                let scale = window.scale_factor();
                super::super::frame::snapped_stroke(1.0, scale) * scale
            });
            let [side, edge] = [side, edge].map(|(colour, _)| {
                let rows = bordered_rows(cx, colour).into_iter();
                rows.map(|(rows, _)| rows).collect::<Vec<_>>()
            });
            let (own, rest) = if at_top {
                ([0.0, wide], [wide, high])
            } else {
                ([high - wide, high], [0.0, high - wide])
            };
            assert!(
                !edge.is_empty() && edge.iter().all(|rows| *rows == own),
                "{what}: the edge's own line {edge:?}, not {own:?}"
            );
            assert!(
                !side.is_empty() && side.iter().all(|rows| *rows == rest),
                "{what}: the other sides' {side:?}, not {rest:?}"
            );
        }
    }
}

/// L26: windows-11's button body, its line `Outside` its fill and
/// translucent: the line lies inside the body's box and the fill ends at
/// the line's inner edge, so the line shows nothing of it. The body states
/// a darker bottom side beside round corners, `#00000029` under its other
/// three sides' `#0000000f`.
#[gpui::test]
fn a_translucent_line_round_the_fill_does_not_show_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let part = r.button.body(WidgetState::NONE);
    assert!(
        PartFrame::new(&part, "button.body").is_ok(),
        "a round corner beside sides that reduce to one line maps"
    );
    let prevailing = part.stroke.prevailing();
    let Stroke::Uniform {
        width,
        color,
        align: StrokeAlign::Outside,
    } = prevailing
    else {
        panic!(
            "windows-11's button.body states a line outside its fill: {:?}",
            part.stroke
        );
    };
    assert!(color.a < 1.0, "a translucent line: {color:?}");
    let fill = crate::fill(&part, "button.body.fill").expect("a fill of one colour");
    let drawn = part.clone();
    let cx = frame_window(cx, move || {
        PartFrame::new(&drawn, "button.body").expect("maps")
    });
    let b = bounds(cx, "frame");
    let (fills, lines) = cx.update(|window, _| {
        let s = window.scale_factor();
        let inside = Bounds::from_corners(
            point(b.left() + px(width), b.top() + px(width)),
            point(b.right() - px(width), b.bottom() - px(width)),
        )
        .scale(s);
        let painted = scene_quads(window);
        let fills = painted
            .iter()
            .filter(|q| q.bounds == inside && q.background.as_solid() == Some(fill))
            .count();
        let lines: Vec<_> = painted
            .iter()
            .filter(|q| q.bounds == b.scale(s) && q.border_widths.top.0 > 0.0)
            .map(|q| {
                (
                    q.background.is_transparent(),
                    q.border_color,
                    q.border_widths.top.0 / s,
                )
            })
            .collect();
        (fills, lines)
    });
    assert_eq!(fills, 1, "the fill at the line's inner edge");
    let bottom = crate::stroke_sides(&part, "button.body")
        .ok()
        .flatten()
        .and_then(|[_, _, bottom, _]| bottom)
        .map(|(colour, _)| colour);
    assert!(
        lines.contains(&(true, crate::hsla(color), width))
            && lines.iter().all(|(clear, line, own)| {
                *clear && *own == width && (*line == crate::hsla(color) || Some(*line) == bottom)
            }),
        "the line on the part's edge, over nothing of the fill: {lines:?}"
    );
    assert!(
        lines.iter().any(|(_, line, _)| Some(*line) == bottom),
        "the darker bottom side: {lines:?}"
    );
}

/// The three alignments, each with the share of a line's width its fill
/// ends in from the part's edge.
const ALIGNS: [(StrokeAlign, f32); 3] = [
    (StrokeAlign::Inside, 0.0),
    (StrokeAlign::Center, 0.5),
    (StrokeAlign::Outside, 1.0),
];

/// A blue part whose line `width` wide, black at `alpha`, is aligned
/// `align`: all round, or on its left side alone.
fn lined(width: f32, alpha: f32, align: StrokeAlign, all_round: bool) -> PartStyle {
    let line = Color { a: alpha, ..BLACK };
    let mut part = filled(BLUE);
    part.stroke = if all_round {
        Stroke::uniform_aligned(width, line, align)
    } else {
        let none = StrokeSide::default;
        let left = StrokeSide {
            width,
            paint: Paint::Solid(line),
        };
        Stroke::sides(none(), none(), none(), left, align)
    };
    part.stated |= PartStated::STROKE;
    part
}

/// A part's line lies inside its box at every alignment, which says where
/// the fill ends (design run 13): under an opaque and a translucent line 2
/// wide, all round and on the left side alone, the line's outer pixel and
/// its inner one show the line over the fill where the fill reaches them,
/// both at `Inside`, the inner one at `Center`, none at `Outside`, and over
/// what is under the part where it does not; a line 1 wide at `Center` over
/// half the fill at scale 1; the pixel outside the box stays as it was and
/// the one inside the line is the fill.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_parts_fill_ends_where_its_line_is_aligned(cx: &mut TestAppContext) {
    // White is red 255; the fill and the line are red 0.
    let red = |covered: f32, alpha: f32| 255.0 * (1.0 - covered) * (1.0 - alpha);
    for alpha in [1.0, 0.4] {
        for all_round in [true, false] {
            for (align, share) in ALIGNS {
                for (width, scale) in [
                    (2.0_f32, 1.0_f32),
                    (1.0, 1.0),
                    (1.0, 1.25),
                    (1.0, 1.5),
                    (1.0, 2.0),
                ] {
                    let part = lined(width, alpha, align, all_round);
                    let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
                    cx.simulate_scale_factor_change(scale);
                    redraw(cx);
                    let b = device_box(cx);
                    let y = b.origin.y.0 + (b.size.height.0 / 2.0).floor() + 0.5;
                    let mut at =
                        |x: f32| f32::from(composited(cx, b.origin.x.0 + x, y, gpui::white())[0]);
                    // gpui's: halves toward zero.
                    let line = (width * scale - 0.5).ceil();
                    let end = match align {
                        StrokeAlign::Outside => line,
                        _ => share * width * scale,
                    };
                    let line = line as usize;
                    let what = format!("{align:?}, {width} at {scale}, {alpha}, {all_round}");
                    assert_eq!(at(-0.5), 255.0, "{what}: outside the box");
                    for pixel in 0..line {
                        let covered = (pixel as f32 + 1.0 - end).clamp(0.0, 1.0);
                        let (got, want) = (at(pixel as f32 + 0.5), red(covered, alpha));
                        assert!((got - want).abs() <= 1.0, "{what}, {pixel}: {got}, {want}");
                    }
                    assert_eq!(at(line as f32 + 0.5), 0.0, "{what}: the fill");
                }
            }
        }
    }
}

/// The signed distance of the device point `(x, y)` from the edge of a box
/// of the corner radius `radius`, negative inside (gpui-pre-wgpu 0.3.16
/// `src/shaders.wgsl`, `quad_sdf_impl`).
#[cfg(not(feature = "gpui-fast"))]
pub(super) fn from_edge(b: Bounds<gpui::ScaledPixels>, radius: f32, x: f32, y: f32) -> f32 {
    let half = (b.size.width.0 / 2.0, b.size.height.0 / 2.0);
    let corner = (
        (x - b.origin.x.0 - half.0).abs() - half.0 + radius,
        (y - b.origin.y.0 - half.1).abs() - half.1 + radius,
    );
    corner.0.max(0.0).hypot(corner.1.max(0.0)) + corner.0.max(corner.1).min(0.0) - radius
}

/// The device pixel whose centre is `(x, y)` as gpui's quad shader draws the
/// window's quads over `ground`, round corners with it (gpui-pre-wgpu 0.3.16
/// `src/shaders.wgsl`, `fs_quad`): each of one corner radius and one line
/// width all round. Official GPUI's scene, in paint order.
#[cfg(not(feature = "gpui-fast"))]
pub(super) fn shaded(cx: &mut VisualTestContext, x: f32, y: f32, ground: Hsla) -> Rgba {
    let quads = cx.update(|window, _| scene_quads(window));
    quads.into_iter().fold(ground.to_rgb(), |under, q| {
        let outer = from_edge(q.bounds, q.corner_radii.top_left.0, x, y);
        let width = q.border_widths.top.0;
        let fill = q.background.as_solid().unwrap_or_default().to_rgb();
        let line = q.border_color.to_rgb();
        let lined = if width > 0.0 {
            (0.5 + outer + width).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // The line over the fill, where it is, and both over what is under.
        let a = line.a + fill.a * (1.0 - line.a);
        let over = |l: f32, f: f32| {
            if a > 0.0 {
                (l * line.a + f * fill.a * (1.0 - line.a)) / a
            } else {
                0.0
            }
        };
        let mixed = |f: f32, l: f32| f + (l - f) * lined;
        let covered = (0.5 - outer).clamp(0.0, 1.0) * mixed(fill.a, a);
        let laid = |u: f32, l: f32, f: f32| u + (mixed(f, over(l, f)) - u) * covered;
        Rgba {
            r: laid(under.r, line.r, fill.r),
            g: laid(under.g, line.g, fill.g),
            b: laid(under.b, line.b, fill.b),
            a: 1.0,
        }
    })
}

/// In a round corner the fill ends under the line as it does on a side: at
/// scale 4, under a translucent line 2 wide at `Center`, the line's outer
/// four pixels along the arc lie over the ground alone and its inner four
/// over the fill.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_parts_fill_ends_under_its_line_in_a_corner_too(cx: &mut TestAppContext) {
    let mut part = lined(2.0, 0.4, StrokeAlign::Center, true);
    part.corners.radius = CornerRadius::Uniform(10.0);
    part.stated |= PartStated::CORNERS;
    let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
    cx.simulate_scale_factor_change(4.0);
    redraw(cx);
    let b = device_box(cx);
    let mut read = [0; 3];
    for row in 0..40 {
        for column in 0..40 {
            let at = |from: f32, by: i32| from + by as f32 + 0.5;
            let (x, y) = (at(b.origin.x.0, column), at(b.origin.y.0, row));
            let deep = -from_edge(b, 40.0, x, y);
            let (band, want) = if (0.5..3.5).contains(&deep) {
                (0, Color::new(0.6, 0.6, 0.6, 1.0))
            } else if (4.5..7.5).contains(&deep) {
                (1, Color::new(0.0, 0.0, 0.6, 1.0))
            } else if deep >= 8.5 {
                (2, BLUE)
            } else {
                continue;
            };
            let got = shaded(cx, x, y, gpui::white());
            assert!(same(got, want), "{deep} inside: {got:?}");
            read[band] += 1;
        }
    }
    assert!(read.iter().all(|pixels| *pixels > 20), "{read:?}");
}

/// A part whose opaque line has its fill's colour is one shape of it: in its
/// round corners every pixel that lies wholly inside the box is that colour,
/// at each scale, so nothing of the ground shows between the two.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_line_of_the_fills_colour_leaves_no_speck_in_a_corner(cx: &mut TestAppContext) {
    let mut part = filled(BLUE);
    part.stroke = Stroke::uniform_aligned(1.0, BLUE, StrokeAlign::Center);
    part.corners.radius = CornerRadius::Uniform(5.0);
    part.stated |= PartStated::STROKE | PartStated::CORNERS;
    let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let b = device_box(cx);
        for row in 0..8 {
            for column in 0..8 {
                let at = |from: f32, by: i32| from + by as f32 + 0.5;
                let (x, y) = (at(b.origin.x.0, column), at(b.origin.y.0, row));
                if from_edge(b, 5.0 * scale, x, y) <= -0.5 {
                    let got = shaded(cx, x, y, gpui::white());
                    assert!(same(got, BLUE), "{scale}, {column} {row}: {got:?}");
                }
            }
        }
    }
}

/// Faded by half, such a part is one tone to its edge: no line lies over the
/// fill there, wherever the line is aligned.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_line_of_the_fills_colour_fades_as_the_fill_does(cx: &mut TestAppContext) {
    for (align, _) in ALIGNS {
        let mut part = filled(BLUE);
        part.stroke = Stroke::uniform_aligned(1.0, BLUE, align);
        part.opacity = 0.5;
        part.stated |= PartStated::STROKE | PartStated::OPACITY;
        let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
        let b = device_box(cx);
        let y = b.origin.y.0 + 20.5;
        for inside in [0.5, 10.5] {
            let got = shaded(cx, b.origin.x.0 + inside, y, gpui::white());
            let want = Color::new(0.5, 0.5, 1.0, 1.0);
            assert!(same(got, want), "{align:?}, {inside}: {got:?}");
        }
    }
}

/// kde-more.md K216 (measured): a pressed tag's line on the window is
/// #72c2eb in light, its translucent line over the window alone, as the
/// fill ends at its inner edge; at scale 2 both its device pixels are that
/// one tone.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_pressed_tags_line_is_kirigamis(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let ground = r.colors.window.background.map(crate::hsla);
    assert!(ground.is_some(), "kde-breeze states the window's colour");
    let Some(ground) = ground else { return };
    let part = r.tag.container(native_theme::WidgetState::PRESSED);
    let cx = frame_window(cx, move || {
        PartFrame::new(&part, "tag.container").expect("maps")
    });
    for scale in [1.0_f32, 2.0] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let b = device_box(cx);
        let y = b.origin.y.0 + (b.size.height.0 / 2.0).floor() + 0.5;
        for pixel in 0..scale as usize {
            let got = composited(cx, b.origin.x.0 + pixel as f32 + 0.5, y, ground);
            assert!(near(got, 0x72c2eb), "scale {scale}, {pixel}: {got:02x?}");
        }
    }
}

/// No quad of a part reaches outside its box, whatever its line's width,
/// alignment and alpha, all round and on one side; and its fill, the
/// largest opaque blue quad, ends by the line's share on the sides that
/// have one.
#[gpui::test]
fn no_quad_reaches_outside_the_box(cx: &mut TestAppContext) {
    for (align, share) in ALIGNS {
        for (width, alpha) in [(2.0, 1.0), (2.0, 0.3), (4.0, 0.3)] {
            for all_round in [true, false] {
                let part = lined(width, alpha, align, all_round);
                let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
                let b = device_box(cx);
                let s = cx.update(|window, _| window.scale_factor());
                let quads = cx.update(|window, _| scene_quads(window));
                let what = format!("{align:?}, {width}, {alpha}, {all_round}");
                let sides = |b: Bounds<gpui::ScaledPixels>| {
                    let (l, t) = (b.origin.x.0, b.origin.y.0);
                    [l, t, l + b.size.width.0, t + b.size.height.0]
                };
                let [l, t, r, bt] = sides(b);
                let part_quads: Vec<_> = quads
                    .iter()
                    .filter(|q| q.bounds.intersects(&b.dilate(gpui::ScaledPixels(8.0 * s))))
                    .filter(|q| !q.background.is_transparent() || q.border_widths.left.0 > 0.0)
                    .collect();
                for q in &part_quads {
                    let [ql, qt, qr, qb] = sides(q.bounds);
                    assert!(
                        ql >= l && qt >= t && qr <= r && qb <= bt,
                        "{what}: {:?} outside {b:?}",
                        q.bounds
                    );
                }
                let end = share * width * s;
                let rest = if all_round { end } else { 0.0 };
                let body = part_quads
                    .iter()
                    .filter(|q| q.background.as_solid() == Some(crate::hsla(BLUE)))
                    .map(|q| sides(q.bounds))
                    .max_by(|a, b| (a[2] - a[0]).total_cmp(&(b[2] - b[0])));
                assert_eq!(
                    body,
                    Some([l + end, t + rest, r - rest, bt - rest]),
                    "{what}: the fill"
                );
            }
        }
    }
}

/// A line 1 px wide on one side is one device pixel wide at scale 1.25
/// wherever the part stands, as gpui's own border is (`snap_stroke`): at
/// the second place the line's two edges, each rounded by itself, would be
/// two device pixels apart. gpui lays elements out on device pixels, so the
/// part is painted on bounds between two.
#[gpui::test]
fn a_side_s_line_is_one_width_at_every_place(cx: &mut TestAppContext) {
    let scale = 1.25_f32;
    // gpui rounds an edge to the nearest device pixel, a half toward zero.
    let rounded = |at: f32| (at * scale - 0.5).ceil();
    let mut apart = Vec::new();
    for left in [20.0_f32, 20.4] {
        let part = lined(1.0, 1.0, StrokeAlign::Inside, false);
        let cx = window_with(
            cx,
            None,
            Box::new(move |_, _| {
                let frame = PartFrame::new(&part, "test").expect("maps");
                let at = Bounds::new(point(px(left), px(20.)), gpui::size(px(100.), px(40.)));
                gpui::canvas(
                    |_, _, _| (),
                    move |_, (), window, _| frame.paint_at(at, window),
                )
                .size_full()
                .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        apart.push(rounded(left + 1.0) - rounded(left));
        let lines: Vec<_> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| q.background.as_solid() == Some(crate::hsla(BLACK)))
                .map(|q| (q.bounds.origin.x.0, q.bounds.size.width.0))
                .collect()
        });
        assert_eq!(lines, vec![(rounded(left), 1.0)], "at {left}");
    }
    assert_eq!(apart, [1.0, 2.0], "the two places round apart");
}

/// A fill's own corners (`MessageWidget::fill_corners`) are the radii of its
/// own outline, where it ends under the line; the line keeps the part's.
#[gpui::test]
fn a_fills_own_corners_round_it_where_it_ends(cx: &mut TestAppContext) {
    use native_theme::Corners;
    let scale = 2.0_f32;
    for (align, end) in [
        (StrokeAlign::Inside, 0.0),
        (StrokeAlign::Center, 1.0),
        (StrokeAlign::Outside, 2.0),
    ] {
        let mut part = lined(1.0, 1.0, align, true);
        part.corners = Corners::uniform(5.0);
        part.stated |= native_theme::PartStated::CORNERS;
        let cx = frame_window(cx, move || {
            PartFrame::new(&part, "test")
                .and_then(|frame| frame.fill_corners(Some(&Corners::uniform(3.0)), "test"))
                .expect("maps")
        });
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let outer = device_box(cx);
        let quads = cx.update(|window, _| scene_quads(window));
        let fill: Vec<_> = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(crate::hsla(BLUE)))
            .map(|q| {
                (
                    q.bounds.origin.x.0 - outer.origin.x.0,
                    q.corner_radii.top_left.0,
                )
            })
            .collect();
        assert_eq!(fill, [(end, 3.0 * scale)], "{align:?}: the fill");
        let line: Vec<_> = quads
            .iter()
            .filter(|q| q.border_widths.top.0 > 0.0)
            .map(|q| q.corner_radii.top_left.0)
            .collect();
        assert_eq!(line, [5.0 * scale], "{align:?}: the line");
    }
}

/// A line narrower than a device pixel is drawn one device pixel wide, its
/// alpha times its share of that pixel (design run 13).
#[gpui::test]
fn a_line_narrower_than_a_pixel_is_one_pixel_at_its_share(cx: &mut TestAppContext) {
    for (align, _) in ALIGNS {
        for (scale, share) in [(1.0, 0.5), (2.0, 1.0)] {
            let part = lined(0.5, 0.8, align, true);
            let cx = frame_window(cx, move || PartFrame::new(&part, "test").expect("maps"));
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let lines: Vec<_> = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.border_widths.top.0 > 0.0 && q.border_color.l == 0.0)
                    .map(|q| (q.border_widths.top.0, q.border_color.a))
                    .collect()
            });
            assert!(
                matches!(lines.as_slice(), [(width, alpha)]
                    if *width == 1.0 && (alpha - 0.8 * share).abs() < 1e-6),
                "{align:?} at {scale}: {lines:?}"
            );
        }
    }
}

/// Three looks differing in their fill: red at rest, green hovered, blue
/// pressed, each changing at once.
fn three_looks(hovered: PartStyle) -> FrameParts {
    FrameParts {
        rest: filled(RED),
        hovered,
        pressed: filled(BLUE),
    }
}

#[gpui::test]
fn the_look_follows_the_pointer_and_the_press(cx: &mut TestAppContext) {
    let parts = three_looks(filled(GREEN));
    let cx = frame_window(cx, move || {
        PartFrame::answering("answering", &parts, "test").expect("maps")
    });
    let b = bounds(cx, "frame");
    let centre = b.center();
    let fill_now = |cx: &mut VisualTestContext| {
        redraw(cx);
        let d = device_box(cx);
        colour_at(
            cx,
            d.origin.x.0 + d.size.width.0 / 2.0,
            d.origin.y.0 + d.size.height.0 / 2.0,
        )
    };
    let looks = [
        ("at rest", RED),
        ("hovered", GREEN),
        ("pressed", BLUE),
        ("after the release", GREEN),
        ("left", RED),
    ];
    let mut seen = Vec::new();
    seen.push(fill_now(cx));
    cx.simulate_mouse_move(centre, None, Modifiers::default());
    seen.push(fill_now(cx));
    cx.simulate_mouse_down(centre, MouseButton::Left, Modifiers::default());
    seen.push(fill_now(cx));
    cx.simulate_mouse_up(centre, MouseButton::Left, Modifiers::default());
    seen.push(fill_now(cx));
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    seen.push(fill_now(cx));
    for ((when, want), got) in looks.iter().zip(seen) {
        assert!(got.is_some_and(|c| same(c, *want)), "{when}: {got:?}");
    }
}

/// A transition alone, with no fades, mixes as gpui-base's transition
/// mixes colours (`animation::Lerp` for `Hsla`, each channel linearly), not
/// by K199's premultiplied mix, which the model states for fades alone
/// (core round 63, item 5): red half way to blue is the hue between, green.
#[gpui::test]
fn half_way_through_a_transition_the_colours_are_half_mixed(cx: &mut TestAppContext) {
    let mut hovered = filled(BLUE);
    hovered.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    hovered.stated |= PartStated::TRANSITION;
    let parts = three_looks(hovered);
    let cx = frame_window(cx, move || {
        PartFrame::answering("fading", &parts, "test").expect("maps")
    });
    let centre = bounds(cx, "frame").center();
    cx.simulate_mouse_move(centre, None, Modifiers::default());
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let d = device_box(cx);
    let got = colour_at(
        cx,
        d.origin.x.0 + d.size.width.0 / 2.0,
        d.origin.y.0 + d.size.height.0 / 2.0,
    );
    assert!(
        got.is_some_and(|c| same(c, Color::new(0.0, 1.0, 0.0, 1.0))),
        "red half way to blue, mixed as gpui-base's transition: {got:?}"
    );
}

/// A window drawing `mark` at 20, 20 under the box "mark".
fn mark_window(cx: &mut TestAppContext, mark: Mark) -> &mut VisualTestContext {
    window_with(
        cx,
        None,
        Box::new(move |_, _| {
            div()
                .m(px(20.))
                .debug_selector(|| "mark".into())
                .child(mark.clone())
                .into_any_element()
        }),
    )
}

#[gpui::test]
fn a_mark_of_boxes_is_turned_to_each_side(cx: &mut TestAppContext) {
    let shape = MarkShape::Boxes {
        boxes: Arc::from([[0.0, 0.0, 0.5, 0.25]]),
        corner_radius: 0.0,
    };
    // The box [left, top, width, height] in the 16 px square, as the arrow
    // points down (as stated), up, left and right.
    let ways = [
        (gpui_base::Placement::Bottom, [0.0, 0.0, 8.0, 4.0]),
        (gpui_base::Placement::Top, [8.0, 12.0, 8.0, 4.0]),
        (gpui_base::Placement::Left, [12.0, 0.0, 4.0, 8.0]),
        (gpui_base::Placement::Right, [0.0, 0.0, 4.0, 8.0]),
    ];
    for (to, [l, t, w, h]) in ways {
        let mark = Mark::new(&shape, px(16.), px(1.), crate::hsla(RED)).pointing(to);
        let cx = mark_window(cx, mark);
        for scale in [1.0, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let origin = bounds(cx, "mark").origin;
            let want = Bounds::new(
                point(origin.x + px(l), origin.y + px(t)),
                gpui::size(px(w), px(h)),
            )
            .scale(scale);
            let painted = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.background.as_solid() == Some(crate::hsla(RED)))
                    .map(|q| q.bounds)
                    .collect::<Vec<_>>()
            });
            assert_eq!(painted, vec![want], "{to:?} at scale {scale}");
        }
    }
}

/// `round` is a stroke's cap and join, both round; without it the cap is
/// square and the join a mitre, at gpui's own mitre limit.
#[test]
fn round_is_the_cap_and_the_join() {
    for (round, line_cap, line_join) in [
        (true, gpui::LineCap::Round, gpui::LineJoin::Round),
        (false, gpui::LineCap::Square, gpui::LineJoin::Miter),
    ] {
        assert_eq!(
            crate::widgets::mark::stroke_options(2.0, round),
            gpui::StrokeOptions {
                line_width: 2.0,
                line_cap,
                line_join,
                ..gpui::StrokeOptions::default()
            },
            "round: {round}"
        );
    }
}

/// A line is painted as its one path, with nothing over it: a disc on a
/// point would lay a translucent colour twice. On GPUI Fast, which hands
/// paths out, the path's box at scale 1 and 2: a V whose corner lies at
/// (8, 12) of 16, 2 wide, reaches 1 past each point where it is round, also
/// below the corner; where it is not, its mitre reaches the square root of 5
/// below the corner and its square ends 3 / sqrt(5) past their points.
#[gpui::test]
fn a_line_is_one_path_round_at_its_corner_or_mitred(cx: &mut TestAppContext) {
    let root = 5.0_f32.sqrt();
    for (round, [end, tip]) in [(true, [1.0, 1.0]), (false, [3.0 / root, root])] {
        let shape = MarkShape::Lines {
            lines: Arc::from([Arc::from([[0.25, 0.25], [0.5, 0.75], [0.75, 0.25]])]),
            round,
        };
        let colour = crate::hsla(RED).opacity(0.5);
        let cx = mark_window(cx, Mark::new(&shape, px(16.), px(2.), colour));
        for scale in [1.0_f32, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let quads = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.background.as_solid() == Some(colour))
                    .count()
            });
            assert_eq!(quads, 0, "round {round} at scale {scale}: a quad");
            #[cfg(feature = "gpui-fast")]
            {
                let origin = bounds(cx, "mark").origin;
                let (x0, y0) = (f32::from(origin.x), f32::from(origin.y));
                let want = [
                    x0 + 4.0 - end,
                    y0 + 4.0 - end,
                    x0 + 12.0 + end,
                    y0 + 12.0 + tip,
                ]
                .map(|v| v * scale);
                let got = super::toggles::paths_in(cx, colour);
                assert_eq!(got.len(), 1, "round {round} at scale {scale}: {got:?}");
                for (g, w) in got[0].iter().zip(want) {
                    assert!(
                        (g - w).abs() < 0.05,
                        "round {round} at scale {scale}: {got:?} against {want:?}"
                    );
                }
            }
            #[cfg(not(feature = "gpui-fast"))]
            let _ = (end, tip);
        }
    }
}

/// From right to left an arrow to one side is painted pointing to the
/// other, and one up or down as it is: the box of
/// [`a_mark_of_boxes_is_turned_to_each_side`] where it lies pointing the
/// other way, read from the painted scene at scale 1 and 2.
#[gpui::test]
fn an_arrow_to_one_side_points_to_the_other_from_right_to_left(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let shape = MarkShape::Boxes {
        boxes: Arc::from([[0.0, 0.0, 0.5, 0.25]]),
        corner_radius: 0.0,
    };
    // The box as it lies pointing right (left right to left), left, up and
    // down.
    let ways = [
        (gpui_base::Placement::Left, [0.0, 0.0, 4.0, 8.0]),
        (gpui_base::Placement::Right, [12.0, 0.0, 4.0, 8.0]),
        (gpui_base::Placement::Top, [8.0, 12.0, 8.0, 4.0]),
        (gpui_base::Placement::Bottom, [0.0, 0.0, 8.0, 4.0]),
    ];
    for (to, [l, t, w, h]) in ways {
        let mark = Mark::new(&shape, px(16.), px(1.), crate::hsla(RED)).pointing(to);
        let cx = mark_window(cx, mark);
        for scale in [1.0, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let origin = bounds(cx, "mark").origin;
            let want = Bounds::new(
                point(origin.x + px(l), origin.y + px(t)),
                gpui::size(px(w), px(h)),
            )
            .scale(scale);
            let painted = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.background.as_solid() == Some(crate::hsla(RED)))
                    .map(|q| q.bounds)
                    .collect::<Vec<_>>()
            });
            assert_eq!(painted, vec![want], "{to:?} at scale {scale}");
        }
    }
}

/// The tooltip under kde-breeze paints `tooltip.panel`'s fill.
#[gpui::test]
fn the_tooltip_draws_its_panel(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = crate::fill(&r.tooltip.panel, "tooltip.panel.fill").expect("a fill");
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, cx| {
            cx.new(|_| Tooltip::new("Saves the file"))
                .into_any_element()
        }),
    );
    redraw(cx);
    let painted = cx.update(|window, _| {
        scene_quads(window)
            .iter()
            .any(|q| q.background.as_solid() == Some(fill))
    });
    assert!(painted, "the panel's fill");
}

/// The tooltip's padding lies inside its panel's line: a `QTipLabel` under
/// Breeze is 26 high round a text line of 18 (kde.md B7, U42), its text one
/// line and one padding from the panel's corner.
#[gpui::test]
fn the_tooltips_padding_lies_inside_its_line(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let [top, _, _, left] = crate::padding_of(&r.tooltip.panel).map(Option::unwrap_or_default);
    let [line, ..] = crate::widgets::button::bands_inside(&r.tooltip.panel, "tooltip.panel")
        .map(Option::unwrap_or_default);
    assert!(line > 0., "kde-breeze states the tooltip's line");
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, cx| {
            div()
                .flex()
                .items_start()
                .child(cx.new(|_| Tooltip::new("Saves the file")))
                .into_any_element()
        }),
    );
    redraw(cx);
    let panel = bounds(cx, "native-tooltip");
    let text = bounds(cx, "native-tooltip-text");
    assert_eq!(
        text.origin - panel.origin,
        point(px(left + line), px(top + line))
    );
    assert_eq!(
        panel.size.height - text.size.height,
        px(2. * (top + line)),
        "the panel round its text"
    );
    assert_eq!(panel.size.height, px(26.));
}
