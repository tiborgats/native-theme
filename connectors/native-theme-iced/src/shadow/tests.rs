use std::collections::HashMap;

use native_theme_test_fixtures::shadow as reference;

use super::*;

mod platforms;
pub(crate) use platforms::platform_cases;

/// Review 39 S4: kde-breeze's scroll bar thumb under Breeze's frame pen,
/// 8 wide with corners of 4.5005 and the pen's path 0.5005 in (probe FP:
/// the pen 1.001), is laid with each corner cut on its own axis, as
/// `drawRoundedRect` cuts it: 3.4995 across and 4.0 along the bar, every
/// pixel as core's pen along `QtPath::rounded_box` with those radii and not
/// as along corners cut to 3.4995 both ways.
#[test]
fn a_thumbs_corners_are_cut_on_each_axis() {
    let path = Shape {
        left: 10.5005,
        top: 10.5005,
        right: 17.4995,
        bottom: 49.4995,
        radii: [4.0; 4],
        continuous: false,
    };
    let pen = 1.001;
    let qt = Qt::Pen {
        path,
        scale: 1.0,
        width: pen,
        mitre: false,
    };
    let clip = DevicePixels::new(6, 6, 22, 54);
    let device = DevicePixels::new(2, 2, 26, 58);
    let along = |radii: [f64; 2]| {
        let rect = [
            path.left,
            path.top,
            span(path.left, path.right),
            span(path.top, path.bottom),
        ];
        let line = QtPath::rounded_box(rect, [radii; 4], QtBoxPath::TopClockwise)?;
        qt_pen_path(&line, 1.0, [0.0, 0.0], pen, QtPenJoin::Bevel, device, clip).map(QtCover::Pen)
    };
    let shares = |cover: &QtCover| -> Vec<f64> {
        (clip.top..=clip.bottom)
            .flat_map(|y| (clip.left..=clip.right).map(move |x| (x, y)))
            .map(|(x, y)| cover.share(x as i32, y as i32))
            .collect()
    };
    let laid = qt.laid(clip).map(|cover| shares(&cover));
    let cut = along([3.4995, 4.0]).map(|cover| shares(&cover));
    let both = along([3.4995, 3.4995]).map(|cover| shares(&cover));
    assert!(laid.is_some(), "core lays the thumb");
    assert_eq!(laid, cut, "3.4995 across, 4.0 along");
    assert_ne!(laid, both, "not 3.4995 both ways");
}

/// Review 40 S2: the same thumb painted through the painter's own route
/// (`paint::paint_part`: the path's radii `paint_part_in` gives, 4.5005 on
/// the 8 wide box, and `qt_line`'s centre line 0.5005 in): the pen it hands
/// core lies on the path 10.5005 to 17.4995 across and 10.5005 to 49.4995
/// down, and covers every pixel as core's pen with corners 3.4995 across
/// and 4.0 along, not 3.4995 both ways.
#[test]
fn the_painted_thumbs_pen_is_cut_on_each_axis() -> Result<(), String> {
    use native_theme::{Orientation, Preset, StyleQuery, ThemeContext, WidgetState};
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let query = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
    let look = crate::paint::Look::of(&r.scrollbar.thumb(query), "scrollbar.thumb", None)
        .map_err(|error| format!("{error:?}"))?;
    let bounds = iced_core::Rectangle::new(
        iced_core::Point::new(10.0, 10.0),
        iced_core::Size::new(8.0, 40.0),
    );
    let passes = crate::paint::tests::passes_laid(|| {
        let mut recorder = crate::paint::tests::Recorder::default();
        crate::scale::with_raster(r.layout.raster_rule, || {
            crate::scale::with_scale(Some(1.0), || {
                crate::paint::paint_part(&mut recorder, bounds, &look);
            });
        });
    });
    let Some(qt @ Qt::Pen { path, width, .. }) = passes.iter().find_map(|pass| match pass.qt {
        Some(pen @ Qt::Pen { .. }) => Some(pen),
        _ => None,
    }) else {
        return Err(format!("no pen laid: {passes:?}"));
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
    assert!(
        near(path.left, 10.5005)
            && near(path.top, 10.5005)
            && near(path.right, 17.4995)
            && near(path.bottom, 49.4995),
        "the pen's path {path:?}"
    );
    assert!(near(width, 1.001), "the pen {width}");
    let clip = DevicePixels::new(6, 6, 22, 54);
    let device = DevicePixels::new(2, 2, 26, 58);
    // Each radius no more than half its side, as the f32 path's 6.9989999
    // across holds 3.4994999 of 3.4995.
    let along = |[across, down]: [f64; 2]| {
        let rect = [
            path.left,
            path.top,
            span(path.left, path.right),
            span(path.top, path.bottom),
        ];
        let radii = [across.min(rect[2] / 2.0), down.min(rect[3] / 2.0)];
        let line = QtPath::rounded_box(rect, [radii; 4], QtBoxPath::TopClockwise)?;
        qt_pen_path(
            &line,
            1.0,
            [0.0, 0.0],
            width,
            QtPenJoin::Bevel,
            device,
            clip,
        )
        .map(QtCover::Pen)
    };
    let shares = |cover: &QtCover| -> Vec<f64> {
        (clip.top..=clip.bottom)
            .flat_map(|y| (clip.left..=clip.right).map(move |x| (x, y)))
            .map(|(x, y)| cover.share(x as i32, y as i32))
            .collect()
    };
    let laid = qt.laid(clip).map(|cover| shares(&cover));
    assert!(laid.is_some(), "core lays the thumb");
    assert_eq!(
        laid,
        along([3.4995, 4.0]).map(|cover| shares(&cover)),
        "3.4995 across, 4.0 along"
    );
    assert_ne!(
        laid,
        along([3.4995, 3.4995]).map(|cover| shares(&cover)),
        "not 3.4995 both ways"
    );
    Ok(())
}

/// A part's box and shadows in logical pixels.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    pub layers: Vec<Layer>,
}

/// A black outer layer `(x, y, blur, spread, alpha)`.
fn black(x: f64, y: f64, blur: f64, spread: f64, alpha: f64) -> Layer {
    Layer {
        offset_x: x,
        offset_y: y,
        blur,
        spread,
        color: [0.0, 0.0, 0.0, alpha],
        inset: false,
    }
}

/// KDE's layers of S §4's test, each from its row of
/// `docs/todo_v0.8.3_correct-values-facts/kde-more.md`, the blurs of K11 to
/// K13 as S §4 fits them, the corners `Frame_FrameRadius` 5 (kde.md U25):
/// the cases of `examples/trial-shadow.rs`. The sizes of K1, K6 and K11 to
/// K13 are those their rows fit at; a button's, a slider handle's and a
/// segment's are the trial's own.
pub(crate) fn kde_cases() -> Vec<Case> {
    let case = |name: &str, width, height, radius, layers| Case {
        name: name.to_owned(),
        width,
        height,
        radius,
        layers,
    };
    let grey = f64::from(0xe8_u8) / 255.0;
    let k14 = Layer {
        offset_x: 0.0,
        offset_y: 1.0,
        blur: 0.0,
        spread: 0.0,
        color: [grey, grey, grey, 0.6],
        inset: false,
    };
    vec![
        case(
            "K1 menu 200x250",
            200.0,
            250.0,
            5.0,
            vec![
                black(0.0, 5.0, 20.0, -2.0, 0.22),
                black(0.0, 2.0, 10.0, -2.0, 0.12),
            ],
        ),
        case(
            "K6 window 400x250",
            400.0,
            250.0,
            5.0,
            vec![
                black(0.0, 12.0, 48.0, -3.0, 0.8),
                black(0.0, 6.0, 24.0, -3.0, 0.2),
            ],
        ),
        case(
            "K7 button 100x30",
            100.0,
            30.0,
            5.0,
            vec![black(0.0, 1.0, 0.0, 0.0, 0.125)],
        ),
        case(
            "K8 handle 20x20",
            20.0,
            20.0,
            10.0,
            vec![black(0.71, 0.71, 0.0, 0.0, 0.125)],
        ),
        case(
            "K11 popover 300x200",
            300.0,
            200.0,
            5.0,
            vec![black(0.0, 4.0, 4.2, 0.0, 0.3)],
        ),
        case(
            "K12 dialog 400x250",
            400.0,
            250.0,
            5.0,
            vec![black(0.0, 1.0, 5.1, 0.0, 0.3)],
        ),
        case(
            "K13+K14 card 300x150",
            300.0,
            150.0,
            5.0,
            vec![black(0.0, 2.0, 10.7, 0.0, 0.05), k14],
        ),
        case(
            "K31 segment 80x30",
            80.0,
            30.0,
            5.0,
            vec![black(0.0, 1.0, 0.0, 0.0, 0.1)],
        ),
    ]
}

/// S §4's sweep, on a box of the test's own: blur 0, 4 and 24, spread −3,
/// 0 and 2, offset 0 and 3, black at alpha 0.3, outer; and inner layers at
/// blur 0, 4 and 24, spread −3 and 2, offset 3.
fn sweep() -> Vec<Case> {
    let mut cases = Vec::new();
    for blur in [0.0, 4.0, 24.0] {
        for spread in [-3.0, 0.0, 2.0] {
            for offset in [0.0, 3.0] {
                cases.push(Case {
                    name: format!("outer blur {blur} spread {spread} offset {offset}"),
                    width: 100.0,
                    height: 60.0,
                    radius: 5.0,
                    layers: vec![black(offset, offset, blur, spread, 0.3)],
                });
            }
        }
        for spread in [-3.0, 2.0] {
            cases.push(Case {
                name: format!("inner blur {blur} spread {spread} offset 3"),
                width: 100.0,
                height: 60.0,
                radius: 5.0,
                layers: vec![Layer {
                    inset: true,
                    ..black(3.0, 3.0, blur, spread, 0.3)
                }],
            });
        }
    }
    cases
}

/// How far a case's shadow reaches past its box, in logical pixels, a
/// multiple of 4 so that the box lies on a physical pixel at 1, 1.25 and 2:
/// the trial's margin.
pub(crate) fn margin(case: &Case) -> f64 {
    let reach = case
        .layers
        .iter()
        .map(|l| 3.5 * l.blur + l.offset_x.abs().max(l.offset_y.abs()) + l.spread.max(0.0))
        .fold(0.0, f64::max);
    ((reach + 4.0) / 4.0).ceil() * 4.0
}

/// The case's box at `(x, y)` logical, `width` by `height`, and its layers,
/// in physical pixels at `scale`.
pub(crate) fn physical(
    case: &Case,
    (x, y): (f64, f64),
    (width, height): (f64, f64),
    scale: f64,
) -> (Shape, Vec<Layer>) {
    let r = case.radius * scale;
    let part = Shape {
        left: x * scale,
        top: y * scale,
        right: (x + width) * scale,
        bottom: (y + height) * scale,
        radii: [r; 4],
        continuous: false,
    };
    let layers = case
        .layers
        .iter()
        .map(|l| Layer {
            offset_x: l.offset_x * scale,
            offset_y: l.offset_y * scale,
            blur: l.blur * scale,
            spread: l.spread * scale,
            ..*l
        })
        .collect();
    (part, layers)
}

/// The reference's shadow of `part` and `layers`.
pub(crate) fn reference_of(part: &Shape, layers: &[Layer]) -> reference::Shadow {
    let as_reference = |l: &Layer| reference::Layer {
        offset_x: l.offset_x,
        offset_y: l.offset_y,
        blur: l.blur,
        spread: l.spread,
        color: l.color,
        inset: l.inset,
    };
    let layers: Vec<reference::Layer> = layers.iter().map(as_reference).collect();
    reference::Shadow::new(
        reference::RoundedBox {
            x: part.left,
            y: part.top,
            width: part.right - part.left,
            height: part.bottom - part.top,
            radii: part.radii,
        },
        &layers,
    )
    .unwrap_or_else(|e| panic!("the reference refuses the case: {e}"))
}

/// The reference's cell at `(x, y)` before rounding: red, green, blue and
/// alpha, each times 255, the layers laid over each other from the back as
/// `examples/trial-shadow.rs`'s `cell` lays them; `None` on the box's edge.
pub(crate) fn reference_cell(
    shadow: &reference::Shadow,
    layers: &[Layer],
    x: i32,
    y: i32,
) -> Option<[f64; 4]> {
    let alphas = shadow.alphas(x, y)?;
    let mut premultiplied = [0.0_f64; 3];
    let mut alpha = 0.0_f64;
    for (layer, a) in layers.iter().zip(alphas).rev() {
        for (channel, c) in premultiplied.iter_mut().zip(layer.color) {
            *channel = c * a + *channel * (1.0 - a);
        }
        alpha = a + alpha * (1.0 - a);
    }
    if alpha <= 0.0 {
        return Some([0.0; 4]);
    }
    let [r, g, b] = premultiplied.map(|c| c / alpha * 255.0);
    Some([r, g, b, alpha * 255.0])
}

/// Every cell [`draw`] hands out for `part` and `layers`, by pixel; each
/// pixel drawn at most once.
pub(crate) fn drawn(part: &Shape, layers: &[Layer]) -> HashMap<(i32, i32), Rgba> {
    drawn_under(part, layers, None)
}

/// [`drawn`] under a fill of alpha `under`.
fn drawn_under(part: &Shape, layers: &[Layer], under: Option<f64>) -> HashMap<(i32, i32), Rgba> {
    let mut pixels = HashMap::new();
    let over = Over {
        fill: under.map(|alpha| (alpha, 0.0)),
        line: None,
    };
    let done = draw(part, layers, over, |cells| {
        assert!(cells.width > 0 && cells.height > 0, "{cells:?}");
        for y in cells.y..cells.y + cells.height {
            for x in cells.x..cells.x + cells.width {
                let before = pixels.insert((x, y), cells.rgba);
                assert!(before.is_none(), "({x}, {y}) drawn twice");
            }
        }
    });
    assert_eq!(done, Ok(()), "{part:?} not drawn");
    pixels
}

/// Whether the byte `got` is the unrounded `want` rounded: within half a
/// step of it, or one step off where `want` lies within 0.01 of a step's
/// boundary.
fn rounds_to(got: u8, want: f64) -> bool {
    (f64::from(got) - want).abs() <= 0.51
}

/// The pixels of `part`'s canvas the comparison reads: every pixel within
/// the corners' reach, the rest every `stride`-th along both axes.
pub(crate) fn sampled(part: &Shape, at: f64, scale: f64) -> Vec<(i32, i32)> {
    let left = (part.left - at * scale).floor() as i32;
    let top = (part.top - at * scale).floor() as i32;
    let right = (part.right + at * scale).ceil() as i32;
    let bottom = (part.bottom + at * scale).ceil() as i32;
    let count = f64::from((right - left) * (bottom - top));
    let stride = (count / 20_000.0).sqrt().ceil().max(1.0) as i32;
    let zone = part.radii[0] + 6.0;
    let near_corner = |x: i32, y: i32| {
        let (x, y) = (f64::from(x), f64::from(y));
        let near_x = (x - part.left).abs() < zone || (x - part.right).abs() < zone;
        let near_y = (y - part.top).abs() < zone || (y - part.bottom).abs() < zone;
        near_x && near_y
    };
    let mut pixels = Vec::new();
    for y in top..bottom {
        for x in left..right {
            if near_corner(x, y) || (x.rem_euclid(stride) == 0 && y.rem_euclid(stride) == 0) {
                pixels.push((x, y));
            }
        }
    }
    pixels
}

/// What a comparison with the reference found.
#[derive(Default)]
struct Found {
    compared: usize,
    /// The largest difference from the reference's unrounded value, in
    /// steps of 255.
    max: f64,
    misses: Vec<String>,
}

/// The cells of `case` at `scale`, its box at `at` and `size`, against the
/// reference's at the sampled pixels off the box's edge.
fn compare(case: &Case, at: (f64, f64), size: (f64, f64), scale: f64, found: &mut Found) {
    let (part, layers) = physical(case, at, size, scale);
    // The box as `draw` places it, its edges on the grid ([`GRID`]): at a
    // pixel of alpha 6 steps beside a hard edge, the straight colour moves
    // by more than half a step for the 1/2048 px that puts an edge there.
    let [left, top, right, bottom] = [part.left, part.top, part.right, part.bottom].map(on_grid);
    let placed = Shape {
        left,
        top,
        right,
        bottom,
        ..part
    };
    let shadow = reference_of(&placed, &layers);
    let cells = drawn(&part, &layers);
    for (x, y) in sampled(&part, margin(case), scale) {
        let Some(want) = reference_cell(&shadow, &layers, x, y) else {
            continue;
        };
        let got = cells.get(&(x, y)).copied().unwrap_or(CLEAR);
        found.compared += 1;
        let alpha_ok = rounds_to(got[3], want[3]);
        let colours_ok = got[3] == 0
            || want[3] < 0.5
            || got.iter().zip(want).take(3).all(|(g, w)| rounds_to(*g, w));
        let off = (f64::from(got[3]) - want[3]).abs();
        found.max = found.max.max(off);
        if !(alpha_ok && colours_ok) && found.misses.len() < 8 {
            found.misses.push(format!(
                "{} at {scale}, box {at:?} {size:?}, pixel ({x}, {y}): {got:?}, \
                 expected {want:?}",
                case.name
            ));
        }
    }
}

/// The nine-slice's cells equal the reference's rounded cells at every
/// sampled pixel off the box's edge, for S §4's cases and its sweep at 1,
/// 1.25 and 2: each box at its size, one size odd, one larger by 2 × 2,
/// and one placed between the physical pixels.
#[test]
fn cells_equal_the_reference() {
    let mut found = Found::default();
    for case in kde_cases().iter().chain(&sweep()) {
        let at = margin(case);
        let (w, h) = (case.width, case.height);
        for scale in [1.0, 1.25, 2.0] {
            for size in [(w, h), (w + 1.0, h + 3.0), (w + 2.0, h + 2.0)] {
                compare(case, (at, at), size, scale, &mut found);
            }
            compare(case, (at + 0.3, at + 0.7), (w, h), scale, &mut found);
        }
    }
    println!(
        "{} pixels compared, alpha at most {:.3} steps from the reference's unrounded value",
        found.compared, found.max
    );
    assert!(found.misses.is_empty(), "{:#?}", found.misses);
}

/// The cells of a box laid out from its nine-slice equal those computed
/// for the box's own size, at sizes around the least whose strips are one
/// pixel long, and a slider handle of 20 × 20, too small for strips, at 1,
/// 1.25 and 2.
#[test]
fn layout_equals_direct_grid() {
    let cases = kde_cases();
    let picked = cases.iter().filter(|case| {
        ["K1", "K8", "K11", "K13"]
            .iter()
            .any(|k| case.name.starts_with(k))
    });
    for case in picked {
        for scale in [1.0, 1.25, 2.0] {
            let (part, layers) = physical(case, (margin(case), margin(case)), (1.0, 1.0), scale);
            let floors = [part.left, part.top].map(f64::floor);
            let phases = [part.left - floors[0], part.top - floors[1], 0.0, 0.0];
            let least = cut_lines(phases, part.radii, false, &layers)
                .map(|[cl, ct, cr, cb]| (cl - cr, ct - cb))
                .unwrap_or_else(|| panic!("{}: no cut lines", case.name));
            for extra in -2..=2 {
                let width = (f64::from(least.0 + extra) / scale).max(1.0);
                let height = (f64::from(least.1 + extra) / scale).max(1.0);
                let sizes = [(width, height), (case.width, case.height)];
                for size in sizes {
                    let at = (margin(case), margin(case));
                    let (part, layers) = physical(case, at, size, scale);
                    let laid = drawn(&part, &layers);
                    let [left, top, right, bottom] =
                        [part.left, part.top, part.right, part.bottom].map(on_grid);
                    let (fl, ft) = (left.floor(), top.floor());
                    let own = Shape {
                        left: left - fl,
                        top: top - ft,
                        right: right - fl,
                        bottom: bottom - ft,
                        ..part
                    };
                    let grid = Grid::of(&own, &layers, Over::default());
                    assert!(grid.is_some(), "{}: too large", case.name);
                    let Some(grid) = grid else { continue };
                    let (fl, ft) = (fl as i32, ft as i32);
                    for y in grid.top..grid.bottom {
                        for x in grid.left..grid.right {
                            let got = laid.get(&(x + fl, y + ft)).copied().unwrap_or(CLEAR);
                            assert_eq!(
                                got,
                                grid.at(x, y),
                                "{} at {scale}, {size:?}: ({}, {})",
                                case.name,
                                x + fl,
                                y + ft
                            );
                        }
                    }
                    let outside = laid.keys().filter(|(x, y)| {
                        !(grid.left..grid.right).contains(&(x - fl))
                            || !(grid.top..grid.bottom).contains(&(y - ft))
                    });
                    assert_eq!(outside.count(), 0, "{} drawn off its canvas", case.name);
                }
            }
        }
    }
}

/// KDE's set, S §4's cases, at 1, 1.25 and 2, fits in half the cache's
/// bound; the size is printed.
#[test]
fn kde_set_fits_the_cache() {
    let held = || {
        CACHE.with(|cache| {
            let cache = cache.borrow();
            (cache.entries.len(), cache.bytes())
        })
    };
    for scale in [1.0, 1.25, 2.0] {
        let before = held().1;
        for case in kde_cases() {
            let at = (margin(&case), margin(&case));
            let (part, layers) = physical(&case, at, (case.width, case.height), scale);
            assert_eq!(draw(&part, &layers, Over::default(), |_| {}), Ok(()));
        }
        println!("KDE's set at {scale}: {} bytes", held().1 - before);
    }
    let (entries, bytes) = held();
    println!("KDE's set at 1, 1.25 and 2: {entries} entries, {bytes} bytes");
    assert_eq!(entries, 24);
    assert!(bytes < CACHE_BOUND / 2, "{bytes} bytes");
}

/// Where the cache is borrowed already, the cells are computed and not
/// kept, and they are the cells the cache keeps.
#[test]
fn reentrant_borrow_computes_uncached() {
    let case = &kde_cases()[0];
    let at = (margin(case), margin(case));
    let (part, layers) = physical(case, at, (case.width, case.height), 1.25);
    let uncached = CACHE.with(|cache| {
        let _held = cache.borrow_mut();
        drawn(&part, &layers)
    });
    assert_eq!(CACHE.with(|cache| cache.borrow().entries.len()), 0);
    assert!(!uncached.is_empty());
    assert_eq!(uncached, drawn(&part, &layers));
    assert_eq!(CACHE.with(|cache| cache.borrow().entries.len()), 1);
}

/// Cells of `count` rectangles.
fn slices_of(count: usize) -> Slices {
    let cells = Cells {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
        rgba: [0, 0, 0, 255],
    };
    Slices::Whole(vec![cells; count])
}

/// Past the bound the least recently used entry goes first; the entry used
/// last stays, even where it alone is larger than the bound.
#[test]
fn lru_keeps_the_entry_in_use() {
    let per_cell = size_of::<Cells>();
    let third = CACHE_BOUND / 3 / per_cell;
    let mut cache = Cache::default();
    let mut made = 0;
    let mut get = |cache: &mut Cache, key: u64, count: usize| {
        cache.get(vec![key], || {
            made += 1;
            Some(slices_of(count))
        });
    };
    get(&mut cache, 1, third);
    get(&mut cache, 2, third);
    get(&mut cache, 1, third);
    get(&mut cache, 3, third);
    let keys = |cache: &Cache| {
        let mut keys: Vec<u64> = cache.entries.keys().flatten().copied().collect();
        keys.sort_unstable();
        keys
    };
    assert_eq!(keys(&cache), [1, 3], "2 was used least recently");
    get(&mut cache, 4, 2 * CACHE_BOUND / per_cell);
    assert_eq!(keys(&cache), [4], "the entry in use stays");
    get(&mut cache, 4, 1);
    assert_eq!(made, 4, "a kept entry is not computed again");
}

/// The cache's entries on this thread.
fn entries() -> usize {
    CACHE.with(|cache| cache.borrow().entries.len())
}

/// `x` logical at `scale` as the painter computes it: an `f32` place
/// times an `f32` scale, in `f64`.
fn painted(x: i32, scale: f32) -> f64 {
    f64::from(x as f32) * f64::from(scale)
}

/// At 1.2 and 1.3 a box 100 wide at each of 1900 whole logical places,
/// its right edge at 2000 at the most, keys one entry for each place
/// between two pixels its edges take (5 at 1.2, 10 at 1.3), not one for
/// each place: the noise of `f32` places is rounded away before the key.
#[test]
fn boxes_at_whole_places_share_their_entries() {
    let case = &kde_cases()[2];
    for (scale, places) in [(1.2_f32, 5), (1.3, 10)] {
        let before = entries();
        let s = f64::from(scale);
        for x in 0..1900 {
            let left = painted(x, scale);
            let part = Shape {
                left,
                top: painted(40, scale),
                right: painted(x + 100, scale),
                bottom: painted(70, scale),
                radii: [case.radius * s; 4],
                continuous: false,
            };
            let layers: Vec<Layer> = case
                .layers
                .iter()
                .map(|l| Layer {
                    offset_y: l.offset_y * s,
                    ..*l
                })
                .collect();
            assert_eq!(draw(&part, &layers, Over::default(), |_| {}), Ok(()));
        }
        assert_eq!(entries() - before, places, "at {scale}");
    }
}

/// At 1.3 no whole place floors one pixel short over 2000 places, which
/// the `f32` product alone does at some of them.
#[test]
fn no_edge_floors_short_at_one_point_three() {
    let mut short = 0;
    for x in 0..2000_i32 {
        let exact = f64::from((x * 13).div_euclid(10));
        let v = painted(x, 1.3);
        short += usize::from(v.floor() < exact);
        assert_eq!(on_grid(v).floor(), exact, "x = {x}");
    }
    println!("the f32 product floors short at {short} of 2000 places");
    assert!(short > 0, "no noise left to round away");
}

/// A canvas at the cache's bound, the largest blur [`grid_bytes`] lets
/// through on a box with square corners and on one with corners of 5:
/// the vectors [`Grid::of`] holds at once, counted by their capacities,
/// take no more than the bound, and a blur a little larger is refused.
#[test]
fn a_canvas_at_the_bound_holds_at_most_the_bound() {
    for radius in [0.0, 5.0] {
        let part = Shape {
            left: 0.0,
            top: 0.0,
            right: 40.0,
            bottom: 30.0,
            radii: [radius; 4],
            continuous: false,
        };
        let layer = |blur: f64| [black(0.0, 4.0, blur, 0.0, 0.3)];
        let (mut fitting, mut over) = (0.0_f64, 4000.0_f64);
        while over - fitting > 0.01 {
            let blur = (fitting + over) / 2.0;
            if grid_bytes(&part, &layer(blur)) <= CACHE_BOUND as f64 {
                fitting = blur;
            } else {
                over = blur;
            }
        }
        PEAK_BYTES.set(0);
        assert!(
            Grid::of(&part, &layer(fitting), Over::default()).is_some(),
            "radius {radius}: blur {fitting} refused"
        );
        let peak = PEAK_BYTES.get();
        println!("radius {radius}: blur {fitting:.2} holds {peak} bytes at the most");
        assert!(
            peak > CACHE_BOUND / 2,
            "radius {radius}: {peak} is no canvas at the bound"
        );
        assert!(peak <= CACHE_BOUND, "radius {radius}: {peak} bytes");
        assert!(Grid::of(&part, &layer(over), Over::default()).is_none());
    }
}

/// Two layers of blur 0.1 on corners of radius 25: with square corners
/// they would fit the bound, but the corners' tables take more, so
/// [`fits`] with the stated radii refuses them, as drawing them on a box
/// that holds those corners does.
#[test]
fn fits_counts_the_stated_radii() {
    let layers = [
        black(0.0, 1.0, 0.1, 0.0, 0.3),
        black(0.0, 2.0, 0.1, 0.0, 0.3),
    ];
    assert!(fits(&layers, [0.0; 4]));
    assert!(!fits(&layers, [25.0; 4]));
    let part = Shape {
        left: 10.0,
        top: 10.0,
        right: 70.0,
        bottom: 70.0,
        radii: [25.0; 4],
        continuous: false,
    };
    assert_eq!(draw(&part, &layers, Over::default(), |_| {}), Err(TooLarge));
}

/// A shadow whose cells exceed the cache's bound is not drawn and nothing
/// is kept: a blur of 2000 and of 1e9 and an offset of 1e9 at scale 1,
/// which [`fits`] refuses too, and KDE's popover (K11) at scale 1e6.
#[test]
fn a_shadow_past_the_bound_is_not_drawn() {
    let part = Shape {
        left: 10.0,
        top: 10.0,
        right: 310.0,
        bottom: 210.0,
        radii: [5.0; 4],
        continuous: false,
    };
    for layer in [
        black(0.0, 4.0, 2000.0, 0.0, 0.3),
        black(0.0, 4.0, 1e9, 0.0, 0.3),
        black(1e9, 4.0, 4.2, 0.0, 0.3),
    ] {
        assert!(!fits(&[layer], part.radii), "{layer:?}");
        let before = entries();
        let mut emitted = 0;
        assert_eq!(
            draw(&part, &[layer], Over::default(), |_| emitted += 1),
            Err(TooLarge)
        );
        assert_eq!((emitted, entries()), (0, before), "{layer:?}");
    }
    let k11 = kde_cases()
        .into_iter()
        .find(|case| case.name.starts_with("K11"));
    assert!(
        k11.as_ref()
            .is_some_and(|case| fits(&case.layers, [case.radius; 4]))
    );
    let Some(k11) = k11 else { return };
    let (huge, layers) = physical(
        &Case {
            name: "K11 at 1e6".to_owned(),
            width: 300.0,
            height: 200.0,
            radius: 5.0,
            layers: k11.layers,
        },
        (24.0, 24.0),
        (300.0, 200.0),
        1e6,
    );
    let mut emitted = 0;
    assert_eq!(
        draw(&huge, &layers, Over::default(), |_| emitted += 1),
        Err(TooLarge)
    );
    assert_eq!(emitted, 0);
    let (mut fitting, mut over) = (0.0_f64, 2000.0_f64);
    while over - fitting > 0.5 {
        let blur = (fitting + over) / 2.0;
        if fits(&[black(0.0, 0.0, blur, 0.0, 0.3)], [0.0; 4]) {
            fitting = blur;
        } else {
            over = blur;
        }
    }
    println!("the largest blur that fits at scale 1: {fitting:.1}");
    for case in kde_cases() {
        let largest = (4..=40)
            .map(|quarter| f64::from(quarter) / 4.0)
            .take_while(|&scale| {
                let (part, layers) = physical(&case, (0.0, 0.0), (1.0, 1.0), scale);
                fits(&layers, part.radii)
            })
            .last();
        println!("{} fits up to scale {largest:?}", case.name);
    }
    let k6 = &kde_cases()[1];
    assert!(fits(&k6.layers, [k6.radius; 4]), "K6 fits at scale 1");
}

/// The pixels of the bottom edge's row of KDE's menu (K1) off the grid at
/// 1.25, away from its corners, under no fill, a fill of alpha 0.5 and an
/// opaque fill: the cell with the fill laid over it by the share `c` the
/// box covers equals the area mix within one step: `f·c + a·(1 − c)`
/// under a fill of alpha `f`, `a·(1 − c)` under none, `a` the reference's
/// layers uncut there. The reference leaves an edge pixel out, so `a` is
/// read from a box moved up by 3 px whose layers are moved down by as
/// much: the same layers, the pixel now outside the box.
#[test]
fn edge_pixels_mix_the_fill_and_the_shadow_by_area() {
    let case = &kde_cases()[0];
    let scale = 1.25;
    let at = margin(case);
    let (part, layers) = physical(case, (at + 0.3, at + 0.7), (case.width, case.height), scale);
    let row = part.bottom.floor();
    let c = part.bottom - row;
    assert!(c > 0.1 && c < 0.9, "the bottom edge crosses its row: {c}");
    let shift = 3.0;
    let moved = Shape {
        top: part.top - shift,
        bottom: part.bottom - shift,
        ..part
    };
    let moved_layers: Vec<Layer> = layers
        .iter()
        .map(|l| Layer {
            offset_y: l.offset_y + shift,
            ..*l
        })
        .collect();
    let reference = reference_of(&moved, &moved_layers);
    let y = row as i32;
    let xs = (part.left + part.radii[0] + 2.0) as i32..(part.right - part.radii[0] - 2.0) as i32;
    let mut worst = 0.0_f64;
    for under in [None, Some(0.5), Some(1.0)] {
        let cells = drawn_under(&part, &layers, under);
        for x in xs.clone() {
            let a = reference_cell(&reference, &moved_layers, x, y).map(|cell| cell[3] / 255.0);
            assert!(a.is_some(), "({x}, {y}) is outside the moved box");
            let Some(a) = a else { continue };
            let drawn = f64::from(cells.get(&(x, y)).copied().unwrap_or(CLEAR)[3]) / 255.0;
            let (shown, want) = match under {
                Some(f) => (f * c + drawn * (1.0 - c * f), f * c + a * (1.0 - c)),
                None => (drawn, a * (1.0 - c)),
            };
            let off = (shown - want).abs() * 255.0;
            worst = worst.max(off);
            assert!(
                off <= 1.0,
                "{under:?} at ({x}, {y}): {shown} against {want}"
            );
        }
    }
    println!("the edge row within {worst:.3} steps of the area mix");
}

/// Blurs on each side of [`FINE`], and on to K11's 4.2: each layer's
/// coverage outside a box of radius 5 at 1, 1.25 and 2 against the
/// reference's, unrounded; the largest difference is printed, and it lies
/// far below a step.
#[test]
fn blurs_on_each_side_of_fine_meet_the_reference() {
    let mut worst = 0.0_f64;
    for blur in [0.03, 0.04, 0.05, 0.06, 0.1, 0.5, 1.0, 2.0, 4.2] {
        for scale in [1.0, 1.25, 2.0] {
            let case = Case {
                name: format!("blur {blur}"),
                width: 60.0,
                height: 40.0,
                radius: 5.0,
                layers: vec![black(0.0, 1.0, blur, 0.0, 1.0)],
            };
            let (part, layers) = physical(&case, (8.3, 8.7), (60.0, 40.0), scale);
            let reference = reference_of(&part, &layers);
            let fitted = part.fitted();
            let casts: Vec<Cast> = layers.iter().map(|l| Cast::of(&fitted, l)).collect();
            let [left, top, right, bottom] = canvas(&fitted, &casts);
            let columns: Vec<i32> = (left as i32..right as i32).collect();
            let rows: Vec<i32> = (top as i32..bottom as i32).collect();
            for cast in &casts {
                let coverage = cast.coverage(&columns, &rows);
                let pixels = rows
                    .iter()
                    .flat_map(|&y| columns.iter().map(move |&x| (x, y)));
                for ((x, y), got) in pixels.zip(coverage) {
                    if reference.place(x, y) != reference::Place::Outside {
                        continue;
                    }
                    if let Some(want) = reference.alphas(x, y).and_then(|a| a.first().copied()) {
                        worst = worst.max((got - want).abs());
                    }
                }
            }
        }
    }
    println!(
        "coverage within {worst:.2e} of the reference's, {:.4} step",
        worst * 255.0
    );
    assert!(worst * 255.0 < 0.01, "{worst}");
}

/// A square part's fill and its line on each side, or a ring round it, at
/// places across physical pixels: the cells [`draw_own`] lays out, nine-slice
/// or whole, hold each pixel once, in the colour of every pass laid source
/// over on those before it by the share of the pixel it covers, each pixel
/// computed on its own; nothing beyond the shapes.
#[test]
fn own_cells_equal_each_pixel_laid_alone() {
    let rect = |left: f64, top: f64, right: f64, bottom: f64| Shape {
        left,
        top,
        right,
        bottom,
        radii: [0.0; 4],
        continuous: false,
    };
    let (fill, line) = ([0.94, 0.94, 0.95, 1.0], [0.4, 0.5, 0.6, 0.7]);
    let mut cases: Vec<Vec<Pass>> = Vec::new();
    for (x, y, w, h, band) in [
        (12.375, 7.625, 40.25, 21.75, 1.25),
        (3.0, 4.0, 30.0, 10.0, 2.0),
        (5.5, 5.25, 3.5, 2.75, 1.5),
        (0.625, 0.625, 61.125, 30.125, 0.75),
    ] {
        let outer = rect(x, y, x + w, y + h);
        let inner = rect(x + band, y + band, x + w - band, y + h - band);
        cases.push(vec![
            Pass {
                shape: inner,
                hole: None,
                rgba: fill,
                qt: None,
            },
            Pass {
                shape: outer,
                hole: Some(inner),
                rgba: line,
                qt: None,
            },
        ]);
        let sides = [
            rect(x, y, x + w, y + band),
            rect(x + w - band, y + band, x + w, y + h - band),
            rect(x, y + h - band, x + w, y + h),
            rect(x, y + band, x + band, y + h - band),
        ];
        let mut passes = vec![Pass {
            shape: outer,
            hole: None,
            rgba: fill,
            qt: None,
        }];
        passes.extend(sides.map(|shape| Pass {
            shape,
            hole: None,
            rgba: line,
            qt: None,
        }));
        cases.push(passes);
    }
    for passes in &cases {
        let mut laid: HashMap<(i32, i32), Rgba> = HashMap::new();
        let mut twice = Vec::new();
        let drawn = draw_own(passes, |cells| {
            for y in cells.y..cells.y + cells.height {
                for x in cells.x..cells.x + cells.width {
                    if laid.insert((x, y), cells.rgba).is_some() {
                        twice.push((x, y));
                    }
                }
            }
        });
        assert_eq!(drawn, Ok(()));
        assert!(twice.is_empty(), "laid twice: {twice:?}");
        let mut wrong = Vec::new();
        for y in -2..40 {
            for x in -2..80 {
                let (px, py) = (f64::from(x), f64::from(y));
                let mut under = [0.0; 4];
                for pass in passes {
                    let on = pass.laid(px, py);
                    let open = 1.0 - on[3];
                    for (under, on) in under.iter_mut().zip(on) {
                        *under = on + *under * open;
                    }
                }
                let want = rounded(under);
                let got = laid.get(&(x, y)).copied().unwrap_or(CLEAR);
                if got != want {
                    wrong.push((x, y, got, want));
                }
            }
        }
        assert!(wrong.is_empty(), "{:?}", &wrong[..wrong.len().min(6)]);
    }
}
