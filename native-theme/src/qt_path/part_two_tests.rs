//! The path fill description's second part, checked on its vectors
//! (`tests/vectors/qt_path_fill_2.txt`): the rectangle route (RR, RC, C-R, C-W), capped thin
//! lines (C-T), clip paths (CP), the mitre join (MJ), the 16-bit colour (C-K) and the measured
//! composites of G9 and G7 (G).

use std::collections::BTreeMap;

use super::*;
use crate::{
    Color, QtPenCap, QtPenLaid, QtRectCall, QtThinPen, qt_fill_rect, qt_pen_path,
    qt_raster_composite, qt_raster_source8, qt_thin_pen_line, qt_thin_pen_path, qt_wide_line,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The second part's vector table.
const VECTORS: &str = include_str!("../../tests/vectors/qt_path_fill_2.txt");

/// A device holding every drawing of the table.
const DEVICE: DevicePixels = DevicePixels::new(0, 0, 4095, 4095);

/// No pixel.
const NOWHERE: DevicePixels = DevicePixels::new(0, 0, -1, -1);

/// The numbers in `text` (integers or decimals), in order.
fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == '+'))
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// The rows of the table that start with `tag` and a space, split at ` | `.
fn rows(tag: &str) -> impl Iterator<Item = Vec<&'static str>> {
    let head = format!("{tag} ");
    VECTORS
        .lines()
        .filter(move |line| line.starts_with(&head))
        .map(|line| line.split(" | ").collect())
}

/// `x,y`.
fn pixel(text: &str) -> Result<(i64, i64), Box<dyn std::error::Error>> {
    let (x, y) = text.split_once(',').ok_or(format!("no pixel: {text}"))?;
    Ok((x.trim().parse()?, y.trim().parse()?))
}

/// `r,g,b`.
fn rgb(text: &str) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    let v: Vec<u8> = text
        .split(',')
        .map(|c| c.trim().parse())
        .collect::<Result<_, _>>()?;
    <[u8; 3]>::try_from(v).map_err(|v| format!("no colour: {v:?}").into())
}

/// The path of `M(x,y) L(x,y) C(x1,y1 x2,y2 x3,y3)` elements.
fn path_of(text: &str) -> Result<QtPath, Box<dyn std::error::Error>> {
    let mut path = QtPath::new();
    for piece in text.split(')').map(str::trim).filter(|p| !p.is_empty()) {
        let (kind, rest) = piece
            .split_once('(')
            .ok_or(format!("no element: {piece}"))?;
        match (kind, &numbers(rest)[..]) {
            ("M", &[x, y]) => path.move_to([x, y]),
            ("L", &[x, y]) => path.line_to([x, y]),
            ("C", &[a, b, c, d, e, f]) => path.cubic_to([a, b], [c, d], [e, f]),
            _ => return Err(format!("not an element: {piece}").into()),
        }
    }
    Ok(path)
}

/// A pixel's coverage where one is listed or laid, and 0, no coverage, where none is.
fn or_none(v: Option<u8>) -> u8 {
    v.unwrap_or_default()
}

/// The coverage at a pixel, 0 where none is laid.
fn cover(coverage: &QtPathCoverage, x: i64, y: i64) -> u8 {
    or_none(coverage.at(x, y))
}

/// A colour of 16-bit channels, as Qt holds it.
fn color16([r, g, b, a]: [u16; 4]) -> Color {
    let unit = |v: u16| f32::from(v) / 65535.0;
    Color {
        r: unit(r),
        g: unit(g),
        b: unit(b),
        a: unit(a),
    }
}

/// Every non-zero pixel of `got` is `want`'s and every pixel of `want` is `got`'s.
fn same_pixels(
    case: &str,
    got: &QtPathCoverage,
    want: &BTreeMap<(i64, i64), u8>,
    wrong: &mut Vec<String>,
) {
    let p = got.pixels;
    for y in p.top..=p.bottom {
        for x in p.left..=p.right {
            let v = cover(got, x, y);
            if v != 0 && or_none(want.get(&(x, y)).copied()) != v {
                wrong.push(format!(
                    "{case} ({x}, {y}): {v}, Qt {:?}",
                    want.get(&(x, y))
                ));
            }
        }
    }
    for (&(x, y), &v) in want {
        if cover(got, x, y) != v {
            wrong.push(format!("{case} ({x}, {y}): {}, Qt {v}", cover(got, x, y)));
        }
    }
}

/// The call a table names: `drawRect`, `fillRect` (with a brush), `fillRectBrush` or
/// `fillRectColor`.
fn call_of(text: &str) -> Result<QtRectCall, String> {
    match text {
        "drawRect" => Ok(QtRectCall::DrawRect),
        "fillRect" | "fillRectBrush" | "fillRectColor" => Ok(QtRectCall::FillRect),
        _ => Err(format!("no call: {text}")),
    }
}

/// The listed coverages `x,y:c` separated by spaces.
fn listed(text: &str) -> Result<BTreeMap<(i64, i64), u8>, Box<dyn std::error::Error>> {
    let mut want = BTreeMap::new();
    for p in text.split(' ').filter(|p| !p.is_empty()) {
        let (at, v) = p.split_once(':').ok_or("no coverage")?;
        want.insert(pixel(at)?, v.parse()?);
    }
    Ok(want)
}

/// Section RR: Qt's drawings of 400 antialiased rectangles black on white (`drawRect`, `fillRect`
/// with a brush and with a colour) at scales 0.5 to 3, sizes 0.05 to 12, fractional offsets:
/// every non-zero pixel is the rectangle route's coverage.
#[test]
fn the_rectangle_route_is_qt_s() -> TestResult {
    let mut want: BTreeMap<&str, BTreeMap<(i64, i64), u8>> = BTreeMap::new();
    for f in rows("RRp") {
        let [case, y, first, values] = f[..] else {
            return Err(format!("not an RRp row: {f:?}").into());
        };
        let case = case.trim_start_matches("RRp ");
        let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
        for (i, v) in values.split(' ').enumerate() {
            let v: u8 = v.parse()?;
            if v != 0 {
                want.entry(case)
                    .or_default()
                    .insert((first + i as i64, y), v);
            }
        }
    }
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    let clip = DevicePixels::new(0, 0, 255, 255);
    let none = BTreeMap::new();
    for f in rows("RR") {
        let [head, call, s, dx, dy, rect] = f[..] else {
            return Err(format!("not an RR row: {f:?}").into());
        };
        let case = head.trim_start_matches("RR ");
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a rectangle")?;
        let offset = [dx.parse()?, dy.parse()?];
        let got = qt_fill_rect(rect, call_of(call)?, s.parse()?, offset, true, clip)
            .ok_or(format!("None: RR {case}"))?;
        let want = want.get(case).unwrap_or(&none);
        same_pixels(case, &got, want, &mut wrong);
        pixels += want.len();
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(
        (cases, pixels),
        (400, 38_315),
        "18,121 + 10,574 + 9,620 non-zero pixels"
    );
    Ok(())
}

/// Section RC: Qt's drawings of 120 rectangles in translucent 16-bit colours at painter
/// opacities 0.37 to 1 over an opaque ground: every pixel is the route's coverage laid in the
/// colour Qt prepares from its 16 bits.
#[test]
fn translucent_rectangles_are_qt_s() -> TestResult {
    let ground = [90, 160, 220];
    let mut want: BTreeMap<&str, BTreeMap<(i64, i64), [u8; 3]>> = BTreeMap::new();
    for f in rows("RCp") {
        let [case, y, first, values] = f[..] else {
            return Err(format!("not an RCp row: {f:?}").into());
        };
        let case = case.trim_start_matches("RCp ");
        let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
        for (i, v) in values.split(' ').enumerate() {
            want.entry(case)
                .or_default()
                .insert((first + i as i64, y), rgb(v)?);
        }
    }
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    let none = BTreeMap::new();
    for f in rows("RC") {
        let [head, call, s, rect, opacity, colour] = f[..] else {
            return Err(format!("not an RC row: {f:?}").into());
        };
        let case = head.trim_start_matches("RC ");
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a rectangle")?;
        let c: Vec<u16> = colour
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        let [r, g, b, a] = c[..] else {
            return Err(format!("no colour: {colour}").into());
        };
        let source = qt_raster_source8(color16([r, g, b, a]), opacity.parse()?).ok_or("source")?;
        let got = qt_fill_rect(rect, call_of(call)?, s.parse()?, [0.3, 0.6], true, DEVICE)
            .ok_or("None")?;
        let want = want.get(case).unwrap_or(&none);
        let p = got.pixels;
        for y in p.top..=p.bottom {
            for x in p.left..=p.right {
                let laid =
                    qt_raster_composite(ground, source, &[cover(&got, x, y)]).ok_or("composite")?;
                let qt = match want.get(&(x, y)) {
                    Some(&qt) => qt,
                    None => ground,
                };
                if laid != qt {
                    wrong.push(format!("RC {case} ({x}, {y}): {laid:?}, Qt {qt:?}"));
                }
            }
        }
        for (&(x, y), &qt) in want {
            if !p.contains(x, y) && qt != ground {
                wrong.push(format!("RC {case} ({x}, {y}): nothing laid"));
            }
        }
        pixels += want.len();
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!(
        (cases, pixels),
        (120, 4_967),
        "the listed pixels, every other the ground"
    );
    Ok(())
}

/// Section C-R: the rectangle route's edge cases as the description computes them.
#[test]
fn the_rectangle_route_s_edge_cases() -> TestResult {
    let mut cases = 0;
    for f in rows("C-R") {
        let [_, what, rect, transform, clip, pixels] = f[..] else {
            return Err(format!("not a C-R row: {f:?}").into());
        };
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a rectangle")?;
        let [s, dx, dy] = numbers(transform)[..] else {
            return Err(format!("no transform: {transform}").into());
        };
        let c: Vec<i64> = numbers(clip).into_iter().map(|v| v as i64).collect();
        let [l, t, r, b] = c[..] else {
            return Err(format!("no clip: {clip}").into());
        };
        let clip = DevicePixels::new(l, t, r, b);
        let got =
            qt_fill_rect(rect, QtRectCall::DrawRect, s, [dx, dy], true, clip).ok_or("None")?;
        let mut wrong = Vec::new();
        same_pixels(what, &got, &listed(pixels)?, &mut wrong);
        assert!(wrong.is_empty(), "{wrong:#?}");
        cases += 1;
    }
    assert_eq!(cases, 8);
    let clip = DevicePixels::new(0, 0, 9, 9);
    let past = qt_fill_rect(
        [-5.0, -5.0, 100.0, 100.0],
        QtRectCall::DrawRect,
        1.0,
        [0.0; 2],
        true,
        clip,
    )
    .ok_or("None")?;
    assert_eq!(past.pixels, clip, "held inside the clip, no column past it");
    Ok(())
}

/// Section C-W: wide lines as the description computes them, square and flat ends, a line of no
/// length a square; a slanted one is not described.
#[test]
fn wide_lines_as_computed() -> TestResult {
    let mut cases = 0;
    let clip = DevicePixels::new(0, 0, 9, 9);
    for f in rows("C-W") {
        let [_, what, ends, width, pixels] = f[..] else {
            return Err(format!("not a C-W row: {f:?}").into());
        };
        let [x1, y1, x2, y2] = numbers(ends)[..] else {
            return Err(format!("no ends: {ends}").into());
        };
        let cap = if what.contains("FlatCap") {
            QtPenCap::Flat
        } else {
            QtPenCap::Square
        };
        let width: f64 = width.trim_start_matches("width ").parse()?;
        let got =
            qt_wide_line([x1, y1], [x2, y2], 1.0, [0.0; 2], width, cap, clip).ok_or("None")?;
        let mut wrong = Vec::new();
        same_pixels(what, &got, &listed(pixels)?, &mut wrong);
        assert!(wrong.is_empty(), "{wrong:#?}");
        cases += 1;
    }
    assert_eq!(cases, 4);
    let slanted = |cap| qt_wide_line([1.0, 1.0], [5.0, 4.0], 1.0, [0.0; 2], 2.0, cap, DEVICE);
    assert_eq!(slanted(QtPenCap::Square), None, "a slanted wide line");
    let point = qt_wide_line([3.3; 2], [3.3; 2], 1.0, [0.0; 2], 2.0, QtPenCap::Flat, clip);
    assert_eq!(
        point.map(|p| p.pixels.is_empty()),
        Some(true),
        "a flat point"
    );
    assert_eq!(
        qt_wide_line(
            [1.0; 2],
            [1.0, 5.0],
            1.0,
            [0.0; 2],
            1.0,
            QtPenCap::Square,
            clip
        ),
        None,
        "a pen of one device pixel is the thin drawer's"
    );
    Ok(())
}

/// Section C-T: thin lines with and without square ends, every pass in order, zeros included;
/// and a `drawLine` of no length one pass at its pixel, the pen's width applied.
#[test]
fn thin_lines_with_ends_as_computed() -> TestResult {
    let mut cases = 0;
    let passes = |pen: &QtThinPen| -> String {
        let all = pen.passes().iter();
        all.map(|p| format!("{},{}:{}", p.x, p.y, p.coverage))
            .collect::<Vec<_>>()
            .join(" ")
    };
    for f in rows("C-T") {
        let [_, ends, caps, flat] = f[..] else {
            return Err(format!("not a C-T row: {f:?}").into());
        };
        let [x1, y1, x2, y2] = numbers(ends)[..] else {
            return Err(format!("no ends: {ends}").into());
        };
        let pen = |cap| {
            qt_thin_pen_line([x1, y1], [x2, y2], 1.0, [0.0; 2], 1.0, cap, DEVICE, DEVICE)
                .ok_or("None")
        };
        assert_eq!(
            passes(&pen(QtPenCap::Square)?),
            caps.trim_start_matches("caps ")
        );
        assert_eq!(
            passes(&pen(QtPenCap::Flat)?),
            flat.trim_start_matches("no caps ")
        );
        cases += 1;
    }
    assert_eq!(cases, 5);
    let point = |width: f64| {
        qt_thin_pen_line(
            [3.7, 2.2],
            [3.7, 2.2],
            0.5,
            [0.25, 0.0],
            width,
            QtPenCap::Square,
            DEVICE,
            DEVICE,
        )
        .ok_or("None")
    };
    assert_eq!(passes(&point(1.0)?), "2,1:127");
    assert_eq!(passes(&point(0.0)?), "2,1:255");
    Ok(())
}

/// Section C-K: Breeze's hover colour prepared from its 16-bit channels, not from its 8-bit
/// print.
#[test]
fn the_16_bit_colour_as_computed() -> TestResult {
    let mut cases = 0;
    for f in rows("C-K") {
        let [_, colour, c8, over] = f[..] else {
            return Err(format!("not a C-K row: {f:?}").into());
        };
        let color = match colour.split_once('/') {
            Some((_, hex)) => {
                let channel = |i: usize| u16::from_str_radix(hex.get(i..i + 4).unwrap_or(""), 16);
                color16([channel(4)?, channel(8)?, channel(12)?, channel(0)?])
            }
            None => {
                let hex = colour.trim_start_matches('#');
                let channel = |i: usize| {
                    u8::from_str_radix(hex.get(i..i + 2).unwrap_or(""), 16)
                        .map(|v| f32::from(v) / 255.0)
                };
                Color {
                    r: channel(2)?,
                    g: channel(4)?,
                    b: channel(6)?,
                    a: channel(0)?,
                }
            }
        };
        let source = qt_raster_source8(color, 1.0).ok_or("source")?;
        let want: Vec<u8> = numbers(c8.trim_start_matches("c8"))
            .into_iter()
            .map(|v| v as u8)
            .collect();
        assert_eq!(source.to_vec(), want, "{colour}");
        let over: Vec<u8> = numbers(over).into_iter().map(|v| v as u8).collect();
        let laid = qt_raster_composite([255; 3], source, &[255]).ok_or("composite")?;
        assert_eq!(laid.to_vec(), over, "{colour}");
        cases += 1;
    }
    assert_eq!(cases, 2);
    Ok(())
}

/// A clip path that is a rectangle (the second part's 4.1) is whole pixels: its corners mapped
/// and rounded half away from zero, the far ones left out, cut to the device; any other path is
/// no such rectangle. A coverage under a clip of 255 is itself.
#[test]
fn a_rectangular_clip_path_is_whole_pixels() -> TestResult {
    let device = DevicePixels::new(0, 0, 99, 99);
    let square = |points: &[[f64; 2]]| {
        let mut path = QtPath::new();
        for (i, &p) in points.iter().enumerate() {
            if i == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
            }
        }
        path
    };
    let corners = [[0.6, 0.6], [69.0, 0.6], [69.0, 35.4], [0.6, 35.4]];
    let closed = [corners.as_slice(), &[[0.6, 0.6]]].concat();
    let want = Some(DevicePixels::new(1, 1, 68, 34));
    assert_eq!(qt_clip_rect(&square(&corners), 1.0, [0.0; 2], device), want);
    assert_eq!(qt_clip_rect(&square(&closed), 1.0, [0.0; 2], device), want);
    let halves = [[0.5, 0.5], [57.5, 0.5], [57.5, 29.5], [0.5, 29.5]];
    let got = qt_clip_rect(&square(&halves), 2.0, [-0.5, 0.25], device);
    assert_eq!(
        got,
        Some(DevicePixels::new(1, 1, 99, 58)),
        "half away from zero, cut"
    );
    let anticlockwise = [[0.6, 0.6], [0.6, 35.4], [69.0, 35.4], [69.0, 0.6]];
    assert_eq!(
        qt_clip_rect(&square(&anticlockwise), 1.0, [0.0; 2], device),
        None
    );
    let thin = [[0.6, 0.6], [0.9, 0.6], [0.9, 35.4], [0.6, 35.4]];
    let empty = qt_clip_rect(&square(&thin), 1.0, [0.0; 2], device).ok_or("None")?;
    assert!(empty.is_empty(), "the rounded corners share a column");
    let rounded = QtPath::rounded_rect([0.5, 0.5, 20.0, 10.0], [2.0; 2]).ok_or("no path")?;
    assert_eq!(qt_clip_rect(&rounded, 1.0, [0.0; 2], device), None);
    let tie = 0.499_999_999_999_999_94;
    let near_half = [[tie, tie], [20.0, tie], [20.0, 10.0], [tie, 10.0]];
    assert_eq!(
        qt_clip_rect(&square(&near_half), 1.0, [0.0; 2], device),
        Some(DevicePixels::new(1, 1, 19, 9)),
        "Qt's rounding: the sum rounded first, so just below a half is 1"
    );
    let past = [[0.0, 0.0], [3e9, 0.0], [3e9, 10.0], [0.0, 10.0]];
    assert_eq!(
        qt_clip_rect(&square(&past), 1.0, [0.0; 2], device),
        None,
        "a corner past Qt's int"
    );
    for c in 0..=255 {
        assert_eq!(qt_clip_coverage(c, 255), c);
        assert_eq!(qt_clip_coverage(c, 0), 0);
    }
    assert_eq!(qt_clip_coverage(128, 128), 64);
    Ok(())
}

/// What one layer of a drawing lays.
enum Laid {
    /// One pass per pixel.
    Cover(QtPathCoverage),
    /// The thin drawer's passes.
    Thin(QtThinPen),
}

impl Laid {
    /// The passes at a pixel, passes of 0 left out.
    fn passes(&self, x: i64, y: i64) -> Vec<u8> {
        match self {
            Self::Cover(c) => c.at(x, y).filter(|&v| v > 0).into_iter().collect(),
            Self::Thin(t) => t.at(x, y).to_vec(),
        }
    }
}

/// Section CP: Qt's drawings of 240 fills, rectangles, thin and wide pens under an antialiased
/// clip path (a rounded rectangle, both rules, scales 0.5 to 3): at every pixel on the clip's
/// partial edge the clip's coverage is the path's fill, the drawing's passes are the routes'
/// (cut to the clip's box), and the colour is each pass under the clip
/// ([`qt_clip_coverage`]).
#[test]
fn drawings_under_a_clip_path_are_qt_s() -> TestResult {
    let mut cases: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for f in rows("CP") {
        let head = f.first().ok_or("no case")?.trim_start_matches("CP ");
        cases.insert(head, f);
    }
    let source = qt_raster_source8(color16([5140, 30840, 51400, 65535]), 1.0).ok_or("source")?;
    let (mut done, mut pixels, mut wrong) = (BTreeMap::new(), 0, Vec::new());
    let mut undescribed = std::collections::BTreeSet::new();
    for f in rows("CPp") {
        let [case, at, k, passes, colour] = f[..] else {
            return Err(format!("not a CPp row: {f:?}").into());
        };
        let case = case.trim_start_matches("CPp ");
        if undescribed.contains(case) {
            continue;
        }
        if !done.contains_key(case) {
            let c = cases.get(case).ok_or(format!("no case {case}"))?;
            let [_, kind, s, dx, dy, rule, clip, shape] = c[..] else {
                return Err(format!("not a CP row: {c:?}").into());
            };
            let (s, offset): (f64, [f64; 2]) = (s.parse()?, [dx.parse()?, dy.parse()?]);
            let rule = match rule {
                "winding" => QtFillRule::Winding,
                _ => QtFillRule::OddEven,
            };
            let clip = qt_fill_path(&path_of(clip)?, rule, s, offset, DEVICE).ok_or("no clip")?;
            let bounds = clip.covered();
            let drawn = match kind {
                "fill" => Laid::Cover(
                    qt_fill_path(&path_of(shape)?, QtFillRule::Winding, s, offset, bounds)
                        .ok_or("no fill")?,
                ),
                "rect" => {
                    let rect = <[f64; 4]>::try_from(numbers(shape)).map_err(|_| "a rectangle")?;
                    let call = QtRectCall::DrawRect;
                    Laid::Cover(qt_fill_rect(rect, call, s, offset, true, bounds).ok_or("no rect")?)
                }
                "thin" | "wide" => {
                    let path = path_of(shape)?;
                    let width = if kind == "thin" { 1.0 } else { 2.0 };
                    let join = QtPenJoin::Bevel;
                    let pen = qt_pen_path(&path, s, offset, width, join, DEVICE, bounds);
                    match pen {
                        Some(QtPenLaid::Thin(pen)) => Laid::Thin(pen),
                        Some(QtPenLaid::Wide(pen)) => Laid::Cover(pen),
                        None => {
                            undescribed.insert(case);
                            continue;
                        }
                    }
                }
                other => return Err(format!("a kind {other}").into()),
            };
            done.insert(case, (clip, drawn));
        }
        let (clip, drawn) = done.get(case).ok_or("no drawing")?;
        let (x, y) = pixel(at)?;
        let k: u8 = k.parse()?;
        let want: Vec<u8> = passes
            .split(' ')
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        let got = drawn.passes(x, y);
        let under: Vec<u8> = got.iter().map(|&c| qt_clip_coverage(c, k)).collect();
        let laid = qt_raster_composite([255; 3], source, &under).ok_or("composite")?;
        if cover(clip, x, y) != k || got != want || laid != rgb(colour)? {
            wrong.push(format!(
                "CP {case} ({x}, {y}): clip {}, passes {got:?}, {laid:?}; Qt {k}, {want:?}, {colour}",
                cover(clip, x, y)
            ));
        }
        pixels += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
    // Case 170's wide pen runs round corners 0.03 in radius, cubics whose control box is under a
    // tenth of the half width: the first part's 6.5 leaves that offsetting undescribed, and the
    // pen is `None` (its 33 listed pixels are not checked).
    let undescribed: Vec<&str> = undescribed.into_iter().collect();
    assert_eq!(undescribed, ["170"]);
    assert_eq!((cases.len(), done.len(), pixels), (240, 236, 5_460));
    Ok(())
}

/// Section MJ: Qt's drawings of 300 wide pens with the mitre join (limit 2), chevrons, open
/// polylines and closed polygons, pens of 1.001 to 3 at scales 1 to 3: every non-zero pixel
/// within 2 device pixels of a vertex, and no other non-zero pixel in the 3 by 3 pixels round
/// each vertex.
#[test]
fn mitre_joins_are_qt_s() -> TestResult {
    let mut want: BTreeMap<&str, BTreeMap<(i64, i64), u8>> = BTreeMap::new();
    for f in rows("MJp") {
        let [case, at, v] = f[..] else {
            return Err(format!("not an MJp row: {f:?}").into());
        };
        let case = case.trim_start_matches("MJp ");
        want.entry(case).or_default().insert(pixel(at)?, v.parse()?);
    }
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    let none = BTreeMap::new();
    for f in rows("MJ") {
        let [head, kind, s, width, dx, dy, points] = f[..] else {
            return Err(format!("not an MJ row: {f:?}").into());
        };
        let case = head.trim_start_matches("MJ ");
        let (s, dx, dy): (f64, f64, f64) = (s.parse()?, dx.parse()?, dy.parse()?);
        let corners: Vec<[f64; 2]> = numbers(points).as_chunks::<2>().0.to_vec();
        let mut path = QtPath::new();
        for (i, &p) in corners.iter().enumerate() {
            if i == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
            }
        }
        if kind == "polygon" {
            path.line_to(*corners.first().ok_or("no point")?);
        }
        let join = QtPenJoin::Miter(2.0);
        let got = qt_wide_pen_path(&path, s, [dx, dy], width.parse()?, join, DEVICE)
            .ok_or(format!("None: MJ {case}"))?;
        let want = want.get(case).unwrap_or(&none);
        for (&(x, y), &v) in want {
            if cover(&got, x, y) != v {
                wrong.push(format!(
                    "MJ {case} ({x}, {y}): {}, Qt {v}",
                    cover(&got, x, y)
                ));
            }
        }
        for p in &corners {
            let cx = s.mul_add(p[0], dx).floor() as i64;
            let cy = s.mul_add(p[1], dy).floor() as i64;
            for y in cy - 1..=cy + 1 {
                for x in cx - 1..=cx + 1 {
                    if cover(&got, x, y) != 0 && !want.contains_key(&(x, y)) {
                        wrong.push(format!("MJ {case} ({x}, {y}): {}, Qt 0", cover(&got, x, y)));
                    }
                }
            }
        }
        pixels += want.len();
        cases += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
    assert_eq!((cases, pixels), (300, 15_265));
    Ok(())
}

/// Qt's drawings of wide lines and aliased rectangles, drawn for this crate
/// (`qt_lines_rects.txt`).
const WIDE_LINES: &str = include_str!("../../tests/vectors/qt_lines_rects.txt");

/// The drawings of `WIDE_LINES` tagged `tag` (`tag` rows and `{tag}p` rows): each case's fields
/// after its number, and its non-zero coverages.
type Drawings = Vec<(String, Vec<&'static str>, BTreeMap<(i64, i64), u8>)>;

fn wide_line_drawings(tag: &str) -> Result<Drawings, Box<dyn std::error::Error>> {
    let (head, pixels) = (format!("{tag} "), format!("{tag}p "));
    let mut want: BTreeMap<String, BTreeMap<(i64, i64), u8>> = BTreeMap::new();
    for line in WIDE_LINES.lines().filter(|l| l.starts_with(&pixels)) {
        let f: Vec<&str> = line.split(" | ").collect();
        let [case, y, first, values] = f[..] else {
            return Err(format!("not a pixel row: {line}").into());
        };
        let case = case.trim_start_matches(&pixels).to_owned();
        let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
        for (i, v) in values.split(' ').enumerate() {
            let v: u8 = v.parse()?;
            if v != 0 {
                want.entry(case.clone())
                    .or_default()
                    .insert((first + i as i64, y), v);
            }
        }
    }
    let mut out = Vec::new();
    for line in WIDE_LINES.lines().filter(|l| l.starts_with(&head)) {
        let mut f: Vec<&str> = line.split(" | ").collect();
        let case = f
            .first()
            .ok_or("no case")?
            .trim_start_matches(&head)
            .to_owned();
        f.remove(0);
        let pixels = want.remove(&case).unwrap_or_default();
        out.push((case, f, pixels));
    }
    Ok(out)
}

/// A wide pen on a path whose every subpath is one flat or upright line (a trailing move left
/// out) is Qt's `drawLine` of each line, not the outline's fill: Qt's drawings of 60 such paths
/// by `drawPath`, through [`qt_wide_pen_path`] and [`qt_pen_path`]. A slanted line and two lines
/// on one pixel are `None`; a line of no length the path holds is the pen's square; a longer
/// subpath beside a line keeps the outline.
#[test]
fn a_wide_pen_on_single_lines_is_qt_s_draw_line() -> TestResult {
    let clip = DevicePixels::new(0, 0, 31, 31);
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    for (case, f, want) in wide_line_drawings("W")? {
        let [s, offset, width, elements] = f[..] else {
            return Err(format!("not a W row: {f:?}").into());
        };
        let [dx, dy] = numbers(offset)[..] else {
            return Err(format!("no offset: {offset}").into());
        };
        let (s, width): (f64, f64) = (s.parse()?, width.parse()?);
        let path = path_of(elements)?;
        let got = qt_wide_pen_path(&path, s, [dx, dy], width, QtPenJoin::Bevel, clip)
            .ok_or(format!("None: W {case}"))?;
        same_pixels(&case, &got, &want, &mut wrong);
        let laid = qt_pen_path(&path, s, [dx, dy], width, QtPenJoin::Bevel, clip, clip);
        assert_eq!(laid, Some(QtPenLaid::Wide(got)), "W {case}");
        pixels += want.len();
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!((cases, pixels), (60, 3_396));
    let wide = |text: &str| -> Result<Option<QtPathCoverage>, Box<dyn std::error::Error>> {
        let path = path_of(text)?;
        Ok(qt_wide_pen_path(
            &path,
            1.25,
            [0.0; 2],
            2.0,
            QtPenJoin::Bevel,
            clip,
        ))
    };
    assert_eq!(wide("M(2,2) L(9,7)")?, None, "a slanted line");
    assert_eq!(
        wide("M(2,5) L(20,5) M(10,1) L(10,20)")?,
        None,
        "two lines on one pixel"
    );
    assert_eq!(
        wide("M(2,5) L(2,5)")?,
        Some(QtPathCoverage::empty()),
        "lineTo drops a line of no length, a lone move draws nothing"
    );
    let mut polygon = QtPath::new();
    polygon.move_to([2.0, 5.0]);
    polygon.push_line([2.0, 5.0]);
    assert_eq!(
        qt_wide_pen_path(&polygon, 1.25, [0.0; 2], 2.0, QtPenJoin::Bevel, clip),
        qt_wide_line(
            [2.0, 5.0],
            [2.0, 5.0],
            1.25,
            [0.0; 2],
            2.0,
            QtPenCap::Square,
            clip
        ),
        "addPolygon's line of no length is the pen's square"
    );
    let mixed = path_of("M(2,5) L(20,5) M(2,10) L(20,10) L(20,20)")?;
    let outline = outline(mixed.elements(), 2.0, QtPenJoin::Bevel).ok_or("no outline")?;
    let filled = fill(&outline, QtFillRule::Winding, 1.25, [0.0; 2], clip);
    assert_eq!(
        wide("M(2,5) L(20,5) M(2,10) L(20,10) L(20,20)")?,
        filled,
        "a longer subpath keeps the outline"
    );
    Ok(())
}

/// Qt's drawings of 40 wide `drawLine`s, flat and upright, square and flat ends, some of no
/// length, some past the image or under a clip rectangle, pens of 1.001 to 4.5 at scales 1 to 3:
/// every non-zero pixel is [`qt_wide_line`]'s (the second part's 1.6).
#[test]
fn wide_lines_are_qt_s() -> TestResult {
    let device = DevicePixels::new(0, 0, 31, 31);
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    for (case, f, want) in wide_line_drawings("L")? {
        let [s, offset, width, cap, ends, clip] = f[..] else {
            return Err(format!("not an L row: {f:?}").into());
        };
        let cap = match cap {
            "square" => QtPenCap::Square,
            "flat" => QtPenCap::Flat,
            _ => return Err(format!("no cap: {cap}").into()),
        };
        let [dx, dy] = numbers(offset)[..] else {
            return Err(format!("no offset: {offset}").into());
        };
        let [x1, y1, x2, y2] = numbers(ends)[..] else {
            return Err(format!("no ends: {ends}").into());
        };
        let clip = match &numbers(clip)[..] {
            [] => device,
            &[l, t, r, b] => DevicePixels::new(l as i64, t as i64, r as i64, b as i64),
            _ => return Err(format!("no clip: {clip}").into()),
        };
        let (s, width): (f64, f64) = (s.parse()?, width.parse()?);
        let got = qt_wide_line([x1, y1], [x2, y2], s, [dx, dy], width, cap, clip)
            .ok_or(format!("None: L {case}"))?;
        same_pixels(&case, &got, &want, &mut wrong);
        pixels += want.len();
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!((cases, pixels), (40, 1_497));
    Ok(())
}

/// Aliased rectangles (the third part's section 5), on this crate's own Qt drawings: `fillRect`
/// of a `QRectF` with a brush or a colour and of a `QRect` round their edges half away from zero,
/// the far ones left out; `drawRect` of a `QRectF` is the rectangle route's aliased branch. Most
/// edges lie on a pixel's middle, where the two differ (case 0: `fillRect(QRectF(1, 0, 5, 3))`
/// at scale 1.5 leaves column 1 unpainted).
#[test]
fn aliased_rectangles_are_qt_s() -> TestResult {
    let device = DevicePixels::new(0, 0, 31, 31);
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    for (case, f, want) in wide_line_drawings("F")? {
        let [call, s, offset, rect, clip] = f[..] else {
            return Err(format!("not an F row: {f:?}").into());
        };
        let call = match call {
            "drawRect" => QtRectCall::DrawRect,
            "fillRect brush" | "fillRect colour" | "fillRect int" => QtRectCall::FillRect,
            _ => return Err(format!("no call: {call}").into()),
        };
        let [dx, dy] = numbers(offset)[..] else {
            return Err(format!("no offset: {offset}").into());
        };
        let rect = <[f64; 4]>::try_from(numbers(rect)).map_err(|_| "a rectangle")?;
        let clip = match &numbers(clip)[..] {
            [] => device,
            &[l, t, r, b] => DevicePixels::new(l as i64, t as i64, r as i64, b as i64),
            _ => return Err(format!("no clip: {clip}").into()),
        };
        let got = qt_fill_rect(rect, call, s.parse()?, [dx, dy], false, clip)
            .ok_or(format!("None: F {case}"))?;
        same_pixels(&case, &got, &want, &mut wrong);
        pixels += want.len();
        cases += 1;
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), wrong);
    assert_eq!((cases, pixels), (48, 2_527));
    let rect = [1.0, 0.0, 5.0, 3.0];
    let integer = |rect, s, antialiased| {
        qt_fill_rect(
            rect,
            QtRectCall::DrawIntegerRect,
            s,
            [0.0; 2],
            antialiased,
            device,
        )
    };
    assert_eq!(
        integer(rect, 1.5, true),
        qt_fill_rect(rect, QtRectCall::FillRect, 1.5, [0.0; 2], true, device),
        "antialiased, every call is the same"
    );
    assert_eq!(
        integer([1.5, 0.0, 5.0, 3.0], 1.5, false),
        None,
        "not a QRect"
    );
    assert_eq!(
        integer([6.0, 0.0, -5.0, 3.0], 1.0, false),
        None,
        "a negative size at scale 1"
    );
    let far = qt_fill_rect(
        [0.0, 0.0, 3e9, 4.0],
        QtRectCall::FillRect,
        1.0,
        [0.0; 2],
        false,
        device,
    );
    assert_eq!(far, None, "a corner past Qt's int");
    Ok(())
}

/// One recorded command of section G: its layers in order (the pass kind, the colour, what is
/// laid) and the rectangles its passes are kept in; `unclipped` where its `sysclip=` is empty, no
/// system clip (the third part's 2.1), which the listing did not take.
struct Command {
    layers: Vec<(&'static str, [u8; 4], Laid)>,
    clip: Vec<DevicePixels>,
    unclipped: bool,
}

/// The value after ` key=` in a command line, up to the next space.
fn field<'a>(line: &'a str, key: &str) -> Result<&'a str, String> {
    let at = format!(" {key}=");
    let (_, rest) = line.split_once(&at).ok_or(format!("no {key}: {line}"))?;
    rest.split(' ').next().ok_or(format!("no {key}: {line}"))
}

/// A recorded colour `#aarrggbb/<a16 r16 g16 b16>` as Qt's source at opacity 1.
fn source_of(text: &str) -> Result<[u8; 4], Box<dyn std::error::Error>> {
    let (_, hex) = text
        .split_once('/')
        .ok_or(format!("no 16-bit colour: {text}"))?;
    let channel = |i: usize| u16::from_str_radix(hex.get(i..i + 4).unwrap_or(""), 16);
    let color = color16([channel(4)?, channel(8)?, channel(12)?, channel(0)?]);
    Ok(qt_raster_source8(color, 1.0).ok_or("source")?)
}

/// The box two boxes share.
fn meet(a: DevicePixels, b: DevicePixels) -> DevicePixels {
    DevicePixels::new(
        a.left.max(b.left),
        a.top.max(b.top),
        a.right.min(b.right),
        a.bottom.min(b.bottom),
    )
}

/// The box holding both boxes.
fn join(a: DevicePixels, b: DevicePixels) -> DevicePixels {
    DevicePixels::new(
        a.left.min(b.left),
        a.top.min(b.top),
        a.right.max(b.right),
        a.bottom.max(b.bottom),
    )
}

/// The system clip's rectangles of a command, device `x,y,w,h;…`.
fn system_clip(line: &str) -> Result<Vec<DevicePixels>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    for rect in field(line, "sysclip")?.split(';').filter(|r| !r.is_empty()) {
        let n: Vec<i64> = rect.split(',').map(str::parse).collect::<Result<_, _>>()?;
        let [x, y, w, h] = n[..] else {
            return Err(format!("no rectangle: {rect}").into());
        };
        out.push(DevicePixels::new(x, y, x + w - 1, y + h - 1));
    }
    Ok(out)
}

/// The rectangles a command's passes are kept in: the system clip's met with a painter clip
/// path, which is a rectangle in every recording. A system clip of no rectangle holds no pixel
/// (k167's three separator commands at 0.6, of which no pass is listed).
fn command_clip(
    line: &str,
    device: DevicePixels,
) -> Result<Vec<DevicePixels>, Box<dyn std::error::Error>> {
    // An empty `sysclip=` is no system clip: the whole device (the third part's 2.1).
    let mut clip = system_clip(line)?;
    if clip.is_empty() {
        clip.push(device);
    }
    if let Some((_, rest)) = line.split_once(" clippath=") {
        let points: Vec<&str> = rest
            .split(' ')
            .take_while(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '-'))
            .collect();
        let mut path = QtPath::new();
        for (i, &p) in numbers(&points.join(" "))
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
        {
            if i == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
            }
        }
        let rect =
            qt_clip_rect(&path, 1.0, [0.0; 2], device).ok_or("a clip path not a rectangle")?;
        clip = clip.into_iter().map(|c| meet(c, rect)).collect();
    }
    Ok(clip
        .into_iter()
        .map(|c| meet(c, device))
        .filter(|c| !c.is_empty())
        .collect())
}

/// The layers of one recorded command on a data set's `device`.
fn command(line: &str, device: DevicePixels) -> Result<Command, Box<dyn std::error::Error>> {
    let kind = line.split(' ').nth(1).ok_or("no kind")?;
    let (s, dx, dy): (f64, f64, f64) = (
        field(line, "s")?.parse()?,
        field(line, "dx")?.parse()?,
        field(line, "dy")?.parse()?,
    );
    let offset = [dx, dy];
    let antialiased = field(line, "aa")? == "True";
    let clip = command_clip(line, device)?;
    let bounds = match clip.iter().copied().reduce(join) {
        Some(b) => b,
        None => NOWHERE,
    };
    let brush = field(line, "brush")?;
    let pen = field(line, "pen")?;
    let width: f64 = match line.split_once(&format!("pen={pen} w ")) {
        Some((_, rest)) => rest.split(' ').next().ok_or("no width")?.parse()?,
        None => f64::NAN,
    };
    let mut layers: Vec<(&'static str, [u8; 4], Laid)> = Vec::new();
    match kind {
        "rects" => {
            let (_, rects) = line.split_once(" rects (").ok_or("no rectangles")?;
            let source = source_of(brush)?;
            for &rect in numbers(rects).as_chunks::<4>().0 {
                let call = QtRectCall::DrawRect;
                let laid =
                    qt_fill_rect(rect, call, s, offset, antialiased, bounds).ok_or("no rect")?;
                let label = if antialiased { "rect-aa" } else { "rect" };
                layers.push((label, source, Laid::Cover(laid)));
            }
        }
        "lines" => {
            let (_, lines) = line.split_once(" lines (").ok_or("no lines")?;
            let source = source_of(pen)?;
            let cap = QtPenCap::Square;
            for &[x1, y1, x2, y2] in numbers(lines).as_chunks::<4>().0 {
                let (from, to) = ([x1, y1], [x2, y2]);
                if width * s > 1.0 {
                    let laid = qt_wide_line(from, to, s, offset, width, cap, bounds)
                        .ok_or("no wide line")?;
                    layers.push(("line-wide", source, Laid::Cover(laid)));
                } else {
                    let laid = qt_thin_pen_line(from, to, s, offset, width, cap, device, bounds)
                        .ok_or("no thin line")?;
                    layers.push(("line-thin", source, Laid::Thin(laid)));
                }
            }
        }
        "path" => {
            let (head, elements) = line.split_once(" drawn-order ").ok_or("no elements")?;
            let rule = match head.rsplit(' ').next() {
                Some("winding") => QtFillRule::Winding,
                Some("oddeven") => QtFillRule::OddEven,
                other => return Err(format!("a rule {other:?}").into()),
            };
            let path = path_of(elements)?;
            if brush != "none" {
                let laid = qt_fill_path(&path, rule, s, offset, bounds).ok_or("no fill")?;
                layers.push(("fill", source_of(brush)?, Laid::Cover(laid)));
            }
            if pen != "none" {
                let source = source_of(pen)?;
                if width * s > 1.0 {
                    let laid = qt_wide_pen_path(&path, s, offset, width, QtPenJoin::Bevel, bounds)
                        .ok_or("no wide pen")?;
                    layers.push(("wide", source, Laid::Cover(laid)));
                } else {
                    let cap = QtPenCap::Square;
                    let laid = qt_thin_pen_path(&path, s, offset, width, cap, device, bounds)
                        .ok_or("no thin pen")?;
                    layers.push(("thin", source, Laid::Thin(laid)));
                }
            }
        }
        "pixmap" => {}
        other => return Err(format!("a command {other}").into()),
    }
    let unclipped = system_clip(line)?.is_empty();
    Ok(Command {
        layers,
        clip,
        unclipped,
    })
}

/// Section G: G9's and G7's light grabs as re-recorded with full precision, every listed pixel
/// (two or more partial passes, or a partial pass of an antialiased rectangle or a capped thin
/// line): each command's passes there, from the routes and inside its clip (the system's
/// rectangles met with a painter clip path that is a rectangle, [`qt_clip_rect`]), and the
/// colour they lay in order over the first, opaque one, which is the grab's.
#[test]
fn g9_and_g7_composites_are_the_grabs() -> TestResult {
    let mut sets: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in VECTORS.lines() {
        if let Some(set) = line.strip_suffix(" commands") {
            current = Some(set.to_string());
            sets.insert(set.to_string(), Vec::new());
        } else if let (Some(set), Some(_)) = (&current, line.strip_prefix("  c")) {
            sets.get_mut(set).ok_or("no set")?.push(line.trim_start());
        } else {
            current = None;
        }
    }
    let mut built: BTreeMap<String, Vec<Command>> = BTreeMap::new();
    for (set, lines) in &sets {
        // The whole paint device (the third part's 2.3 (a)), read as the box of every system
        // clip of the set: on each of the 35 sets that box is the grab's size, the device.
        let mut device: Option<DevicePixels> = None;
        for line in lines {
            for c in system_clip(line)? {
                device = Some(device.map_or(c, |d| join(d, c)));
            }
        }
        let device = device.ok_or(format!("{set}: no system clip"))?;
        let commands = lines
            .iter()
            .map(|line| command(line, device))
            .collect::<Result<Vec<_>, _>>()?;
        built.insert(set.clone(), commands);
    }
    let (mut counts, mut wrong) = (BTreeMap::new(), Vec::new());
    for f in VECTORS
        .lines()
        .filter(|l| l.starts_with("G9 | ") || l.starts_with("G7 | "))
        .map(|l| l.split(" | ").collect::<Vec<_>>())
    {
        let [grab, tag, at, passes, desc, seen, verdict] = f[..] else {
            return Err(format!("not a G row: {f:?}").into());
        };
        let set = format!("{grab} {tag}");
        let commands = built.get(&set).ok_or(format!("no commands for {set}"))?;
        let (x, y) = pixel(at)?;
        let mut got = Vec::new();
        let mut laid = None;
        // The passes of commands without a system clip, which the listing leaves out: they are
        // listed as laid unless a later opaque pass of 255 covers them (the third part's 2.1:
        // the two readings then give the same pixel).
        let mut unlisted = Vec::new();
        for (i, c) in commands.iter().enumerate() {
            if !c.clip.iter().any(|r| r.contains(x, y)) {
                continue;
            }
            let covers = c
                .layers
                .iter()
                .any(|(_, source, layer)| source[3] == 255 && layer.passes(x, y).contains(&255));
            if covers {
                unlisted.clear();
            }
            if c.unclipped {
                for (label, source, layer) in c.layers.iter().filter(|(_, s, _)| s[3] != 0) {
                    for coverage in layer.passes(x, y) {
                        unlisted.push(format!("c{i}:{label}:{coverage}"));
                        laid = match laid {
                            None if coverage == 255 && source[3] == 255 => Some([255; 3]),
                            other => other,
                        }
                        .and_then(|ground| qt_raster_composite(ground, *source, &[coverage]));
                    }
                }
                continue;
            }
            // A colour whose alpha is 0 after the opacity is skipped (the third part's 2.2), as
            // k267's frame brush; one whose 8-bit source alpha is 0 changes no pixel either.
            let drawn = c.layers.iter().filter(|(_, source, _)| source[3] != 0);
            for (label, source, layer) in drawn {
                for coverage in layer.passes(x, y) {
                    got.push(format!("c{i}:{label}:{coverage}"));
                    laid = match laid {
                        None if coverage == 255 && source[3] == 255 => Some([255; 3]),
                        other => other,
                    }
                    .and_then(|ground| qt_raster_composite(ground, *source, &[coverage]));
                }
            }
        }
        got.extend(unlisted);
        let got = got.join(" ");
        let grabbed = rgb(seen.trim_start_matches("grab "))?;
        if got != passes || laid != Some(grabbed) || verdict != "exact" {
            wrong.push(format!(
                "{set} ({x}, {y}): {got} -> {laid:?}; listed {passes} | {desc} | {seen}"
            ));
        }
        *counts.entry(grab).or_insert(0) += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(30)]
    );
    assert_eq!(counts.get("G9").copied(), Some(11_651));
    assert_eq!(counts.get("G7").copied(), Some(341));
    Ok(())
}
