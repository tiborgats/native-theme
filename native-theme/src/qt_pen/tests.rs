use std::collections::BTreeMap;

use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const H4: &str = include_str!("../../tests/fixtures/qt-thin-pen-h4-list.txt");
const G1: &str = include_str!("../../tests/fixtures/qt-thin-pen-g1.txt");
const P21C: &str = include_str!("../../tests/fixtures/qt-thin-pen-p21c.txt");
const PATHS: &str = include_str!("../../tests/vectors/qt_thin_pen_paths.txt");

/// A device holding every drawing of G1 and P21c: their images start at the device origin.
const DEVICE: DevicePixels = DevicePixels::new(0, 0, 4095, 4095);

fn hex(field: &str) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    let digits = field.trim().trim_start_matches('#');
    let value = u32::from_str_radix(digits.get(..6).ok_or("short colour")?, 16)?;
    Ok([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn opaque([r, g, b]: [u8; 3]) -> Color {
    Color::from_srgb8(r, g, b, 255)
}

fn source(color: Color) -> Result<[u8; 4], Box<dyn std::error::Error>> {
    Ok(qt_raster_source8(color, 1.0).ok_or("no source")?)
}

/// The numbers in `text` (integers or decimals), in order.
fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == '+'))
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// The pixels `(x, y)` named in a recording: `[(5, 95), (3, 77)]`.
fn pixels(text: &str) -> Vec<(i64, i64)> {
    text.split('(')
        .skip(1)
        .filter_map(|p| {
            let (x, rest) = p.split_once(", ")?;
            let (y, _) = rest.split_once(')')?;
            Some((x.parse().ok()?, y.parse().ok()?))
        })
        .collect()
}

/// Breeze's list hover box as probe H4 (a) recorded it: the path's rectangle 1.5005 to 173.4995
/// by 73.5005 to 94.4995, corners of 4.5, translated by (2, 2), on the grab's 200 by 160 device
/// pixels, its clip's device box (3, 75) 173 by 22, a pen 1 wide at scale 1.
fn hover_box_pen(order: QtBoxPath) -> Option<QtThinPen> {
    qt_thin_pen_box(
        [1.5005, 73.5005, 171.999, 20.999],
        [[4.5; 2]; 4],
        order,
        1.0,
        [2.0, 2.0],
        1.0,
        DevicePixels::new(0, 0, 199, 159),
        DevicePixels::new(3, 75, 175, 96),
    )
}

/// The description's worked passes (Appendix A): the top side one pass of 255 on row 75, the
/// right side 3 and 252 on columns 174 and 175, and two pieces of a corner's curve meeting in a
/// pixel: (5, 95) 220 then 23, (5, 76) 25 then 216. The pass of 0 below the top side is kept
/// among the passes and left out per pixel.
#[test]
fn the_description_s_worked_passes() -> TestResult {
    let pen = hover_box_pen(QtBoxPath::LeftClockwise).ok_or("no pen")?;
    assert_eq!(pen.at(40, 75), [255]);
    assert!(pen.at(40, 76).is_empty());
    assert!(
        pen.passes()
            .iter()
            .any(|p| (p.x, p.y, p.coverage) == (40, 76, 0))
    );
    assert_eq!(pen.at(174, 85), [3]);
    assert_eq!(pen.at(175, 85), [252]);
    assert_eq!(pen.at(5, 95), [220, 23]);
    assert_eq!(pen.at(5, 76), [25, 216]);
    assert_eq!(pen.coverage(40, 76), 0);
    assert_eq!(pen.coverage(40, 75), 255);
    let laid: Vec<_> = pen.pixels().map(|(x, y, c)| (x, y, c.to_vec())).collect();
    assert!(laid.contains(&(5, 95, vec![220, 23])));
    assert!(laid.windows(2).all(|w| (w[0].1, w[0].0) < (w[1].1, w[1].0)));
    Ok(())
}

/// Probe H4 (a): every pixel the recording names (328, light and dark, plain and alternating
/// rows): the folded coverage is the recorded pen coverage (a white mask), and the passes laid
/// in order over the pixel after the brush in the recorded pen colour are the grab. The
/// recorder logged `addRoundedRect`'s order; `drawRoundedRect`'s gives the same pixels here.
#[test]
fn breeze_s_list_hover_box_is_h4_s_recording() -> TestResult {
    for order in [QtBoxPath::LeftClockwise, QtBoxPath::TopClockwise] {
        let pen = hover_box_pen(order).ok_or("no pen")?;
        let mut colour = None;
        let mut named = 0;
        for line in H4.lines().filter(|l| !l.starts_with('#')) {
            if let Some((_, rest)) = line.split_once("pen rgba64 (") {
                let v = numbers(rest.split(')').next().ok_or("no pen colour")?);
                let [r, g, b, a] = <[f64; 4]>::try_from(v).map_err(|_| "four channels")?;
                let c = |v: f64| (v / 65535.0) as f32;
                colour = Some(source(Color::new(c(r), c(g), c(b), c(a)))?);
                continue;
            }
            let fields: Vec<&str> = line.split(" | ").collect();
            let [ground, _, after, mask, _, grab, _, named_pixels] = fields[..] else {
                continue;
            };
            if !ground.contains("]       #") {
                continue;
            }
            let pen_colour = colour.ok_or("a row before its pen colour")?;
            let (after, grab) = (hex(after)?, hex(grab)?);
            let mask: u8 = mask.trim().parse()?;
            for (x, y) in pixels(named_pixels) {
                let passes = pen.at(x, y);
                assert_eq!(pen.coverage(x, y), mask, "{order:?} ({x}, {y}): {passes:?}");
                assert_eq!(
                    qt_raster_composite(after, pen_colour, passes),
                    Some(grab),
                    "{order:?} ({x}, {y}): {passes:?}"
                );
                named += 1;
            }
        }
        assert_eq!(named, 328, "the pixels named");
    }
    Ok(())
}

/// Probe H4 (a)'s scroll bar thumb (command #19): `drawRoundedRect` of 6.999 by 73.999 with
/// radii of 4 cuts the radius across to 3.4995 and keeps 4 down, the two top cubics back to
/// back. Its path with a radius per axis per corner, in the recorder's (`addRoundedRect`'s)
/// order, is the recorded one to the 6 digits printed; in `drawRoundedRect`'s order it is
/// `drawRoundedRect`'s own path; the thin pen draws it.
#[test]
fn h4_s_scroll_bar_thumb_has_a_radius_per_axis() -> TestResult {
    let line = H4
        .lines()
        .find(|l| l.contains("#19 path:"))
        .ok_or("no thumb")?;
    let (_, rest) = line.split_once("OddEvenFill: ").ok_or("no elements")?;
    let (elements, _) = rest.split_once(" | ").ok_or("no end")?;
    let rect = [7.5005, 3.5005, 6.999, 73.999];
    let radii = [[3.4995, 4.0]; 4];
    let path = QtPath::rounded_box(rect, radii, QtBoxPath::LeftClockwise).ok_or("no thumb")?;
    let ours: Vec<f64> = path
        .elements()
        .iter()
        .flat_map(|e| match *e {
            QtPathElement::MoveTo(p) | QtPathElement::LineTo(p) => p.to_vec(),
            QtPathElement::CubicTo(a, b, c) => [a, b, c].concat(),
        })
        .collect();
    let printed = numbers(elements);
    assert_eq!(ours.len(), printed.len(), "{elements}");
    for (a, b) in ours.iter().zip(&printed) {
        assert!((a - b).abs() <= 5e-6 * b.abs() + 1e-12, "{a} against {b}");
    }
    let drawn = QtPath::rounded_rect(rect, [4.0, 4.0]).ok_or("no drawRoundedRect")?;
    let boxed = QtPath::rounded_box(rect, radii, QtBoxPath::TopClockwise).ok_or("no box")?;
    assert_eq!(drawn, boxed);
    let pen = qt_thin_pen_path(
        &drawn,
        1.0,
        [177.0, 2.0],
        1.001,
        QtPenCap::Square,
        DevicePixels::new(0, 0, 199, 159),
        DevicePixels::new(177, 2, 197, 157),
    );
    assert_eq!(pen, None, "1.001 at scale 1 is the wide pen");
    let pen = qt_thin_pen_path(
        &drawn,
        0.5,
        [88.5, 1.0],
        1.001,
        QtPenCap::Square,
        DEVICE,
        DEVICE,
    )
    .ok_or("no pen")?;
    assert!(!pen.passes().is_empty());
    Ok(())
}

/// One bar of G1's recordings: the bar's place and size in the window, its tab rects' places,
/// widths and heights, all logical.
struct Bar {
    at: [f64; 2],
    width: f64,
    height: f64,
    tabs: Vec<[f64; 3]>,
}

fn bar(line: &str) -> Result<Bar, Box<dyn std::error::Error>> {
    let mut rects = Vec::new();
    for rect in line.split("L(").skip(1) {
        let (inside, _) = rect.split_once(')').ok_or("an unclosed rect")?;
        rects.push(numbers(inside));
    }
    let (bar, tabs) = rects.split_first().ok_or("no bar")?;
    let [x, y, width, height] = <[f64; 4]>::try_from(bar.clone()).map_err(|_| "the bar")?;
    let tabs = tabs
        .iter()
        .map(|t| match t[..] {
            [x, _, w, h] => Ok([x, w, h]),
            _ => Err("a tab rect"),
        })
        .collect::<Result<_, _>>()?;
    Ok(Bar {
        at: [x, y],
        width,
        height,
        tabs,
    })
}

/// The colour of column `x` in a recorded row's runs (`5-104 #eff0f1, 105 #dedfe0`).
fn run_colour(runs: &str, x: i64) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    for run in runs.split(", ") {
        let (span, colour) = run.trim().split_once(' ').ok_or("a run")?;
        let (from, to) = span.split_once('-').unwrap_or((span, span));
        if (from.parse()?..=to.parse::<i64>()?).contains(&x) {
            return hex(colour);
        }
    }
    Err(format!("column {x} not in `{runs}`").into())
}

/// Probe G1 (the design ruling on its pen, *G1*): below scale 1 the current tab's 1.001 pen is
/// Qt's thin line drawer on the tab's path, run anticlockwise from its top side's left end,
/// its foot at the tab rect's height + s² + 0.4995, cut to the bar's device rows round(s y) to
/// round(s (y + h)) − 1. At a column a quarter into the current tab, clear of its sides, its
/// text and the other tabs, every recorded row of every bar drawn without its base line is the
/// window colour with the pen's passes laid on it: 18 recordings (light and dark, 0.2 to 0.9)
/// of 8 fonts, 4 tab states, 4 rows each, 276 of them showing the pen. Where the first tab is
/// current, the bar's first two columns too, which its left side and its foot cross (two
/// passes where they meet): they pin the path's order and the pen's 1.001.
#[test]
fn breeze_s_current_tab_below_scale_1_is_g1_s_recording() -> TestResult {
    // The pen's colour as G1 recorded it (`out_g1_rec_{light,dark}_*`): #c6c8c9, #4c4e51.
    let pens = [("light", [0xc6, 0xc8, 0xc9]), ("dark", [0x4c, 0x4e, 0x51])];
    let (mut window, mut scale, mut pen) = (None, None, None);
    let (mut current_bar, mut current_tab) = (None, None);
    let (mut rows, mut shown, mut edge, mut edge_shown, mut edge_two) = (0, 0, 0, 0, 0);
    let mut example = None;
    for line in G1.lines().filter(|l| !l.starts_with('#')) {
        if let Some((_, rest)) = line.split_once("| Window ") {
            window = Some(hex(rest)?);
            let tag = line.split(']').next().ok_or("no tag")?;
            let s: f64 = tag.rsplit("_x").next().ok_or("no scale")?.parse()?;
            scale = Some(s);
            let (_, colour) = pens
                .iter()
                .find(|(name, _)| tag.contains(name))
                .ok_or("no scheme")?;
            pen = Some(*colour);
        } else if line.contains("drawBase False") {
            current_bar = Some((line.to_owned(), bar(line)?));
        } else if let Some((_, rest)) = line.split_once("    tab ") {
            let (tab, _) = rest.split_once(' ').ok_or("no tab")?;
            current_tab = Some(tab.parse::<usize>()?);
        } else if let Some((_, rest)) = line.split_once("window row ") {
            let (row, runs) = rest.split_once(": ").ok_or("a window row")?;
            let (row, _) = row.split_once(' ').ok_or("no row")?;
            let row: i64 = row.parse()?;
            let s = scale.ok_or("no scale")?;
            let (bar_line, bar) = current_bar.as_ref().ok_or("a row before its bar")?;
            let tab_index = current_tab.ok_or("a row before its tab")?;
            let [tab_x, tab_w, tab_h] = *bar.tabs.get(tab_index).ok_or("no such tab")?;
            let [bx, by] = bar.at;
            let clip = DevicePixels::new(
                (s * bx).round() as i64,
                (s * by).round() as i64,
                (s * (bx + bar.width)).round() as i64 - 1,
                (s * (by + bar.height)).round() as i64 - 1,
            );
            let foot = tab_h + s * s + 0.4995;
            let tab = qt_thin_pen_box(
                [tab_x + 0.5005, 0.5005, tab_w - 1.001, foot - 0.5005],
                [[4.5; 2], [4.5; 2], [0.0; 2], [0.0; 2]],
                QtBoxPath::TopAnticlockwise,
                s,
                [s * bx, s * by],
                1.001,
                DEVICE,
                clip,
            )
            .ok_or("no pen")?;
            let ground = window.ok_or("no window colour")?;
            let colour = source(opaque(pen.ok_or("no pen colour")?))?;
            let column = (s * (bx + tab_x + tab_w / 4.0)).floor() as i64;
            let laid = qt_raster_composite(ground, colour, tab.at(column, row));
            assert_eq!(
                laid,
                Some(run_colour(runs, column)?),
                "{bar_line}, tab {current_tab:?}, row {row}"
            );
            if laid != Some(ground) {
                shown += 1;
            }
            if s == 0.4 && bar_line.contains("13.5 pt") && row == 32 && ground == [0xef, 0xf0, 0xf1]
            {
                example = laid;
            }
            if tab_index == 0 {
                for column in [clip.left, clip.left + 1] {
                    let passes = tab.at(column, row);
                    assert_eq!(
                        qt_raster_composite(ground, colour, passes),
                        Some(run_colour(runs, column)?),
                        "{bar_line}, tab 0, row {row}, column {column}: {passes:?}"
                    );
                    edge += 1;
                    if !passes.is_empty() {
                        edge_shown += 1;
                    }
                    if passes.len() > 1 {
                        edge_two += 1;
                    }
                }
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 18 * 8 * 4 * 4, "the rows");
    assert_eq!(shown, 276, "the rows showing the pen");
    assert_eq!(
        (edge, edge_shown, edge_two),
        (2304, 996, 136),
        "the edge readings, those with the pen and those with two passes"
    );
    // The ruling's worked example: 0.4, 13.5 pt, light, row 32: one pass of 44, #e8eaea.
    assert_eq!(example, Some([0xe8, 0xea, 0xea]));
    Ok(())
}

/// Probe P21c: the left and right edges of D42's list frame and K162's focus frame below scale
/// 1, light and dark, the frame's fill laid by its area over the ground outside and then the
/// 1.001 pen's passes, its centre line 0.5005 inside the frame's edges at 0 and 200: within one
/// 8-bit step of every pixel measured but one. That one, K162's dark left edge at 0.5, reads 3
/// steps off; its fill pixel there is not the fill's colour (`F #171a1d` where the frame's fill
/// is #141618; the design ruling on G1's pen, *2.3*).
#[test]
fn breeze_s_frame_edges_below_scale_1_are_p21c_s() -> TestResult {
    let (mut ours, mut pen, mut section) = (false, None, String::new());
    let mut checked = 0;
    for line in P21C.lines().filter(|l| !l.starts_with('#')) {
        if let Some(title) = line.strip_prefix("== ") {
            ours = title.starts_with("D42 list frame") || title.starts_with("K162 focus frame");
            section = title.to_owned();
            continue;
        }
        if !ours {
            continue;
        }
        if line.contains(" P (") {
            let (_, colour) = line.split_once(") = ").ok_or("no pen colour")?;
            pen = Some(hex(colour)?);
            continue;
        }
        let Some((s, rest)) = line
            .strip_prefix("   s ")
            .and_then(|rest| rest.split_once(": O "))
        else {
            continue;
        };
        let s: f64 = s.parse()?;
        let (outside, rest) = rest.split_once(" F ").ok_or("no F")?;
        let (fill, rest) = rest.split_once(" measured ").ok_or("no measured")?;
        let (measured, _) = rest.split_once(" | ").ok_or("no pixels")?;
        if section.starts_with("K162 focus frame, left (dark)") && s == 0.5 {
            continue;
        }
        let (outside, fill) = (hex(outside)?, hex(fill)?);
        let (near, far) = (0.5005, 199.4995);
        let row = (s * 100.0).floor() as i64;
        let frame = qt_thin_pen_box(
            [near, near, far - near, far - near],
            [[0.0; 2]; 4],
            QtBoxPath::TopClockwise,
            s,
            [0.0, 0.0],
            1.001,
            DEVICE,
            DevicePixels::new(-1, row, 1000, row),
        )
        .ok_or("no pen")?;
        let pen = source(opaque(pen.ok_or("no pen colour")?))?;
        for reading in measured.split(' ') {
            let (column, colour) = reading.split_once(':').ok_or("a reading")?;
            let column: i64 = column.parse()?;
            let (from, to) = (column as f64, column as f64 + 1.0);
            let area = (to.min(s * far) - from.max(s * near)).clamp(0.0, 1.0);
            let filled = qt_raster_composite(
                outside,
                source(opaque(fill))?,
                &[(255.0 * area).round() as u8],
            )
            .ok_or("no fill")?;
            let laid = qt_raster_composite(filled, pen, frame.at(column, row)).ok_or("no pen")?;
            let want = hex(colour)?;
            let off = laid
                .iter()
                .zip(want)
                .map(|(a, b)| a.abs_diff(b))
                .max()
                .ok_or("no channel")?;
            assert!(
                off <= 1,
                "{section}, s {s}, column {column}: {laid:?} {want:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 87, "the pixels measured");
    Ok(())
}

/// The passes per pixel, each pixel's sorted.
fn pass_sets(pen: &QtThinPen) -> BTreeMap<(i64, i64), Vec<u8>> {
    let mut sets: BTreeMap<(i64, i64), Vec<u8>> = BTreeMap::new();
    for pass in pen.passes() {
        sets.entry((pass.x, pass.y))
            .or_default()
            .push(pass.coverage);
    }
    for coverages in sets.values_mut() {
        coverages.sort_unstable();
    }
    sets
}

/// The three orders of a box with four different corners lay the same passes on each pixel,
/// only in another order, at scales 1, 0.75, 0.5 and 0.3.
#[test]
fn every_order_lays_the_same_passes_per_pixel() -> TestResult {
    let rect = [2.5005, 3.5005, 40.999, 20.999];
    let radii = [[3.0, 4.0], [5.0, 2.5], [1.5, 1.5], [4.5, 6.0]];
    for scale in [1.0, 0.75, 0.5, 0.3] {
        let pen = |order| {
            qt_thin_pen_box(rect, radii, order, scale, [0.3, 0.6], 1.0, DEVICE, DEVICE)
                .ok_or("no pen")
        };
        let top = pass_sets(&pen(QtBoxPath::TopClockwise)?);
        assert!(!top.is_empty());
        assert_eq!(pass_sets(&pen(QtBoxPath::LeftClockwise)?), top, "{scale}");
        assert_eq!(
            pass_sets(&pen(QtBoxPath::TopAnticlockwise)?),
            top,
            "{scale}"
        );
    }
    Ok(())
}

/// A line within one column is drawn there by its length in 1/64 pixel (Appendix A: `e₀` =
/// X₂ − X₁, no last column): from x 10.1 to 10.6 on y 5.5, 32 of 64, so 127 and 0.
#[test]
fn a_line_within_one_column_is_drawn_by_its_length() -> TestResult {
    let mut passes = Vec::new();
    line(
        [10.1, 5.5],
        [10.6, 5.5],
        256,
        Ends::default(),
        DevicePixels::new(0, 0, 20, 20),
        &mut passes,
    )
    .ok_or("no line")?;
    let laid: Vec<_> = passes.iter().map(|p| (p.x, p.y, p.coverage)).collect();
    assert_eq!(laid, [(10, 5, 127), (10, 6, 0)]);
    Ok(())
}

/// The coverage per pixel of a 12 by 12 image of an `Np` or `Bp` table: every pixel the table
/// leaves out is 0 (it lists each row's run from its first to its last pixel other than 0, and
/// only rows with one).
fn table_image<'a>(
    rows: impl Iterator<Item = &'a str>,
    tag: &str,
) -> Result<BTreeMap<(i64, i64), u8>, Box<dyn std::error::Error>> {
    let mut want: BTreeMap<(i64, i64), u8> = (0..12)
        .flat_map(|y| (0..12).map(move |x| ((x, y), 0)))
        .collect();
    for line in rows.filter(|l| l.starts_with(tag)) {
        let f: Vec<&str> = line.split(" | ").collect();
        let [_, row, first, values] = f[..] else {
            return Err(format!("not a row: {line}").into());
        };
        let (row, first): (i64, i64) = (row.parse()?, first.parse()?);
        for (i, value) in values.split(' ').enumerate() {
            want.insert((first + i as i64, row), value.parse()?);
        }
    }
    Ok(want)
}

/// Every pixel of the 12 by 12 image of the pen in black on white against `want`, what differs
/// pushed to `wrong`; the pixels compared.
fn compare_image(
    pen: &QtThinPen,
    want: &BTreeMap<(i64, i64), u8>,
    case: &str,
    wrong: &mut Vec<String>,
) -> Result<usize, Box<dyn std::error::Error>> {
    let black = source(opaque([0, 0, 0]))?;
    for (&(x, y), &expected) in want {
        let [red, _, _] =
            qt_raster_composite([255; 3], black, pen.at(x, y)).ok_or("no composite")?;
        if 255 - red != expected {
            wrong.push(format!(
                "{case} ({x}, {y}): {:?}, Qt {expected}",
                pen.at(x, y)
            ));
        }
    }
    Ok(want.len())
}

/// A table's cases (`N` or `B`): each case line's fields after the tag and the image its rows
/// give.
type TableCase = (Vec<&'static str>, BTreeMap<(i64, i64), u8>);

fn table_cases(
    case_tag: &str,
    row_tag: &str,
) -> Result<Vec<TableCase>, Box<dyn std::error::Error>> {
    let lines: Vec<&'static str> = PATHS.lines().collect();
    let mut cases = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix(case_tag) else {
            continue;
        };
        let f: Vec<&str> = rest.split(" | ").collect();
        let case = f.first().ok_or("no case")?;
        let tag = format!("{row_tag}{case} |");
        let rows = lines
            .iter()
            .skip(i + 1)
            .take_while(|l| l.starts_with(row_tag))
            .copied();
        cases.push((f, table_image(rows, &tag)?));
    }
    Ok(cases)
}

/// The second part's vectors N (9.1): 200 open paths of a pen 1 wide with FlatCap, starting at
/// device coordinates from −0.99, at scales 0.5 to 1, every pixel of each 12 by 12 image
/// (28,800): the 1/64 positions truncated toward 0, everything after rounded down.
#[test]
fn thin_paths_at_negative_coordinates_are_qt_s() -> TestResult {
    let image = DevicePixels::new(0, 0, 11, 11);
    let (mut pixels, mut wrong) = (0, Vec::new());
    let cases = table_cases("N ", "Np ")?;
    for (f, want) in &cases {
        let [case, s, points] = f[..] else {
            return Err(format!("not an N case: {f:?}").into());
        };
        let s: f64 = s.parse()?;
        let mut path = QtPath::new();
        for (j, point) in points.split(' ').enumerate() {
            let [x, y] = <[f64; 2]>::try_from(numbers(point)).map_err(|_| "a point")?;
            if j == 0 {
                path.move_to([x, y]);
            } else {
                path.line_to([x, y]);
            }
        }
        // The device points are the drawing's mapped points: drawn at scale 1 with the pen's
        // width times the scale, its factor ⌊256 × 1 × s⌋.
        let pen = qt_thin_pen_path(&path, 1.0, [0.0; 2], s, QtPenCap::Flat, image, image)
            .ok_or("no pen")?;
        pixels += compare_image(&pen, want, case, &mut wrong)?;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases.len(), pixels), (200, 28_800));
    Ok(())
}

/// Qt's drawings of open thin paths (`qt_thin_pen_caps.txt`).
const CAPS: &str = include_str!("../../tests/vectors/qt_thin_pen_caps.txt");

/// The path of `M(x,y) L(x,y) C(x,y) c(x,y) c(x,y)` elements.
fn element_path(text: &str) -> Result<QtPath, Box<dyn std::error::Error>> {
    let mut points = Vec::new();
    for word in text.split(' ') {
        let kind = word.get(..1).ok_or("an element")?;
        let [x, y] = <[f64; 2]>::try_from(numbers(word.get(1..).ok_or("a point")?))
            .map_err(|_| format!("a point: {word}"))?;
        points.push((kind, [x, y]));
    }
    let mut path = QtPath::new();
    let mut i = 0;
    while let Some(&(kind, at)) = points.get(i) {
        match kind {
            "M" => path.move_to(at),
            "L" => path.line_to(at),
            "C" => {
                let (Some(&("c", c2)), Some(&("c", to))) = (points.get(i + 1), points.get(i + 2))
                else {
                    return Err(format!("a cubic: {text}").into());
                };
                path.cubic_to(at, c2, to);
                i += 2;
            }
            other => return Err(format!("an element {other}").into()),
        }
        i += 1;
    }
    Ok(path)
}

/// Qt's drawings of 75 open thin paths (lines, polylines, cubics and a line, a cubic and a line
/// in one subpath) on a 24 by 24 image at scales 0.5, 0.75 and 1, pens of 1 and 1.001, with
/// `QPen`'s default ends and with FlatCap: every pixel of each image is the second part's 2.3,
/// the default ends laid by the one call [`qt_pen_path`], as the wide pen's above the switch.
#[test]
fn open_thin_paths_lay_qt_s_ends() -> TestResult {
    let image = DevicePixels::new(0, 0, 23, 23);
    let black = source(opaque([0, 0, 0]))?;
    let lines: Vec<&str> = CAPS.lines().collect();
    let (mut cases, mut squares, mut pixels, mut wrong) = (0, 0, 0, Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("T ") else {
            continue;
        };
        let f: Vec<&str> = rest.split(" | ").collect();
        let [case, s, width, cap, elements] = f[..] else {
            return Err(format!("not a T case: {line}").into());
        };
        let (s, width): (f64, f64) = (s.parse()?, width.parse()?);
        let path = element_path(elements)?;
        let pen = match cap {
            "square" => {
                squares += 1;
                qt_pen_path(&path, s, [0.0; 2], width, QtPenJoin::Bevel, image, image)
                    .ok_or("no pen")?
            }
            "flat" => QtPenLaid::Thin(
                qt_thin_pen_path(&path, s, [0.0; 2], width, QtPenCap::Flat, image, image)
                    .ok_or("no pen")?,
            ),
            other => return Err(format!("a cap {other}").into()),
        };
        assert!(matches!(pen, QtPenLaid::Thin(_)), "{case}: the thin drawer");
        let tag = format!("Tp {case} |");
        let rows = lines
            .iter()
            .skip(i + 1)
            .take_while(|l| l.starts_with("Tp "))
            .copied();
        let mut want: BTreeMap<(i64, i64), u8> = (0..24)
            .flat_map(|y| (0..24).map(move |x| ((x, y), 0)))
            .collect();
        for row in rows.filter(|l| l.starts_with(&tag)) {
            let [_, y, first, values] = row.split(" | ").collect::<Vec<_>>()[..] else {
                return Err(format!("not a row: {row}").into());
            };
            let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
            for (k, value) in values.split(' ').enumerate() {
                want.insert((first + k as i64, y), value.parse()?);
            }
        }
        for (&(x, y), &expected) in &want {
            let [red, _, _] = pen.composite([255; 3], black, x, y).ok_or("no composite")?;
            if 255 - red != expected {
                wrong.push(format!(
                    "T{case} ({x}, {y}): {:?}, Qt {expected}",
                    pen.at(x, y)
                ));
            }
        }
        pixels += want.len();
        cases += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases, squares, pixels), (75, 50, 75 * 576));
    Ok(())
}

/// Qt's drawings of wide lines, aliased rectangles and thin paths, drawn for this crate.
const LINES_RECTS: &str = include_str!("../../tests/vectors/qt_lines_rects.txt");

/// Section S of `qt_lines_rects.txt`: 8 thin square-capped subpaths whose last point lies one
/// unit in the last place from the first, the two mapping to one device point: Qt takes them as
/// open, as the path holds them, and lays both ends' caps; every pixel of each 24 by 24 image.
#[test]
fn a_subpath_ending_a_rounding_from_its_start_is_open() -> TestResult {
    let image = DevicePixels::new(0, 0, 23, 23);
    let lines: Vec<&str> = LINES_RECTS.lines().collect();
    let (mut cases, mut pixels, mut wrong) = (0, 0, Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("S ") else {
            continue;
        };
        let [case, s, width, _, elements] = rest.split(" | ").collect::<Vec<_>>()[..] else {
            return Err(format!("not an S case: {line}").into());
        };
        let path = element_path(elements)?;
        let pen = qt_thin_pen_path(
            &path,
            s.parse()?,
            [0.0; 2],
            width.parse()?,
            QtPenCap::Square,
            image,
            image,
        )
        .ok_or("no pen")?;
        let rows = lines
            .iter()
            .skip(i + 1)
            .take_while(|l| l.starts_with("Sp "))
            .copied();
        let mut want: BTreeMap<(i64, i64), u8> = (0..24)
            .flat_map(|y| (0..24).map(move |x| ((x, y), 0)))
            .collect();
        for row in rows {
            let [_, y, first, values] = row.split(" | ").collect::<Vec<_>>()[..] else {
                return Err(format!("not a row: {row}").into());
            };
            let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
            for (k, value) in values.split(' ').enumerate() {
                want.insert((first + k as i64, y), value.parse()?);
            }
        }
        pixels += compare_image(&pen, &want, &format!("S{case}"), &mut wrong)?;
        cases += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases, pixels), (8, 8 * 576));
    Ok(())
}

/// The second part's vectors B (9.2): thin lines with ends far outside a 12 by 12 image, cut in
/// double precision to the device widened by a pixel before and two after before their 1/64
/// positions are taken, and a path whose first point `QPainterPath` ignores (1e300) starting at
/// (0, 0): every pixel of the 6 images.
#[test]
fn thin_lines_at_very_large_coordinates_are_qt_s() -> TestResult {
    let image = DevicePixels::new(0, 0, 11, 11);
    let (mut pixels, mut wrong) = (0, Vec::new());
    let cases = table_cases("B ", "Bp ")?;
    for (f, want) in &cases {
        let [case, a, b] = f[..] else {
            return Err(format!("not a B case: {f:?}").into());
        };
        let point = |text: &str| -> Result<[f64; 2], Box<dyn std::error::Error>> {
            let (x, y) = text.split_once(',').ok_or("a point")?;
            Ok([x.trim().parse()?, y.trim().parse()?])
        };
        let mut path = QtPath::new();
        path.move_to(point(a)?);
        path.line_to(point(b)?);
        let pen = qt_thin_pen_path(&path, 1.0, [0.0; 2], 1.0, QtPenCap::Flat, image, image)
            .ok_or("no pen")?;
        pixels += compare_image(&pen, want, case, &mut wrong)?;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases.len(), pixels), (6, 864));
    Ok(())
}

/// The second part's vector K (9.3): a corner of 4.5 from 0.5005 has its control point at
/// (1 − K) × 4.5 + 0.5005 with Qt's literal K, the value the vector gives.
#[test]
fn the_arc_constant_is_vector_k_s() -> TestResult {
    let line = PATHS
        .lines()
        .find(|l| l.starts_with("K | "))
        .ok_or("no K")?;
    let (_, value) = line.rsplit_once("= ").ok_or("no value")?;
    let want: f64 = value.trim().parse()?;
    let path = QtPath::rounded_box(
        [0.5005, 0.5005, 20.0, 20.0],
        [[4.5; 2]; 4],
        QtBoxPath::TopAnticlockwise,
    )
    .ok_or("no path")?;
    let Some(&QtPathElement::CubicTo([x, _], _, _)) = path.elements().get(1) else {
        return Err("the top-left corner first".into());
    };
    assert_eq!(x, want);
    Ok(())
}

/// Where the drawer does not draw the pen, or the descriptions stop: no passes.
#[test]
fn a_pen_the_drawer_does_not_draw_gives_none() {
    let clip = DevicePixels::new(0, 0, 100, 100);
    let pen = |rect, radii, scale, width| {
        qt_thin_pen_box(
            rect,
            radii,
            QtBoxPath::LeftClockwise,
            scale,
            [0.0, 0.0],
            width,
            clip,
            clip,
        )
    };
    let rect = [0.5, 0.5, 20.0, 10.0];
    let round = [[4.5; 2]; 4];
    assert!(pen(rect, round, 1.0, 1.0).is_some());
    assert!(pen(rect, round, 1.0, 1.001).is_none());
    assert!(pen(rect, round, 0.9, 1.2).is_none());
    assert!(pen(rect, round, 0.0, 1.0).is_none());
    assert!(pen(rect, round, f64::NAN, 1.0).is_none());
    assert!(pen(rect, round, 0.5, -1.0).is_none());
    assert!(pen(rect, [[-1.0, 0.0], [0.0; 2], [0.0; 2], [0.0; 2]], 0.5, 1.0).is_none());
    assert!(pen(rect, [[6.0; 2], [0.0; 2], [0.0; 2], [6.0; 2]], 0.5, 1.0).is_none());
    let huge = DevicePixels::new(0, 0, 1 << 40, 1 << 40);
    let far = QtPath::rounded_box(
        [0.0, 0.0, 1e12, 1.0],
        [[0.0; 2]; 4],
        QtBoxPath::TopClockwise,
    );
    assert!(
        far.and_then(|path| {
            qt_thin_pen_path(&path, 1.0, [0.0; 2], 1.0, QtPenCap::Square, huge, clip)
        })
        .is_none(),
        "a 1/64 position beyond 32 bits"
    );
}

/// Every shape constructor refuses an edge `QPainterPath` ignores (10^128 and beyond) rather
/// than build a part of the shape.
#[test]
fn a_shape_with_an_ignored_edge_is_none() {
    let far = [0.0, 0.0, 1e128, 10.0];
    assert_eq!(QtPath::rounded_rect(far, [2.0; 2]), None);
    assert_eq!(QtPath::ellipse(far), None);
    assert_eq!(QtPath::added_rounded_rect(far, [2.0; 2]), None);
    assert_eq!(
        QtPath::rounded_box(far, [[2.0; 2]; 4], QtBoxPath::TopClockwise),
        None
    );
    assert!(QtPath::rounded_rect([0.0, 0.0, 1e127, 10.0], [2.0; 2]).is_some());
}

/// A pill whose radii meet, built from its edges' coordinates, is drawn, though its width
/// computed from them falls short of the radii's sum by a rounding: its radii cut to half the
/// width as `drawRoundedRect` cuts them, it is [`QtPath::rounded_rect`]'s path.
#[test]
fn a_pill_built_from_its_edges_is_drawn() -> TestResult {
    let (left, right) = (0.5005, 9.4995);
    let width = right - left;
    assert!(2.0 * 4.4995 > width, "the rounding the rule allows");
    let rect = [left, 0.5005, width, 20.0];
    assert_eq!(
        QtPath::rounded_box(rect, [[4.4995; 2]; 4], QtBoxPath::TopClockwise),
        QtPath::rounded_rect(rect, [4.4995; 2])
    );
    // One radius longer than half the side, the other not: the longer cut to what the shorter
    // leaves.
    let cut = QtPath::rounded_box(
        [0.0, 0.0, 10.0, 20.0],
        [[6.0 + 1e-12, 2.0], [4.0, 2.0], [0.0; 2], [0.0; 2]],
        QtBoxPath::TopClockwise,
    )
    .ok_or("no box")?;
    assert_eq!(
        cut.elements().first(),
        Some(&QtPathElement::MoveTo([6.0, 0.0]))
    );
    // A corner square on one axis is square on both before the radii are fitted to the sides.
    let square = |down: f64| {
        QtPath::rounded_box(
            [0.0, 0.0, 15.0, 20.0],
            [[10.0, down], [10.0, down], [0.0; 2], [0.0; 2]],
            QtBoxPath::TopClockwise,
        )
    };
    assert_eq!(
        square(0.0),
        QtPath::rounded_box(
            [0.0, 0.0, 15.0, 20.0],
            [[0.0; 2]; 4],
            QtBoxPath::TopClockwise
        )
    );
    assert_eq!(square(1.0), None, "two round corners of 10 on a side of 15");
    let pill = qt_thin_pen_box(
        [left, 0.5005, width, 20.0],
        [[4.4995; 2]; 4],
        QtBoxPath::TopClockwise,
        1.0,
        [0.0; 2],
        1.0,
        DEVICE,
        DEVICE,
    )
    .ok_or("no pill")?;
    assert!(!pill.passes().is_empty());
    Ok(())
}

/// One call at every scale: Breeze's 1.001 pen is the thin drawer's below scale 1 and the wide
/// pen's outline at 1, each laid by the same calls.
#[test]
fn one_pen_call_serves_every_scale() -> TestResult {
    let path = QtPath::rounded_box(
        [0.5005, 0.5005, 40.999, 20.999],
        [[4.5; 2]; 4],
        QtBoxPath::TopClockwise,
    )
    .ok_or("no path")?;
    let pen = |scale: f64, width: f64| {
        qt_pen_path(
            &path,
            scale,
            [0.0; 2],
            width,
            QtPenJoin::Bevel,
            DEVICE,
            DEVICE,
        )
    };
    let thin = pen(0.5, 1.001).ok_or("no pen")?;
    let QtPenLaid::Thin(passes) = &thin else {
        return Err("the thin drawer below 1".into());
    };
    let wide = pen(1.0, 1.001).ok_or("no pen")?;
    let QtPenLaid::Wide(outline) = &wide else {
        return Err("the wide pen at 1".into());
    };
    let black = source(opaque([0, 0, 0]))?;
    for (x, y) in [(10, 0), (0, 5), (1, 1), (20, 5)] {
        assert_eq!(thin.at(x, y), passes.at(x, y));
        assert_eq!(thin.coverage(x, y), passes.coverage(x, y));
        let one: Vec<u8> = outline.at(x, y).into_iter().collect();
        assert_eq!(wide.at(x, y), one.as_slice());
        assert_eq!(
            wide.composite([255; 3], black, x, y),
            qt_raster_composite([255; 3], black, &one)
        );
    }
    assert!(pen(f64::INFINITY, 1.0).is_none());
    Ok(())
}

/// The switch at a product of exactly 1: a pen of 2 at scale 0.5 is the thin drawer's, the next
/// double up the wide pen's.
#[test]
fn the_pen_switches_above_a_product_of_1() -> TestResult {
    let path = QtPath::rounded_box(
        [2.5, 2.5, 20.0, 10.0],
        [[4.0; 2]; 4],
        QtBoxPath::TopClockwise,
    )
    .ok_or("no path")?;
    let pen = |width: f64| {
        qt_pen_path(
            &path,
            0.5,
            [0.0; 2],
            width,
            QtPenJoin::Bevel,
            DEVICE,
            DEVICE,
        )
    };
    assert!(matches!(pen(2.0), Some(QtPenLaid::Thin(_))));
    assert!(matches!(pen(2.0_f64.next_up()), Some(QtPenLaid::Wide(_))));
    Ok(())
}

/// Vector EO (the second part's 3.1): G9's k267 frame at scale 0.75 (light), a thin pen 1 wide
/// along the box from 0.5005 to 199.4995 by 0.5005 to 159.4995 with corners of 4.5, takes its
/// passes at (3, 0) and (0, 3) as 42 then 132 in `drawRoundedRect`'s order, as grabbed, and as
/// 132 then 42 in `addRoundedRect`'s, which composite a step off.
#[test]
fn the_two_clockwise_orders_differ_where_g9_shows_it() -> TestResult {
    let frame = |order| {
        qt_thin_pen_box(
            [0.5005, 0.5005, 199.4995 - 0.5005, 159.4995 - 0.5005],
            [[4.5; 2]; 4],
            order,
            0.75,
            [0.0; 2],
            1.0,
            DEVICE,
            DEVICE,
        )
        .ok_or("no pen")
    };
    let top = frame(QtBoxPath::TopClockwise)?;
    let left = frame(QtBoxPath::LeftClockwise)?;
    for (x, y) in [(3, 0), (0, 3)] {
        assert_eq!(top.at(x, y), [42, 132], "({x}, {y})");
        assert_eq!(left.at(x, y), [132, 42], "({x}, {y})");
    }
    Ok(())
}

/// Qt's `addRoundedRect` paths, their elements and their drawings by a pen 1 wide.
const ADDED: &str = include_str!("../../tests/vectors/qt_added_rounded_rect.txt");

/// The elements of `M(x,y) L(x,y) C(x,y) c(x,y) c(x,y)` as they stand, none dropped.
fn raw_elements(text: &str) -> Result<Vec<QtPathElement>, Box<dyn std::error::Error>> {
    let mut points = Vec::new();
    for word in text.split(' ') {
        let kind = word.get(..1).ok_or("an element")?;
        let [x, y] = <[f64; 2]>::try_from(numbers(word.get(1..).ok_or("a point")?))
            .map_err(|_| format!("a point: {word}"))?;
        points.push((kind, [x, y]));
    }
    let mut elements = Vec::new();
    let mut i = 0;
    while let Some(&(kind, at)) = points.get(i) {
        elements.push(match kind {
            "M" => QtPathElement::MoveTo(at),
            "L" => QtPathElement::LineTo(at),
            "C" => {
                let (Some(&("c", c2)), Some(&("c", to))) = (points.get(i + 1), points.get(i + 2))
                else {
                    return Err(format!("a cubic: {text}").into());
                };
                i += 2;
                QtPathElement::CubicTo(at, c2, to)
            }
            other => return Err(format!("an element {other}").into()),
        });
        i += 1;
    }
    Ok(elements)
}

/// 560 boxes Qt's `addRoundedRect` added (pills, radii past half a side and ordinary radii among
/// them; `qt_added_rounded_rect.txt`): [`QtPath::added_rounded_rect`] holds Qt's elements to
/// the bit, and 160 of them drawn by a pen 1 wide at scales 0.6 to 1 (the thin drawer) are
/// Qt's in every pixel of the 28 by 28 image, a path whose last corner ends a rounding from its
/// start among them (the first case).
#[test]
fn added_rounded_rects_hold_and_draw_qt_s_path() -> TestResult {
    let image = DevicePixels::new(0, 0, 27, 27);
    let black = source(opaque([0, 0, 0]))?;
    let pair = |text: &str| -> Result<Vec<f64>, Box<dyn std::error::Error>> {
        text.split(',')
            .map(|v| v.parse::<f64>().map_err(Into::into))
            .collect()
    };
    let lines: Vec<&str> = ADDED.lines().collect();
    let (mut cases, mut drawn, mut pixels, mut wrong) = (0, 0, 0, Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("A ") else {
            continue;
        };
        let [case, rect, radius, s, offset, elements] = rest.split(" | ").collect::<Vec<_>>()[..]
        else {
            return Err(format!("not an A case: {line}").into());
        };
        let rect = <[f64; 4]>::try_from(pair(rect)?).map_err(|_| "a box")?;
        let radius = <[f64; 2]>::try_from(pair(radius)?).map_err(|_| "radii")?;
        let path = QtPath::added_rounded_rect(rect, radius).ok_or("no path")?;
        if path.elements() != raw_elements(elements)? {
            wrong.push(format!("A{case}: {:?}", path.elements()));
        }
        cases += 1;
        if s == "-" {
            continue;
        }
        let offset = <[f64; 2]>::try_from(pair(offset)?).map_err(|_| "an offset")?;
        let pen = qt_pen_path(
            &path,
            s.parse()?,
            offset,
            1.0,
            QtPenJoin::Bevel,
            image,
            image,
        )
        .ok_or("no pen")?;
        assert!(
            matches!(pen, QtPenLaid::Thin(_)),
            "A{case}: the thin drawer"
        );
        let tag = format!("Ap {case} |");
        let mut want: BTreeMap<(i64, i64), u8> = (0..28)
            .flat_map(|y| (0..28).map(move |x| ((x, y), 0)))
            .collect();
        for row in lines
            .iter()
            .skip(i + 1)
            .take_while(|l| l.starts_with("Ap "))
            .filter(|l| l.starts_with(&tag))
        {
            let [_, y, first, values] = row.split(" | ").collect::<Vec<_>>()[..] else {
                return Err(format!("not a row: {row}").into());
            };
            let (y, first): (i64, i64) = (y.parse()?, first.parse()?);
            for (k, value) in values.split(' ').enumerate() {
                want.insert((first + k as i64, y), value.parse()?);
            }
        }
        for (&(x, y), &expected) in &want {
            let [red, _, _] = pen.composite([255; 3], black, x, y).ok_or("no composite")?;
            if 255 - red != expected {
                wrong.push(format!("A{case} ({x}, {y}): {}, Qt {expected}", 255 - red));
            }
        }
        pixels += want.len();
        drawn += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert_eq!((cases, drawn, pixels), (560, 160, 160 * 784));
    Ok(())
}

/// A pen of width 0 lays the drawer's coverage whole, a pen half a device pixel wide half of
/// it; a clip that holds no pixel of the path leaves no pass.
#[test]
fn the_width_scales_each_pass_and_the_clip_drops_them() -> TestResult {
    let top = |width, clip| {
        qt_thin_pen_box(
            [0.5, 10.5, 40.0, 10.0],
            [[0.0; 2]; 4],
            QtBoxPath::TopAnticlockwise,
            1.0,
            [0.0, 0.0],
            width,
            DEVICE,
            clip,
        )
    };
    let all = DevicePixels::new(0, 0, 100, 100);
    assert_eq!(top(0.0, all).ok_or("no pen")?.at(20, 10), [255]);
    assert_eq!(top(0.5, all).ok_or("no pen")?.at(20, 10), [127]);
    assert!(
        top(1.0, DevicePixels::new(60, 60, 70, 70))
            .ok_or("no pen")?
            .passes()
            .is_empty()
    );
    Ok(())
}

/// Probe P21c's pixels of the frames whose sections start with `name`, the frame's box `[left,
/// top, right, bottom]` in the window, read across a vertical edge (`vertical`) or a horizontal
/// one, laid as a rectangle `inset` inside the box stroked with a pen `width` wide over the fill
/// (where the section states one): how many pixels were read, how many lie within one 8-bit step
/// and the largest step.
fn p21c_frame(
    name: &str,
    [l, t, r, b]: [f64; 4],
    vertical: bool,
    (d, w): (f64, f64),
) -> Result<(usize, usize, u8), Box<dyn std::error::Error>> {
    let (mut pen, mut ours) = (None, false);
    let (mut checked, mut within, mut worst) = (0, 0, 0u8);
    for line in P21C.lines().filter(|l| !l.starts_with('#')) {
        if let Some(title) = line.strip_prefix("== ") {
            ours = title.starts_with(name);
            continue;
        }
        if !ours {
            continue;
        }
        if line.contains(" P (") {
            let (_, colour) = line.split_once(") = ").ok_or("no pen colour")?;
            pen = Some(hex(colour)?);
            continue;
        }
        let Some((s, rest)) = line
            .strip_prefix("   s ")
            .and_then(|rest| rest.split_once(": O "))
        else {
            continue;
        };
        let s: f64 = s.parse()?;
        let (outside, rest) = rest.split_once(" F ").ok_or("no F")?;
        let (fill, rest) = rest.split_once(" measured ").ok_or("no measured")?;
        let (measured, _) = rest.split_once(" | ").ok_or("no pixels")?;
        let outside = hex(outside)?;
        let fill = if fill.trim() == "-" {
            None
        } else {
            Some(hex(fill)?)
        };
        let rect = [l + d, t + d, r - l - 2.0 * d, b - t - 2.0 * d];
        let across = if vertical {
            (s * (t + b) / 2.0).floor() as i64
        } else {
            (s * (l + r) / 2.0).floor() as i64
        };
        let frame = qt_thin_pen_box(
            rect,
            [[0.0; 2]; 4],
            QtBoxPath::TopClockwise,
            s,
            [0.0, 0.0],
            w,
            DEVICE,
            DEVICE,
        )
        .ok_or("no pen")?;
        let pen = source(opaque(pen.ok_or("no pen colour")?))?;
        for reading in measured.split(' ') {
            let (at, colour) = reading.split_once(':').ok_or("a reading")?;
            let at: i64 = at.parse()?;
            let (from, to) = (at as f64, at as f64 + 1.0);
            let (near, far) = if vertical {
                (l + d, r - d)
            } else {
                (t + d, b - d)
            };
            let ground = match fill {
                Some(fill) => {
                    let area = (to.min(s * far) - from.max(s * near)).clamp(0.0, 1.0);
                    qt_raster_composite(
                        outside,
                        source(opaque(fill))?,
                        &[(255.0 * area).round() as u8],
                    )
                    .ok_or("no fill")?
                }
                None => outside,
            };
            let passes = if vertical {
                frame.at(at, across)
            } else {
                frame.at(across, at)
            };
            let laid = qt_raster_composite(ground, pen, passes).ok_or("no pen")?;
            let want = hex(colour)?;
            let off = laid
                .iter()
                .zip(want)
                .map(|(a, b)| a.abs_diff(b))
                .max()
                .ok_or("no channel")?;
            checked += 1;
            if off <= 1 {
                within += 1;
            }
            worst = worst.max(off);
        }
    }
    Ok((checked, within, worst))
}

/// Probe FP (kde-more.md K215's tool buttons recorded: the 1.001 pen's path 1.5015 inside the
/// widget, the frame 1.001 inside it) against P21c's tool buttons below scale 1: K266's hovered
/// text button and K328's navigation button lie on every pixel measured at a margin of 1.001 and
/// a pen of 1.001; a margin and a pen of 1 miss 5 of 68 and 5 of 62 by 2 or 3 steps.
#[test]
fn breeze_s_tool_button_frames_below_scale_1_take_the_1_001_pen_and_margin() -> TestResult {
    let k266 = ("K266 tool button hover", [16.0, 8.0, 63.0, 38.0], false);
    let k328 = ("K328 calendar button hover", [0.0, 0.0, 28.0, 28.0], true);
    for ((name, frame, vertical), read, whole) in [(k266, 68, 63), (k328, 62, 57)] {
        assert_eq!(
            p21c_frame(name, frame, vertical, (1.001 + 1.001 / 2.0, 1.001))?,
            (read, read, 0),
            "{name}"
        );
        let (checked, within, _) = p21c_frame(name, frame, vertical, (1.5, 1.0))?;
        assert_eq!((checked, within), (read, whole), "{name}");
    }
    Ok(())
}

/// Probe FP (K162's frame recorded with a pen of 1.0 on a path 0.5005 inside the view) against
/// P21c's K162 focus frame below scale 1: at 0.5005 every pixel but the one the test above
/// names lies within one step; at 0.5, the model's centre for a pen of 1, two more miss by 2
/// (the right edge at 0.75, light and dark). D42's list frame lies within one step at both.
#[test]
fn k162_s_one_pixel_frame_lies_0_5005_inside() -> TestResult {
    let view = [0.0, 0.0, 200.0, 200.0];
    assert_eq!(
        p21c_frame("K162 focus frame", view, true, (0.5005, 1.0))?,
        (44, 43, 3)
    );
    assert_eq!(
        p21c_frame("K162 focus frame", view, true, (0.5, 1.0))?,
        (44, 41, 3)
    );
    for inset in [0.5, 0.5005] {
        assert_eq!(
            p21c_frame("D42 list frame", view, true, (inset, 1.0))?,
            (44, 44, 1)
        );
    }
    Ok(())
}

/// The grooves (kde.md B1 to B3; probe FP: Breeze's path on the groove's rectangle 0.5 inside,
/// its radii 3 and 2.5, the pen 1.001): the 1.001 pen centred 0.5005 inside, as `kde-breeze`
/// states it, lays the passes Breeze's centre 0.5 lays at scales 1, 1.25 and 1.5, where K130 and
/// B1 to B3 were measured at 1, on the slider's groove (200 x 6) and the progress bar's (160 x
/// 6), the path's radii kept Breeze's.
#[test]
fn the_grooves_pen_centred_0_5005_inside_lays_breeze_s_passes_at_scale_1() -> TestResult {
    for [x, y, w, h] in [[0.0, 7.0, 200.0, 6.0], [0.0, 10.0, 160.0, 6.0]] {
        for s in [1.0, 1.25, 1.5] {
            let lay = |d: f64, ry: f64| -> Result<QtPenLaid, Box<dyn std::error::Error>> {
                let path = QtPath::rounded_box(
                    [x + d, y + d, w - 2.0 * d, h - 2.0 * d],
                    [[3.0, ry]; 4],
                    QtBoxPath::TopClockwise,
                )
                .ok_or("no path")?;
                Ok(
                    qt_pen_path(&path, s, [0.0; 2], 1.001, QtPenJoin::Bevel, DEVICE, DEVICE)
                        .ok_or("no pen")?,
                )
            };
            let (breeze, stated) = (lay(0.5, 2.5)?, lay(0.5005, 2.4995)?);
            for py in -2..((y + h) * s + 3.0) as i64 {
                for px in -2..((x + w) * s + 3.0) as i64 {
                    assert_eq!(breeze.at(px, py), stated.at(px, py), "{s} ({px}, {py})");
                }
            }
        }
    }
    Ok(())
}
