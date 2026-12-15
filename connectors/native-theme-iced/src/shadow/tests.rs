use std::collections::HashMap;

use native_theme_test_fixtures::shadow as reference;

use super::*;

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
    let mut pixels = HashMap::new();
    draw(part, layers, |cells| {
        assert!(cells.width > 0 && cells.height > 0, "{cells:?}");
        for y in cells.y..cells.y + cells.height {
            for x in cells.x..cells.x + cells.width {
                let before = pixels.insert((x, y), cells.rgba);
                assert!(before.is_none(), "({x}, {y}) drawn twice");
            }
        }
    });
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
    let shadow = reference_of(&part, &layers);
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
            let least = cut_lines(phases, part.radii, &layers)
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
                    let fl = part.left.floor();
                    let ft = part.top.floor();
                    let own = Shape {
                        left: part.left - fl,
                        top: part.top - ft,
                        right: part.right - fl,
                        bottom: part.bottom - ft,
                        radii: part.radii,
                    };
                    let grid = Grid::of(&own, &layers);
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
            draw(&part, &layers, |_| {});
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
            slices_of(count)
        });
    };
    get(&mut cache, 1, third);
    get(&mut cache, 2, third);
    get(&mut cache, 1, third);
    get(&mut cache, 3, third);
    let keys = |cache: &Cache| {
        let mut keys: Vec<u64> = cache.entries.iter().flat_map(|e| e.key.clone()).collect();
        keys.sort_unstable();
        keys
    };
    assert_eq!(keys(&cache), [1, 3], "2 was used least recently");
    get(&mut cache, 4, 2 * CACHE_BOUND / per_cell);
    assert_eq!(keys(&cache), [4], "the entry in use stays");
    get(&mut cache, 4, 1);
    assert_eq!(made, 4, "a kept entry is not computed again");
}
