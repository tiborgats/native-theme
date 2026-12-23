use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const H4: &str = include_str!("../../tests/fixtures/qt-thin-pen-h4-list.txt");
const G1: &str = include_str!("../../tests/fixtures/qt-thin-pen-g1.txt");
const P21C: &str = include_str!("../../tests/fixtures/qt-thin-pen-p21c.txt");

/// `(t + ⌊t / 256⌋ + 128) / 256` with `t = x · a`: an 8-bit value times `a / 255`, rounded.
fn bytemul(x: u32, a: u32) -> u32 {
    let t = x * a;
    (t + t / 256 + 128) / 256
}

/// The passes folded into one coverage, as a white pen on a transparent image reads them.
fn white_mask(passes: &[u8]) -> u32 {
    passes.iter().fold(0, |mask, &c| {
        let c = u32::from(c);
        c + bytemul(mask, 255 - c)
    })
}

fn hex(field: &str) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    let digits = field.trim().trim_start_matches('#');
    let value = u32::from_str_radix(digits.get(..6).ok_or("short colour")?, 16)?;
    Ok([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn opaque([r, g, b]: [u8; 3]) -> Color {
    Color::from_srgb8(r, g, b, 255)
}

fn source(color: Color) -> Result<[u8; 4], Box<dyn std::error::Error>> {
    Ok(raster_source8(color, 1.0).ok_or("no source")?)
}

/// The numbers in `text` (integers or decimals), in order.
fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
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
/// by 73.5005 to 94.4995, corners of 4.5, translated by (2, 2), its clip's device box (3, 75)
/// 173 by 22, a pen 1 wide at scale 1.
fn hover_box_pen() -> Option<QtThinPen> {
    qt_thin_pen_box(
        [1.5005, 73.5005, 171.999, 20.999],
        [4.5; 4],
        QtBoxPath::LeftClockwise,
        1.0,
        [2.0, 2.0],
        1.0,
        DevicePixels::new(3, 75, 175, 96),
    )
}

/// The description's worked passes (Appendix A): the top side one pass of 255 on row 75, the
/// right side 3 and 252 on columns 174 and 175, and two pieces of a corner's curve meeting in a
/// pixel: (5, 95) 220 then 23, (5, 76) 25 then 216.
#[test]
fn the_description_s_worked_passes() -> TestResult {
    let pen = hover_box_pen().ok_or("no pen")?;
    assert_eq!(pen.at(40, 75), [255]);
    assert_eq!(pen.at(40, 76), [0]);
    assert_eq!(pen.at(174, 85), [3]);
    assert_eq!(pen.at(175, 85), [252]);
    assert_eq!(pen.at(5, 95), [220, 23]);
    assert_eq!(pen.at(5, 76), [25, 216]);
    Ok(())
}

/// Probe H4 (a): every pixel the recording names (328, light and dark, plain and alternating
/// rows): the passes folded as a white mask are the recorded pen coverage, and laid in order
/// over the pixel after the brush in the recorded pen colour they are the grab.
#[test]
fn breeze_s_list_hover_box_is_h4_s_recording() -> TestResult {
    let pen = hover_box_pen().ok_or("no pen")?;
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
        let mask: u32 = mask.trim().parse()?;
        for (x, y) in pixels(named_pixels) {
            let passes = pen.at(x, y);
            assert_eq!(white_mask(&passes), mask, "({x}, {y}): {passes:?}");
            assert_eq!(
                raster_composite(after, pen_colour, &passes),
                Some(grab),
                "({x}, {y}): {passes:?}"
            );
            named += 1;
        }
    }
    assert_eq!(named, 328, "the pixels named");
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
/// Qt's thin line drawer on the tab's path, its foot at the tab rect's height + s² + 0.4995, cut
/// to the bar's device rows round(s y) to round(s (y + h)) − 1. At a column a quarter into the
/// current tab, clear of its sides, its text and the other tabs, every recorded row of every bar
/// drawn without its base line is the window colour with the pen's passes laid on it: 18
/// recordings (light and dark, 0.2 to 0.9) of 8 fonts, 4 tab states, 4 rows each.
#[test]
fn breeze_s_current_tab_below_scale_1_is_g1_s_recording() -> TestResult {
    // The pen's colour as G1 recorded it (`out_g1_rec_{light,dark}_*`): #c6c8c9, #4c4e51.
    let pens = [("light", [0xc6, 0xc8, 0xc9]), ("dark", [0x4c, 0x4e, 0x51])];
    let (mut window, mut scale, mut pen) = (None, None, None);
    let (mut current_bar, mut current_tab) = (None, None);
    let mut rows = 0;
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
            let [tab_x, tab_w, tab_h] = *bar
                .tabs
                .get(current_tab.ok_or("a row before its tab")?)
                .ok_or("no such tab")?;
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
                [4.5, 4.5, 0.0, 0.0],
                QtBoxPath::TopAnticlockwise,
                s,
                [s * bx, s * by],
                1.001,
                clip,
            )
            .ok_or("no pen")?;
            let column = (s * (bx + tab_x + tab_w / 4.0)).floor() as i64;
            let ground = window.ok_or("no window colour")?;
            let laid = raster_composite(
                ground,
                source(opaque(pen.ok_or("no pen colour")?))?,
                &tab.at(column, row),
            );
            assert_eq!(
                laid,
                Some(run_colour(runs, column)?),
                "{bar_line}, tab {current_tab:?}, row {row}"
            );
            if s == 0.4 && bar_line.contains("13.5 pt") && row == 32 && ground == [0xef, 0xf0, 0xf1]
            {
                example = laid;
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 18 * 8 * 4 * 4, "the rows");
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
            [0.0; 4],
            QtBoxPath::LeftClockwise,
            s,
            [0.0, 0.0],
            1.001,
            DevicePixels::new(-1, row, 1000, row),
        )
        .ok_or("no pen")?;
        let pen = source(opaque(pen.ok_or("no pen colour")?))?;
        for reading in measured.split(' ') {
            let (column, colour) = reading.split_once(':').ok_or("a reading")?;
            let column: i64 = column.parse()?;
            let (from, to) = (column as f64, column as f64 + 1.0);
            let area = (to.min(s * far) - from.max(s * near)).clamp(0.0, 1.0);
            let filled = raster_composite(
                outside,
                source(opaque(fill))?,
                &[(255.0 * area).round() as u8],
            )
            .ok_or("no fill")?;
            let laid = raster_composite(filled, pen, &frame.at(column, row)).ok_or("no pen")?;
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

/// A line within one column is drawn there by its length in 1/64 pixel (Appendix A: `e₀` =
/// X₂ − X₁, no last column): from x 10.1 to 10.6 on y 5.5, 32 of 64, so 127 and 0.
#[test]
fn a_line_within_one_column_is_drawn_by_its_length() -> TestResult {
    let mut passes = Vec::new();
    line(
        [10.1, 5.5],
        [10.6, 5.5],
        256,
        DevicePixels::new(0, 0, 20, 20),
        &mut passes,
    )
    .ok_or("no line")?;
    let laid: Vec<_> = passes.iter().map(|p| (p.x, p.y, p.coverage)).collect();
    assert_eq!(laid, [(10, 5, 127), (10, 6, 0)]);
    Ok(())
}

/// Where the drawer does not draw the pen, or the data stops: no passes.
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
        )
    };
    let rect = [0.5, 0.5, 20.0, 10.0];
    assert!(pen(rect, [4.5; 4], 1.0, 1.0).is_some());
    assert!(pen(rect, [4.5; 4], 1.0, 1.001).is_none());
    assert!(pen(rect, [4.5; 4], 0.9, 1.2).is_none());
    assert!(pen(rect, [4.5; 4], 0.0, 1.0).is_none());
    assert!(pen(rect, [4.5; 4], f64::NAN, 1.0).is_none());
    assert!(pen(rect, [4.5; 4], 0.5, -1.0).is_none());
    assert!(pen(rect, [-1.0, 0.0, 0.0, 0.0], 0.5, 1.0).is_none());
    assert!(pen(rect, [6.0, 0.0, 0.0, 6.0], 0.5, 1.0).is_none());
    assert!(pen([1e20, 0.0, 1.0, 1.0], [0.0; 4], 0.5, 1.0).is_none());
}

/// A pen of width 0 lays the drawer's coverage whole, a pen half a device pixel wide half of
/// it; a clip that holds no pixel of the path leaves no pass.
#[test]
fn the_width_scales_each_pass_and_the_clip_drops_them() -> TestResult {
    let top = |width, clip| {
        qt_thin_pen_box(
            [0.5, 10.5, 40.0, 10.0],
            [0.0; 4],
            QtBoxPath::TopAnticlockwise,
            1.0,
            [0.0, 0.0],
            width,
            clip,
        )
    };
    let all = DevicePixels::new(0, 0, 100, 100);
    assert_eq!(top(0.0, all).ok_or("no pen")?.at(20, 10), [255]);
    assert_eq!(top(0.5, all).ok_or("no pen")?.at(20, 10), [127]);
    assert!(
        top(1.0, DevicePixels::new(60, 60, 70, 70))
            .ok_or("no pen")?
            .passes
            .is_empty()
    );
    Ok(())
}
