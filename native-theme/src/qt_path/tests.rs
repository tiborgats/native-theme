use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The description's vector table: Qt's own drawings (P22, R, Q, E, V) and the computed
/// intermediate values (C).
const VECTORS: &str = include_str!("../../tests/vectors/qt_path_fill.txt");

/// A clip holding every drawing of the table: its images start at the device origin.
const CLIP: DevicePixels = DevicePixels::new(0, 0, 4095, 4095);

/// The fields of a row, split at ` | `.
fn fields(line: &str) -> Vec<&str> {
    line.split(" | ").collect()
}

fn number(text: &str) -> Result<f64, Box<dyn std::error::Error>> {
    Ok(text.trim().parse()?)
}

/// `a,b` as a point.
fn point(text: &str) -> Result<Point, Box<dyn std::error::Error>> {
    let (x, y) = text.split_once(',').ok_or(format!("no point: {text}"))?;
    Ok([number(x)?, number(y)?])
}

/// The numbers of `a,b,c,d` or `a, b, c`.
fn numbers(text: &str) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    text.split(',').map(number).collect()
}

/// `[x, y, w, h]` from `x,y,w,h`.
fn rect(text: &str) -> Result<[f64; 4], Box<dyn std::error::Error>> {
    let n = numbers(text)?;
    let [x, y, w, h] = n[..] else {
        return Err(format!("no rectangle: {text}").into());
    };
    Ok([x, y, w, h])
}

/// A recorded path: `M(x,y)`, `L(x,y)`, and `C(x,y) c(x,y) c(x,y)` for a cubic's two control
/// points and its end.
fn recorded_path(text: &str) -> Result<QtPath, Box<dyn std::error::Error>> {
    let mut path = QtPath::new();
    let mut words = text.split_whitespace();
    let inner = |word: &str, tag: char| -> Result<Point, Box<dyn std::error::Error>> {
        let body = word
            .strip_prefix(tag)
            .and_then(|w| w.strip_prefix('('))
            .and_then(|w| w.strip_suffix(')'))
            .ok_or(format!("not {tag}(..): {word}"))?;
        point(body)
    };
    while let Some(word) = words.next() {
        match word.chars().next() {
            Some('M') => path.move_to(inner(word, 'M')?),
            Some('L') => path.line_to(inner(word, 'L')?),
            Some('C') => {
                let c1 = inner(word, 'C')?;
                let c2 = inner(words.next().ok_or("no second control")?, 'c')?;
                let end = inner(words.next().ok_or("no end")?, 'c')?;
                path.cubic_to(c1, c2, end);
            }
            _ => return Err(format!("unknown element: {word}").into()),
        }
    }
    Ok(path)
}

/// An element list as section C writes it: `M(x,y)`, `L(x,y)`, `C(x,y x,y x,y)`.
fn computed_elements(text: &str) -> Result<Vec<QtPathElement>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let open = rest.find('(').ok_or("no (")?;
        let close = rest.find(')').ok_or("no )")?;
        let tag = rest.get(..open).ok_or("no tag")?.trim();
        let body = rest.get(open + 1..close).ok_or("no body")?;
        let points: Vec<Point> = body.split(' ').map(point).collect::<Result<_, _>>()?;
        out.push(match (tag, &points[..]) {
            ("M", [p]) => QtPathElement::MoveTo(*p),
            ("L", [p]) => QtPathElement::LineTo(*p),
            ("C", [c1, c2, end]) => QtPathElement::CubicTo(*c1, *c2, *end),
            _ => return Err(format!("unknown element: {tag}({body})").into()),
        });
        rest = rest.get(close + 1..).ok_or("no rest")?.trim();
    }
    Ok(out)
}

/// `QPainterPath::toReversed` of a one-subpath path: its last point first, each element
/// walked backwards, a cubic's control points swapped.
fn reversed(path: &QtPath) -> Result<QtPath, Box<dyn std::error::Error>> {
    let elements = path.elements();
    let mut ends = Vec::new();
    for element in elements {
        ends.push(match *element {
            QtPathElement::MoveTo(p) | QtPathElement::LineTo(p) => p,
            QtPathElement::CubicTo(_, _, p) => p,
        });
    }
    let mut out = QtPath::new();
    out.move_to(*ends.last().ok_or("empty path")?);
    for (i, element) in elements.iter().enumerate().skip(1).rev() {
        let from = ends[i - 1];
        match *element {
            QtPathElement::LineTo(_) => out.line_to(from),
            QtPathElement::CubicTo(c1, c2, _) => out.cubic_to(c2, c1, from),
            QtPathElement::MoveTo(_) => return Err("a second subpath".into()),
        }
    }
    Ok(out)
}

/// Whether the coverage at the pixel is `want` (nothing laid where it is 0).
fn covers(coverage: &QtPathCoverage, x: i64, y: i64, want: u8) -> bool {
    match coverage.at(x, y) {
        Some(got) => got == want,
        None => want == 0,
    }
}

type Fallible<T> = Result<T, Box<dyn std::error::Error>>;

/// A pixel's column, row and coverage.
type Pixel = (i64, i64, u8);

/// What a case draws: its path, its pen's width (`None` for a brush) and its fill rule.
type Case = (QtPath, Option<f64>, QtFillRule);

/// What [`compare_grids`] compared.
struct Compared {
    cases: usize,
    pixels: usize,
    skipped: usize,
    wrong: Vec<String>,
}

/// A row `<tag> | y <row> | x <first>..<last> | <values>`: the pixels and their coverages.
fn grid_row(line: &str) -> Fallible<(String, Vec<Pixel>)> {
    let f = fields(line);
    let [tag, row, columns, values] = f[..] else {
        return Err(format!("not a grid row: {line}").into());
    };
    let y: i64 = row.strip_prefix("y ").ok_or("no y")?.parse()?;
    let (first, last) = columns
        .strip_prefix("x ")
        .and_then(|c| c.split_once(".."))
        .ok_or("no x range")?;
    let (first, last): (i64, i64) = (first.parse()?, last.parse()?);
    let values: Vec<u8> = values
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    if values.len() as i64 != last - first + 1 {
        return Err(format!("not as many values as columns: {line}").into());
    }
    let pixels = (first..=last).zip(values).map(|(x, v)| (x, y, v)).collect();
    Ok((tag.to_string(), pixels))
}

/// The coverage a case asks for: a fill by `rule` or a wide pen `width` wide.
fn draw(
    path: &QtPath,
    pen: Option<f64>,
    rule: QtFillRule,
    transform: &str,
) -> Result<Option<QtPathCoverage>, Box<dyn std::error::Error>> {
    let t = numbers(transform)?;
    let [s, dx, dy] = t[..] else {
        return Err(format!("no transform: {transform}").into());
    };
    Ok(match pen {
        Some(width) => qt_wide_pen_path(path, s, [dx, dy], width, CLIP),
        None => qt_fill_path(path, rule, s, [dx, dy], CLIP),
    })
}

/// Every pixel of the grid rows under each case of `section`, compared; the cases `case`
/// gives no drawing for counted apart.
fn compare_grids(
    section: char,
    case: impl Fn(&[&str]) -> Fallible<Option<Case>>,
) -> Fallible<Compared> {
    let mut wrong = Vec::new();
    let (mut cases, mut pixels, mut skipped) = (0, 0, 0);
    let mut current: Option<(String, QtPathCoverage)> = None;
    let case_prefix = format!("CASE {section}");
    for line in VECTORS.lines() {
        if let Some(rest) = line.strip_prefix(&case_prefix) {
            let f = fields(line);
            let tag = format!("{section}{}", rest.split(' ').next().ok_or("no tag")?);
            current = None;
            let Some((path, pen, rule)) = case(&f)? else {
                skipped += 1;
                continue;
            };
            let transform = f.last().ok_or("no transform")?;
            let transform = if section == 'R' {
                f.get(4).ok_or("no transform")?
            } else {
                transform
            };
            match draw(&path, pen, rule, transform)? {
                Some(coverage) => current = Some((tag, coverage)),
                None => wrong.push(format!("None: {line}")),
            }
            cases += 1;
        } else if line.starts_with(section) && line.contains(" | y ") {
            let (tag, row) = grid_row(line)?;
            let Some((case_tag, coverage)) = &current else {
                continue;
            };
            if *case_tag != tag {
                continue;
            }
            for (x, y, want) in row {
                pixels += 1;
                if !covers(coverage, x, y, want) {
                    wrong.push(format!(
                        "{tag} ({x}, {y}): {:?}, Qt {want}",
                        coverage.at(x, y)
                    ));
                }
            }
        }
    }
    Ok(Compared {
        cases,
        pixels,
        skipped,
        wrong,
    })
}

/// The rule a description names, odd-even where it names none.
fn rule_of(what: &str) -> QtFillRule {
    if what.contains("nonzero") {
        QtFillRule::Winding
    } else {
        QtFillRule::OddEven
    }
}

/// The pen's width of `pen width W`, `None` for a brush.
fn pen_of(what: &str) -> Result<Option<f64>, Box<dyn std::error::Error>> {
    match what.strip_prefix("pen width ") {
        Some(rest) => Ok(Some(number(
            rest.split([',', ' ']).next().ok_or("no width")?,
        )?)),
        None => Ok(None),
    }
}

/// Probe P22's corner boxes: every one of the 5,946 pixels of the 18 images has the brush and
/// pen coverages the table gives. `primary` is `drawRoundedRect((4, 4, 82, 30), 5, 5)`'s
/// fill; `primary_pen` and `button` are `drawRoundedRect((4.5005, 4.5005, 80.999, 28.999),
/// 4.5, 4.5)` filled, then stroked with Breeze's pen of 1.001.
#[test]
fn p22_corner_boxes_are_qts() -> TestResult {
    let primary = QtPath::rounded_rect([4.0, 4.0, 82.0, 30.0], [5.0, 5.0]).ok_or("primary")?;
    let button =
        QtPath::rounded_rect([4.5005, 4.5005, 80.999, 28.999], [4.5, 4.5]).ok_or("button")?;
    let mut drawn: BTreeMap<String, (QtPathCoverage, Option<QtPathCoverage>)> = BTreeMap::new();
    let mut wrong = Vec::new();
    let mut rows = 0;
    for line in VECTORS.lines().filter(|l| l.starts_with("P22 | ")) {
        let f = fields(line);
        let [_, shape, scale, at, brush, pen, _] = f[..] else {
            return Err(format!("not a P22 row: {line}").into());
        };
        let s = number(scale)?;
        let key = format!("{shape} {scale}");
        if !drawn.contains_key(&key) {
            let (path, penned) = match shape {
                "primary" => (&primary, false),
                "primary_pen" | "button" => (&button, true),
                _ => return Err(format!("unknown shape: {line}").into()),
            };
            let fill = qt_fill_path(path, QtFillRule::OddEven, s, [0.0; 2], CLIP)
                .ok_or(format!("no fill: {key}"))?;
            let stroke = if penned {
                Some(qt_wide_pen_path(path, s, [0.0; 2], 1.001, CLIP).ok_or("no pen")?)
            } else {
                None
            };
            drawn.insert(key.clone(), (fill, stroke));
        }
        let (fill, stroke) = drawn.get(&key).ok_or("not drawn")?;
        let [x, y] = point(at)?.map(|v| v as i64);
        let (brush, pen): (u8, u8) = (brush.parse()?, pen.parse()?);
        let pen_ok = match stroke {
            Some(stroke) => covers(stroke, x, y, pen),
            None => pen == 0,
        };
        if !covers(fill, x, y, brush) || !pen_ok {
            let got = stroke.as_ref().map(|s| s.at(x, y));
            wrong.push(format!("{line}: {:?} {got:?}", fill.at(x, y)));
        }
        rows += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!(rows, 5946, "P22's rows");
    Ok(())
}

/// Every path G1, G7 and G9 recorded, as Qt draws it alone: the fills and the wide pens,
/// every pixel of the four corner boxes. The thin pens (width × scale at most 1) are Qt's thin
/// line drawer's, not this module's.
#[test]
fn recorded_paths_are_qts() -> TestResult {
    let Compared {
        cases,
        pixels,
        skipped,
        wrong,
    } = compare_grids('R', |f| {
        let [_, _, what, rule, _, elements] = f[..] else {
            return Err(format!("not an R case: {f:?}").into());
        };
        if what.contains("thin pen") {
            return Ok(None);
        }
        let pen = pen_of(what)?;
        Ok(Some((recorded_path(elements)?, pen, rule_of(rule))))
    })?;
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!(
        (cases, skipped),
        (93, 63),
        "R's fills and wide pens, and its thin pens"
    );
    assert_eq!(pixels, 24_568, "the fills' and wide pens' listed pixels");
    Ok(())
}

/// The path of a `Q`, `E` or `V` case's description.
fn described_path(text: &str) -> Result<QtPath, Box<dyn std::error::Error>> {
    let words: Vec<&str> = text.split(' ').collect();
    let after = |name: &str| -> Result<&str, Box<dyn std::error::Error>> {
        let i = words
            .iter()
            .position(|w| *w == name)
            .ok_or(format!("no {name}"))?;
        Ok(words.get(i + 1).ok_or(format!("nothing after {name}"))?)
    };
    if let Some(rest) = text.strip_prefix("two subpaths: ") {
        let mut path = QtPath::new();
        for (i, part) in rest.split(" then ").enumerate() {
            let args = part
                .split_once("addRoundedRect(")
                .and_then(|(_, a)| a.split_once(')'))
                .ok_or(format!("no addRoundedRect: {part}"))?
                .0;
            let n = numbers(args)?;
            let [x, y, w, h, rx, ry] = n[..] else {
                return Err(format!("not six numbers: {args}").into());
            };
            let mut sub = QtPath::added_rounded_rect([x, y, w, h], [rx, ry]).ok_or("no path")?;
            if i == 1 && part.contains("toReversed") {
                sub = reversed(&sub)?;
            }
            for element in sub.elements() {
                path.elements.push(*element);
            }
        }
        return Ok(path);
    }
    let path = match words.first().copied() {
        Some("drawRoundedRect") => {
            let r = number(after("r")?)?;
            QtPath::rounded_rect(rect(after("rect")?)?, [r, r])
        }
        Some("path_addRoundedRect") => {
            let r = number(after("r")?)?;
            QtPath::added_rounded_rect(rect(after("rect")?)?, [r, r])
        }
        Some("drawEllipse") => QtPath::ellipse(rect(after("rect")?)?),
        Some("drawRect") => {
            let [x, y, w, h] = rect(after("rect")?)?;
            let mut path = QtPath::new();
            path.move_to([x, y]);
            path.line_to([x + w, y]);
            path.line_to([x + w, y + h]);
            path.line_to([x, y + h]);
            path.line_to([x, y]);
            Some(path)
        }
        Some("polyline") => {
            let mut path = QtPath::new();
            for (i, word) in words.iter().skip(2).enumerate() {
                if i == 0 {
                    path.move_to(point(word)?);
                } else {
                    path.line_to(point(word)?);
                }
            }
            Some(path)
        }
        _ => None,
    };
    Ok(path.ok_or(format!("no path: {text}"))?)
}

/// The describer's own drawings through Qt: `drawRoundedRect` fills (radii 1 to 8, circles)
/// and wide pens (1.001 to 3), `addRoundedRect` with `drawPath`, rectangles and open polylines
/// with a pen; every pixel listed.
#[test]
fn own_drawings_are_qts() -> TestResult {
    let Compared {
        cases,
        pixels,
        skipped,
        wrong,
    } = compare_grids('Q', |f| {
        let [_, text, what, _] = f[..] else {
            return Err(format!("not a Q case: {f:?}").into());
        };
        Ok(Some((described_path(text)?, pen_of(what)?, rule_of(what))))
    })?;
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases, skipped), (481, 0), "Q's cases");
    assert_eq!(pixels, 207_252, "Q's listed pixels");
    Ok(())
}

/// Ellipses filled and stroked, every pixel listed.
#[test]
fn ellipses_are_qts() -> TestResult {
    let Compared {
        cases,
        pixels,
        skipped,
        wrong,
    } = compare_grids('E', |f| {
        let [_, text, what, _] = f[..] else {
            return Err(format!("not an E case: {f:?}").into());
        };
        Ok(Some((described_path(text)?, pen_of(what)?, rule_of(what))))
    })?;
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases, skipped), (132, 0), "E's cases");
    assert_eq!(pixels, 47_296, "E's listed pixels");
    Ok(())
}

/// Two overlapping subpaths, the same way round and the second reversed, under each fill
/// rule.
#[test]
fn overlapping_subpaths_under_both_rules_are_qts() -> TestResult {
    let Compared {
        cases,
        pixels,
        skipped,
        wrong,
    } = compare_grids('V', |f| {
        let [_, text, what, _] = f[..] else {
            return Err(format!("not a V case: {f:?}").into());
        };
        Ok(Some((described_path(text)?, None, rule_of(what))))
    })?;
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases, skipped), (16, 0), "V's cases");
    assert_eq!(pixels, 17_632, "V's listed pixels");
    Ok(())
}

/// The rows of section C whose second field starts with `name`.
fn computed(name: &str) -> impl Iterator<Item = Vec<&'static str>> + '_ {
    VECTORS
        .lines()
        .filter(move |l| l.starts_with(&format!("{name} | ")))
        .map(fields)
}

/// The points of `x,y x,y ...`.
fn point_list(text: &str) -> Result<Vec<Point>, Box<dyn std::error::Error>> {
    text.split_whitespace().map(point).collect()
}

/// C1: the corner cubic flattened at 0.25 / S, every point to the last bit.
#[test]
fn c1_the_corner_flattens_as_computed() -> TestResult {
    let control = 4.0 + (1.0 - QUARTER) * 5.0;
    let corner = [[4.0, 9.0], [4.0, control], [control, 4.0], [9.0, 4.0]];
    let mut rows = 0;
    for f in computed("C1") {
        let [_, scale, count, points] = f[..] else {
            return Err(format!("not a C1 row: {f:?}").into());
        };
        let s = number(scale.strip_prefix("S ").ok_or("no S")?)?;
        let want = point_list(points)?;
        assert_eq!(count, format!("{} points", want.len()));
        let mut got = Vec::new();
        flatten(corner, 0.25 / s, &mut got);
        assert_eq!(got, want, "at S {s}");
        rows += 1;
    }
    assert_eq!(rows, 9);
    Ok(())
}

/// C2: the 26.6 polygons of `drawRoundedRect((4, 4, 82, 30), 5, 5)`.
#[test]
fn c2_the_polygons_are_as_computed() -> TestResult {
    let path = QtPath::rounded_rect([4.0, 4.0, 82.0, 30.0], [5.0, 5.0]).ok_or("path")?;
    let mut rows = 0;
    for f in computed("C2") {
        let [_, scale, _, points] = f[..] else {
            return Err(format!("not a C2 row: {f:?}").into());
        };
        let s = number(scale.strip_prefix("S ").ok_or("no S")?)?;
        let want: Vec<[i64; 2]> = point_list(points)?
            .into_iter()
            .map(|p| p.map(|v| v as i64))
            .collect();
        let map = |[x, y]: Point| [s.mul_add(x, 0.0), s.mul_add(y, 0.0)];
        let bounds = [0.0, 0.0, 4096.0, 4096.0];
        let polygons = polygons(path.elements(), 0.25 / s, map, bounds).ok_or("polygons")?;
        let [polygon] = &polygons[..] else {
            return Err("not one polygon".into());
        };
        let got: Vec<[i64; 2]> = polygon
            .iter()
            .map(|p| map(*p).map(|v| qround(64.0 * v)))
            .map(|[x, y]| Ok([x.ok_or("x")?, y.ok_or("y")?]))
            .collect::<Result<_, Box<dyn std::error::Error>>>()?;
        assert_eq!(got, want, "at S {s}");
        rows += 1;
    }
    assert_eq!(rows, 3);
    Ok(())
}

/// The p22 button's path, as C3 and C4 take it.
fn button() -> Result<QtPath, Box<dyn std::error::Error>> {
    Ok(QtPath::rounded_rect([4.5005, 4.5005, 80.999, 28.999], [4.5, 4.5]).ok_or("button")?)
}

/// C3: the button's path and its pen's outline, element for element, to the last bit.
#[test]
fn c3_the_outline_is_as_computed() -> TestResult {
    let path = button()?;
    let mut rows = 0;
    for f in computed("C3") {
        let [_, which, elements] = f[..] else {
            return Err(format!("not a C3 row: {f:?}").into());
        };
        let want = computed_elements(elements)?;
        match which {
            "input" => assert_eq!(path.elements(), &want[..]),
            "outline" => {
                let got = outline(path.elements(), 1.001).ok_or("no outline")?;
                assert_eq!(got, want);
            }
            _ => return Err(format!("unknown C3 row: {which}").into()),
        }
        rows += 1;
    }
    assert_eq!(rows, 2);
    Ok(())
}

/// C4: the top-right corner's cubic offset outward and, reversed, inward; the inner one
/// flattened at 0.25 / S, its jump between 1.25 and 1.5.
#[test]
fn c4_the_corner_offsets_are_as_computed() -> TestResult {
    let path = button()?;
    let corner = path
        .elements()
        .iter()
        .zip(path.elements().iter().skip(1))
        .find_map(|(before, element)| match (*before, *element) {
            (QtPathElement::LineTo(start), QtPathElement::CubicTo(c1, c2, end)) => {
                Some([start, c1, c2, end])
            }
            _ => None,
        })
        .ok_or("no corner")?;
    let [start, c1, c2, end] = corner;
    let one = |c: [Point; 4]| -> Result<[Point; 4], Box<dyn std::error::Error>> {
        let got = offset_cubic(c, 0.5005, 0.25).ok_or("None")?;
        let [only] = got[..] else {
            return Err(format!("not one cubic: {got:?}").into());
        };
        Ok(only)
    };
    let outer = one(corner)?;
    let inner = one([end, c2, c1, start])?;
    let mut rows = 0;
    for f in computed("C4") {
        let (which, body) = (f.get(1).ok_or("no name")?, f.last().ok_or("no body")?);
        let cubic = || -> Result<Vec<Point>, Box<dyn std::error::Error>> {
            point_list(
                body.trim()
                    .strip_prefix("C(")
                    .and_then(|b| b.strip_suffix(')'))
                    .ok_or("no C(..)")?,
            )
        };
        match *which {
            "outer" => assert_eq!(cubic()?, outer.to_vec()),
            "inner" => assert_eq!(cubic()?, inner.to_vec()),
            name => {
                let s = number(name.strip_prefix("inner flattened S ").ok_or("unknown")?)?;
                let mut got = Vec::new();
                flatten(inner, 0.25 / s, &mut got);
                assert_eq!(got, point_list(body)?, "at S {s}");
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 6);
    Ok(())
}

/// A closed polygon of device points at scale 1.
fn polygon(points: &[Point]) -> QtPath {
    let mut path = QtPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            path.move_to(*p);
        } else {
            path.line_to(*p);
        }
    }
    path
}

/// Every pixel of `coverage` as `(x, y, value)`, the zeros left out.
fn laid(coverage: &QtPathCoverage) -> Vec<(i64, i64, u8)> {
    let p = coverage.pixels;
    let mut out = Vec::new();
    for y in p.top..=p.bottom {
        for x in p.left..=p.right {
            if let Some(v) = coverage.at(x, y).filter(|v| *v != 0) {
                out.push((x, y, v));
            }
        }
    }
    out
}

/// C5: small polygons through the rasteriser's arithmetic, every pixel laid.
#[test]
fn c5_small_polygons_cover_as_computed() -> TestResult {
    let square = [[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]];
    let mut anticlockwise = square;
    anticlockwise.reverse();
    let mut twice = polygon(&square);
    for element in polygon(&square).elements() {
        twice.elements.push(*element);
    }
    let cases = [
        (polygon(&square), QtFillRule::Winding),
        (polygon(&anticlockwise), QtFillRule::Winding),
        (
            polygon(&[[1.5, 1.0], [2.0, 1.0], [2.0, 3.0], [1.5, 3.0]]),
            QtFillRule::Winding,
        ),
        (
            polygon(&[[0.0, 0.0], [3.0, 0.0], [0.0, 3.0]]),
            QtFillRule::Winding,
        ),
        (
            polygon(&[[0.3, 0.2], [2.7, 0.9], [1.1, 2.6]]),
            QtFillRule::Winding,
        ),
        (twice, QtFillRule::OddEven),
    ];
    let rows: Vec<_> = computed("C5").collect();
    assert_eq!(rows.len(), cases.len());
    for ((path, rule), f) in cases.iter().zip(&rows) {
        let [_, name, _, pixels] = f[..] else {
            return Err(format!("not a C5 row: {f:?}").into());
        };
        let mut want = Vec::new();
        for pixel in pixels.split_whitespace() {
            let (at, value) = pixel.split_once('=').ok_or("no =")?;
            let [x, y] = point(at)?.map(|v| v as i64);
            want.push((x, y, value.parse::<u8>()?));
        }
        want.sort_by_key(|&(x, y, _)| (y, x));
        let got = qt_fill_path(path, *rule, 1.0, [0.0; 2], CLIP).ok_or("None")?;
        assert_eq!(laid(&got), want, "{name}");
    }
    Ok(())
}

/// The fill rules part where a path covers a pixel twice: odd-even lays nothing there,
/// winding the whole pixel; and a pixel covered once is the same under both.
#[test]
fn each_fill_rule_counts_its_crossings() -> TestResult {
    let square = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    let mut path = polygon(&square);
    for element in polygon(&[[2.0, 1.0], [4.0, 1.0], [4.0, 3.0], [2.0, 3.0]]).elements() {
        path.elements.push(*element);
    }
    let odd = qt_fill_path(&path, QtFillRule::OddEven, 1.0, [0.0; 2], CLIP).ok_or("None")?;
    let winding = qt_fill_path(&path, QtFillRule::Winding, 1.0, [0.0; 2], CLIP).ok_or("None")?;
    for y in 1..3 {
        assert_eq!(odd.at(1, y), Some(255));
        assert_eq!(odd.at(2, y), Some(0), "covered twice, odd-even");
        assert_eq!(winding.at(2, y), Some(255), "covered twice, winding");
        assert_eq!((odd.at(3, y), winding.at(3, y)), (Some(255), Some(255)));
    }
    let mut opposite = polygon(&square);
    let back = polygon(&[[2.0, 1.0], [2.0, 3.0], [4.0, 3.0], [4.0, 1.0]]);
    for element in back.elements() {
        opposite.elements.push(*element);
    }
    let winding =
        qt_fill_path(&opposite, QtFillRule::Winding, 1.0, [0.0; 2], CLIP).ok_or("None")?;
    assert_eq!(winding.at(2, 1), Some(0), "wound once each way");
    Ok(())
}

/// A partly covered pixel rounds up under a clockwise contour and down under an
/// anticlockwise one; a pixel outside the coverage's box is `None`.
#[test]
fn the_direction_decides_a_partial_pixel() -> TestResult {
    // 0.3 in 26.6 is 19/64, 76/256: the triangle's cell has an area of 76 × 76 and no
    // cover, v = ∓5776, which is ∓11.28 × 512.
    let clockwise = polygon(&[[0.0, 0.0], [0.3, 0.0], [0.0, 0.3]]);
    let anticlockwise = polygon(&[[0.0, 0.0], [0.0, 0.3], [0.3, 0.0]]);
    let fill = |path: &QtPath| qt_fill_path(path, QtFillRule::Winding, 1.0, [0.0; 2], CLIP);
    let (cw, acw) = (
        fill(&clockwise).ok_or("None")?,
        fill(&anticlockwise).ok_or("None")?,
    );
    assert_eq!(cw.at(0, 0), Some(12));
    assert_eq!(acw.at(0, 0), Some(11));
    assert_eq!(cw.at(5, 5), None);
    Ok(())
}

/// What the description does not cover is `None`.
#[test]
fn what_is_not_covered_is_none() -> TestResult {
    let path = QtPath::rounded_rect([2.0, 2.0, 20.0, 14.0], [5.0, 5.0]).ok_or("path")?;
    let fill = |path: &QtPath, scale: f64, offset: [f64; 2]| {
        qt_fill_path(path, QtFillRule::OddEven, scale, offset, CLIP)
    };
    assert!(fill(&path, 0.0, [0.0; 2]).is_none(), "scale 0");
    assert!(fill(&path, -1.0, [0.0; 2]).is_none(), "a negative scale");
    assert!(fill(&path, f64::NAN, [0.0; 2]).is_none());
    assert!(fill(&path, 1.0, [f64::INFINITY, 0.0]).is_none());
    assert!(
        fill(&path, 1.0, [-2000.0, 0.0]).is_none(),
        "beyond the clip's margin"
    );
    assert!(fill(&path, 1.0, [1e30, 0.0]).is_none(), "beyond 26.6");
    let mut lone = QtPath::new();
    lone.line_to([1.0, 1.0]);
    assert!(fill(&lone, 1.0, [0.0; 2]).is_none(), "no move first");
    assert!(
        qt_wide_pen_path(&lone, 2.0, [0.0; 2], 1.0, CLIP).is_none(),
        "no move first, pen"
    );
    let pen = |scale: f64, width: f64| qt_wide_pen_path(&path, scale, [0.0; 2], width, CLIP);
    assert!(pen(1.0, 1.0).is_none(), "width × scale 1: the thin pen");
    assert!(pen(0.9, 1.001).is_none(), "the thin pen below 1");
    assert!(pen(2.0, 0.0).is_none(), "a cosmetic pen");
    assert!(pen(2.0, f64::NAN).is_none());
    assert!(pen(1.0, 1.001).is_some());
    assert!(QtPath::rounded_rect([0.0, 0.0, 10.0, 10.0], [0.0, 3.0]).is_none());
    assert!(QtPath::rounded_rect([0.0, 0.0, -10.0, 10.0], [3.0, 3.0]).is_none());
    assert!(QtPath::rounded_box([0.0, 0.0, 10.0, 10.0], [6.0, 5.0, 0.0, 0.0]).is_none());
    assert!(QtPath::rounded_box([0.0, 0.0, 10.0, 10.0], [-1.0, 0.0, 0.0, 0.0]).is_none());
    assert!(QtPath::added_rounded_rect([0.0, 0.0, 10.0, 10.0], [0.0, 3.0]).is_none());
    assert!(QtPath::ellipse([0.0, 0.0, 0.0, 10.0]).is_none());
    let empty = QtPath::added_rounded_rect([3.0, 3.0, 0.0, 0.0], [2.0, 2.0]).ok_or("empty")?;
    assert!(empty.elements().is_empty());
    let nothing = fill(&empty, 1.0, [0.0; 2]).ok_or("None")?;
    assert!(nothing.pixels.is_empty());
    Ok(())
}

/// A box with a radius per corner: a square corner is the sides' meeting, a rounded one a
/// cubic; under a clip only the clip's pixels are held.
#[test]
fn a_box_with_a_radius_per_corner() -> TestResult {
    let tab = QtPath::rounded_box([0.5, 0.5, 40.0, 20.0], [4.5, 4.5, 0.0, 0.0]).ok_or("tab")?;
    let cubics = tab
        .elements()
        .iter()
        .filter(|e| matches!(e, QtPathElement::CubicTo(..)))
        .count();
    assert_eq!(cubics, 2);
    let got = qt_fill_path(&tab, QtFillRule::OddEven, 1.0, [0.0; 2], CLIP).ok_or("None")?;
    assert_eq!(
        got.at(0, 20),
        Some(64),
        "a quarter of the square bottom-left corner"
    );
    assert!(covers(&got, 0, 0, 0), "outside the rounded top-left corner");
    assert_eq!(got.at(20, 10), Some(255));
    let clip = DevicePixels::new(10, 5, 19, 9);
    let cut = qt_fill_path(&tab, QtFillRule::OddEven, 1.0, [0.0; 2], clip).ok_or("None")?;
    assert_eq!(cut.pixels, clip);
    assert_eq!(cut.at(15, 7), Some(255));
    let pen = qt_wide_pen_path(&tab, 2.0, [0.0; 2], 1.0, CLIP).ok_or("pen")?;
    assert_eq!(
        pen.at(80, 30),
        Some(255),
        "the right side's pen, 80 to 82 at scale 2"
    );
    assert!(covers(&pen, 79, 30, 0), "inside the pen");
    Ok(())
}
