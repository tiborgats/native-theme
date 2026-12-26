//! What a pass's shapes give on a pixel: epaint's own triangles, sampled at the pixel's centre
//! and laid one over the other as egui's painters lay them, source over in gamma-encoded sRGB
//! on premultiplied colours (`egui_glow-0.38.0/src/painter.rs`: `blend_func_separate(ONE,
//! ONE_MINUS_SRC_ALPHA, ..)` with `FRAMEBUFFER_SRGB` disabled, after a fragment shader that
//! keeps the vertex colours in gamma).

use super::*;

use egui::epaint::{Mesh, Primitive};

/// The meshes of a pass.
pub(super) struct Picture {
    meshes: Vec<(egui::Rect, Mesh)>,
    pub(super) pixels_per_point: f32,
}

impl Picture {
    /// `shapes` as egui would draw them; text and images left out.
    pub(super) fn of(ctx: &egui::Context, shapes: Vec<egui::epaint::ClippedShape>) -> Self {
        // a disc of the font texture would need the texture
        ctx.tessellation_options_mut(|o| o.prerasterized_discs = false);
        let pixels_per_point = ctx.pixels_per_point();
        let shapes: Vec<_> = shapes
            .into_iter()
            .flat_map(|clipped| {
                flat_shape(clipped.shape)
                    .into_iter()
                    .filter(|shape| !matches!(shape, egui::Shape::Text(_)))
                    .map(move |shape| egui::epaint::ClippedShape {
                        clip_rect: clipped.clip_rect,
                        shape,
                        transform_after_tessellation: clipped.transform_after_tessellation,
                    })
            })
            .collect();
        let meshes = ctx
            .tessellate(shapes, pixels_per_point)
            .into_iter()
            .filter_map(|clipped| match clipped.primitive {
                Primitive::Mesh(mesh) => Some((clipped.clip_rect, mesh)),
                Primitive::Callback(_) | Primitive::Clear(_) => None,
            })
            .collect();
        Self {
            meshes,
            pixels_per_point,
        }
    }

    /// The pixel whose centre is at `at`, in points, over `ground`.
    pub(super) fn at(&self, ground: egui::Color32, at: egui::Pos2) -> egui::Color32 {
        // off an edge two triangles share, which a painter gives to one of them
        let at = at + egui::vec2(0.0013, 0.0027);
        let mut pixel = ground;
        for (clip, mesh) in &self.meshes {
            if !clip.contains(at) {
                continue;
            }
            for corners in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = corners.map(|i| mesh.vertices[i as usize]);
                let Some(shares) = inside([a.pos, b.pos, c.pos], at) else {
                    continue;
                };
                let channels = [a, b, c].map(|v| v.color.to_array().map(f32::from));
                let mixed: [f32; 4] = std::array::from_fn(|i| {
                    shares
                        .iter()
                        .zip(&channels)
                        .map(|(share, color)| share * color[i])
                        .sum()
                });
                let under = pixel.to_array().map(f32::from);
                let over: [u8; 4] = std::array::from_fn(|i| {
                    let laid = mixed[i] + under[i] * (1.0 - mixed[3] / 255.0);
                    laid.round().clamp(0.0, 255.0) as u8
                });
                let [r, g, b, a] = over;
                pixel = egui::Color32::from_rgba_premultiplied(r, g, b, a);
            }
        }
        pixel
    }

    /// Every pixel centre in `rect`, in points.
    pub(super) fn centres(&self, rect: egui::Rect) -> Vec<egui::Pos2> {
        let step = 1.0 / self.pixels_per_point;
        let first = |v: f32| ((v / step).floor() + 0.5) * step;
        let mut all = Vec::new();
        let mut y = first(rect.top());
        while y < rect.bottom() {
            let mut x = first(rect.left());
            while x < rect.right() {
                all.push(egui::pos2(x, y));
                x += step;
            }
            y += step;
        }
        all
    }
}

/// The share of each corner at `p`, where it lies in the triangle.
fn inside([a, b, c]: [egui::Pos2; 3], p: egui::Pos2) -> Option<[f32; 3]> {
    let cross = |o: egui::Pos2, u: egui::Pos2, v: egui::Pos2| {
        (u.x - o.x) * (v.y - o.y) - (u.y - o.y) * (v.x - o.x)
    };
    let whole = cross(a, b, c);
    if whole == 0.0 {
        return None;
    }
    let shares = [
        cross(b, c, p) / whole,
        cross(c, a, p) / whole,
        cross(a, b, p) / whole,
    ];
    shares.iter().all(|share| *share >= 0.0).then_some(shares)
}

/// How much of `frame`'s line covers each of the first three device pixels inside its edge, as
/// `picture` draws them over `ground`, the top edge's at the frame's middle column and the left
/// edge's at its middle row; and the same from the bottom and the right edge, the device pixel
/// the edge's rounded place ends before first: `(F − P) / (F − L)` over the colour channels, `F`
/// the frame's fill and `L` its line's colour (kde-measure batch/q68-rows.md, KQ-68.2's
/// coverage). `[top, left, bottom, right]`.
pub(super) fn edge_cover(
    picture: &Picture,
    ground: egui::Color32,
    frame: &egui::epaint::RectShape,
) -> [[f32; 3]; 4] {
    let s = picture.pixels_per_point;
    let rect = frame.rect;
    let (fill, line) = (frame.fill.to_array(), frame.stroke.color.to_array());
    let cover = |at: egui::Pos2| {
        let pixel = picture.at(ground, at).to_array();
        let shares = (0..3)
            .filter(|&i| fill[i] != line[i])
            .map(|i| {
                (f32::from(fill[i]) - f32::from(pixel[i]))
                    / (f32::from(fill[i]) - f32::from(line[i]))
            })
            .collect::<Vec<_>>();
        shares.iter().sum::<f32>() / shares.len() as f32
    };
    let centre = |device: f32| (device + 0.5) / s;
    let middle_x = centre((rect.center().x * s).floor());
    let middle_y = centre((rect.center().y * s).floor());
    let (top, left) = ((rect.top() * s).round(), (rect.left() * s).round());
    let (bottom, right) = ((rect.bottom() * s).round(), (rect.right() * s).round());
    let each = |at: &dyn Fn(f32) -> egui::Pos2| [0.0, 1.0, 2.0].map(|i| cover(at(i)));
    [
        each(&|i| egui::pos2(middle_x, centre(top + i))),
        each(&|i| egui::pos2(centre(left + i), middle_y)),
        each(&|i| egui::pos2(middle_x, centre(bottom - 1.0 - i))),
        each(&|i| egui::pos2(centre(right - 1.0 - i), middle_y)),
    ]
}

/// How far apart two colours are: their channel furthest apart.
pub(super) fn apart(a: egui::Color32, b: egui::Color32) -> u8 {
    a.to_array()
        .iter()
        .zip(b.to_array())
        .map(|(a, b)| a.abs_diff(b))
        .fold(0, u8::max)
}
