//! The continuous corner drawn: macOS 26's outer shadows round it, the
//! part's line their first layer, and a pill's fill and line, each compared
//! with the curve summed line by line here, by none of the mesh's own sums.

use std::collections::HashMap;
use std::sync::Arc;

use gpui::{AppContext as _, Context, HeadlessAppContext, NoopTextSystem, Render, canvas, size};
use native_theme::{Color, PartStated, PartStyle, ShadowLayer, StrokeAlign};

use super::super::*;
use super::{BOUND, black, part_of};

/// How many lines a row of pixels is summed by.
const LINES: usize = 256;

/// A box in device pixels, left, top, right, bottom, and the radius of its
/// continuous corners.
#[derive(Clone, Copy)]
struct Curved {
    sides: [f64; 4],
    radius: f64,
}

impl Curved {
    /// Moved by `down` and grown by `by`, its corners with it.
    fn grown(self, by: f64, down: f64) -> Self {
        let [l, t, r, b] = self.sides;
        Self {
            sides: [l - by, t - by + down, r + by, b + by + down],
            radius: self.radius + by,
        }
    }

    /// How long its outline is.
    fn length(self) -> f64 {
        let [l, t, r, b] = self.sides;
        let edge = self.corner_edge();
        let curved: f64 = edge
            .iter()
            .zip(edge.iter().skip(1))
            .map(|([x0, y0], [x1, y1])| (x1 - x0).hypot(y1 - y0))
            .sum();
        let (along, down) = match (edge.first(), edge.last()) {
            (Some([along, _]), Some([_, down])) => (*along, *down),
            _ => (0.0, 0.0),
        };
        4.0 * curved + 2.0 * (r - l - 2.0 * along) + 2.0 * (b - t - 2.0 * down)
    }

    /// The points of a corner's curve, from its end on the top or bottom edge
    /// to its end on the left or right one, as their distances from the box's
    /// corner across and down.
    fn corner_edge(self) -> Vec<[f64; 2]> {
        let [l, t, r, b] = self.sides;
        let size = [(r - l) as f32, (b - t) as f32];
        let corner = curve::corner(self.radius as f32, size).map(|at| at.map(f64::from));
        let mut edge: Vec<[f64; 2]> = Vec::new();
        for first in [0, 3, 6] {
            for step in 0..=1024 {
                let t = f64::from(step) / 1024.0;
                let s = 1.0 - t;
                let weights = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
                edge.push([0, 1].map(|axis| {
                    weights
                        .iter()
                        .zip(&corner[first..])
                        .map(|(weight, point)| weight * point[axis])
                        .sum()
                }));
            }
        }
        edge
    }

    /// The share of each pixel of `columns` by `rows` it covers, row by row.
    fn cover(self, columns: (i32, i32), rows: (i32, i32)) -> Vec<Vec<f64>> {
        let [l, t, r, b] = self.sides;
        let edge = self.corner_edge();
        let inset = |depth: f64| {
            let after = edge.partition_point(|[_, down]| *down < depth);
            match (edge.get(after.wrapping_sub(1)), edge.get(after)) {
                (Some([x0, y0]), Some([x1, y1])) => x0 + (x1 - x0) * (depth - y0) / (y1 - y0),
                (None, Some([x, _])) => *x,
                _ => 0.0,
            }
        };
        (rows.0..rows.1)
            .map(|y| {
                let (from, to) = (f64::from(y).max(t), f64::from(y + 1).min(b));
                let mut row = vec![0.0; columns.1.abs_diff(columns.0) as usize];
                if to <= from {
                    return row;
                }
                let height = (to - from) / LINES as f64;
                for line in 0..LINES {
                    let at = from + height * (line as f64 + 0.5);
                    let inside = inset((at - t).min(b - at));
                    for (share, x) in row.iter_mut().zip(columns.0..) {
                        let (left, right) = (f64::from(x), f64::from(x + 1));
                        let across = right.min(r - inside) - left.max(l + inside);
                        *share += across.max(0.0) * height;
                    }
                }
                row
            })
            .collect()
    }
}

/// `cells` blurred by a Gaussian of `sigma` cells, 4 or more: along the
/// rows, then down them.
fn blurred(cells: Vec<Vec<f64>>, sigma: f64) -> Vec<Vec<f64>> {
    let reach = (5.0 * sigma).ceil() as usize;
    let mut kernel: Vec<f64> = (0..=2 * reach)
        .map(|k| {
            let off = k as f64 - reach as f64;
            (-off * off / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let all: f64 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= all);
    let along = |cells: Vec<Vec<f64>>| -> Vec<Vec<f64>> {
        cells
            .iter()
            .map(|row| {
                (0..row.len())
                    .map(|x| {
                        kernel
                            .iter()
                            .enumerate()
                            .filter_map(|(k, w)| {
                                Some(w * row.get((x + k).checked_sub(reach)?).copied()?)
                            })
                            .sum()
                    })
                    .collect()
            })
            .collect()
    };
    let turned = |cells: Vec<Vec<f64>>| -> Vec<Vec<f64>> {
        let width = cells.first().map_or(0, Vec::len);
        (0..width)
            .map(|x| cells.iter().map(|row| row[x]).collect())
            .collect()
    };
    turned(along(turned(along(cells))))
}

/// macOS 26's outer shadows, the front layer first: the line round the part
/// of alpha `line`, 1 wide and not blurred, over one black layer.
fn lined(line: f32, blur: f32, down: f32, alpha: f32) -> Vec<ShadowLayer> {
    vec![
        black(0.0, 0.0, 0.0, 1.0, line),
        black(0.0, down, blur, 0.0, alpha),
    ]
}

/// A box `width` by `height` with corners of `radius`, off the device grid.
fn placed(width: f32, height: f32, radius: f32) -> RoundBox {
    let bounds = Bounds::new(point(px(0.3), px(0.7)), size(px(width), px(height)));
    RoundBox::new(bounds, [radius; 4], false).curving(true)
}

/// The alpha of every device pixel of `columns` by `rows` that the mesh of
/// `layers` round `part` paints at `scale`, row by row.
fn meshed(
    part: RoundBox,
    layers: &[ShadowLayer],
    scale: f32,
    columns: (i32, i32),
    rows: (i32, i32),
) -> Vec<Vec<f64>> {
    let all = Bounds::new(point(px(-1e4), px(-1e4)), size(px(2e4), px(2e4)));
    let (patches, [ox, oy]) =
        outer_mesh(part, &outer_layers(layers, scale), None, scale, all).expect("a mesh");
    let mut out: HashMap<(i32, i32), f32> = HashMap::new();
    for patch in patches {
        for y in patch.y0..patch.y1 {
            for x in patch.x0..patch.x1 {
                out.insert((x + ox as i32, y + oy as i32), patch.color[3]);
            }
        }
    }
    (rows.0..rows.1)
        .map(|y| {
            (columns.0..columns.1)
                .map(|x| out.get(&(x, y)).copied().map_or(0.0, f64::from))
                .collect()
        })
        .collect()
}

/// The worst difference, in steps of 255, between two fields.
fn worst(one: &[Vec<f64>], other: &[Vec<f64>]) -> f64 {
    one.iter()
        .flatten()
        .zip(other.iter().flatten())
        .map(|(a, b)| (a - b).abs() * 255.0)
        .fold(0.0, f64::max)
}

/// macOS 26's shadows (`fits.md` S15, S18 and S20, dark, whose first layer is
/// the part's line, drawn as a shadow spread by 1) round continuous corners
/// of 16 to 26, and round the pills of 80 by 28, 18 by 18 and 80 by 24,
/// within one step of 255 of the curve summed line by line, at 1, 1.25 and 2
/// device pixels a pixel. The same layers round the circle of the radius,
/// as they were before, leave a pixel beside the corner up to 89 steps off
/// at a radius of 26.
#[test]
fn outer_shadows_follow_a_continuous_corner() {
    let window = || lined(0.93, 40.0, 18.0, 0.7);
    let menu = || lined(0.83, 16.0, 4.0, 0.31);
    let tooltip = || lined(0.45, 8.0, 2.0, 0.25);
    let scales = [1.0, 1.25, 2.0];
    let mut cases = vec![
        ("window", placed(120.0, 90.0, 26.0), window(), 1.0),
        ("menu", placed(120.0, 90.0, 16.0), menu(), 1.0),
    ];
    for scale in scales {
        cases.extend([
            ("menu", placed(120.0, 90.0, 26.0), menu(), scale),
            ("80x28", placed(80.0, 28.0, 14.0), tooltip(), scale),
            ("18x18", placed(18.0, 18.0, 9.0), tooltip(), scale),
            ("80x24", placed(80.0, 24.0, 12.0), tooltip(), scale),
        ]);
    }
    for (name, part, layers, scale) in cases {
        let s = f64::from(scale);
        let of = part.device(scale, [0.0; 2]);
        let own = Curved {
            sides: [of.left, of.top, of.right, of.bottom],
            radius: of.radii[0][0],
        };
        // Five standard deviations and the layer's own offset round the part.
        let room = layers
            .iter()
            .map(|l| f64::from(l.blur * 2.5 + l.offset_y + l.spread) * s)
            .fold(0.0, f64::max)
            .ceil() as i32
            + 3;
        let columns = (-room, of.right.ceil() as i32 + room);
        let rows = (-room, of.bottom.ceil() as i32 + room);
        let part_share = own.cover(columns, rows);
        let mut want = part_share
            .iter()
            .map(|row| vec![0.0; row.len()])
            .collect::<Vec<_>>();
        for layer in layers.iter().rev() {
            let shape = own.grown(f64::from(layer.spread) * s, f64::from(layer.offset_y) * s);
            let sigma = f64::from(layer.blur) / 2.0 * s;
            let mut share = shape.cover(columns, rows);
            if sigma > 0.0 {
                share = blurred(share, sigma);
            }
            for (out, share) in want.iter_mut().flatten().zip(share.iter().flatten()) {
                let a = f64::from(layer.color.a) * share;
                *out = a + *out * (1.0 - a);
            }
        }
        for (out, inside) in want.iter_mut().flatten().zip(part_share.iter().flatten()) {
            *out *= 1.0 - inside;
        }
        let drawn = meshed(part, &layers, scale, columns, rows);
        let off = worst(&drawn, &want);
        eprintln!("{name}, {} at {scale}: {off:.2} steps", own.radius / s);
        assert!(off <= BOUND, "{name} at {scale}: {off} steps");
        if name == "menu" {
            let circle = meshed(part.curving(false), &layers, scale, columns, rows);
            let off = worst(&circle, &want);
            assert!(off > 20.0, "{name} at {scale}: a circle is {off} steps off");
        }
    }
}

/// A box with continuous corners and the same box with circular ones keep a
/// mesh each: a key without the curve would give one the other's.
#[test]
fn a_curve_and_a_circle_have_a_mesh_each() {
    let layers = lined(0.5, 9.0, 3.0, 0.2);
    let part = placed(140.0, 77.0, 17.0);
    let made = |part| {
        let all = Bounds::new(point(px(-1e4), px(-1e4)), size(px(2e4), px(2e4)));
        outer_mesh(part, &outer_layers(&layers, 1.0), None, 1.0, all).ok()
    };
    let before = mesh::built();
    let curved = made(part);
    let circle = made(part.curving(false));
    assert!(curved.is_some() && curved != circle);
    assert_eq!(made(part), curved);
    assert_eq!(mesh::built() - before, 2);
}

/// A white window with a part drawn on it at the window's corner, 4 in.
struct Alone {
    part: PartStyle,
    width: f32,
    height: f32,
}

impl Render for Alone {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let frame = PartFrame::new(&self.part, "test").expect("the part maps");
        let bounds = Bounds::new(
            point(px(4.0), px(4.0)),
            size(px(self.width), px(self.height)),
        );
        div().size_full().bg(gpui::white()).child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| frame.paint_at(bounds, window),
            )
            .size_full(),
        )
    }
}

/// How dark every pixel of the window is that [`Alone`] draws `part` in at
/// `scale`, row by row.
fn drawn(part: PartStyle, width: f32, height: f32, scale: f32) -> Vec<Vec<f64>> {
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(NoopTextSystem),
        Arc::new(()),
        gpui::platform::current_headless_renderer,
    );
    let handle = cx
        .open_window(size(px(width + 8.0), px(height + 8.0)), move |_, cx| {
            cx.new(|_| Alone {
                part,
                width,
                height,
            })
        })
        .expect("a headless window");
    cx.simulate_window_scale_factor_change(handle.into(), scale);
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .expect("a drawn frame");
    let image = cx
        .capture_screenshot(handle.into())
        .expect("the headless renderer needs a GPU adapter; NT_NO_GPU=1 skips this test");
    let (width, height) = image.dimensions();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| 1.0 - f64::from(image.get_pixel(x, y).0[0]) / 255.0)
                .collect()
        })
        .collect()
}

/// A pill with continuous corners is drawn: macOS 26's large push button,
/// 80 by 28 with a radius of 14, a round button of 18 and a segment of 80 by
/// 24. Its fill has the ink of the curve's own area, within a hundredth, each
/// pixel within a quarter of what the curve covers: gpui estimates a path's
/// share of a pixel from the rays through its centre (`shaders.wgsl`,
/// `fs_path_tile`), which computed for these three is up to 31 steps of 255
/// off in one pixel and 0.3 % in all. Its line of 1 is its centre line
/// stroked ([`Look::stroked`]), so its area is that line's length by 1,
/// whatever the curve: it has that ink, within a hundredth. Computed for the
/// round button at 1, gpui's estimate alone is 0.4 % over it, and the area
/// itself is 0.5 % over the ring between the part's edge and the box 1 in,
/// whose inner curve is no parallel of its outer one; their edges lie within
/// 0.02 pixels of each other. With the curve run on past the middle of the
/// side a connector's outline met itself there and lost the fill.
#[test]
fn a_pill_with_continuous_corners_is_drawn() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    let black = Color::new(0.0, 0.0, 0.0, 1.0);
    for (width, height, radius) in [(80.0, 28.0, 14.0), (18.0, 18.0, 9.0), (80.0, 24.0, 12.0)] {
        for scale in [1.0_f32, 2.0] {
            let what = format!("{width} by {height} at {scale}");
            let s = f64::from(scale);
            let side = |v: f32| f64::from(v) * s;
            let own = Curved {
                sides: [side(4.0), side(4.0), side(4.0 + width), side(4.0 + height)],
                radius: side(radius),
            };
            let columns = (0, side(width + 8.0) as i32);
            let rows = (0, side(height + 8.0) as i32);
            let rounded = |mut part: PartStyle| {
                part.corners = native_theme::Corners::continuous(radius);
                part.stated |= PartStated::CORNERS;
                part
            };
            let fill = drawn(rounded(part_of(Some(black), None)), width, height, scale);
            let want = own.cover(columns, rows);
            let ink = |cells: &[Vec<f64>]| cells.iter().flatten().sum::<f64>();
            let off = worst(&fill, &want);
            assert!(off <= 255.0 / 4.0, "{what}: the fill is {off} steps off");
            let (filled, whole) = (ink(&fill), ink(&want));
            assert!(
                (filled / whole - 1.0).abs() < 0.01,
                "{what}: the fill has {filled} of {whole} pixels' ink"
            );

            let line = rounded(part_of(None, Some((1.0, black, StrokeAlign::Inside))));
            let line = drawn(line, width, height, scale);
            let stroked = own.grown(-s / 2.0, 0.0).length() * s;
            let inked = ink(&line);
            assert!(
                (inked / stroked - 1.0).abs() < 0.01,
                "{what}: the line has {inked} of {stroked} pixels' ink"
            );
        }
    }
}

/// Lines and how many device pixels wide gpui draws each, by scale.
const WIDE: [(f32, [(f32, f32); 2]); 3] = [
    (1.25, [(1.0, 1.0), (2.0, 2.0)]),
    (1.5, [(1.0, 1.0), (2.0, 3.0)]),
    (1.75, [(1.0, 2.0), (2.0, 3.0)]),
];

/// Wherever a part with continuous corners stands, its line lies on whole
/// device pixels, from the part's rounded edge in, as many as gpui draws a
/// quad's border in. Stroked at its stated width, a line of 1 was 1.25
/// pixels wide at 1.25, its inner row a grey one.
#[test]
fn a_line_beside_a_continuous_corner_lies_on_whole_pixels() {
    let black = Color::new(0.0, 0.0, 0.0, 1.0);
    for (scale, lines) in WIDE {
        for (stated, wide) in lines {
            let mut part = part_of(None, Some((stated, black, StrokeAlign::Inside)));
            part.corners = native_theme::Corners::continuous(8.0);
            part.stated |= PartStated::CORNERS;
            let look = Look::of(&part, "test").expect("the part maps");
            let ring = look.ring().expect("one line round the part");
            for step in 0..20_u8 {
                let at = f32::from(step) * 0.37;
                let bounds = Bounds::new(point(px(at), px(at)), size(px(80.0), px(28.0)));
                let (path, width) = look.stroked(&ring, bounds, scale);
                let what = format!("{stated} at {at}, x {scale}");
                assert!((width * scale - wide).abs() < 1e-3, "{what}: {width} wide");
                let edge = snapped(bounds, scale);
                let outer = [path.left - width / 2.0, path.top - width / 2.0];
                let from = [edge.left(), edge.top()].map(f32::from);
                for (outer, from) in outer.into_iter().zip(from) {
                    assert!((outer - from).abs() < 1e-3, "{what}: {outer}, not {from}");
                }
            }
        }
    }
}

/// A black line inside a part with continuous corners of 8, `wide` on three
/// sides and `foot` at the bottom.
fn footed(wide: f32, foot: f32) -> PartStyle {
    let side = |width| native_theme::StrokeSide {
        width,
        paint: native_theme::Paint::Solid(Color::new(0.0, 0.0, 0.0, 1.0)),
    };
    let mut part = part_of(None, None);
    part.stroke = Stroke::sides(
        side(wide),
        side(wide),
        side(foot),
        side(wide),
        StrokeAlign::Inside,
    );
    part.corners = native_theme::Corners::continuous(8.0);
    part.stated |= PartStated::STROKE | PartStated::CORNERS;
    part
}

/// The widths of [`footed`]'s lines, and the device pixels of the foot and
/// of the others at 1, 1.25, 1.5 and 2.
const FOOTED: [([f32; 2], [[f32; 2]; 4]); 2] = [
    ([2.0, 1.0], [[1.0, 2.0], [1.0, 2.0], [1.0, 3.0], [2.0, 4.0]]),
    ([1.0, 2.0], [[2.0, 1.0], [2.0, 1.0], [3.0, 1.0], [4.0, 2.0]]),
];

/// Beside continuous corners a side thinner or thicker than the others is as
/// wide as itself: the line lies between the part's edge and that edge moved
/// in by each side's own device pixels. Stroked as wide as the three, a
/// foot of 1 beside sides of 2 was 2 wide.
#[test]
fn a_side_of_its_own_width_bounds_the_line_beside_a_continuous_corner() {
    for ([wide, foot], devices) in FOOTED {
        let look = Look::of(&footed(wide, foot), "test").expect("the part maps");
        let ring = look.ring().expect("one line round the part");
        for (scale, [low, other]) in [1.0_f32, 1.25, 1.5, 2.0].into_iter().zip(devices) {
            let bounds = Bounds::new(point(px(4.3), px(4.7)), size(px(80.0), px(28.0)));
            let (outer, inner) = look.banded(&ring, bounds, scale);
            let edge = snapped(bounds, scale);
            let sides = [outer.left, outer.top, outer.right, outer.bottom];
            assert_eq!(sides, sides_of(edge), "{wide}, {foot} x {scale}");
            let widths = [
                inner.top - outer.top,
                outer.right - inner.right,
                outer.bottom - inner.bottom,
                inner.left - outer.left,
            ];
            for (width, want) in widths.into_iter().zip([other, other, low, other]) {
                assert!(
                    (width * scale - want).abs() < 1e-3,
                    "{wide}, {foot} x {scale}: {widths:?}"
                );
            }
            assert!(inner.continuous && outer.continuous);
        }
    }
}

/// The same lines drawn: half way along the part, the foot is black on its
/// own rows alone, and the line along the top on its own.
#[test]
fn a_side_of_its_own_width_is_drawn_beside_a_continuous_corner() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    for ([wide, foot], devices) in FOOTED {
        for (scale, [low, other]) in [1.0_f32, 1.25, 1.5, 2.0].into_iter().zip(devices) {
            let image = drawn(footed(wide, foot), 80.0, 28.0, scale);
            let middle = (44.0 * scale) as usize;
            // The part stands 4 in and ends at 32, whole pixels at each of
            // the scales.
            let (first, end) = ((4.0 * scale) as usize, (32.0 * scale) as usize);
            for (row, pixels) in image.iter().enumerate() {
                let inked = (first..first + other as usize).contains(&row)
                    || (end - low as usize..end).contains(&row);
                let want = if inked { 1.0 } else { 0.0 };
                let ink = pixels[middle];
                assert!(
                    (ink - want).abs() * 255.0 <= 2.0 * BOUND,
                    "{wide}, {foot} x {scale}, row {row}: {ink}, not {want}"
                );
            }
        }
    }
}

/// The lines of [`WIDE`] drawn: half way along a panel's top edge, as many rows as
/// gpui draws a quad's border in are black and the next is white.
#[test]
fn a_line_beside_a_continuous_corner_is_drawn_sharp() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    let black = Color::new(0.0, 0.0, 0.0, 1.0);
    for (scale, lines) in WIDE {
        for (stated, wide) in lines {
            let mut part = part_of(None, Some((stated, black, StrokeAlign::Inside)));
            part.corners = native_theme::Corners::continuous(8.0);
            part.stated |= PartStated::CORNERS;
            let image = drawn(part, 80.0, 28.0, scale);
            let middle = (44.0 * scale) as usize;
            let column: Vec<f64> = image.iter().map(|row| row[middle]).collect();
            // The part stands 4 in, a whole pixel at each of the scales.
            let first = (4.0 * scale) as usize;
            for (row, ink) in column.iter().enumerate().take(first + 8) {
                let inked = row >= first && row < first + wide as usize;
                let want = if inked { 1.0 } else { 0.0 };
                assert!(
                    (ink - want).abs() * 255.0 <= 2.0 * BOUND,
                    "{stated} x {scale}, row {row}: {ink}, not {want}"
                );
            }
        }
    }
}
