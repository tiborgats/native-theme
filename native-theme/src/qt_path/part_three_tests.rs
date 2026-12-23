//! The path fill description's third part, checked on its vectors
//! (`tests/vectors/qt_path_fill_4.txt`): single roundings (F), a brush of alpha 0 (Y3),
//! lines-only paths (U), aliased rectangles (V), clips that become rectangles (W), the elements
//! `QPainterPath` drops (X) and thin pieces at one 26.6 position (Z).

use super::*;
use crate::{QtRectCall, qt_fill_rect, qt_wide_line};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The third part's vector table.
const VECTORS: &str = include_str!("../../tests/vectors/qt_path_fill_4.txt");

/// The numbers in `text` (integers or decimals), in order.
fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == '+'))
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// The rows of the table whose first field is `tag` and a number, split at ` | `.
fn rows(tag: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    VECTORS
        .lines()
        .filter(move |line| {
            line.strip_prefix(tag)
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
        .map(|line| line.split(" | ").collect())
}

/// Section V: 190 aliased rectangle calls on a 24 by 20 image, each Qt's pixels one solid
/// rectangle: `fillRect` of a `QRectF` and of a `QRect` round the edges, the far one recomputed
/// from the mapped width (V154 to V189); `drawRect` of a `QRect` moves by the truncated offset at
/// scale 1 (V16); `drawRect` of a `QRectF` is the rectangle route (V4).
#[test]
fn aliased_rectangles_per_call_are_qt_s() -> TestResult {
    let device = DevicePixels::new(0, 0, 23, 19);
    let (mut cases, mut wrong) = (0, Vec::new());
    for f in rows("V") {
        let [case, call, rect, transform, qt, ..] = f[..] else {
            return Err(format!("not a V row: {f:?}").into());
        };
        let call = match call {
            "fillRect(QRectF)" | "fillRect(QRect)" => QtRectCall::FillRect,
            "drawRect(QRect)" | "drawRects([QRect])" => QtRectCall::DrawIntegerRect,
            "drawRect(QRectF)" => QtRectCall::DrawRect,
            _ => return Err(format!("no call: {call}").into()),
        };
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a rectangle")?;
        let [s, dx, dy] = numbers(transform)[..] else {
            return Err(format!("no transform: {transform}").into());
        };
        let want = match &numbers(&qt.replace("..", " "))[..] {
            [] if qt == "Qt: nothing" => DevicePixels::new(0, 0, -1, -1),
            &[l, r, t, b] => DevicePixels::new(l as i64, t as i64, r as i64, b as i64),
            _ => return Err(format!("no pixels: {qt}").into()),
        };
        let got =
            qt_fill_rect(rect, call, s, [dx, dy], false, device).ok_or(format!("None: {case}"))?;
        let filled = got.covered();
        let solid = (filled.top..=filled.bottom)
            .all(|y| (filled.left..=filled.right).all(|x| got.at(x, y) == Some(255)));
        if filled != want && !(filled.is_empty() && want.is_empty()) || !solid {
            wrong.push(format!("{case}: {filled:?}, Qt {want:?}"));
        }
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(cases, 190);
    Ok(())
}

/// The path of a row's listed elements, built by the calls whose rules keep them.
fn listed_path(text: &str) -> Result<QtPath, Box<dyn std::error::Error>> {
    let mut path = QtPath::new();
    for element in listed_elements(text)? {
        match element {
            QtPathElement::MoveTo(p) => path.move_to(p),
            QtPathElement::LineTo(p) => path.line_to(p),
            QtPathElement::CubicTo(c1, c2, end) => path.cubic_to(c1, c2, end),
        }
    }
    if path.elements() != listed_elements(text)? {
        return Err(format!("not kept: {text}").into());
    }
    Ok(path)
}

/// The image rows a table lists for `case` (`<case> | y <row> | x <first>..<last> | values`).
fn listed_image(
    case: &str,
) -> Result<std::collections::BTreeMap<(i64, i64), u8>, Box<dyn std::error::Error>> {
    let mut image = std::collections::BTreeMap::new();
    for f in VECTORS
        .lines()
        .filter_map(|l| l.strip_prefix(case)?.strip_prefix(" | y "))
        .map(|l| l.split(" | ").collect::<Vec<_>>())
    {
        let [y, xs, values] = f[..] else {
            return Err(format!("not an image row: {f:?}").into());
        };
        let y: i64 = y.parse()?;
        let first: i64 = xs
            .strip_prefix("x ")
            .and_then(|x| x.split_once(".."))
            .ok_or("a column range")?
            .0
            .parse()?;
        for (k, v) in values.split(' ').enumerate() {
            image.insert((first + i64::try_from(k)?, y), v.parse()?);
        }
    }
    Ok(image)
}

/// Section U (the third part's section 4): `drawPath` of single-line subpaths under a wide pen
/// of square caps, BevelJoin, under a uniform scale. The paths that pass the lines-only test take
/// the line route: the upright line (U2) is Qt's at every pixel, a slanted one (the second part's
/// 1.3 step 6, not described) is `None`. The three that fail take the stroker: Qt's at every
/// pixel.
#[test]
fn lines_only_paths_take_the_line_route() -> TestResult {
    let device = DevicePixels::new(0, 0, 39, 29);
    let (mut exact, mut slanted, mut wrong) = (Vec::new(), Vec::new(), Vec::new());
    for f in rows("U") {
        let [case, _, elements, test, pen, transform] = f[..] else {
            continue;
        };
        let [s, 0.0, 0.0, s_y, dx, dy] = numbers(transform)[..] else {
            continue;
        };
        if s != s_y || !pen.ends_with("cap square style solid cosmetic False") {
            continue;
        }
        let path = listed_path(elements.trim_start_matches("elements "))?;
        let width: f64 = pen.split(' ').nth(1).ok_or("a pen width")?.parse()?;
        let got = qt_wide_pen_path(&path, s, [dx, dy], width, QtPenJoin::Bevel, device);
        let passes = test == "lines-only test passes";
        let Some(got) = got else {
            slanted.push(case);
            continue;
        };
        for ((x, y), want) in listed_image(case)? {
            let have = got.at(x, y);
            let same = match have {
                Some(v) => v == want,
                None => want == 0,
            };
            if !same {
                wrong.push(format!("{case} ({x}, {y}): {have:?}, Qt {want}"));
            }
        }
        exact.push((case, passes));
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(
        exact,
        [("U2", true), ("U7", false), ("U8", false), ("U9", false)]
    );
    assert_eq!(slanted, ["U0", "U3", "U4", "U5", "U6"]);
    Ok(())
}

/// Section X's 37 call sequences on a new path, in the table's order; `addPolygon` (X36) is a
/// move and lines kept whatever their length.
const SEQUENCES: [fn(&mut QtPath); 37] = [
    |p| {
        p.move_to([5.0, 3.0]);
        p.line_to([5.000_000_000_000_001, 3.0]);
    },
    |p| {
        p.move_to([5.0, 3.0]);
        p.line_to([5.000_000_000_000_499, 3.0]);
    },
    |p| {
        p.move_to([5.0, 3.0]);
        p.line_to([5.000_000_000_004_995, 3.0]);
    },
    |p| {
        p.move_to([5.0, 3.0]);
        p.line_to([5.000_000_000_005_005, 3.0]);
    },
    |p| {
        p.move_to([5.0, 3.0]);
        p.line_to([5.000_000_000_05, 3.0]);
    },
    |p| {
        p.move_to([5.0, 3.0]);
        p.line_to([5.0, 3.000_000_000_000_299_8]);
    },
    |p| {
        p.move_to([0.0, 3.0]);
        p.line_to([0.9e-12, 3.0]);
    },
    |p| {
        p.move_to([0.0, 3.0]);
        p.line_to([1.1e-12, 3.0]);
    },
    |p| {
        p.move_to([1e-20, 3.0]);
        p.line_to([2e-20, 3.0]);
    },
    |p| {
        p.move_to([-0.0, 3.0]);
        p.line_to([0.5e-12, 3.0]);
    },
    |p| p.line_to([0.0, 0.0]),
    |p| p.line_to([2.0, 1.0]),
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 2.0]);
        p.line_to([4.0, 2.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.cubic_to([2.0, 0.0], [3.0, 0.0], [4.0, 1.0]);
        p.line_to([4.0, 1.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.cubic_to([1.0, 1.0], [1.0, 1.0], [1.0, 1.0]);
    },
    |p| {
        let near = 1.000_000_000_000_1;
        p.move_to([1.0, 1.0]);
        p.cubic_to([near, 1.0], [1.0, near], [near, near]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.cubic_to(
            [1.000_000_000_000_9, 1.0],
            [1.000_000_000_001_8, 1.0],
            [1.000_000_000_002_7, 1.0],
        );
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.cubic_to([2.0, 1.0], [2.0, 2.0], [1.0, 1.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.quad_to([1.0, 1.0], [1.0, 1.0]);
    },
    |p| {
        p.move_to([7.0, 7.0]);
        p.move_to([2.0, 3.0]);
        p.line_to([4.0, 4.0]);
    },
    |p| p.move_to([2.0, 3.0]),
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([2.0, 2.0]);
        p.move_to([3.0, 3.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 1.0]);
        p.line_to([4.0, 3.0]);
        p.close_subpath();
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 1.0]);
        p.line_to([4.0, 3.0]);
        p.line_to([1.0, 1.0]);
        p.close_subpath();
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 1.0]);
        p.line_to([4.0, 3.0]);
        p.line_to([1.000_000_000_000_1, 1.0]);
        p.close_subpath();
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 1.0]);
        p.close_subpath();
        p.line_to([2.0, 5.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 1.0]);
        p.close_subpath();
        p.line_to([1.0, 1.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([4.0, 1.0]);
        p.close_subpath();
        p.cubic_to([1.0, 1.0], [1.0, 1.0], [1.0, 1.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.close_subpath();
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([f64::NAN, 1.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([1e128, 2.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.line_to([9.9e127, 2.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.add_rect([0.0; 4]);
    },
    |p| p.add_rect([3.0, 3.0, 0.0, 2.0]),
    |p| {
        p.move_to([7.0, 7.0]);
        p.add_rect([3.0, 3.0, 2.0, 2.0]);
    },
    |p| {
        p.add_rect([3.0, 3.0, 2.0, 2.0]);
        p.line_to([8.0, 8.0]);
    },
    |p| {
        p.move_to([1.0, 1.0]);
        p.push_line([1.0, 1.0]);
        p.push_line([3.0, 1.0]);
    },
];

/// The elements a section X row lists (`M(x,y)`, `L(x,y)`, `C(x,y) c(x,y) c(x,y)`).
fn listed_elements(text: &str) -> Result<Vec<QtPathElement>, Box<dyn std::error::Error>> {
    let mut points = Vec::new();
    for token in text.split_whitespace() {
        let (kind, rest) = token.split_once('(').ok_or("a point")?;
        let (x, y) = rest
            .strip_suffix(')')
            .and_then(|r| r.split_once(','))
            .ok_or("a point")?;
        points.push((kind, [x.parse::<f64>()?, y.parse::<f64>()?]));
    }
    let mut out = Vec::new();
    let mut rest = &points[..];
    while let Some(((kind, p), after)) = rest.split_first() {
        rest = after;
        out.push(match *kind {
            "M" => QtPathElement::MoveTo(*p),
            "L" => QtPathElement::LineTo(*p),
            "C" => match rest {
                [("c", c2), ("c", end), after @ ..] => {
                    rest = after;
                    QtPathElement::CubicTo(*p, *c2, *end)
                }
                _ => return Err(format!("a cubic: {text}").into()),
            },
            _ => return Err(format!("an element: {text}").into()),
        });
    }
    Ok(out)
}

/// Every coordinate's bits, so 0 and −0 differ.
fn bits(elements: &[QtPathElement]) -> Vec<u64> {
    elements
        .iter()
        .flat_map(|element| match *element {
            QtPathElement::MoveTo(p) | QtPathElement::LineTo(p) => vec![p],
            QtPathElement::CubicTo(c1, c2, end) => vec![c1, c2, end],
        })
        .flatten()
        .map(f64::to_bits)
        .collect()
}

/// Section X (the third part's section 7): what `QPainterPath` holds after each of 37 call
/// sequences, element for element and bit for bit, its count and whether it is empty.
#[test]
fn qpainterpath_s_dropped_elements_are_dropped() -> TestResult {
    let mut cases = 0;
    for f in rows("X") {
        let [case, _, listed, count, empty] = f[..] else {
            return Err(format!("not an X row: {f:?}").into());
        };
        let n: usize = case.trim_start_matches('X').parse()?;
        let sequence = SEQUENCES.get(n).ok_or(format!("no sequence {case}"))?;
        let mut path = QtPath::new();
        sequence(&mut path);
        let want = listed_elements(listed)?;
        assert_eq!(path.elements(), want, "{case}");
        assert_eq!(bits(path.elements()), bits(&want), "{case}");
        let qt_count: usize = path
            .elements()
            .iter()
            .map(|e| {
                if matches!(e, QtPathElement::CubicTo(..)) {
                    3
                } else {
                    1
                }
            })
            .sum();
        assert_eq!(count, format!("count {qt_count}"), "{case}");
        let is_empty = matches!(path.elements(), [] | [QtPathElement::MoveTo(_)]);
        let title = if is_empty { "True" } else { "False" };
        assert_eq!(empty, format!("isEmpty {title}"), "{case}");
        cases += 1;
    }
    assert_eq!(cases, 37);
    Ok(())
}

/// `addRect` tests x, y, w and h, not the far edges: Qt's (9.9e127, 0, 9.9e127, 1) holds a
/// move and four lines, two of them at 1.98e128 (drawn through Qt 6.12.1 for this crate), and
/// (9.9e127, 0, 1e128, 1) nothing.
#[test]
fn add_rect_keeps_far_edges_past_the_limit() {
    let mut path = QtPath::new();
    path.add_rect([9.9e127, 0.0, 9.9e127, 1.0]);
    assert_eq!(
        path.elements(),
        [
            QtPathElement::MoveTo([9.9e127, 0.0]),
            QtPathElement::LineTo([1.98e128, 0.0]),
            QtPathElement::LineTo([1.98e128, 1.0]),
            QtPathElement::LineTo([9.9e127, 1.0]),
            QtPathElement::LineTo([9.9e127, 0.0]),
        ]
    );
    let mut wide = QtPath::new();
    wide.add_rect([9.9e127, 0.0, 1e128, 1.0]);
    assert!(wide.elements().is_empty());
}

/// An offset that is not finite is `None` on every route of the wide pen, an empty path's and a
/// lone move's among them.
#[test]
fn the_wide_pen_tests_the_offset_first() {
    let device = DevicePixels::new(0, 0, 9, 9);
    let mut lone = QtPath::new();
    lone.move_to([2.0, 2.0]);
    let mut line = lone.clone();
    line.line_to([6.0, 2.0]);
    for path in [QtPath::new(), lone, line] {
        for offset in [[f64::NAN, 0.0], [0.0, f64::INFINITY]] {
            let pen = qt_wide_pen_path(&path, 1.0, offset, 2.0, QtPenJoin::Bevel, device);
            assert_eq!(pen, None, "{:?}", path.elements());
        }
        let pen = qt_wide_pen_path(&path, 1.0, [0.0; 2], 2.0, QtPenJoin::Bevel, device);
        assert!(pen.is_some(), "{:?}", path.elements());
    }
}

/// Section Z (the third part's section 8): a thin square-capped piece whose ends truncate to
/// one 26.6 position draws nothing; `drawLine` of ends fuzzily one point draws one pixel at 255,
/// `drawPath` (whose `lineTo` drops the line) and `drawPolyline` (a piece of equal ends)
/// nothing; ends one 1/64 step apart draw. Every antialiased drawing (78), every pixel of the
/// 12 by 10 image.
#[test]
fn a_thin_piece_at_one_fixed_position_draws_nothing() -> TestResult {
    let device = DevicePixels::new(0, 0, 11, 9);
    let black =
        crate::qt_raster_source8(crate::Color::from_srgb8(0, 0, 0, 255), 1.0).ok_or("no source")?;
    let (mut cases, mut wrong) = (0, Vec::new());
    for f in rows("Z") {
        let [case, _, a, b, call, mode, listed] = f[..] else {
            return Err(format!("not a Z row: {f:?}").into());
        };
        if mode != "on" {
            continue;
        }
        let point = |text: &str| <[f64; 2]>::try_from(numbers(text)).map_err(|_| "a point");
        let (a, b) = (point(a)?, point(b)?);
        let pen = match call {
            "drawLine" => crate::qt_thin_pen_line(
                a,
                b,
                1.0,
                [0.0; 2],
                1.0,
                crate::QtPenCap::Square,
                device,
                device,
            ),
            "drawPath" | "drawPolyline" => {
                let mut path = QtPath::new();
                path.move_to(a);
                if call == "drawPath" {
                    path.line_to(b);
                } else {
                    path.push_line(b);
                }
                crate::qt_thin_pen_path(
                    &path,
                    1.0,
                    [0.0; 2],
                    1.0,
                    crate::QtPenCap::Square,
                    device,
                    device,
                )
            }
            _ => return Err(format!("no call: {call}").into()),
        }
        .ok_or(format!("None: {case}"))?;
        let mut want = std::collections::BTreeMap::new();
        if listed != "nothing" {
            for triple in numbers(listed).chunks(3) {
                let &[x, y, c] = triple else {
                    return Err(format!("not a pixel: {listed}").into());
                };
                want.insert((x as i64, y as i64), c as u8);
            }
        }
        for y in device.top..=device.bottom {
            for x in device.left..=device.right {
                let [red, _, _] = crate::qt_raster_composite([255; 3], black, pen.at(x, y))
                    .ok_or("no composite")?;
                let expected = want.get(&(x, y)).copied().unwrap_or_default();
                if 255 - red != expected {
                    wrong.push(format!("{case} ({x}, {y}): {}, Qt {expected}", 255 - red));
                }
            }
        }
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(cases, 78);
    Ok(())
}

/// Section F (the third part's section 3): each case built so that one rounding and two give
/// different pixels, Qt's the one rounding's: a rectangular clip path's corners (F1, 40 edges),
/// a wide upright `drawLine`'s square caps (F2, 53) and sides (F3, 25), and an antialiased
/// `fillRect` turned upright (F4, 25), every listed pixel.
#[test]
fn single_roundings_are_qt_s() -> TestResult {
    let image = DevicePixels::new(0, 0, 15, 23);
    let (mut counts, mut wrong) = (std::collections::BTreeMap::new(), Vec::new());
    for f in rows("F") {
        let [group, ..] = f[..] else {
            continue;
        };
        let group = group.split(' ').next().ok_or("a group")?;
        let call = f
            .iter()
            .find(|field| field.starts_with("drawLine(") || field.starts_with("fillRect("));
        if group == "F1" {
            let [case, transform, path, _, qt] = f[..] else {
                return Err(format!("not an F1 row: {f:?}").into());
            };
            let [s, dx, dy] = numbers(transform)[..] else {
                return Err(format!("no transform: {transform}").into());
            };
            let elements = path
                .strip_prefix("rect path ")
                .and_then(|p| p.strip_suffix(" close"))
                .ok_or("a closed path")?;
            let mut clip_path = listed_path(elements)?;
            clip_path.close_subpath();
            let device = DevicePixels::new(0, 0, 63, 63);
            let rect = qt_clip_rect(&clip_path, s, [dx, dy], device).ok_or("no clip")?;
            let want: i64 = qt
                .strip_prefix("Qt ")
                .and_then(|q| q.split(' ').next())
                .ok_or("Qt's column")?
                .parse()?;
            let got = if f.iter().any(|field| field.starts_with("right edge")) {
                rect.right + 1
            } else {
                rect.left
            };
            if got != want {
                wrong.push(format!("{case}: {got}, Qt {want}"));
            }
        } else {
            let call = call.ok_or(format!("no call: {f:?}"))?;
            let got = if let [x1, y1, x2, y2, width] = numbers(call)[..] {
                qt_wide_line(
                    [x1, y1],
                    [x2, y2],
                    1.0,
                    [0.0; 2],
                    width,
                    crate::QtPenCap::Square,
                    image,
                )
            } else if let [x, y, w, h] = numbers(call)[..] {
                qt_fill_rect(
                    [x, y, w, h],
                    QtRectCall::FillRect,
                    1.0,
                    [0.0; 2],
                    true,
                    image,
                )
            } else {
                return Err(format!("no call: {call}").into());
            }
            .ok_or(format!("None: {call}"))?;
            let pixels = f
                .last()
                .and_then(|p| p.split_once("Qt: "))
                .ok_or("no pixels")?
                .1;
            for pixel in pixels.split(' ') {
                let (at, values) = pixel.split_once(':').ok_or("a pixel")?;
                let (x, y) = at.split_once(',').ok_or("a pixel")?;
                let (x, y): (i64, i64) = (x.parse()?, y.parse()?);
                let want: u8 = values.rsplit('/').next().ok_or("Qt's value")?.parse()?;
                if got.at(x, y) != Some(want) {
                    wrong.push(format!(
                        "{} ({x}, {y}): {:?}, Qt {want}",
                        f[0],
                        got.at(x, y)
                    ));
                }
            }
        }
        *counts.entry(group).or_insert(0) += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [("F1", 40), ("F2", 53), ("F3", 25), ("F4", 25)]
    );
    Ok(())
}

/// Section W (the third part's section 6): 11 clips on a 26 by 16 device, each a clip path
/// (nonzero) alone, after a rectangle clip, or after a clip path, then a black `fillRect` of the
/// whole image: whether the clip became a rectangle, and every pixel's coverage, Qt's.
#[test]
fn a_clip_path_seen_through_a_narrower_clip_is_qt_s() -> TestResult {
    let device = DevicePixels::new(0, 0, 25, 15);
    let (mut cases, mut wrong) = (0, Vec::new());
    for f in rows("W") {
        let [case, _, _, transform, calls] = f[..] else {
            continue;
        };
        let [s, dx, dy] = numbers(transform)[..] else {
            return Err(format!("no transform: {transform}").into());
        };
        let calls = calls
            .strip_suffix(", then fillRect of the whole image, black")
            .ok_or("the calls")?;
        let mut clip = crate::QtClip::rect(device);
        for call in calls.split(" ; ") {
            let rect_of = |text: &str| -> Result<[f64; 4], Box<dyn std::error::Error>> {
                Ok(<[f64; 4]>::try_from(numbers(text)).map_err(|_| "a rectangle")?)
            };
            clip = if let Some(r) = call.strip_prefix("setClipRect(") {
                let mut path = QtPath::new();
                path.add_rect(rect_of(r)?);
                clip.with_rect(qt_clip_rect(&path, s, [dx, dy], device).ok_or("no rect")?)
            } else if let Some(r) = call.strip_prefix("setClipPath(addRect(") {
                let mut path = QtPath::new();
                path.add_rect(rect_of(r)?);
                clip.with_path(&path, QtFillRule::Winding, s, [dx, dy], device)
            } else if let Some(elements) = call
                .strip_prefix("setClipPath(nonzero: ")
                .and_then(|e| e.strip_suffix(')'))
            {
                let path = listed_path(elements)?;
                clip.with_path(&path, QtFillRule::Winding, s, [dx, dy], device)
            } else {
                return Err(format!("no call: {call}").into());
            }
            .ok_or(format!("None: {case} {call}"))?;
        }
        let result = VECTORS
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{case} result | clip became a rectangle: ")))
            .ok_or("no result")?;
        let rectangle = clip.rectangle().map(|r| {
            format!(
                "yes, ({}, {}, {}, {})",
                r.left,
                r.top,
                r.right - r.left + 1,
                r.bottom - r.top + 1
            )
        });
        let said = result.split(" | ").next().ok_or("a verdict")?;
        if rectangle.as_deref().unwrap_or("no") != said {
            wrong.push(format!("{case}: {rectangle:?}, Qt {said}"));
        }
        let listed = listed_image(case)?;
        for y in device.top..=device.bottom {
            for x in device.left..=device.right {
                let want = listed.get(&(x, y)).copied().unwrap_or_default();
                if clip.at(x, y) != want {
                    wrong.push(format!("{case} ({x}, {y}): {}, Qt {want}", clip.at(x, y)));
                }
            }
        }
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(cases, 11);
    Ok(())
}

/// Section Y3 (the third part's 2.2): a brush whose alpha after the painter opacity is 0, or
/// whose 8-bit alpha is 0 (16-bit alphas 1 and 128), changes no pixel; from 129 up it does. The
/// 8-bit source is all zeros exactly where Qt changed nothing, and laid fully over the opaque
/// grounds it leaves them.
#[test]
fn a_brush_of_alpha_0_draws_nothing() -> TestResult {
    let mut cases = 0;
    for line in VECTORS
        .lines()
        .filter_map(|l| l.strip_prefix("Y3 | alpha16 "))
    {
        let [
            alpha,
            "opacity",
            opacity,
            "ground",
            ground,
            "changed",
            "pixels",
            changed,
        ] = line.split_whitespace().collect::<Vec<_>>()[..]
        else {
            return Err(format!("not a Y3 row: {line}").into());
        };
        let (alpha, opacity): (f64, f32) = (alpha.parse()?, opacity.parse()?);
        let changed: u32 = changed.parse()?;
        let color = crate::Color::new(
            1.0,
            30_000.0 / 65_535.0,
            1_000.0 / 65_535.0,
            (alpha / 65_535.0) as f32,
        );
        let source = crate::qt_raster_source8(color, opacity).ok_or("no source")?;
        assert_eq!(source == [0; 4], changed == 0, "{line}");
        if let Some(hex) = ground.strip_prefix("#ff").and_then(|g| g.strip_suffix(':'))
            && changed == 0
        {
            let value = u32::from_str_radix(hex, 16)?;
            let rgb = [(value >> 16) as u8, (value >> 8) as u8, value as u8];
            assert_eq!(crate::qt_raster_composite(rgb, source, &[255]), Some(rgb));
        }
        cases += 1;
    }
    assert_eq!(cases, 24);
    Ok(())
}

/// The path of a row's listed elements as it holds them, every element kept.
fn exact_path(text: &str) -> Result<QtPath, Box<dyn std::error::Error>> {
    let mut path = QtPath::new();
    for element in listed_elements(text)? {
        match element {
            QtPathElement::MoveTo(p) => path.move_to(p),
            QtPathElement::LineTo(p) => path.push_line(p),
            QtPathElement::CubicTo(c1, c2, end) => path.push_cubic(c1, c2, end),
        }
    }
    if path.elements() != listed_elements(text)? {
        return Err(format!("not kept: {text}").into());
    }
    Ok(path)
}

/// Section T (the third part's section 1): 68 wide pens along paths of tiny corners, tiny
/// half-turns, wide pens on open cubics (restarts) and corners outside the image, CP 170 among
/// them (T0), drawn by `drawPath`: every pixel of each image Qt's (29,949 listed in the boxes of
/// their pixels above 0, 0 outside them).
#[test]
fn the_offsetting_of_tiny_curves_is_qt_s() -> TestResult {
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    for line in VECTORS.lines().filter_map(|l| l.strip_prefix("CASE ")) {
        let [case, path, pen, transform] = line.split(" | ").collect::<Vec<_>>()[..] else {
            return Err(format!("not a T case: {line}").into());
        };
        let (elements, image) = path
            .strip_prefix("path ")
            .and_then(|p| p.split_once(" image "))
            .ok_or("a path and an image")?;
        let (w, h) = image.split_once('x').ok_or("an image size")?;
        let device = DevicePixels::new(0, 0, w.parse::<i64>()? - 1, h.parse::<i64>()? - 1);
        let width: f64 = pen
            .strip_prefix("pen width ")
            .and_then(|p| p.split(' ').next())
            .ok_or("a pen width")?
            .parse()?;
        let [s, dx, dy] = numbers(transform)[..] else {
            return Err(format!("no transform: {transform}").into());
        };
        let path = exact_path(elements)?;
        let got = qt_wide_pen_path(&path, s, [dx, dy], width, QtPenJoin::Bevel, device)
            .ok_or(format!("None: {case}"))?;
        let listed = listed_image(case)?;
        for y in device.top..=device.bottom {
            for x in device.left..=device.right {
                let want = listed.get(&(x, y)).copied().unwrap_or_default();
                let have = got.at(x, y).unwrap_or_default();
                if have != want {
                    wrong.push(format!("{case} ({x}, {y}): {have}, Qt {want}"));
                }
            }
        }
        pixels += listed.len();
        cases += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(40)]
    );
    assert_eq!((cases, pixels), (68, 29_949));
    Ok(())
}

/// Qt's `drawRoundedRect` of corners of 0.25 under a pen 1.5 wide, drawn for this crate.
const SMALL_RADII: &str = include_str!("../../tests/vectors/qt_wide_pen_small_radii.txt");

/// `drawRoundedRect` with radii of 0.25 under a pen 1.5 wide (BevelJoin) at scale 1, offset 0
/// or 0.5 (`qt_wide_pen_small_radii.txt`): every pixel of the 400 48 by 40 images Qt's. The
/// offset curve's middle point is the corner point plus the summed normals times `half / r` in
/// one rounding: rounded twice, 5 images differ, (31, 16) of the first (the review's box) 232
/// where Qt has 223 and (31, 26) 152 where it has 143.
#[test]
fn the_offset_middle_point_is_rounded_once() -> TestResult {
    let device = DevicePixels::new(0, 0, 47, 39);
    let lines: Vec<&str> = SMALL_RADII.lines().collect();
    let (mut cases, mut wrong) = (0, Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("M ") else {
            continue;
        };
        let [case, rect, offset] = rest.split(" | ").collect::<Vec<_>>()[..] else {
            return Err(format!("not an M case: {line}").into());
        };
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a box")?;
        let offset = <[f64; 2]>::try_from(numbers(offset)).map_err(|_| "an offset")?;
        let path = QtPath::rounded_rect(rect, [0.25; 2]).ok_or("no path")?;
        let got = qt_wide_pen_path(&path, 1.0, offset, 1.5, QtPenJoin::Bevel, device)
            .ok_or(format!("None: {case}"))?;
        let tag = format!("Mp {case} |");
        let mut want = std::collections::BTreeMap::new();
        for row in lines
            .iter()
            .skip(i + 1)
            .take_while(|l| l.starts_with("Mp "))
            .filter(|l| l.starts_with(&tag))
        {
            let [_, y, first, values] = row.split(" | ").collect::<Vec<_>>()[..] else {
                return Err(format!("not a row: {row}").into());
            };
            let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
            for (k, value) in values.split(' ').enumerate() {
                want.insert((first + i64::try_from(k)?, y), value.parse::<u8>()?);
            }
        }
        for y in device.top..=device.bottom {
            for x in device.left..=device.right {
                let want = want.get(&(x, y)).copied().unwrap_or_default();
                let have = got.at(x, y).unwrap_or_default();
                if have != want {
                    wrong.push(format!("M{case} ({x}, {y}): {have}, Qt {want}"));
                }
            }
        }
        cases += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(40)]
    );
    assert_eq!(cases, 400);
    Ok(())
}
