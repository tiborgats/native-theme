use std::sync::Arc;

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};
use crate::widgets::window_scale;

mod fits;

/// Four colours on 16 by 16: an opaque red, a yellow at a half and a blue at
/// a quarter, each a quarter of the picture, and a green disc with its
/// smoothed edge over all.
pub(crate) const COLOURED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="8" height="8" fill="#e01b24"/><rect x="8" width="8" height="8" fill="#f5c211" fill-opacity="0.5"/><rect y="8" width="8" height="8" fill="#1c71d8" fill-opacity="0.25"/><circle cx="8" cy="8" r="4.3" fill="#2ec27e"/></svg>"##;

/// An icon in its own colours under a stated scale is resvg's picture of it
/// at its size in device pixels laid over what is under it, each pixel by
/// its alpha and the stated opacity, its place rounded to a device pixel
/// where the theme states `layout.raster_rule` `QtRaster`, else where
/// tiny-skia cuts it down to one, as it lays an image of its own.
#[test]
fn an_icon_in_its_own_colours_is_laid_by_its_alpha() -> TestResult {
    for rule in [Some(native_theme::RasterRule::QtRaster), None] {
        crate::scale::with_raster(rule, || icon_laid_by_its_alpha(rule.is_some()))?;
    }
    Ok(())
}

/// [`an_icon_in_its_own_colours_is_laid_by_its_alpha`] under one rule:
/// `rounded`, Qt's raster rule stated.
fn icon_laid_by_its_alpha(rounded: bool) -> TestResult {
    use iced::advanced::renderer::Headless as _;
    use iced_core::Renderer as _;

    use crate::widgets::text_field::tests::renderer;

    let icon = svg::Handle::from_memory(COLOURED.as_bytes());
    let mut renderer = renderer()?;
    let at = Rectangle::new(Point::new(4.0, 4.4), Size::new(16.0, 16.0));
    let window = Size::new(24.0, 24.0);
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        let side = (16.0 * scale).round() as u32;
        let picture = native_theme::rasterize::rasterize_svg(COLOURED.as_bytes(), side)?;
        let icons::IconData::Rgba(picture) = &picture else {
            return Err("no pixels".into());
        };
        let place = [at.x, at.y].map(|c| {
            let corner = c * scale;
            let corner = if rounded {
                corner.round()
            } else {
                corner.floor()
            };
            corner as u32
        });
        let device = Size::new((24.0 * scale) as u32, (24.0 * scale) as u32);
        for ground in [Color::WHITE, Color::BLACK] {
            for opacity in [1.0_f32, 0.5] {
                renderer.reset(Rectangle::with_size(window));
                let paint = MarkPaint {
                    opacity: Some(opacity),
                    ..MarkPaint::default()
                };
                crate::scale::with_scale(Some(scale), || {
                    paint.draw_icon(&mut renderer, &icon, None, at, at.expand(1.0));
                });
                let shot = renderer.screenshot(device, scale, ground);
                let mut worst = 0_u8;
                for (i, [r, g, b, a]) in picture.data().as_chunks::<4>().0.iter().enumerate() {
                    let i = i as u32;
                    let (x, y) = (place[0] + i % side, place[1] + i / side);
                    let alpha = f32::from(*a) / 255.0 * opacity;
                    let first = (y * device.width + x) as usize * 4;
                    let got = shot.get(first..first + 3).ok_or("no pixel")?;
                    for (c, got) in [r, g, b].into_iter().zip(got) {
                        let under = ground.r * 255.0;
                        let want = f32::from(*c) * alpha + under * (1.0 - alpha);
                        worst = worst.max(got.abs_diff(want.round() as u8));
                    }
                }
                assert!(
                    worst <= 2,
                    "at {scale} over {ground:?} at {opacity}: {worst} of 255 off"
                );
            }
        }
    }
    Ok(())
}

/// The numbers of attribute `name` of each element of `svg` whose tag is
/// `tag`, in order.
fn attributes(svg: &str, tag: &str, name: &str) -> Vec<String> {
    svg.split(&format!("<{tag} "))
        .skip(1)
        .filter_map(|element| {
            let (_, rest) = element.split_once(&format!(" {name}=\""))?;
            let (value, _) = rest.split_once('"')?;
            Some(value.to_owned())
        })
        .collect()
}

/// A polyline's points, as numbers.
fn points(list: &str) -> Vec<[f32; 2]> {
    list.split(' ')
        .filter_map(|pair| {
            let (x, y) = pair.split_once(',')?;
            Some([x.parse().ok()?, y.parse().ok()?])
        })
        .collect()
}

fn close(a: &[[f32; 2]], b: &[[f32; 2]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|([ax, ay], [bx, by])| (ax - bx).abs() < 1e-4 && (ay - by).abs() < 1e-4)
}

/// Breeze's three marks as the preset states them (kde-more.md K36, K37,
/// K42): the check mark through (4, 8), (7, 11), (12.5, 5.5) of 16, square
/// ends, mitred, 2 wide; the half-checked mark three 2 by 2 squares at
/// x 3, 7 and 11, y 7; the arrow through (0.5, 3.5), (5, 8), (9.5, 3.5) of
/// 10, 1 wide, turned right, up and left as the row states.
#[test]
fn mark_svg_holds_the_points() -> TestResult {
    let r = kde();
    let check = r
        .marks
        .check
        .as_ref()
        .ok_or("kde-breeze states a check mark")?;
    let svg = svg_of(check, 16.0, Some(2.0), Turn::Down).map_err(|e| format!("{e:?}"))?;
    let lines = attributes(&svg, "polyline", "points");
    let [line] = lines.as_slice() else {
        return Err(format!("one line: {svg}").into());
    };
    assert!(close(
        &points(line),
        &[[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]]
    ));
    assert_eq!(attributes(&svg, "polyline", "stroke-width"), ["2"]);
    assert_eq!(attributes(&svg, "polyline", "stroke-linecap"), ["square"]);
    assert_eq!(attributes(&svg, "polyline", "stroke-linejoin"), ["miter"]);
    assert!(svg.contains("width=\"16\" height=\"16\" viewBox=\"0 0 16 16\""));

    let mixed = r
        .marks
        .mixed
        .as_ref()
        .ok_or("kde-breeze states a mixed mark")?;
    let svg = svg_of(mixed, 16.0, None, Turn::Down).map_err(|e| format!("{e:?}"))?;
    let xs: Vec<f32> = attributes(&svg, "rect", "x")
        .iter()
        .filter_map(|x| x.parse().ok())
        .collect();
    assert_eq!(xs, [3.0, 7.0, 11.0]);
    for (name, want) in [("y", 7.0), ("width", 2.0), ("height", 2.0), ("rx", 0.0)] {
        let values: Vec<f32> = attributes(&svg, "rect", name)
            .iter()
            .filter_map(|v| v.parse().ok())
            .collect();
        assert_eq!(values, [want; 3], "{name}");
    }

    let arrow = r.marks.arrow.as_ref().ok_or("kde-breeze states an arrow")?;
    for (turn, want) in [
        (Turn::Down, [[0.5, 3.5], [5.0, 8.0], [9.5, 3.5]]),
        (Turn::Right, [[3.5, 0.5], [8.0, 5.0], [3.5, 9.5]]),
        (Turn::Up, [[9.5, 6.5], [5.0, 2.0], [0.5, 6.5]]),
        (Turn::Left, [[6.5, 0.5], [2.0, 5.0], [6.5, 9.5]]),
    ] {
        let svg = svg_of(arrow, 10.0, Some(1.0), turn).map_err(|e| format!("{e:?}"))?;
        let lines = attributes(&svg, "polyline", "points");
        let [line] = lines.as_slice() else {
            return Err(format!("one line: {svg}").into());
        };
        assert!(close(&points(line), &want), "{turn:?}: {line}");
        assert_eq!(attributes(&svg, "polyline", "stroke-width"), ["1"]);
    }
    Ok(())
}

/// K178: the check mark drawn along `min(1, c · w)` of its length, `w` its
/// pen's width: one dash from the first point, its gap the whole length;
/// whole and undashed from a share of 1; a box whole at every progress.
#[test]
fn a_mark_drawn_along_is_one_dash_of_its_share() -> TestResult {
    let r = kde();
    let check = r
        .marks
        .check
        .as_ref()
        .ok_or("kde-breeze states a check mark")?;
    let written = Written::at(check, 16.0, Some(2.0), Turn::Down).map_err(|e| format!("{e:?}"))?;
    let svg = svg_along(check, 16.0, Some(2.0), Turn::Down, 0.6).map_err(|e| format!("{e:?}"))?;
    let dashes = attributes(&svg, "polyline", "stroke-dasharray");
    let [dash] = dashes.as_slice() else {
        return Err(format!("one dash: {svg}").into());
    };
    let numbers: Vec<f32> = dash.split(',').filter_map(|n| n.parse().ok()).collect();
    let [drawn, gap] = numbers.as_slice() else {
        return Err(format!("a dash and a gap: {dash}").into());
    };
    // (4, 8) to (7, 11) to (12.5, 5.5) is 3 √2 + 5.5 √2 long.
    assert!((gap - 12.020_815).abs() < 1e-3, "{gap}");
    assert!((drawn / gap - 0.6).abs() < 1e-4, "{drawn}");
    // c 0.3 at a pen of 2 is the share 0.6 above; c 0.5 is whole.
    assert_ne!(written.drawn_along(0.3), written);
    assert_eq!(written.drawn_along(0.3).size, written.size);
    assert_eq!(written.drawn_along(0.5), written);
    assert_eq!(written.drawn_along(1.0), written);
    let whole = svg_of(check, 16.0, Some(2.0), Turn::Down).map_err(|e| format!("{e:?}"))?;
    assert!(!whole.contains("stroke-dasharray"), "{whole}");

    let mixed = r
        .marks
        .mixed
        .as_ref()
        .ok_or("kde-breeze states a mixed mark")?;
    let boxes = Written::at(mixed, 16.0, None, Turn::Down).map_err(|e| format!("{e:?}"))?;
    assert_eq!(boxes.drawn_along(0.1), boxes);
    Ok(())
}

/// No size, no stroke width for lines, a line of one point, a point that
/// is not finite: the shape is refused or the line left out.
#[test]
fn a_mark_without_its_values_is_not_written() {
    let line = |points: Vec<[f32; 2]>| MarkShape::Lines {
        lines: Arc::from([Arc::from(points)]),
        round: true,
    };
    let two = line(vec![[0.0, 0.0], [1.0, 1.0]]);
    assert_eq!(
        svg_of(&two, 0.0, Some(1.0), Turn::Down),
        Err(Unwritten::Values)
    );
    assert_eq!(
        svg_of(&two, f32::NAN, Some(1.0), Turn::Down),
        Err(Unwritten::Values)
    );
    assert_eq!(svg_of(&two, 10.0, None, Turn::Down), Err(Unwritten::Values));
    assert_eq!(
        svg_of(&two, 10.0, Some(-1.0), Turn::Down),
        Err(Unwritten::Values)
    );
    let one = line(vec![[0.0, 0.0], [f32::NAN, 1.0]]);
    let svg = svg_of(&one, 10.0, Some(1.0), Turn::Down);
    assert!(svg.is_ok_and(|svg| !svg.contains("polyline")));
    let svg = svg_of(&two, 10.0, Some(1.0), Turn::Down);
    assert!(svg.is_ok_and(|svg| svg.contains("stroke-linecap=\"round\"")));
    let boxes = |corner_radius: f32| MarkShape::Boxes {
        boxes: Arc::from([[0.1, 0.1, 0.2, 0.2]]),
        corner_radius,
    };
    let svg = svg_of(&boxes(0.05), 10.0, None, Turn::Down);
    assert!(svg.is_ok_and(|svg| svg.contains("<rect")));
    for radius in [f32::NAN, f32::INFINITY] {
        let svg = svg_of(&boxes(radius), 10.0, None, Turn::Down);
        assert!(
            svg.as_ref().is_ok_and(|svg| !svg.contains("<rect")),
            "{radius}: {svg:?}"
        );
    }
}

/// `mark` names its home where the style states no size, and `marks`
/// for nothing else; a stated style draws.
#[test]
fn mark_reports_a_missing_size_at_its_home() -> TestResult {
    let r = kde();
    let arrow = r.marks.arrow.as_ref().ok_or("kde-breeze states an arrow")?;
    let no_size = IconStyle::default();
    let home = "expander.arrow(NONE)";
    assert_eq!(
        mark::<(), iced::Renderer>(arrow, &no_size, home, Turn::Down).err(),
        Some(Unmapped(home))
    );
    let style = r.expander.arrow(WidgetState::NONE);
    assert!(mark::<(), iced::Renderer>(arrow, &style, home, Turn::Down).is_ok());
    Ok(())
}

/// The shortest distance from `p` to the segment `a`-`b`.
fn to_segment([px, py]: [f32; 2], [ax, ay]: [f32; 2], [bx, by]: [f32; 2]) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((px - ax) * dx + (py - ay) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (x, y) = (ax + t * dx - px, ay + t * dy - py);
    (x * x + y * y).sqrt()
}

/// Whether the pixel whose centre is `p` lies wholly inside the band a
/// segment `a`-`b` strokes `half` to each side, reaching `[before, after]`
/// beyond its ends (a square cap reaches half the stroke; a join, none):
/// its centre that far inside every edge that a pixel's half reaches
/// across it.
fn in_band(
    [px, py]: [f32; 2],
    [ax, ay]: [f32; 2],
    [bx, by]: [f32; 2],
    half: f32,
    [before, after]: [f32; 2],
) -> bool {
    let (dx, dy) = (bx - ax, by - ay);
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 0.0 {
        return false;
    }
    let (ux, uy) = (dx / length, dy / length);
    let margin = 0.5 * (ux.abs() + uy.abs());
    let along = (px - ax) * ux + (py - ay) * uy;
    let across = ((px - ax) * uy - (py - ay) * ux).abs();
    across <= half - margin && along >= -before + margin && along <= length + after - margin
}

const PAD: f32 = 8.0;

/// `style`'s mark of `shape` drawn black on white at `scale`, `PAD` in from
/// the window's corner: the shot and the window.
fn drawn(
    shape: &MarkShape,
    style: &IconStyle,
    turn: Turn,
    scale: f32,
) -> Result<(Vec<u8>, Window<'static>), Box<dyn std::error::Error>> {
    let leaf: El<'static> = mark(shape, style, "test", turn)?;
    let element = window_scale(Some(scale), iced_widget::container(leaf).padding(PAD));
    let side = style.size + 2.0 * PAD;
    let mut window = Window::new(element, Size::new(side, side))?;
    let shot = window.shot(scale);
    Ok((shot, window))
}

/// A black style `size` square, lines `stroke` wide.
fn black(size: f32, stroke: f32) -> IconStyle {
    let mut style = IconStyle::default();
    style.size = size;
    style.color = native_theme::Color::new(0.0, 0.0, 0.0, 1.0);
    style.stroke_width = Some(stroke);
    style.stated = IconStated::SIZE | IconStated::COLOR | IconStated::STROKE_WIDTH;
    style
}

/// The check mark, the arrow turned each way and the half-checked squares
/// at scale 1 and 2, on tiny-skia: every pixel wholly inside a line's band
/// (its square caps included) is at full colour, and every pixel wholly
/// beyond what a mitred corner reaches is clear; inside each square less
/// half a pixel full, outside it plus half a pixel clear. A line one pixel
/// wide along the pixels' diagonal holds no whole pixel: there, the
/// pixels it is drawn on are more than half covered.
#[test]
fn mark_pixels_follow_the_points() -> TestResult {
    let r = kde();
    let check = r.marks.check.clone().ok_or("no check mark")?;
    let arrow = r.marks.arrow.clone().ok_or("no arrow")?;
    let mixed = r.marks.mixed.clone().ok_or("no mixed mark")?;
    let mut cases = vec![(check, black(16.0, 2.0), Turn::Down)];
    for turn in [Turn::Down, Turn::Up, Turn::Left, Turn::Right] {
        cases.push((arrow.clone(), black(10.0, 1.0), turn));
    }
    cases.push((mixed, black(16.0, 2.0), Turn::Down));
    for scale in [1.0_f32, 2.0] {
        for (shape, style, turn) in &cases {
            let (shot, window) = drawn(shape, style, *turn, scale)?;
            let side = style.size * scale;
            let origin = PAD * scale;
            let at = |[x, y]: [f32; 2]| [origin + x * side, origin + y * side];
            let width = (window.size.width * scale) as u32;
            let mut full = 0;
            let mut drawn = 0;
            for py in 0..width {
                for px in 0..width {
                    let Some(pixel) = window.pixel(&shot, scale, px, py) else {
                        continue;
                    };
                    let centre = [px as f32 + 0.5, py as f32 + 0.5];
                    if pixel.iter().all(|c| *c < 128) {
                        drawn += 1;
                    }
                    let dark = pixel.iter().all(|c| *c <= 3);
                    let clear = pixel.iter().all(|c| *c >= 252);
                    let (inside, outside) = match shape {
                        MarkShape::Lines { lines, .. } => {
                            let half = style.stroke_width.unwrap_or_default() * scale / 2.0;
                            let mut inside = false;
                            let mut reach = f32::INFINITY;
                            for line in lines.iter() {
                                let turned: Vec<[f32; 2]> =
                                    line.iter().map(|p| at(turn.point(*p))).collect();
                                let last = turned.len().saturating_sub(2);
                                for (i, pair) in turned.windows(2).enumerate() {
                                    if let [a, b] = pair {
                                        let ends = [
                                            if i == 0 { half } else { 0.0 },
                                            if i == last { half } else { 0.0 },
                                        ];
                                        inside |= in_band(centre, *a, *b, half, ends);
                                    }
                                }
                                for pair in turned.windows(2) {
                                    if let [a, b] = pair {
                                        reach = reach.min(to_segment(centre, *a, *b));
                                    }
                                }
                            }
                            // A mitred corner of 90 degrees reaches half the
                            // stroke times the square root of 2 from its point,
                            // as a square cap's corner does from the line's end;
                            // a pixel's corner, half the square root of 2 from
                            // its centre.
                            let root = std::f32::consts::SQRT_2;
                            (inside, reach > (half + 0.5) * root)
                        }
                        MarkShape::Boxes { boxes, .. } => {
                            let mut inside = false;
                            let mut outside = true;
                            for b in boxes.iter() {
                                let [x, y, w, h] = turn.rect(*b);
                                let [left, top] = at([x, y]);
                                let [right, bottom] = at([x + w, y + h]);
                                let [cx, cy] = centre;
                                inside |= cx >= left + 0.5
                                    && cx <= right - 0.5
                                    && cy >= top + 0.5
                                    && cy <= bottom - 0.5;
                                outside &= cx < left - 0.5
                                    || cx > right + 0.5
                                    || cy < top - 0.5
                                    || cy > bottom + 0.5;
                            }
                            (inside, outside)
                        }
                        _ => (false, false),
                    };
                    if inside {
                        full += 1;
                        assert!(dark, "{turn:?} at {scale}: ({px}, {py}) {pixel:?}");
                    }
                    if outside {
                        assert!(clear, "{turn:?} at {scale}: ({px}, {py}) {pixel:?}");
                    }
                }
            }
            // A line one pixel wide across the pixels' diagonal holds no
            // whole pixel; its pixels are more than half covered.
            assert!(drawn > 0, "{turn:?} at {scale}: nothing drawn");
            let thin = matches!(shape, MarkShape::Lines { .. })
                && style.stroke_width.unwrap_or_default() * scale < 2.0;
            assert!(full > 0 || thin, "{turn:?} at {scale}: no pixel inside");
        }
    }
    Ok(())
}

/// A V whose corner at (8, 10) of 16 turns by more than a right angle, its
/// lines 4 wide.
fn sharp(round: bool) -> MarkShape {
    MarkShape::Lines {
        lines: Arc::from([Arc::from([[0.25, 0.25], [0.5, 0.625], [0.75, 0.25]])]),
        round,
    }
}

/// `round` is the line cap and the line join of the SVG, round both; without
/// it the ends are square and the corners mitred. Nothing else in the SVG
/// depends on it.
#[test]
fn round_is_the_cap_and_the_join() {
    let svg = |cap: &str, join: &str| {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" \
             viewBox=\"0 0 16 16\"><polyline fill=\"none\" stroke=\"#000\" stroke-width=\"4\" \
             stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" points=\"4,4 8,10 12,4\"/></svg>"
        )
    };
    for (round, want) in [
        (true, svg("round", "round")),
        (false, svg("square", "miter")),
    ] {
        assert_eq!(
            svg_of(&sharp(round), 16.0, Some(4.0), Turn::Down),
            Ok(want),
            "round: {round}"
        );
    }
}

/// At scale 2, on tiny-skia: a round line paints no pixel farther than half
/// its width from it, at its ends and at its corner; the mitre of a square
/// one, 1.8 times as long, paints some below the corner, which a round line
/// drawn with a mitred corner would too.
#[test]
fn a_round_corner_keeps_to_half_the_width() -> TestResult {
    let scale = 2.0;
    let style = black(16.0, 4.0);
    let line = [[4.0, 4.0], [8.0, 10.0], [12.0, 4.0]].map(|[x, y]| [x + PAD, y + PAD]);
    for round in [true, false] {
        let (shot, window) = drawn(&sharp(round), &style, Turn::Down, scale)?;
        let side = (window.size.width * scale) as u32;
        let (mut inside, mut beyond, mut below) = (0, 0, 0);
        for py in 0..side {
            for px in 0..side {
                let Some(pixel) = window.pixel(&shot, scale, px, py) else {
                    continue;
                };
                let centre = [px as f32 + 0.5, py as f32 + 0.5];
                let away = line
                    .windows(2)
                    .filter_map(|pair| match pair {
                        [a, b] => Some(to_segment(
                            centre,
                            a.map(|v| v * scale),
                            b.map(|v| v * scale),
                        )),
                        _ => None,
                    })
                    .fold(f32::INFINITY, f32::min);
                // Half the line, 4 pixels; a pixel's corner lies 0.71 from
                // its centre.
                if away < 4.0 - 0.8 {
                    inside += 1;
                    assert!(
                        pixel.iter().all(|c| *c <= 3),
                        "round {round}: ({px}, {py}) {pixel:?}"
                    );
                }
                if away > 4.0 + 0.8 && pixel.iter().any(|c| *c < 252) {
                    beyond += 1;
                    if centre[1] > line[1][1] * scale {
                        below += 1;
                    }
                }
            }
        }
        assert!(inside > 0, "round {round}: nothing drawn");
        if round {
            assert_eq!(beyond, 0, "painted beyond half the width");
        } else {
            assert!(below > 0, "no mitre below the corner");
        }
    }
    Ok(())
}

/// The expander's arrow turns by its side and state: leading, right
/// collapsed and down expanded; trailing, down and up.
#[test]
fn expander_arrow_turns_by_side_and_state() {
    let mut r = kde();
    r.expander.arrow_side = Some(native_theme::ArrowSide::Leading);
    assert_eq!(expander_turn(&r, false), Turn::Right);
    assert_eq!(expander_turn(&r, true), Turn::Down);
    r.expander.arrow_side = None;
    assert_eq!(expander_turn(&r, false), Turn::Right);
    r.expander.arrow_side = Some(native_theme::ArrowSide::Trailing);
    assert_eq!(expander_turn(&r, false), Turn::Down);
    assert_eq!(expander_turn(&r, true), Turn::Up);
}

/// An expander's own shape is drawn in the place of the theme's arrow, as
/// that one would be, and leaves every other arrow alone: kde-breeze whose
/// expander has the check mark's shape draws what it draws with that shape
/// for `marks.arrow`. Left unread the two would differ.
#[test]
fn an_expanders_own_arrow_is_drawn_in_the_arrows_place() -> TestResult {
    let drawn = |r: &ResolvedTheme| -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let arrow: El<'static> = expander_arrow(r, true, false)?;
        let element = crate::widgets::window_scale(Some(1.0), arrow);
        Ok(Window::new(element, Size::new(40.0, 40.0))?.shot(1.0))
    };
    let r = kde();
    assert!(r.expander.arrow_shape.is_none());
    let check = r.marks.check.clone().ok_or("no check mark")?;
    let (mut own, mut shared) = (r.clone(), r.clone());
    own.expander.arrow_shape = Some(check.clone());
    shared.marks.arrow = Some(check);
    let drawn_own = drawn(&own)?;
    assert!(drawn_own == drawn(&shared)?, "not as the arrow is drawn");
    assert!(drawn_own != drawn(&r)?, "still the theme's arrow");
    Ok(())
}

/// The colours the expander's arrow is drawn in at rest and hovered: the
/// arrow's own (kde-breeze, kde.md D9), and the colour handed down where
/// the arrow states none; without `marks.arrow` the renderer's chevron.
#[test]
fn expander_arrow_draws_its_colour_or_the_one_handed_down() -> TestResult {
    let r = kde();
    let rest = r.expander.arrow(WidgetState::NONE);
    let hover = r.expander.arrow(WidgetState::HOVER);
    assert!(rest.stated.contains(IconStated::COLOR));
    assert_ne!(
        rest.color, hover.color,
        "D9: the hovered arrow is the focus colour"
    );
    for (hovered, want) in [(false, rest.color), (true, hover.color)] {
        let arrow: El<'static> = expander_arrow(&r, false, hovered)?;
        // The arrow as Qt's pen lays it, where the scale and Qt's raster
        // rule are stated.
        let element = crate::widgets::window_scale_ruled(
            Some(1.0),
            r.layout.raster_rule,
            iced_widget::container(arrow).padding(PAD),
        );
        let side = rest.size + 2.0 * PAD;
        let mut window = Window::new(element, Size::new(side, side))?;
        let shot = window.shot(1.0);
        let want = to_color(want);
        let want = [want.r, want.g, want.b].map(|c| (c * 255.0).round());
        let found = (0..side as u32)
            .flat_map(|y| (0..side as u32).map(move |x| (x, y)))
            .filter_map(|(x, y)| window.pixel(&shot, 1.0, x, y))
            .any(|pixel| {
                pixel
                    .iter()
                    .zip(want)
                    .all(|(got, want)| (f32::from(*got) - want).abs() <= 2.0)
            });
        assert!(found, "hovered {hovered}: no pixel in the arrow's colour");
    }
    let mut bare = kde();
    bare.marks.arrow = None;
    let arrow: El<'static> = expander_arrow(&bare, true, false)?;
    let mut window = Window::new(arrow, Size::new(40.0, 40.0))?;
    let shot = window.shot(1.0);
    assert!(
        shot.chunks(4).any(|p| p.iter().take(3).any(|c| *c < 200)),
        "the renderer's chevron is drawn"
    );
    Ok(())
}

/// The arrow of an expander's header the pointer holds down is in
/// `expander.arrow(PRESSED)`'s colour, closed and open: macOS states it
/// twice as strong as the one at rest, which was drawn. kde-breeze states
/// none, and its arrow keeps its own.
#[test]
fn a_pressed_headers_arrow_is_in_the_colour_of_pressed() -> TestResult {
    use native_theme::{Preset, StyleQuery, ThemeContext};
    // The darkest red drawn on the white window, the pointer on the header
    // and holding it, or away.
    let darkest = |r: &ResolvedTheme,
                   expanded: bool,
                   is_held: bool|
     -> Result<i16, Box<dyn std::error::Error>> {
        let arrow: El<'static> = expander_arrow(r, expanded, false)?;
        let header = crate::widgets::Button::<(), iced::Renderer>::expander_header(
            r,
            |_: &Theme, _| iced_widget::button::Style::default(),
            arrow,
            iced_widget::Space::new(),
            6.0,
        )?
        .expanded(expanded)
        .on_press_maybe(Some(()));
        let mut window = Window::new(header.into(), Size::new(160.0, 60.0))?;
        let at = Layout::new(&window.node).bounds().center();
        let cursor = if is_held {
            mouse::Cursor::Available(at)
        } else {
            mouse::Cursor::Unavailable
        };
        if is_held {
            let down = mouse::Event::ButtonPressed(mouse::Button::Left);
            let _ = window.event(iced_core::Event::Mouse(down), cursor);
        }
        let _ = window.frame(iced_core::time::Instant::now(), cursor);
        let shot = window.shot_under(4.0, cursor);
        let reds = shot.chunks(4).filter_map(|p| p.first().copied());
        Ok(i16::from(reds.min().ok_or("no pixel")?))
    };
    let held = WidgetState::PRESSED;
    for (preset, is_stated) in [(Preset::MacosTahoe, true), (Preset::KdeBreeze, false)] {
        let r = native_theme::Theme::preset(preset).resolve(&ThemeContext::light());
        for (expanded, open) in [(false, WidgetState::NONE), (true, WidgetState::OPEN)] {
            let own = (r.expander).arrow(StyleQuery::new(held | open).asking(held));
            assert_eq!(own.from_state.contains(IconStated::COLOR), is_stated);
            let rest = darkest(&r, expanded, false)?;
            let pressed = darkest(&r, expanded, true)?;
            assert!(rest < 235, "{preset:?}, {expanded}: {rest}");
            if is_stated {
                assert!(pressed < rest - 30, "{expanded}: {rest}, {pressed}");
            } else {
                assert_eq!(pressed, rest, "{expanded}");
            }
        }
    }
    Ok(())
}

/// An open expander's arrow is in `expander.arrow(OPEN)`'s colour, hovered
/// or not, and disabled in a header told it is open in that colour dimmed as
/// its title is: on adwaita, which states it accent and a closed one's grey.
/// Without the code an open arrow is the closed one's grey.
#[test]
fn an_open_expanders_arrow_is_in_the_colour_of_open() -> TestResult {
    let r = native_theme::Theme::preset(native_theme::Preset::Adwaita)
        .resolve(&native_theme::ThemeContext::light());
    let arrow = |state: WidgetState| to_color(r.expander.arrow(state).color);
    let [closed, open] = [WidgetState::NONE, WidgetState::OPEN].map(arrow);
    // Blue over red: the accent's far above it, the grey's level.
    let blueness = |color: Color| color.b - color.r;
    assert!(blueness(open) > 0.5 && blueness(closed).abs() < 0.1);
    // The most blue over red of the pixels drawn.
    let bluest = |element: El<'static>| -> Result<i16, String> {
        let mut window = Window::new(element, Size::new(160.0, 60.0))?;
        let shot = window.shot(4.0);
        let blue = |p: &[u8]| match p {
            [red, _, blue, ..] => i16::from(*blue) - i16::from(*red),
            _ => 0,
        };
        Ok(shot.chunks(4).map(blue).max().unwrap_or_default())
    };
    for hovered in [false, true] {
        for (expanded, accent) in [(false, false), (true, true)] {
            let drawn = bluest(expander_arrow(&r, expanded, hovered)?)?;
            assert_eq!(drawn > 120, accent, "{expanded} {hovered}: {drawn}");
        }
    }
    for expanded in [false, true] {
        let arrow: El<'static> = expander_arrow(&r, expanded, false)?;
        let header = crate::widgets::Button::<(), iced::Renderer>::expander_header(
            &r,
            crate::styles::expander(&r)?,
            arrow,
            iced_widget::Space::new(),
            6.0,
        )?
        .expanded(expanded);
        let drawn = bluest(header.into())?;
        assert_eq!(drawn > 40, expanded, "disabled, {expanded}: {drawn}");
    }
    Ok(())
}

/// A number input's step buttons on kde-breeze: the letters drawn
/// transparent, an arrow in each button, up in the first and down in the
/// second, and the one that cannot step further in the disabled colour.
#[cfg(feature = "iced_aw")]
#[test]
fn number_input_draws_two_arrows_and_no_letter() -> TestResult {
    use crate::widgets::steps;
    use iced_aw::widget::NumberInput;

    let r = kde();
    let colors = steps::StepColors::of(&r);
    let enabled = colors.enabled.ok_or("kde-breeze states the field's text")?;
    let disabled = colors
        .disabled
        .ok_or("kde-breeze states the disabled text")?;
    assert!(steps::step_arrows(&r).is_some(), "kde-breeze draws arrows");
    // At its maximum the input cannot increase: up is disabled.
    let input = NumberInput::new(&10_i32, 0..=10, |_| ()).padding(8.0);
    let element: El<'static> = number_arrows(&r, input)?;
    let mut window = Window::new(
        crate::widgets::window_scale_ruled(
            Some(1.0),
            r.layout.raster_rule,
            iced_widget::container(element).padding(PAD),
        ),
        Size::new(240.0, 60.0),
    )?;
    let shot = window.shot(1.0);
    let modifiers = Layout::new(&window.node)
        .children()
        .next()
        .and_then(|input| input.children().nth(1))
        .ok_or("no step buttons")?;
    let mut buttons = modifiers.children();
    let (up, down) = (
        buttons.next().ok_or("no up")?.bounds(),
        buttons.next().ok_or("no down")?.bounds(),
    );
    let has = |bounds: Rectangle, color: Color| {
        let want = [color.r, color.g, color.b].map(|c| (c * 255.0).round());
        let a = color.a;
        let want = want.map(|c| c * a + 255.0 * (1.0 - a));
        (bounds.y as u32..(bounds.y + bounds.height) as u32)
            .flat_map(|y| (bounds.x as u32..(bounds.x + bounds.width) as u32).map(move |x| (x, y)))
            .filter_map(|(x, y)| window.pixel(&shot, 1.0, x, y))
            .any(|pixel| {
                pixel
                    .iter()
                    .zip(want)
                    .all(|(got, want)| (f32::from(*got) - want).abs() <= 3.0)
            })
    };
    assert!(has(up, disabled), "up, which cannot step, is disabled");
    assert!(has(down, enabled), "down is enabled");
    Ok(())
}

/// K161: the two step buttons stand as `input.step_buttons` says, one column
/// centred in the field's height, the increase button above, each half its
/// height, the arrow centred in it; iced_aw's own places where the theme
/// states no column. A press in a button steps.
#[cfg(feature = "iced_aw")]
#[test]
fn a_number_inputs_buttons_stand_in_the_step_column() -> TestResult {
    use iced_aw::widget::NumberInput;
    use iced_core::{Event, Vector};
    use native_theme::{Direction, Preset, StepButtons, ThemeContext};

    let size = Size::new(160.0, 60.0);
    let input = || {
        NumberInput::new(&5_i32, 0..=10, |_| ())
            .padding(8.0)
            .width(120.0)
    };
    let boxes = |window: &Window<'_>| -> Option<[Rectangle; 3]> {
        let whole = Layout::new(&window.node);
        let mut buttons = whole.children().nth(1)?.children();
        Some([
            whole.children().next()?.bounds(),
            buttons.next()?.bounds(),
            buttons.next()?.bounds(),
        ])
    };
    let r = kde();
    let Some(StepButtons::Column {
        inset: gap,
        width,
        height,
    }) = r.input.step_buttons
    else {
        return Err("K161's column".into());
    };
    let mut window = Window::new(number_arrows(&r, input())?, size)?;
    let [field, up, down] = boxes(&window).ok_or("no step buttons")?;
    let column = Rectangle::new(
        Point::new(
            field.x + field.width - gap - width,
            field.y + (field.height - height) / 2.0,
        ),
        Size::new(width, height / 2.0),
    );
    assert_eq!(up, column);
    assert_eq!(down, column + Vector::new(0.0, height / 2.0));
    let shot = window.shot(1.0);
    let ink = |button: Rectangle| {
        let background = window.pixel(&shot, 1.0, button.x as u32, button.y as u32);
        let xs = (button.x as u32..(button.x + button.width) as u32).filter(|x| {
            (button.y as u32..(button.y + button.height) as u32)
                .any(|y| window.pixel(&shot, 1.0, *x, y) != background)
        });
        let xs: Vec<u32> = xs.collect();
        Some((xs.first()? + xs.last()? + 1) as f32 / 2.0)
    };
    for button in [up, down] {
        let centre = ink(button).ok_or("no arrow")?;
        assert!((centre - button.center_x()).abs() <= 0.5, "{centre}");
    }
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let foot = Point::new(down.x + 1.0, down.y + down.height - 1.0);
    let stepped = window.event(press, mouse::Cursor::Available(foot));
    assert_eq!(stepped.published, 1);

    // From right to left the column stands at the field's left, the number
    // at the left of the room beside it (K246).
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let mut window = Window::new(number_arrows(&rtl, input())?, size)?;
    let [field, up, down] = boxes(&window).ok_or("no step buttons")?;
    assert_eq!([up.x, down.x], [field.x + gap; 2]);
    let shot = window.shot(1.0);
    let background = window.pixel(&shot, 1.0, field.center_x() as u32, field.y as u32 + 4);
    let room = up.x + up.width;
    // The number's first inked column on any row inside the field's line:
    // which columns of "5" the field's middle row inks is the face's (from
    // 23 in Noto Sans, from 28 in DejaVu Sans).
    let rows = field.y as u32 + 4..(field.y + field.height) as u32 - 4;
    let first = (room as u32..(field.x + field.width) as u32 - 3)
        .find(|x| {
            rows.clone()
                .any(|y| window.pixel(&shot, 1.0, *x, y) != background)
        })
        .ok_or("no number")?;
    assert!(
        first as f32 <= room + 4.0,
        "the number starts at {first}, its room at {room}"
    );

    let mut own = kde();
    own.input.step_buttons = None;
    let theirs = Window::new(input().into(), size)?;
    let own = Window::new(number_arrows(&own, input())?, size)?;
    assert_eq!(boxes(&own), boxes(&theirs));
    Ok(())
}

/// K270: iced_aw's number input in [`number_arrows`] ignores Escape as Qt's
/// spin box does, with Escape's own text (winit's `"\u{1b}"`) and without
/// it: the key is left to what is round it, the number sent nothing, the
/// text kept and the focus with it, after a first press and a second.
#[cfg(feature = "iced_aw")]
#[test]
fn a_number_input_leaves_escape_as_it_is() -> TestResult {
    use crate::widgets::drop_down::tests::{key_event, send_told};
    use iced_aw::widget::NumberInput;
    use iced_core::keyboard::{self, key::Named};
    use iced_core::widget::{self, Operation, operation};

    /// The text of the text input an operation meets.
    #[derive(Default)]
    struct Shown(String);

    impl Operation for Shown {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn text_input(
            &mut self,
            _: Option<&widget::Id>,
            _: Rectangle,
            state: &mut dyn operation::TextInput,
        ) {
            state.text().clone_into(&mut self.0);
        }
    }

    let r = kde();
    for text in [None, Some("\u{1b}")] {
        let input = NumberInput::new(&5_i32, 0..=100, |_| ()).id("number");
        let mut window = Window::new(number_arrows(&r, input)?, Size::new(240.0, 60.0))?;
        window.focus("number");
        for press in 1..=2 {
            let escape = key_event(keyboard::Key::Named(Named::Escape), text, false);
            let (captured, sent) = send_told(&mut window, escape, mouse::Cursor::Unavailable);
            let what = format!("press {press}, Escape's text {text:?}");
            assert!(!captured, "{what}: left to what is round it");
            assert_eq!(sent, 0, "{what}: nothing sent");
            assert_eq!(window.focused(), Some(widget::Id::new("number")), "{what}");
            let mut shown = Shown::default();
            window.operate(&mut shown);
            assert_eq!(shown.0, "5", "{what}: the text kept");
        }
    }
    Ok(())
}

/// A number longer than its field is cut where the step column starts: the
/// column looks as beside a short one, in both directions.
#[cfg(feature = "iced_aw")]
#[test]
fn a_long_number_ends_at_the_step_column() -> TestResult {
    use iced_aw::widget::NumberInput;
    use native_theme::{Direction, Preset, ThemeContext};

    let size = Size::new(160.0, 60.0);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let column = |value: i64| -> Result<Vec<Option<[u8; 3]>>, Box<dyn std::error::Error>> {
            let input = NumberInput::new(&value, 0..=i64::MAX, |_| ())
                .padding(8.0)
                .width(120.0);
            let mut window = Window::new(number_arrows(&r, input)?, size)?;
            let steps = Layout::new(&window.node)
                .children()
                .nth(1)
                .ok_or("no steps")?
                .bounds();
            let shot = window.shot(1.0);
            let (xs, ys) = (steps.x as u32, steps.y as u32);
            Ok((ys..ys + steps.height as u32)
                .flat_map(|y| (xs..xs + steps.width as u32).map(move |x| (x, y)))
                .map(|(x, y)| window.pixel(&shot, 1.0, x, y))
                .collect())
        };
        assert!(
            column(5)? == column(8_888_888_888_888_888)?,
            "{direction:?}: the number runs into the column"
        );
    }
    Ok(())
}

/// A number input's field takes the theme's line by its state, fading as
/// the text field's does (K194), and each arrow `input.step_arrow`'s colour
/// by its own button's state and fade (K203): the one left fades out as the
/// other fades in, a press changes nothing, and a press let go of outside
/// the button leaves the arrow at rest.
#[cfg(feature = "iced_aw")]
#[test]
fn a_number_inputs_line_and_arrows_fade() -> TestResult {
    use crate::widgets::text_field::tests::{Timed, assert_between, lined};
    use iced_aw::widget::NumberInput;
    use iced_core::Event;
    use native_theme::{Color as Native, IconPatch, InputRule};

    let r = lined(|patch, state, part| {
        let patch = patch.input(InputRule::new().states(state).field(part));
        if state != WidgetState::HOVER {
            return patch;
        }
        let arrow = |rule: InputRule, r, g, b| {
            rule.step_arrow(IconPatch::new().color(Native::rgb(r, g, b)))
        };
        patch
            .input(arrow(InputRule::new(), 1.0, 0.0, 0.0))
            .input(arrow(InputRule::new().states(state), 0.0, 0.0, 1.0))
    });
    let input = NumberInput::new(&5_i32, 0..=10, |_| ())
        .padding(8.0)
        .id("number");
    let mut t = Timed::new(number_arrows(&r, input)?, Size::new(160.0, 60.0))?;
    let [up, down] = Layout::new(&t.window.node)
        .children()
        .nth(1)
        .map(|buttons| buttons.children().map(|b| b.bounds()).collect::<Vec<_>>())
        .and_then(|buttons| <[Rectangle; 2]>::try_from(buttons).ok())
        .ok_or("no step buttons")?;
    let arrow = |t: &Timed<'_>, button: Rectangle| {
        let mut darkest = [u8::MAX; 3];
        for x in button.x as u32..(button.x + button.width) as u32 {
            for y in button.y as u32..(button.y + button.height) as u32 {
                let p = t.px((x, y));
                if p[1] < darkest[1] {
                    darkest = p;
                }
            }
        }
        darkest
    };
    let none = mouse::Cursor::Unavailable;
    let [on_up, on_down] = [up, down].map(|b| mouse::Cursor::Available(b.center()));
    let line = (0, t.window.node.bounds().center_y() as u32);

    let _ = t.at(0, none);
    let (rest, red) = (t.px(line), arrow(&t, up));
    let _ = t.at(100, on_up);
    let _ = t.at(200, on_up);
    let blue = arrow(&t, up);
    assert!(red[0] > 200 && blue[2] > 200, "{red:?} {blue:?}");
    let hovered = t.px(line);
    assert_ne!(rest, hovered);
    assert_eq!(arrow(&t, down), arrow(t.at(201, on_up), down));
    let still = arrow(&t, down);

    let _ = t.at(300, on_down);
    let _ = t.at(350, on_down);
    assert_between(arrow(&t, up), red, blue, 0.5, "the arrow left");
    assert_between(arrow(&t, down), still, blue, 0.5, "the other");
    assert_eq!(t.px(line), hovered, "the pointer still on the field");

    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = t.at(500, on_down);
    let _ = t.window.event(press, on_down);
    let pressed = arrow(t.at(510, on_down), down);
    assert_between(pressed, still, blue, 1.0, "pressed");
    let _ = t.window.event(release, none);
    let _ = t.at(600, none);
    let _ = t.at(650, none);
    assert_between(t.px(line), rest, hovered, 0.5, "the pointer gone");
    assert_eq!(arrow(t.at(700, none), down), still);

    t.window.focus("number");
    let _ = t.at(800, none);
    assert_between(t.at(850, none).px(line), rest, [0, 0, 255], 0.5, "focused");
    Ok(())
}
