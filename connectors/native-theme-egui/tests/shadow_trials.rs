//! The trials O1 and O2 of 0.8.3 (spec, the egui part, "Open"; E10), made before any widget draws
//! a shadow. Each prints what it found; `--nocapture` shows it.
//!
//! O1: whether the pair `Frame::paint` writes for a frame with a shadow, `Shape::Vec([carrier,
//! box])` (`egui/src/containers/frame.rs`, `Frame::paint`), reaches a plugin's `output_hook` in
//! `FullOutput::shapes`, in a `Window`, a `Modal`, a `Popup` and a `Tooltip`, with a stated and
//! with a transparent carrier, while fading, and in a nested immediate viewport.
//!
//! O2: whether a mesh of coloured vertices, its rings round the part's outline and each vertex the
//! Gaussian's value at its place, read back as egui's renderers draw it (the triangles
//! interpolated at each pixel's centre, into 8 bits), stays within 1/255 of the formula
//! (`native_theme_test_fixtures::shadow`) at a corner whose radius is smaller than sigma: with the
//! rings 0.09 sigma apart it does, with them 0.18 apart it does not. The mesh's builder here is
//! the trial's; E10's `shadow_shape` can take it.

#![allow(clippy::print_stdout)]

use std::f64::consts::{FRAC_PI_2, PI, SQRT_2};
use std::sync::{Arc, Mutex};

use native_theme_egui::egui::{
    self, Color32, Context, FullOutput, Id, LayerId, Pos2, Rect, Shadow, Shape, Vec2,
    ViewportBuilder, ViewportId,
    epaint::{ClippedShape, Mesh, RectShape},
};
use native_theme_test_fixtures::shadow::{Layer, Place, RoundedBox, Shadow as Formula};

type TestResult = Result<(), Box<dyn std::error::Error>>;

// ---- O1 ------------------------------------------------------------------------------------------

/// Every `FullOutput::shapes` the output hook was given, in the order it was given them.
type Outputs = Arc<Mutex<Vec<Vec<ClippedShape>>>>;

/// A plugin that keeps the shapes of every output.
struct Recorder(Outputs);

impl egui::Plugin for Recorder {
    fn debug_name(&self) -> &'static str {
        "shadow trial recorder"
    }

    fn output_hook(&mut self, _ctx: &Context, output: &mut FullOutput) {
        if let Ok(mut outputs) = self.0.lock() {
            outputs.push(output.shapes.clone());
        }
    }
}

/// A carrier with a colour: test data, no platform's value.
const STATED: Shadow = Shadow {
    offset: [0, 2],
    blur: 8,
    spread: 1,
    color: Color32::from_black_alpha(60),
};

/// A transparent carrier: it paints nothing; its offset marks it.
const TRANSPARENT: Shadow = Shadow {
    offset: [3, 0],
    blur: 0,
    spread: 0,
    color: Color32::TRANSPARENT,
};

/// The containers of the trial.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Container {
    Window,
    Modal,
    Popup,
    Tooltip,
}

const CONTAINERS: [Container; 4] = [
    Container::Window,
    Container::Modal,
    Container::Popup,
    Container::Tooltip,
];

/// A pair found in one output: the carrier and the box after it.
#[derive(Clone, Debug)]
struct Pair {
    carrier: RectShape,
    frame: RectShape,
}

/// The pairs of `shapes`: each shape that is a `Shape::Vec` of two rectangles, the first being
/// `carrier`'s own rectangle for the second (`epaint::Shadow::as_shape`: the box moved by the
/// offset, grown by the spread, blurred by the blur), its colour `carrier`'s or faded from it.
fn pairs(shapes: &[ClippedShape], carrier: Shadow) -> Vec<Pair> {
    shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Vec(list) => match list.as_slice() {
                [Shape::Rect(c), Shape::Rect(f)] => Some(Pair {
                    carrier: c.clone(),
                    frame: f.clone(),
                }),
                _ => None,
            },
            _ => None,
        })
        .filter(|pair| carries(pair, carrier))
        .collect()
}

/// Whether `pair.carrier` is `carrier`'s rectangle for `pair.frame`.
fn carries(pair: &Pair, carrier: Shadow) -> bool {
    let [dx, dy] = carrier.offset;
    let expected = pair
        .frame
        .rect
        .translate(Vec2::new(f32::from(dx), f32::from(dy)))
        .expand(f32::from(carrier.spread));
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let same_rect = near(pair.carrier.rect.min.x, expected.min.x)
        && near(pair.carrier.rect.min.y, expected.min.y)
        && near(pair.carrier.rect.max.x, expected.max.x)
        && near(pair.carrier.rect.max.y, expected.max.y);
    let c = pair.carrier.fill;
    let colour = if carrier.color == Color32::TRANSPARENT {
        c == Color32::TRANSPARENT
    } else {
        c.a() <= carrier.color.a() && c.r() == 0 && c.g() == 0 && c.b() == 0
    };
    same_rect && near(pair.carrier.blur_width, f32::from(carrier.blur)) && colour
}

/// One pass of `ctx` at `time` on a screen of 800 by 600 points.
fn run(ctx: &Context, time: f64, ui: impl FnMut(&mut egui::Ui)) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
        time: Some(time),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    ctx.run_ui(input, ui).textures_delta.clear();
}

/// `container` shown on `ui`; a `Window` only while `open`.
fn show(ui: &mut egui::Ui, container: Container, open: &mut bool) {
    let ctx = ui.ctx().clone();
    match container {
        Container::Window => {
            egui::Window::new("window")
                .default_pos([100.0, 100.0])
                .open(open)
                .show(&ctx, |ui| ui.label("in a window"));
        }
        Container::Modal => {
            egui::Modal::new(Id::unique("modal")).show(&ctx, |ui| ui.label("in a modal"));
        }
        Container::Popup => {
            egui::Popup::new(
                Id::unique("popup"),
                ctx,
                egui::PopupAnchor::Position(Pos2::new(200.0, 200.0)),
                LayerId::background(),
            )
            .show(|ui| ui.label("in a popup"));
        }
        Container::Tooltip => {
            egui::Tooltip::always_open(
                ctx,
                LayerId::background(),
                Id::unique("tooltip owner"),
                egui::PopupAnchor::Position(Pos2::new(300.0, 300.0)),
            )
            .show(|ui| ui.label("in a tooltip"));
        }
    }
}

/// A context whose every frame carries `carrier`, and the outputs its recorder keeps.
fn context(carrier: Shadow) -> (Context, Outputs) {
    let ctx = Context::default();
    ctx.all_styles_mut(|style| {
        style.visuals.window_shadow = carrier;
        style.visuals.popup_shadow = carrier;
    });
    let outputs = Outputs::default();
    ctx.add_plugin(Recorder(Arc::clone(&outputs)));
    (ctx, outputs)
}

/// The last output kept, emptied out of `outputs`.
fn take(outputs: &Outputs) -> Vec<Vec<ClippedShape>> {
    outputs
        .lock()
        .map(|mut kept| std::mem::take(&mut *kept))
        .unwrap_or_default()
}

/// One line of what a pass's pairs hold.
fn describe(found: &[Pair]) -> String {
    found
        .iter()
        .map(|p| {
            format!(
                "carrier {:?} blur {} at {:?}; box {:?} fill {:?}",
                p.carrier.fill, p.carrier.blur_width, p.carrier.rect, p.frame.rect, p.frame.fill
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// O1 in one context: each container with each carrier, from its first pass (fading in) to rest,
/// and a `Window` closed (fading out). Each pass prints the pairs found; a pass whose box is drawn
/// at all must have exactly one.
#[test]
fn o1_the_pair_is_found_in_every_container() -> TestResult {
    let dt = 1.0 / 60.0;
    let mut faults = Vec::new();
    for (name, carrier) in [("stated", STATED), ("transparent", TRANSPARENT)] {
        for container in CONTAINERS {
            let (ctx, outputs) = context(carrier);
            let mut open = true;
            let mut time = 0.0;
            let mut rest = None;
            for frame in 0..20 {
                if container == Container::Window && frame == 12 {
                    open = false;
                }
                run(&ctx, time, |ui| show(ui, container, &mut open));
                time += dt;
                for shapes in take(&outputs) {
                    let found = pairs(&shapes, carrier);
                    let drawn = shapes.iter().any(|c| !matches!(c.shape, Shape::Noop));
                    println!(
                        "O1 {name} {container:?} pass {frame} ({} shapes): {} pair(s) {}",
                        shapes.len(),
                        found.len(),
                        describe(&found)
                    );
                    if frame == 10 {
                        rest = found.first().cloned();
                    }
                    let fill_shown = found.iter().any(|p| p.frame.fill.a() > 0);
                    if found.len() > 1 || ((2..12).contains(&frame) && found.len() != 1) {
                        faults.push(format!(
                            "{name} {container:?} pass {frame}: {} pairs, drawn {drawn}",
                            found.len()
                        ));
                    }
                    if found.len() == 1 && !fill_shown && frame < 12 {
                        faults.push(format!("{name} {container:?} pass {frame}: no fill"));
                    }
                }
            }
            match rest {
                Some(pair) => println!("O1 {name} {container:?} at rest: {pair:#?}"),
                None => faults.push(format!("{name} {container:?}: no pair at rest")),
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// O1 in a nested viewport: a `Window` and a `Popup` inside an immediate viewport inside the root
/// one. The child's pass runs inside the root's, and its output reaches the hook first.
#[test]
fn o1_the_pair_is_found_in_a_nested_viewport() -> TestResult {
    let mut faults = Vec::new();
    for (name, carrier) in [("stated", STATED), ("transparent", TRANSPARENT)] {
        let (ctx, outputs) = context(carrier);
        ctx.set_embed_viewports(false);
        let child = ViewportId::from_hash_of("shadow trial child");
        Context::set_immediate_viewport_renderer(move |ctx, viewport| {
            let mut input = egui::RawInput {
                viewport_id: viewport.ids.this,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))),
                time: ctx.input(|i| Some(i.time)),
                predicted_dt: 1.0 / 60.0,
                ..Default::default()
            };
            input
                .viewports
                .insert(viewport.ids.this, egui::ViewportInfo::default());
            let mut show = viewport.viewport_ui_cb;
            ctx.run_ui(input, |ui| show(ui)).textures_delta.clear();
        });
        let mut time = 0.0;
        for frame in 0..12 {
            run(&ctx, time, |ui| {
                ui.ctx()
                    .show_viewport_immediate(child, ViewportBuilder::default(), |ui, _| {
                        let mut open = true;
                        show(ui, Container::Window, &mut open);
                        show(ui, Container::Popup, &mut open);
                    });
            });
            time += 1.0 / 60.0;
            let kept = take(&outputs);
            for (n, shapes) in kept.iter().enumerate() {
                let found = pairs(shapes, carrier);
                println!(
                    "O1 nested {name} pass {frame}, output {n} of {} ({} shapes): {} pair(s) {}",
                    kept.len(),
                    shapes.len(),
                    found.len(),
                    describe(&found)
                );
            }
            if frame >= 2 {
                let child_pairs = kept.first().map_or(0, |s| pairs(s, carrier).len());
                let root_pairs = kept.get(1).map_or(0, |s| pairs(s, carrier).len());
                if kept.len() != 2 || child_pairs != 2 || root_pairs != 0 {
                    faults.push(format!(
                        "{name} pass {frame}: {} outputs, the child's {child_pairs} pairs, the \
                         root's {root_pairs}",
                        kept.len()
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

// ---- O2 ------------------------------------------------------------------------------------------

/// The standard normal distribution `Φ(z)`.
fn cdf(z: f64) -> f64 {
    0.5 * libm::erfc(-z / SQRT_2)
}

/// The standard normal density `φ(z)`.
fn pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * PI).sqrt()
}

/// `∫ Φ(t / σ) dt` from minus infinity to `z`.
fn ramp(sigma: f64, z: f64) -> f64 {
    let u = z / sigma;
    sigma * (u * cdf(u) + pdf(u))
}

/// The mean over the pixel centred on `c` of the blurred span from `a` to `b`: the share of a
/// Gaussian of `sigma` round each point of the pixel that falls in the span.
fn span(sigma: f64, c: f64, a: f64, b: f64) -> f64 {
    let at = |edge: f64| ramp(sigma, edge - c + 0.5) - ramp(sigma, edge - c - 0.5);
    at(b) - at(a)
}

/// The mean over the pixel centred on `0` of the Gaussian's density at `d`.
fn density(sigma: f64, d: f64) -> f64 {
    cdf((d + 0.5) / sigma) - cdf((d - 0.5) / sigma)
}

/// The five-point Gauss–Legendre rule on `[-1, 1]`: nodes and weights in closed form.
fn gauss_legendre() -> [(f64, f64); 5] {
    let s = (10.0_f64 / 7.0).sqrt();
    let near = (5.0 - 2.0 * s).sqrt() / 3.0;
    let far = (5.0 + 2.0 * s).sqrt() / 3.0;
    let w_near = (322.0 + 13.0 * 70.0_f64.sqrt()) / 900.0;
    let w_far = (322.0 - 13.0 * 70.0_f64.sqrt()) / 900.0;
    [
        (-far, w_far),
        (-near, w_near),
        (0.0, 128.0 / 225.0),
        (near, w_near),
        (far, w_far),
    ]
}

/// A rounded box by its edges; radii top left, top right, bottom right, bottom left.
#[derive(Clone, Copy, Debug)]
struct Outline {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    radii: [f64; 4],
}

impl Outline {
    /// The box grown by `growth` (CSS Backgrounds 3, §6.1.1: a radius smaller than the growth
    /// grows by `growth · (1 + (r − 1)³)`, `r` the radius over the growth; a shrunk radius
    /// floors at 0), then moved by `(dx, dy)`.
    fn cast(&self, growth: f64, dx: f64, dy: f64) -> Self {
        let radius = |r: f64| {
            if growth <= 0.0 {
                (r + growth).max(0.0)
            } else if r < growth {
                r + growth * (1.0 + (r / growth - 1.0).powi(3))
            } else {
                r + growth
            }
        };
        Self {
            left: self.left - growth + dx,
            top: self.top - growth + dy,
            right: self.right + growth + dx,
            bottom: self.bottom + growth + dy,
            radii: self.radii.map(radius),
        }
    }

    /// Each corner: its centre, its radius and the directions its arc bulges to.
    fn corners(&self) -> [(f64, f64, f64, f64, f64); 4] {
        let [tl, tr, br, bl] = self.radii;
        [
            (self.left + tl, self.top + tl, tl, -1.0, -1.0),
            (self.right - tr, self.top + tr, tr, 1.0, -1.0),
            (self.right - br, self.bottom - br, br, 1.0, 1.0),
            (self.left + bl, self.bottom - bl, bl, -1.0, 1.0),
        ]
    }

    /// The box blurred by a Gaussian of `sigma`, its mean over the pixel centred on `(x, y)`: the
    /// bounds' share in closed form, less each corner's cut-off share, summed over the corner's
    /// rows by the Gauss–Legendre rule on its angle.
    fn coverage(&self, sigma: f64, x: f64, y: f64) -> f64 {
        if self.right <= self.left || self.bottom <= self.top {
            return 0.0;
        }
        let whole = span(sigma, x, self.left, self.right) * span(sigma, y, self.top, self.bottom);
        let rule = gauss_legendre();
        let pieces = 16;
        let step = FRAC_PI_2 / f64::from(pieces);
        let mut cut = 0.0;
        for (cx, cy, r, sx, sy) in self.corners() {
            if r <= 0.0 {
                continue;
            }
            for piece in 0..pieces {
                let mid = (f64::from(piece) + 0.5) * step;
                for (node, weight) in rule {
                    let theta = mid + node * step / 2.0;
                    let v = cy + sy * r * theta.sin();
                    let (edge, arc) = (cx + sx * r, cx + sx * r * theta.cos());
                    let (a, b) = if edge < arc { (edge, arc) } else { (arc, edge) };
                    let row = density(sigma, y - v) * span(sigma, x, a, b);
                    cut += weight * step / 2.0 * row * r * theta.cos();
                }
            }
        }
        (whole - cut).clamp(0.0, 1.0)
    }
}

/// The outset layer `layer` of the part `part` as a mesh: rings round the part's outline, the
/// first the outline itself, each the outline grown by its distance, out to three sigma beyond the
/// shadow's own box (its spread and offset added); rings and the vertices along them closer than
/// `step`. Each vertex is the layer's colour, premultiplied, at the coverage `Outline::coverage`
/// gives at its place. Beside it, each vertex's red channel and alpha, premultiplied, unrounded
/// (out of 255), for the trial's measure of what the 8 bits of a vertex cost.
fn shadow_mesh(part: &Outline, layer: &Layer, step: f64) -> (Mesh, Vec<[f64; 2]>) {
    let sigma = layer.blur / 2.0;
    let cast = part.cast(layer.spread, layer.offset_x, layer.offset_y);
    let reach = 3.0 * sigma + layer.spread.max(0.0) + layer.offset_x.hypot(layer.offset_y);
    let rings = (reach / step).floor() as u32 + 1;
    let ring_step = reach / f64::from(rings);
    let longest_arc = part.radii.iter().fold(0.0_f64, |m, r| m.max(*r)) + reach;
    let arc_steps = (longest_arc * FRAC_PI_2 / step).floor() as u32 + 1;
    let corners = part.corners();
    let mut mesh = Mesh::default();
    let mut exact = Vec::new();
    let mut per_ring = 0;
    for ring in 0..=rings {
        let d = f64::from(ring) * ring_step;
        let mut points = Vec::new();
        for (n, (cx, cy, r, _, _)) in corners.iter().enumerate() {
            // the arc from the edge before the corner to the edge after it, clockwise
            let start = match n {
                0 => PI,
                1 => 1.5 * PI,
                2 => 0.0,
                _ => FRAC_PI_2,
            };
            for k in 0..=arc_steps {
                let a = start + FRAC_PI_2 * f64::from(k) / f64::from(arc_steps);
                points.push((cx + (r + d) * a.cos(), cy + (r + d) * a.sin()));
            }
            // the straight edge to the next corner
            let Some(next) = corners.get((n + 1) % 4).copied() else {
                continue;
            };
            let from = points.last().copied().unwrap_or_default();
            let end_angle = match n {
                0 => 1.5 * PI,
                1 => 0.0,
                2 => FRAC_PI_2,
                _ => PI,
            };
            let to = (
                next.0 + (next.2 + d) * end_angle.cos(),
                next.1 + (next.2 + d) * end_angle.sin(),
            );
            let length = (to.0 - from.0).hypot(to.1 - from.1);
            let edge_steps = (length / step).floor() as u32 + 1;
            for k in 1..edge_steps {
                let t = f64::from(k) / f64::from(edge_steps);
                points.push((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
            }
        }
        per_ring = points.len();
        for (x, y) in points {
            let alpha = layer.color[3] * cast.coverage(sigma, x, y);
            let premultiplied = |c: f64| (c * alpha * 255.0).round() as u8;
            let color = Color32::from_rgba_premultiplied(
                premultiplied(layer.color[0]),
                premultiplied(layer.color[1]),
                premultiplied(layer.color[2]),
                (alpha * 255.0).round() as u8,
            );
            mesh.colored_vertex(Pos2::new(x as f32, y as f32), color);
            exact.push([layer.color[0] * alpha * 255.0, alpha * 255.0]);
        }
    }
    let n = per_ring as u32;
    for ring in 0..rings {
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (ring * n + i, ring * n + j);
            let (c, d) = ((ring + 1) * n + j, (ring + 1) * n + i);
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(a, c, d);
        }
    }
    (mesh, exact)
}

/// One pixel of the mesh over white, its red channel three ways: from the vertices' unrounded
/// values and unrounded, from their 8 bits and unrounded, and as drawn (8 bits in, 8 bits out).
#[derive(Clone, Copy, Debug)]
struct Drawn {
    exact: f64,
    vertices_8_bit: f64,
    drawn: f64,
}

/// `mesh` drawn over an opaque white canvas of `width` by `height` pixels as egui's renderers draw
/// it: at each pixel's centre the first triangle holding it, its vertex colours interpolated, laid
/// over the white with premultiplied alpha and kept in 8 bits; `exact` are the vertices' unrounded
/// values.
fn draw(mesh: &Mesh, exact: &[[f64; 2]], width: usize, height: usize) -> Vec<Option<Drawn>> {
    let mut out: Vec<Option<Drawn>> = vec![None; width * height];
    for tri in mesh.indices.as_chunks::<3>().0 {
        let vertex = |k: usize| {
            let i = *tri.get(k)? as usize;
            let v = mesh.vertices.get(i)?;
            let [r, a] = *exact.get(i)?;
            let (qr, qa) = (f64::from(v.color.r()), f64::from(v.color.a()));
            Some((f64::from(v.pos.x), f64::from(v.pos.y), [r, a, qr, qa]))
        };
        let (Some(a), Some(b), Some(c)) = (vertex(0), vertex(1), vertex(2)) else {
            continue;
        };
        let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
        if area.abs() < 1e-12 {
            continue;
        }
        let x0 = a.0.min(b.0).min(c.0).floor().max(0.0) as usize;
        let x1 = (a.0.max(b.0).max(c.0).ceil() as usize).min(width);
        let y0 = a.1.min(b.1).min(c.1).floor().max(0.0) as usize;
        let y1 = (a.1.max(b.1).max(c.1).ceil() as usize).min(height);
        for py in y0..y1 {
            for px in x0..x1 {
                let Some(slot) = out.get_mut(py * width + px) else {
                    continue;
                };
                if slot.is_some() {
                    continue;
                }
                let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
                let wa = ((b.0 - x) * (c.1 - y) - (c.0 - x) * (b.1 - y)) / area;
                let wb = ((c.0 - x) * (a.1 - y) - (a.0 - x) * (c.1 - y)) / area;
                let wc = 1.0 - wa - wb;
                if wa < -1e-9 || wb < -1e-9 || wc < -1e-9 {
                    continue;
                }
                let mut v = [0.0; 4];
                for (k, value) in v.iter_mut().enumerate() {
                    let at = |p: &(f64, f64, [f64; 4])| p.2.get(k).copied().unwrap_or(0.0);
                    *value = wa * at(&a) + wb * at(&b) + wc * at(&c);
                }
                let [r, alpha, qr, qa] = v;
                let quantised = qr + 255.0 - qa;
                *slot = Some(Drawn {
                    exact: r + 255.0 - alpha,
                    vertices_8_bit: quantised,
                    drawn: quantised.round(),
                });
            }
        }
    }
    out
}

/// What [`compare`] measured, each difference from the formula in steps of 255 over every pixel
/// outside the part.
#[derive(Clone, Copy, Debug, Default)]
struct Measure {
    /// The worst, from the vertices' unrounded values.
    exact: f64,
    /// The worst, from the vertices' 8 bits, unrounded.
    vertices_8_bit: f64,
    /// The worst as drawn, and its pixel.
    drawn: f64,
    at: (i32, i32),
    /// How many pixels as drawn differ by more than one step.
    over: usize,
    /// Whether a pixel inside the part was drawn.
    inside_drawn: bool,
    /// The mesh's vertices and triangles.
    vertices: usize,
    triangles: usize,
}

/// The mesh of `layer` under `part`, its rings and vertices `step_in_sigma` sigma apart, against
/// the formula.
fn compare(part: RoundedBox, layer: Layer, step_in_sigma: f64) -> Result<Measure, String> {
    let (width, height) = (320, 260);
    let outline = Outline {
        left: part.x,
        top: part.y,
        right: part.x + part.width,
        bottom: part.y + part.height,
        radii: part.radii,
    };
    let (mesh, exact) = shadow_mesh(&outline, &layer, step_in_sigma * layer.blur / 2.0);
    let drawn = draw(&mesh, &exact, width, height);
    let formula = Formula::new(part, &[layer]).map_err(|e| e.to_string())?;
    let mut m = Measure {
        vertices: mesh.vertices.len(),
        triangles: mesh.indices.len() / 3,
        ..Measure::default()
    };
    for py in 0..height {
        for px in 0..width {
            let got = drawn.get(py * width + px).copied().flatten();
            let (x, y) = (px as i32, py as i32);
            match formula.place(x, y) {
                Place::Inside => m.inside_drawn |= got.is_some(),
                Place::Edge => {}
                Place::Outside => {
                    let want = formula.over([1.0; 3], x, y).ok_or("no value outside")?[0] * 255.0;
                    let white = Drawn {
                        exact: 255.0,
                        vertices_8_bit: 255.0,
                        drawn: 255.0,
                    };
                    let got = got.unwrap_or(white);
                    m.exact = m.exact.max((got.exact - want).abs());
                    m.vertices_8_bit = m.vertices_8_bit.max((got.vertices_8_bit - want).abs());
                    let diff = (got.drawn - want).abs();
                    if diff > m.drawn {
                        m.drawn = diff;
                        m.at = (x, y);
                    }
                    if diff > 1.0 {
                        m.over += 1;
                    }
                }
            }
        }
    }
    Ok(m)
}

/// One case of the trial, black at full alpha over white (the strictest colour) under a box of
/// 120 by 80 with corners of `radius`, its measure printed; the printed line where a pixel outside
/// the part is more than one step of 255 from the formula, or one inside is drawn.
fn case(
    blur: f64,
    radius: f64,
    spread: f64,
    offset: f64,
    step: f64,
) -> Result<Option<String>, String> {
    let part = RoundedBox {
        x: 100.0,
        y: 90.0,
        width: 120.0,
        height: 80.0,
        radii: [radius; 4],
    };
    let layer = Layer {
        offset_x: 0.0,
        offset_y: offset,
        blur,
        spread,
        color: [0.0, 0.0, 0.0, 1.0],
        inset: false,
    };
    let m = compare(part, layer, step)?;
    let line = format!(
        "blur {blur} radius {radius} spread {spread} offset {offset}, rings {step} sigma apart: \
         worst {:.3} unrounded, {:.3} from 8-bit vertices, {:.3} drawn at {:?}; {} pixels drawn \
         over one step, inside drawn {}; {} vertices, {} triangles",
        m.exact, m.vertices_8_bit, m.drawn, m.at, m.over, m.inside_drawn, m.vertices, m.triangles
    );
    println!("O2 {line}");
    Ok((m.over > 0 || m.inside_drawn).then_some(line))
}

/// O2: S §4's test on the mesh with blur 24 and radius 5 (sigma 12, the corner's radius smaller);
/// offsets 0 and 3, spreads -3, 0 and 2. With the rings and the vertices along them 0.09 sigma
/// apart, every pixel outside the part is within one step of 255 of the formula and none inside
/// is drawn. E10's 0.18 sigma is printed beside it: there the two roundings to 8 bits, the
/// vertices' and the pixel's, take it past one step (the trial's note in the egui part, O2).
#[test]
fn o2_the_mesh_stays_within_one_step_at_a_small_corner() -> TestResult {
    let mut faults = Vec::new();
    for spread in [-3.0, 0.0, 2.0] {
        for offset in [0.0, 3.0] {
            faults.extend(case(24.0, 5.0, spread, offset, 0.09)?);
            let _ = case(24.0, 5.0, spread, offset, 0.18)?;
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// S §4's sweep, printed only: blur 4 and 24, corners of 0, 5 and 16, spreads -3, 0 and 2,
/// offsets 0 and 3, the rings 0.09 sigma apart.
#[test]
#[ignore = "a sweep that prints, for 0.8.4; run with --ignored --nocapture"]
fn o2_sweep() -> TestResult {
    for blur in [24.0, 4.0] {
        for radius in [0.0, 5.0, 16.0] {
            for spread in [-3.0, 0.0, 2.0] {
                for offset in [0.0, 3.0] {
                    let _ = case(blur, radius, spread, offset, 0.09)?;
                }
            }
        }
    }
    Ok(())
}
