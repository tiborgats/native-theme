//! The mesh's nine-slice and its cache (the G1 review's fixes, item 2; the
//! G5 G6 review's fixes, items 1 and 7).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::HashMap;

use super::*;

/// A black layer `(x, y, blur, spread, alpha)` of the model, in the device
/// pixels of `scale`.
fn black(scale: f64, (x, y, blur, spread, alpha): (f64, f64, f64, f64, f32)) -> MeshLayer {
    MeshLayer {
        growth: spread * scale,
        dx: x * scale,
        dy: y * scale,
        sigma: blur / 2.0 * scale,
        color: [0.0, 0.0, 0.0, alpha],
    }
}

/// KDE's menu (K1) and card (K13 and K14), the back layer first, in the
/// device pixels of `scale`: the layers of `frame/tests.rs`' `cases`.
fn kde_layers(scale: f64) -> [(&'static str, Vec<MeshLayer>); 2] {
    let grey = f32::from(0xe8_u8) / 255.0;
    [
        (
            "K1",
            vec![
                black(scale, (0.0, 2.0, 10.0, -2.0, 0.12)),
                black(scale, (0.0, 5.0, 20.0, -2.0, 0.22)),
            ],
        ),
        (
            "K13+K14",
            vec![
                MeshLayer {
                    color: [grey, grey, grey, 0.6],
                    ..black(scale, (0.0, 1.0, 0.0, 0.0, 0.0))
                },
                black(scale, (0.0, 2.0, 10.7, 0.0, 0.05)),
            ],
        ),
    ]
}

/// Every pixel `patches` paint, premultiplied.
fn painted(patches: &[Patch]) -> HashMap<(i32, i32), [f32; 4]> {
    let mut out = HashMap::new();
    for p in patches {
        let [r, g, b, a] = p.color;
        for y in p.y0..p.y1 {
            for x in p.x0..p.x1 {
                let earlier = out.insert((x, y), [r * a, g * a, b * a, a]);
                assert!(earlier.is_none(), "({x}, {y}) is painted once");
            }
        }
    }
    out
}

/// Every pixel of the mesh of `layers` round `part`, computed whole, with
/// no nine-slice and no cache, premultiplied.
fn whole(
    part: &DeviceBox,
    layers: &[MeshLayer],
    under: Option<f64>,
) -> HashMap<(i32, i32), [f32; 4]> {
    let region = region(part, layers, EVERYWHERE).expect("a region");
    let field = Field::of(part, layers, region).expect("within the bound");
    let mut out = HashMap::new();
    for y in field.y0..field.y1 {
        for x in field.x0..field.x1 {
            let (colour, cover) = field.at(x, y);
            let colour = colour.map(|channel| channel * kept(cover, under));
            if colour[3] > 0.0 {
                out.insert((x, y), colour);
            }
        }
    }
    out
}

/// The nine-slice laid out for a box of any size draws, pixel for pixel,
/// what the box computed whole draws, within two merges' tolerance: KDE's
/// menu and card at 1, 1.25 and 2 off the device grid, under no fill, a
/// fill of alpha 0.5 and an opaque one, with round corners, with quarter
/// ellipses of their own per corner and with continuous corners; and a line
/// drawn as a layer of no blur round continuous corners at the top alone,
/// whose curve a least box with room for those two alone cut short, 80 steps
/// of 255 off; each through the nine-slice.
#[test]
fn a_nine_slice_draws_what_the_whole_box_draws() {
    let tolerance = 2.0 * MERGE + 1e-6;
    for scale in [1.0, 1.25, 2.0] {
        let elliptic = [[3.5, 4.0], [5.0, 2.0], [4.0, 3.5], [2.0, 5.0]]
            .map(|radius: [f64; 2]| radius.map(|r| r * scale));
        let round = [16.0 * scale; 2];
        let lined = ("lined", vec![black(scale, (0.0, 0.0, 0.0, 1.0, 0.93))]);
        let cases = kde_layers(scale)
            .into_iter()
            .flat_map(|layers| {
                [
                    (layers.clone(), [[5.0 * scale; 2]; 4], false),
                    (layers.clone(), elliptic, false),
                    (layers, [round; 4], true),
                ]
            })
            .chain([(lined, [round, round, [0.0; 2], [0.0; 2]], true)]);
        for ((name, layers), radii, continuous) in cases {
            let part = DeviceBox {
                left: 3.3,
                top: 5.7,
                right: 3.3 + 300.0 * scale,
                bottom: 5.7 + 150.0 * scale,
                radii,
                continuous,
            };
            let before = built();
            for under in [None, Some(0.5), Some(1.0)] {
                let laid = mesh(&part, &layers, under, EVERYWHERE).expect("built");
                assert_eq!(built(), before + 1, "{name} at {scale}: one mesh");
                let snapped = DeviceBox {
                    left: on_grid(part.left),
                    top: on_grid(part.top),
                    right: on_grid(part.right),
                    bottom: on_grid(part.bottom),
                    ..part
                };
                let drawn = painted(&laid);
                let want = whole(&snapped, &layers, under.map(on_steps));
                let mut worst = 0.0_f64;
                for (at, w) in &want {
                    let d = drawn.get(at).copied().unwrap_or_default();
                    for (a, b) in d.iter().zip(w) {
                        worst = worst.max((f64::from(*a) - f64::from(*b)).abs());
                    }
                }
                for (at, d) in &drawn {
                    assert!(
                        want.contains_key(at) || d[3] <= MERGE as f32,
                        "{name} at {scale}, {under:?}: {at:?} painted, not in the whole mesh"
                    );
                }
                assert!(
                    worst <= tolerance,
                    "{name} at {scale}, {under:?}: {:.3} steps",
                    worst * 255.0
                );
            }
        }
    }
}

/// A box resized, or moved by whole device pixels, takes the mesh it took:
/// KDE's card from 300 to 340 wide and 40 places along a row build one; and
/// so does one that fades, each alpha of its fill from nothing to the whole
/// laid over the same mesh. Keyed by that alpha, each frame of a fade
/// computed a mesh of its own.
#[test]
fn a_resize_a_move_by_whole_pixels_and_a_fade_build_one_mesh() {
    let [_, (_, layers)] = kde_layers(1.0);
    let at = |x: f64, width: f64| device_box(x + 0.25, 10.5, width, 150.0, 5.0);
    let before = built();
    for width in 300..340 {
        mesh(&at(0.0, f64::from(width)), &layers, Some(0.5), EVERYWHERE).expect("built");
    }
    for x in 0..40 {
        mesh(&at(f64::from(x), 300.0), &layers, Some(0.5), EVERYWHERE).expect("built");
    }
    mesh(&at(0.0, 300.0), &layers, Some(0.5 + 1e-6), EVERYWHERE).expect("built");
    // The alpha on the row the card's foot, at 160.5, crosses.
    let foot = |under: f64| {
        let patches = mesh(&at(0.0, 300.0), &layers, Some(under), EVERYWHERE).ok()?;
        let on = |p: &&Patch| (p.x0..p.x1).contains(&150) && (p.y0..p.y1).contains(&160);
        patches.iter().find(on).map(|patch| patch.color[3])
    };
    let laid: Vec<Option<f32>> = (0..=20).map(|step| foot(f64::from(step) / 20.0)).collect();
    assert!(
        laid.iter().all(Option::is_some) && laid.windows(2).all(|pair| pair[0] < pair[1]),
        "the more lies over the edge, the more shadow is under it: {laid:?}"
    );
    assert_eq!(built() - before, 1, "one for every size, place and fade");
}

/// A box with rounded corners, in device pixels.
fn device_box(x: f64, y: f64, width: f64, height: f64, radius: f64) -> DeviceBox {
    DeviceBox {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
        radii: [[radius; 2]; 4],
        continuous: false,
    }
}

/// A box with corners of radii `[across, down]` each, quarter ellipses,
/// covers its area: the rectangle less `(1 − π/4)·a·b` per corner, summed
/// over its pixels, off the device grid; and blurred, each layer's share of
/// the pixels it reaches sums to the same area, the Gaussian's mass kept
/// (the cut's quadrature weighed along the arc across).
#[test]
fn an_elliptic_corner_covers_its_area() {
    let part = DeviceBox {
        left: 2.3,
        top: 4.6,
        right: 2.3 + 6.999,
        bottom: 4.6 + 30.999,
        radii: [[3.4995, 4.0]; 4],
        continuous: false,
    };
    let area = part.width() * part.height() - 4.0 * (1.0 - PI / 4.0) * 3.4995 * 4.0;
    let shared: f64 = (0..40)
        .flat_map(|y| (0..12).map(move |x| (x, y)))
        .map(|(x, y)| part.share(x, y))
        .sum();
    assert!((shared - area).abs() < 1e-9, "{shared} of {area}");
    for sigma in [0.0, 0.8, 3.0] {
        let layer = MeshLayer {
            growth: 0.0,
            dx: 0.0,
            dy: 0.0,
            sigma,
            color: [0.0, 0.0, 0.0, 1.0],
        };
        let [x0, y0, x1, y1] = region(&part, &[layer], EVERYWHERE)
            .expect("a region")
            .map(|edge| edge as i32);
        let coverage = Coverage::new(&layer.shape(&part), sigma, (x0, x1), (y0, y1));
        let mut sum = 0.0;
        for (row, y) in (y0..y1).enumerate() {
            for (column, x) in (x0..x1).enumerate() {
                let cut: f64 = coverage.corners.iter().filter_map(|c| c.at(x, y)).sum();
                sum += coverage.columns[column] * coverage.rows[row] - cut;
            }
        }
        // Within the error of `erf`'s approximation, 1.5e-7 a pixel, over
        // the thousands of pixels the blur reaches.
        assert!((sum - area).abs() < 1e-3, "blur {sigma}: {sum} of {area}");
    }
}

/// Patches of about `bytes` bytes.
fn slices_of(bytes: usize) -> Slices {
    let patch = Patch {
        x0: 0,
        y0: 0,
        x1: 1,
        y1: 1,
        color: [0.0; 4],
        cover: 0.0,
    };
    Slices::Whole(vec![patch; bytes / size_of::<Patch>()])
}

/// The frame drawn ends ([`frame_watch`]).
fn end_frame() {
    drop(frame_watch(0).expect("no frame end is out"));
}

/// A window that draws no more frames keeps its frame's end out, and
/// another window's frames still end: each window has its own watch (the
/// G11 G10 review, item 3).
#[test]
fn each_window_has_its_own_frame_end() {
    let idle = frame_watch(1);
    assert!(idle.is_some(), "window 1's frame end");
    let before = FRAME.with(Cell::get);
    // A frame asks for each part it casts a shadow of. An end made for the
    // asking and dropped would end the frame there and give out a second.
    for _ in 0..2 {
        assert!(frame_watch(1).is_none(), "one out for window 1");
    }
    assert!(watched(1), "and still out");
    assert_eq!(FRAME.with(Cell::get), before, "its frame goes on");
    let other = frame_watch(2);
    assert!(other.is_some(), "window 2's, while window 1's is out");
    drop(other);
    assert_eq!(
        FRAME.with(Cell::get),
        before.wrapping_add(1),
        "window 2's frame ended"
    );
    drop(idle);
    assert!(frame_watch(1).is_some(), "window 1's is given again");
}

/// A frame that drew more than [`BOUND`] keeps no more than that once it
/// ends (the G11 G10 review, item 3).
#[test]
fn a_frame_past_the_bound_is_trimmed_when_it_ends() {
    let quarter = BOUND / 4 - 1024;
    let kept_bytes = || MESHES.with(|meshes| meshes.borrow().bytes());
    for key in 0..6_u64 {
        let made = cached(vec![u64::MAX - key], || Some(slices_of(quarter)));
        assert!(made.is_some(), "{key} made");
    }
    assert!(kept_bytes() > BOUND, "the frame's own are all kept");
    let end = frame_watch(3);
    assert!(end.is_some(), "the frame's end");
    drop(end);
    assert!(kept_bytes() <= BOUND, "trimmed: {}", kept_bytes());
}

/// Past [`BOUND`], the cache drops the meshes drawn before the previous
/// frame first, then the previous frame's, the least recently drawn first,
/// and never one of the frame being drawn, which may hold more than the
/// bound.
#[test]
fn the_cache_drops_older_frames_first_and_never_the_frames_own() {
    // Four fit with what each entry adds; five do not.
    let quarter = BOUND / 4 - 1024;
    let mut cache = Cache::default();
    let get = |cache: &mut Cache, key: u64| {
        let mut made = false;
        cache.get(vec![key], || {
            made = true;
            Some(slices_of(quarter))
        });
        made
    };
    let kept = |cache: &Cache| {
        let mut kept: Vec<u64> = cache.entries.keys().flatten().copied().collect();
        kept.sort_unstable();
        kept
    };
    // Frame 1: five meshes, more than the bound, all kept.
    for key in 1..=5 {
        assert!(get(&mut cache, key), "{key} made");
    }
    assert_eq!(
        kept(&cache),
        vec![1, 2, 3, 4, 5],
        "the frame's own are kept"
    );
    end_frame();
    // Frame 2: 4 and 5 drawn again, from the cache.
    assert!(!get(&mut cache, 4) && !get(&mut cache, 5), "kept");
    end_frame();
    // Frame 3: 5 drawn again; 6 made: 1 and 2 (frame 1) go, the least
    // recently drawn first, till four fit.
    assert!(!get(&mut cache, 5), "kept");
    assert!(get(&mut cache, 6), "6 made");
    assert_eq!(kept(&cache), vec![3, 4, 5, 6], "frame 1's dropped first");
    // 7 drops 3, the last of frame 1; 8 then drops 4, the previous frame's.
    assert!(get(&mut cache, 7), "7 made");
    assert_eq!(kept(&cache), vec![4, 5, 6, 7], "frame 1's last");
    assert!(get(&mut cache, 8), "8 made");
    assert_eq!(kept(&cache), vec![5, 6, 7, 8], "then the previous frame's");
}

/// KDE's dialog (K12) and window (K6) at 900 by 580 and scale 2 keep their
/// shadow, which the count of 0.8.3's G1 (a cell per pixel) refused; a
/// round shadow, a circle of 360 px blurred by 180, is refused or within
/// the bound, its patches counted in bytes (the G5 G6 review's fixes, item
/// 1).
#[test]
fn large_parts_keep_their_shadow_and_a_round_one_stays_within_the_bound() {
    let scale = 2.0;
    for (name, layers) in [
        ("K12", vec![black(scale, (0.0, 1.0, 5.1, 0.0, 0.3))]),
        (
            "K6",
            vec![
                black(scale, (0.0, 6.0, 24.0, -3.0, 0.2)),
                black(scale, (0.0, 12.0, 48.0, -3.0, 0.8)),
            ],
        ),
    ] {
        let part = device_box(40.0, 40.0, 900.0 * scale, 580.0 * scale, 5.0 * scale);
        let patches = mesh(&part, &layers, Some(1.0), EVERYWHERE);
        assert!(
            patches.as_ref().is_ok_and(|p| !p.is_empty()),
            "{name} at 2 is drawn"
        );
    }
    let round = [black(1.0, (0.0, 0.0, 180.0, 0.0, 0.5))];
    let part = device_box(0.0, 0.0, 360.0, 360.0, 180.0);
    match mesh(&part, &round, None, EVERYWHERE) {
        Err(TooLarge) => {}
        Ok(patches) => assert!(
            patches.len() * size_of::<Patch>() <= BOUND / 2,
            "within the patches' budget"
        ),
    }
}

/// The strips' runs are paid from what the corners left of the budget: a
/// nine-slice whose four strips hold as many bytes of runs as is left is
/// made, one byte less left and it is not.
#[test]
fn the_strips_runs_count_in_the_budget() {
    let run = Run {
        from: 0,
        to: 1,
        color: [0.0, 0.0, 0.0, 0.5],
        cover: 0.0,
    };
    let strips = [vec![run; 3], vec![run; 2], vec![run], Vec::new()];
    let held = (6 * size_of::<Run>()) as f64;
    assert!(strips_fit(&strips, held), "as many bytes as are left");
    assert!(
        !strips_fit(&strips, held - 1.0),
        "one byte past what is left"
    );
    assert!(strips_fit(
        &[Vec::new(), Vec::new(), Vec::new(), Vec::new()],
        0.0
    ));
}
