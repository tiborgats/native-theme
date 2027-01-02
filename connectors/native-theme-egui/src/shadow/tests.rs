//! E10: the shadow mesh against the formula, its cache and its cost.

use std::time::Instant;

use native_theme::{
    PartStyle, Preset, ResolvedTheme, Theme, ThemeContext, WidgetState, WindowState,
};

use super::*;

mod continuous;
mod desktops;
mod inside_line;

/// kde-breeze, resolved light for an active window.
fn kde() -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light())
}

/// The cache emptied, so that the next mesh is computed.
fn emptied() {
    CACHE.with(|cache| {
        if let Ok(mut cache) = cache.try_borrow_mut() {
            *cache = Cache::default();
        }
    });
}

/// One mesh of `part`'s outer layers under a box of `size` at one pixel per point, epaint's
/// soft edge of one pixel and an opaque part, computed afresh, `cuts` read as asked: its time and
/// its vertices.
fn miss(part: &PartStyle, size: egui::Vec2, cuts: Cuts) -> Result<(f64, usize), String> {
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(part).ok_or("the part states no corners")?;
    let corners = (corners, CornerCurve::Circular);
    let under = Under {
        pixels_per_point: 1.0,
        feather: 1.0,
        cover: 1.0,
        clip: egui::Rect::EVERYTHING,
    };
    let rect = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), size);
    emptied();
    let start = Instant::now();
    let mesh = placed(rect, corners, &layers, false, under, cuts).ok_or("no mesh for the part")?;
    let seconds = start.elapsed().as_secs_f64();
    Ok((seconds * 1000.0, mesh.vertices.len()))
}

/// The pixels of a canvas over white, red, green and blue out of 255, and whether a triangle
/// covered each.
struct Canvas {
    x0: i32,
    y0: i32,
    width: i32,
    height: i32,
    pixels: Vec<([f64; 3], bool)>,
}

impl Canvas {
    /// White pixels from `(x0, y0)`, `width` by `height`.
    fn new(x0: i32, y0: i32, width: i32, height: i32) -> Self {
        Self::of(x0, y0, width, height, 255.0)
    }

    /// Pixels of grey `level` out of 255 from `(x0, y0)`, `width` by `height`.
    fn of(x0: i32, y0: i32, width: i32, height: i32, level: f64) -> Self {
        let count = usize::try_from(width.max(0) * height.max(0)).ok();
        Self {
            x0,
            y0,
            width,
            height,
            pixels: count.map_or_else(Vec::new, |n| vec![([level; 3], false); n]),
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<([f64; 3], bool)> {
        let (cx, cy) = (x - self.x0, y - self.y0);
        if cx < 0 || cy < 0 || cx >= self.width || cy >= self.height {
            return None;
        }
        self.pixels.get((cy * self.width + cx) as usize).copied()
    }

    /// `mesh` drawn as egui's renderers draw it at `ppp` physical pixels per point: each
    /// triangle in turn, at each pixel's centre it holds the vertices' 8-bit premultiplied
    /// colours interpolated and laid over the pixel, kept in 8 bits. A centre on an edge shared
    /// by two triangles goes to one of them, as a rasteriser's fill rule gives it: membership is
    /// tested at a point a millionth of a pixel off the centre.
    fn draw(&mut self, mesh: &Mesh, ppp: f32) {
        let ppp = f64::from(ppp);
        for tri in mesh.indices.as_chunks::<3>().0 {
            let corners: Vec<(f64, f64, [f64; 4])> = tri
                .iter()
                .filter_map(|&i| mesh.vertices.get(i as usize))
                .map(|v| {
                    let c = v.color.to_array().map(f64::from);
                    (f64::from(v.pos.x) * ppp, f64::from(v.pos.y) * ppp, c)
                })
                .collect();
            let [a, b, c] = corners.as_slice() else {
                continue;
            };
            let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
            if area.abs() < 1e-12 {
                continue;
            }
            let weights = |x: f64, y: f64| {
                let wa = ((b.0 - x) * (c.1 - y) - (c.0 - x) * (b.1 - y)) / area;
                let wb = ((c.0 - x) * (a.1 - y) - (a.0 - x) * (c.1 - y)) / area;
                (wa, wb, 1.0 - wa - wb)
            };
            let x0 = a.0.min(b.0).min(c.0).floor() as i32;
            let x1 = a.0.max(b.0).max(c.0).ceil() as i32;
            let y0 = a.1.min(b.1).min(c.1).floor() as i32;
            let y1 = a.1.max(b.1).max(c.1).ceil() as i32;
            for py in y0.max(self.y0)..y1.min(self.y0 + self.height) {
                for px in x0.max(self.x0)..x1.min(self.x0 + self.width) {
                    let (x, y) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
                    let (na, nb, nc) = weights(x + 1.0e-6, y + 1.7e-6);
                    if na < 0.0 || nb < 0.0 || nc < 0.0 {
                        continue;
                    }
                    let (wa, wb, wc) = weights(x, y);
                    let src: Vec<f64> =
                        a.2.iter()
                            .zip(&b.2)
                            .zip(&c.2)
                            .map(|((va, vb), vc)| wa * va + wb * vb + wc * vc)
                            .collect();
                    let [r, g, bl, alpha] = src.as_slice() else {
                        continue;
                    };
                    let i = ((py - self.y0) * self.width + px - self.x0) as usize;
                    if let Some((rgb, touched)) = self.pixels.get_mut(i) {
                        for (channel, src) in rgb.iter_mut().zip([r, g, bl]) {
                            *channel = (src + *channel * (1.0 - alpha / 255.0)).round();
                        }
                        *touched = true;
                    }
                }
            }
        }
    }
}

/// The worst difference from the formula, in steps of 255, over the pixels outside the part,
/// and the inside pixels a triangle covered.
#[derive(Debug, Default)]
struct Measured {
    worst: f64,
    at: (i32, i32),
    inside_drawn: usize,
}

/// S §4's test on `part`'s outer layers under a box `size` at `(37, 41)` points, at `ppp`
/// physical pixels per point and an opaque part: the mesh read back on the CPU against the
/// formula of `tools/test-fixtures/src/shadow.rs`, every pixel outside the part. The box's
/// corners are `round`'s where given, else the part's.
fn against_formula(
    part: &PartStyle,
    round: Option<[f32; 4]>,
    size: egui::Vec2,
    ppp: f32,
) -> Result<Measured, String> {
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = round
        .or_else(|| corners_of(part))
        .ok_or("the part states no corners")?;
    let rect = egui::Rect::from_min_size(egui::pos2(37.0, 41.0), size);
    layers_against_formula(&layers, corners, rect, ppp)
}

/// [`against_formula`] for `layers` under the box `rect` of `corners`.
fn layers_against_formula(
    layers: &[ShadowLayer],
    corners: [f32; 4],
    rect: egui::Rect,
    ppp: f32,
) -> Result<Measured, String> {
    use native_theme_test_fixtures::shadow::{Layer as Stated, Place, RoundedBox, Shadow};
    let under = Under {
        pixels_per_point: ppp,
        feather: 1.0,
        cover: 1.0,
        clip: egui::Rect::EVERYTHING,
    };
    let shape = shadow_shape(rect, corners, layers, false, under);
    let egui::Shape::Mesh(mesh) = shape else {
        return Err(format!("no mesh: {shape:?}"));
    };
    let k = f64::from(ppp);
    let size = rect.size();
    let half = 0.5 * f64::from(size.x.min(size.y)) * k;
    let formula = Shadow::new(
        RoundedBox {
            x: f64::from(rect.min.x) * k,
            y: f64::from(rect.min.y) * k,
            width: f64::from(size.x) * k,
            height: f64::from(size.y) * k,
            radii: corners.map(|r| (f64::from(r) * k).min(half)),
        },
        &layers
            .iter()
            .filter(|l| !l.inset)
            .map(|l| Stated {
                offset_x: f64::from(l.offset_x) * k,
                offset_y: f64::from(l.offset_y) * k,
                blur: f64::from(l.blur) * k,
                spread: f64::from(l.spread) * k,
                color: [l.color.r, l.color.g, l.color.b, l.color.a].map(f64::from),
                inset: false,
            })
            .collect::<Vec<_>>(),
    )
    .map_err(|e| e.to_string())?;
    let bounds = mesh.calc_bounds();
    let (x0, y0) = (
        (f64::from(bounds.min.x) * k).floor() as i32 - 2,
        (f64::from(bounds.min.y) * k).floor() as i32 - 2,
    );
    let (x1, y1) = (
        (f64::from(bounds.max.x) * k).ceil() as i32 + 2,
        (f64::from(bounds.max.y) * k).ceil() as i32 + 2,
    );
    let mut canvas = Canvas::new(x0, y0, x1 - x0, y1 - y0);
    canvas.draw(&mesh, ppp);
    let mut m = Measured::default();
    for py in y0..y1 {
        for px in x0..x1 {
            let Some((rgb, touched)) = canvas.at(px, py) else {
                continue;
            };
            match formula.place(px, py) {
                Place::Inside => m.inside_drawn += usize::from(touched),
                Place::Edge => {}
                Place::Outside => {
                    let want = formula.over([1.0; 3], px, py).ok_or("no value outside")?;
                    let diff = rgb
                        .iter()
                        .zip(want)
                        .map(|(got, want)| (got - want * 255.0).abs())
                        .fold(0.0, f64::max);
                    if diff > m.worst {
                        m.worst = diff;
                        m.at = (px, py);
                    }
                }
            }
        }
    }
    Ok(m)
}

/// kde-breeze's parts with shadows, each under a box of test data's size (S §4's for K11 to
/// K13): K1 to K3 the menu's, K6 an active and a background window's frame, K7 the button's,
/// K8 the slider's handle, K11 the popover's, K12 the dialog's, K13 and K14 the card's, K31 a
/// segment's.
fn kde_cases() -> Vec<(&'static str, PartStyle, egui::Vec2)> {
    kde_parts()
}

/// The slider's handle, which states no corners: our slider draws it as a circle
/// (`native-theme-egui-widgets`' `slider_ui`, a `CircleShape`), so its box's corners are each
/// half its side.
const HANDLE: &str = "K8 handle";

/// The corners a case's box is drawn with: the handle's a circle's, every other part's its own.
fn round_of(name: &str) -> Option<[f32; 4]> {
    (name == HANDLE).then_some([f32::INFINITY; 4])
}

/// [`kde_cases`]' list.
fn kde_parts() -> Vec<(&'static str, PartStyle, egui::Vec2)> {
    use native_theme::ButtonVariant;
    let r = kde();
    let background =
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_window_active(false));
    vec![
        (
            "K1 menu",
            r.menu.panel(WidgetState::NONE),
            egui::vec2(200.0, 30.0),
        ),
        (
            "K6 window",
            r.window.frame(WindowState::default()),
            egui::vec2(300.0, 200.0),
        ),
        (
            "K6 background window",
            background.window.frame(WindowState::default()),
            egui::vec2(300.0, 200.0),
        ),
        (
            "K7 button",
            r.button.body(ButtonVariant::Standard),
            egui::vec2(100.0, 30.0),
        ),
        (
            HANDLE,
            r.slider.thumb(WidgetState::NONE),
            egui::vec2(18.0, 18.0),
        ),
        (
            "K11 popover",
            r.popover.panel.clone(),
            egui::vec2(300.0, 200.0),
        ),
        (
            "K12 dialog",
            r.dialog.panel.clone(),
            egui::vec2(400.0, 250.0),
        ),
        (
            "K13 K14 card",
            r.card.container(WidgetState::NONE),
            egui::vec2(300.0, 150.0),
        ),
        (
            "K31 segment",
            r.segmented_control.segment(WidgetState::NONE),
            egui::vec2(80.0, 30.0),
        ),
    ]
}

/// S §4's test: every kde-breeze part's outer layers, at 1, 1.25 and 2 pixels per point, are
/// within one step of 255 of the formula at every pixel outside the part, and no pixel inside it
/// is drawn.
#[test]
fn kdes_layers_are_within_one_step_of_the_formula() -> Result<(), String> {
    let mut faults = Vec::new();
    for (name, part, size) in kde_cases() {
        for ppp in [1.0, 1.25, 2.0] {
            let m = against_formula(&part, round_of(name), size, ppp)
                .map_err(|e| format!("{name}: {e}"))?;
            if m.worst > 1.0 || m.inside_drawn > 0 {
                faults.push(format!("{name} at {ppp}: {m:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// S §4's test where the box lies between pixels: K3 (the drop-down's list, a negative spread),
/// K6 (a window, a negative spread) and K8 (the handle, an offset of 0.71) under a box at
/// (37.3, 41.6) points need nothing more than the same mesh.
#[test]
fn a_negative_spread_and_a_fractional_offset_need_nothing_more() -> Result<(), String> {
    let r = kde();
    let cases = [
        (
            "K3 list",
            r.combo_box.list(WidgetState::NONE),
            None,
            egui::vec2(160.0, 120.0),
        ),
        (
            "K6 window",
            r.window.frame(WindowState::default()),
            None,
            egui::vec2(300.0, 200.0),
        ),
        (
            HANDLE,
            r.slider.thumb(WidgetState::NONE),
            round_of(HANDLE),
            egui::vec2(18.0, 18.0),
        ),
    ];
    let mut faults = Vec::new();
    for (name, part, round, size) in cases {
        let layers = part.shadows.clone().ok_or("the part states no shadows")?;
        let corners = round
            .or_else(|| corners_of(&part))
            .ok_or("the part states no corners")?;
        let rect = egui::Rect::from_min_size(egui::pos2(37.3, 41.6), size);
        for ppp in [1.0, 1.25, 2.0] {
            let m = layers_against_formula(&layers, corners, rect, ppp)
                .map_err(|e| format!("{name}: {e}"))?;
            if m.worst > 1.0 || m.inside_drawn > 0 {
                faults.push(format!("{name} at {ppp}: {m:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// A part that does not change computes its mesh once: the same box, and the box moved by whole
/// physical pixels, read the one mesh of the cache.
#[test]
fn a_still_part_builds_its_mesh_once() -> Result<(), String> {
    let part = kde().menu.panel(WidgetState::NONE);
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    let corners = (corners, CornerCurve::Circular);
    let under = Under {
        pixels_per_point: 1.25,
        feather: 1.0,
        cover: 1.0,
        clip: egui::Rect::EVERYTHING,
    };
    let rect = egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(200.0, 30.0));
    emptied();
    let mesh =
        |rect| placed(rect, corners, &layers, false, under, Cuts::Tabulated).ok_or("no mesh");
    let first = mesh(rect)?;
    let again = mesh(rect)?;
    // 4 points at 1.25 are 5 physical pixels.
    let moved = mesh(rect.translate(egui::vec2(4.0, 8.0)))?;
    assert!(
        Arc::ptr_eq(&first, &again),
        "the second call copied or computed"
    );
    let mut shifted = Mesh::clone(&first);
    shifted.translate(egui::vec2(4.0, 8.0));
    assert_eq!(*moved, shifted, "a move by whole pixels draws another mesh");
    assert_eq!(computed()?, 1, "a move by whole pixels computed anew");
    Ok(())
}

/// What `read` reads from this thread's cache.
fn in_cache<R>(read: impl FnOnce(&Cache) -> R) -> Result<R, String> {
    CACHE.with(|cache| {
        cache
            .try_borrow()
            .map(|cache| read(&cache))
            .map_err(|e| e.to_string())
    })
}

/// How many meshes the cache holds as computed, apart from their copies on whole pixels.
fn computed() -> Result<usize, String> {
    in_cache(|cache| {
        cache
            .entries
            .iter()
            .filter(|(key, entry)| key.first() == Some(&0) && matches!(entry.kept, Kept::Mesh(_)))
            .count()
    })
}

/// A corner's table is kept, and the four corners of one radius share it: kde-breeze's menu
/// panel (K1) computes one table per layer.
#[test]
fn a_corners_table_is_kept() -> Result<(), String> {
    let part = kde().menu.panel(WidgetState::NONE);
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    emptied();
    let rect = egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(200.0, 30.0));
    let _ = shadow_shape(rect, corners, &layers, false, under_all(1.0));
    let tables = in_cache(|cache| {
        cache
            .entries
            .values()
            .filter(|entry| matches!(entry.kept, Kept::Table(_)))
            .count()
    })?;
    assert_eq!(tables, layers.len());
    Ok(())
}

/// Everything seen at `ppp`, with epaint's soft edge of one pixel and an opaque part.
fn under_all(ppp: f32) -> Under {
    Under {
        pixels_per_point: ppp,
        feather: 1.0,
        cover: 1.0,
        clip: egui::Rect::EVERYTHING,
    }
}

/// Two parts drawn in turn, pass after pass, each compute their mesh once, however large: the
/// cache keeps what this pass and the last one used. kde-breeze's window frame (K6) and menu (K1).
#[test]
fn two_shadows_drawn_in_turn_compute_once_each() -> Result<(), String> {
    let r = kde();
    let parts = [
        (
            r.window.frame(WindowState::default()),
            egui::vec2(800.0, 600.0),
        ),
        (r.menu.panel(WidgetState::NONE), egui::vec2(200.0, 30.0)),
    ];
    emptied();
    for _ in 0..4 {
        next_pass(egui::ViewportId::ROOT, &[]);
        for (part, size) in &parts {
            let layers = part.shadows.clone().ok_or("the part states no shadows")?;
            let corners = corners_of(part).ok_or("the part states no corners")?;
            let rect = egui::Rect::from_min_size(egui::pos2(40.0, 40.0), *size);
            for ppp in [1.0, 2.0] {
                let _ = shadow_shape(rect, corners, &layers, false, under_all(ppp));
            }
        }
    }
    assert_eq!(computed()?, 4, "a mesh was computed again");
    Ok(())
}

/// Entries no pass has used for two passes are dropped once the cache would hold more than its
/// bound: K6's frame at two pixels per point under boxes of ever new widths, one a pass, until
/// more than the bound was computed; the cache holds the bound at most, fewer meshes than were
/// drawn, and the last box's mesh still.
#[test]
fn an_entry_unused_for_two_passes_is_dropped() -> Result<(), String> {
    let part = kde().window.frame(WindowState::default());
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    let at =
        |width: f32| egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(width, 600.0));
    emptied();
    let (mut put, mut drawn, mut last_mesh) = (0_usize, 0_usize, None);
    let mut width = 800.0;
    while put <= CACHE_BOUND && drawn < 100 {
        next_pass(egui::ViewportId::ROOT, &[]);
        let egui::Shape::Mesh(mesh) =
            shadow_shape(at(width), corners, &layers, false, under_all(2.0))
        else {
            return Err(format!("no mesh under {width}"));
        };
        put += 2 * Kept::Mesh(mesh.clone()).bytes();
        last_mesh = Some(mesh);
        drawn += 1;
        width += 1.0;
    }
    assert!(put > CACHE_BOUND, "{drawn} meshes took {put} bytes");
    let held = in_cache(Cache::bytes)?;
    assert!(held <= CACHE_BOUND, "{held} bytes held");
    let meshes = in_cache(|cache| {
        cache
            .entries
            .values()
            .filter(|entry| matches!(entry.kept, Kept::Mesh(_)))
            .count()
    })?;
    assert!(meshes < 2 * drawn, "nothing was dropped");
    // the last two passes' meshes are kept
    next_pass(egui::ViewportId::ROOT, &[]);
    let last = at(width - 1.0);
    let egui::Shape::Mesh(again) = shadow_shape(last, corners, &layers, false, under_all(2.0))
    else {
        return Err("no mesh under the last box".into());
    };
    let kept = last_mesh.ok_or("no mesh drawn")?;
    assert!(
        Arc::ptr_eq(&kept, &again),
        "the last pass's mesh was dropped"
    );
    Ok(())
}

/// K6's frame at two pixels per point under `width` × 600 points.
fn k6_at(width: f32) -> Result<Arc<Mesh>, String> {
    let part = kde().window.frame(WindowState::default());
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    let rect = egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(width, 600.0));
    match shadow_shape(rect, corners, &layers, false, under_all(2.0)) {
        egui::Shape::Mesh(mesh) => Ok(mesh),
        _ => Err(format!("no mesh under {width}")),
    }
}

/// A pass that draws more than the cache's bound keeps all of it for the next pass: K6's frame
/// at two pixels per point under five widths in one pass, then again in the next, each mesh
/// computed once.
#[test]
fn a_pass_over_the_bound_is_kept_for_the_next() -> Result<(), String> {
    let widths = [800.0, 801.0, 802.0, 803.0, 804.0];
    emptied();
    next_pass(egui::ViewportId::ROOT, &[]);
    let first = widths
        .iter()
        .map(|w| k6_at(*w))
        .collect::<Result<Vec<_>, _>>()?;
    let held = in_cache(Cache::bytes)?;
    assert!(held > CACHE_BOUND, "the pass held only {held} bytes");
    next_pass(egui::ViewportId::ROOT, &[]);
    for (width, kept) in widths.iter().zip(&first) {
        let again = k6_at(*width)?;
        assert!(Arc::ptr_eq(kept, &again), "{width}: computed again");
    }
    Ok(())
}

/// A viewport that waits keeps its shadows while another repaints: B draws three widths of K6's
/// frame, the root viewport then draws a new width in each of four passes, over the bound; B's
/// next pass computes none of its three again. Once B is closed, what it used is no longer kept
/// for it.
#[test]
fn a_waiting_viewport_keeps_its_shadows() -> Result<(), String> {
    let (root, b) = (egui::ViewportId::ROOT, egui::ViewportId::from_hash_of("b"));
    let live = [root, b];
    emptied();
    next_pass(root, &live);
    let _ = k6_at(700.0)?;
    next_pass(b, &live);
    let widths = [900.0, 901.0, 902.0];
    let first = widths
        .iter()
        .map(|w| k6_at(*w))
        .collect::<Result<Vec<_>, _>>()?;
    let mut put = in_cache(Cache::bytes)?;
    for width in [800.0, 801.0, 802.0, 803.0] {
        next_pass(root, &live);
        let _ = k6_at(width)?;
        put = put.max(in_cache(Cache::bytes)?);
    }
    assert!(put > CACHE_BOUND, "the passes held only {put} bytes");
    next_pass(b, &live);
    for (width, kept) in widths.iter().zip(&first) {
        let again = k6_at(*width)?;
        assert!(Arc::ptr_eq(kept, &again), "B's {width}: computed again");
    }
    next_pass(root, &[root]);
    let viewports = in_cache(|cache| cache.viewports.keys().copied().collect::<Vec<_>>())?;
    assert_eq!(viewports, vec![root], "B closed");
    Ok(())
}

/// A viewport that waits keeps what it drew, not what the others drew since: B draws one width
/// of K6's frame and waits while the root draws a new width in each of twelve passes, three
/// times the bound in all; the cache holds no more than its bound, B's mesh, the root's last two
/// passes' meshes and the corners' tables, and B's mesh is still kept.
#[test]
fn a_waiting_viewport_keeps_only_its_own() -> Result<(), String> {
    let (root, b) = (egui::ViewportId::ROOT, egui::ViewportId::from_hash_of("b"));
    let live = [root, b];
    emptied();
    next_pass(b, &live);
    let waiting = k6_at(900.0)?;
    let waiting_bytes = 2 * Kept::Mesh(Arc::clone(&waiting)).bytes();
    let mut drawn = Vec::new();
    for width in (0..12_u8).map(|n| 700.0 + f32::from(n)) {
        next_pass(root, &live);
        drawn.push(2 * Kept::Mesh(k6_at(width)?).bytes());
        let recent: usize = drawn.iter().rev().take(2).sum();
        let tables = in_cache(|cache| {
            cache
                .entries
                .values()
                .filter(|entry| matches!(entry.kept, Kept::Table(_)))
                .map(|entry| entry.bytes)
                .sum::<usize>()
        })?;
        let held = in_cache(Cache::bytes)?;
        let most = CACHE_BOUND + waiting_bytes + recent + tables;
        assert!(held <= most, "{width}: {held} bytes held, at most {most}");
    }
    assert!(
        drawn.iter().sum::<usize>() > 3 * CACHE_BOUND,
        "the root drew only {} bytes",
        drawn.iter().sum::<usize>()
    );
    next_pass(b, &live);
    assert!(
        Arc::ptr_eq(&waiting, &k6_at(900.0)?),
        "B's mesh computed again"
    );
    Ok(())
}

/// The pixels the part's own edge crosses, under an opaque inside stroke without a fill and under
/// a translucent fill within an opaque stroke, the box tessellated by epaint and drawn over the
/// mesh: each holds the part and the shadow mixed by the share `c` epaint's soft edge gives the
/// part there, `c·P + (1 − c)·S`, within one step. `c` and `P` are read from the part drawn
/// alone over black and over white; `S` is the formula's value where the part is not, read as
/// the iced lane reads it: from a box moved 3 px down whose layers are moved up as much, so the
/// top corners' pixels lie outside it.
#[test]
fn the_edge_pixels_mix_the_part_and_the_shadow() -> Result<(), String> {
    use egui::epaint::{RectShape, Stroke, StrokeKind, TessellationOptions, Tessellator};
    use native_theme_test_fixtures::shadow::{Layer as Stated, Place, RoundedBox, Shadow};
    let part = kde().menu.panel(WidgetState::NONE);
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    let radius = corners.first().copied().ok_or("no corner")?.round();
    let stroke = Stroke::new(1.0, Color32::from_rgb(0x3d, 0xae, 0xe9));
    let mut faults = Vec::new();
    let mut edges = 0;
    for ppp in [1.0_f32, 2.0] {
        for fill in [
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(0xef, 0xf0, 0xf1, 128),
        ] {
            let rect = egui::Rect::from_min_size(egui::pos2(40.0, 40.0), egui::vec2(120.0, 60.0));
            let cover = {
                let (f, s) = (
                    f32::from(fill.a()) / 255.0,
                    f32::from(stroke.color.a()) / 255.0,
                );
                1.0 - (1.0 - f) * (1.0 - s)
            };
            let under = Under {
                pixels_per_point: ppp,
                feather: 1.0,
                cover,
                clip: egui::Rect::EVERYTHING,
            };
            let egui::Shape::Mesh(shadow) = shadow_shape(rect, [radius; 4], &layers, false, under)
            else {
                return Err("no mesh".into());
            };
            let mut box_mesh = Mesh::default();
            let mut tessellator =
                Tessellator::new(ppp, TessellationOptions::default(), [1, 1], Vec::new());
            tessellator.tessellate_shape(
                egui::Shape::Rect(RectShape::new(
                    rect,
                    radius,
                    fill,
                    stroke,
                    StrokeKind::Inside,
                )),
                &mut box_mesh,
            );
            let k = f64::from(ppp);
            let (x0, y0) = ((40.0 * k) as i32 - 2, (40.0 * k) as i32 - 2);
            let (w, h) = ((120.0 * k) as i32 + 4, (30.0 * k) as i32 + 2);
            let mut over_black = Canvas::of(x0, y0, w, h, 0.0);
            over_black.draw(&box_mesh, ppp);
            let mut over_white = Canvas::new(x0, y0, w, h);
            over_white.draw(&box_mesh, ppp);
            let mut drawn = Canvas::new(x0, y0, w, h);
            drawn.draw(&shadow, ppp);
            drawn.draw(&box_mesh, ppp);
            let shift = 3.0;
            let stated = |l: &ShadowLayer| Stated {
                offset_x: f64::from(l.offset_x) * k,
                offset_y: f64::from(l.offset_y) * k - shift,
                blur: f64::from(l.blur) * k,
                spread: f64::from(l.spread) * k,
                color: [l.color.r, l.color.g, l.color.b, l.color.a].map(f64::from),
                inset: false,
            };
            let at = |dy: f64| RoundedBox {
                x: 40.0 * k,
                y: 40.0 * k + dy,
                width: 120.0 * k,
                height: 60.0 * k,
                radii: [f64::from(radius) * k; 4],
            };
            let here = Shadow::new(at(0.0), &[]).map_err(|e| e.to_string())?;
            let moved = Shadow::new(
                at(shift),
                &layers
                    .iter()
                    .filter(|l| !l.inset)
                    .map(stated)
                    .collect::<Vec<_>>(),
            )
            .map_err(|e| e.to_string())?;
            for py in y0..y0 + h {
                for px in x0..x0 + w {
                    if here.place(px, py) != Place::Edge || moved.place(px, py) != Place::Outside {
                        continue;
                    }
                    let (Some((black, _)), Some((white, _)), Some((got, _))) = (
                        over_black.at(px, py),
                        over_white.at(px, py),
                        drawn.at(px, py),
                    ) else {
                        continue;
                    };
                    let s = moved.over([1.0; 3], px, py).ok_or("no value")?;
                    let [kb, kw] = [black, white].map(|c| c.iter().sum::<f64>() / 3.0);
                    // What the part covers, `c·O`, and so `c`.
                    let covered = 1.0 - (kw - kb) / 255.0;
                    let c = covered / f64::from(cover);
                    edges += 1;
                    for ((channel, part), s) in got.iter().zip(black).zip(s) {
                        let want = part + 255.0 * (c - covered) + (1.0 - c) * s * 255.0;
                        let off = (channel - want).abs();
                        if off > 1.0 {
                            faults.push(format!(
                                "fill {fill:?} at {ppp}, ({px}, {py}), c {c:.3}: {got:?} against {want:.2}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(edges > 8, "only {edges} edge pixels");
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// S §4's sweep for 0.8.4: the worst difference from the formula, in steps of 255, for a box of
/// 200 × 100 points with corners of 6 under one black layer of alpha 0.5, at blur 0, 4 and 24,
/// spread −3, 0 and 2, offset 0 and 3, at 1, 1.25 and 2 pixels per point.
#[test]
#[ignore = "a sweep that prints; run with --ignored --nocapture"]
fn the_sweep_is_printed() -> Result<(), String> {
    let rect = egui::Rect::from_min_size(egui::pos2(37.0, 41.0), egui::vec2(200.0, 100.0));
    for blur in [0.0, 4.0, 24.0] {
        for spread in [-3.0, 0.0, 2.0] {
            for offset in [0.0, 3.0] {
                let layer = ShadowLayer {
                    offset_x: 0.0,
                    offset_y: offset,
                    blur,
                    spread,
                    color: native_theme::Color::new(0.0, 0.0, 0.0, 0.5),
                    inset: false,
                };
                for ppp in [1.0, 1.25, 2.0] {
                    let m = layers_against_formula(&[layer], [6.0; 4], rect, ppp)?;
                    println!(
                        "blur {blur}, spread {spread}, offset {offset}, at {ppp}: {:.3} steps at {:?}, {} inside",
                        m.worst, m.at, m.inside_drawn
                    );
                }
            }
        }
    }
    Ok(())
}

/// A box far larger than the clip draws only the cells the clip shows, each as the whole box's
/// mesh draws it: kde-breeze's button line (K7, cells) under a box two million points wide, seen
/// through a clip 200 by 100, against a box whose ends lie 100 points past the clip, drawn whole;
/// a box whose layers reach nowhere into the clip draws nothing.
#[test]
fn a_box_larger_than_its_clip_draws_only_what_the_clip_shows() -> Result<(), String> {
    let part = kde().button.body(native_theme::ButtonVariant::Standard);
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    let clip = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(200.0, 100.0));
    let under = |clip| Under {
        pixels_per_point: 1.0,
        feather: 1.0,
        cover: 1.0,
        clip,
    };
    let drawn =
        |rect: egui::Rect, clip| match shadow_shape(rect, corners, &layers, false, under(clip)) {
            egui::Shape::Mesh(mesh) => Ok(mesh),
            other => Err(format!("{rect:?}: {other:?}")),
        };
    let huge = drawn(
        egui::Rect::from_min_max(egui::pos2(-1.0e6, 20.0), egui::pos2(1.0e6, 50.0)),
        clip,
    )?;
    let whole = drawn(
        egui::Rect::from_min_max(egui::pos2(-100.0, 20.0), egui::pos2(300.0, 50.0)),
        egui::Rect::EVERYTHING,
    )?;
    let bounds = huge.calc_bounds();
    assert!(clip.expand(1.0).contains_rect(bounds), "{bounds:?}");
    let (mut seen, mut all) = (Canvas::new(0, 0, 200, 100), Canvas::new(0, 0, 200, 100));
    seen.draw(&huge, 1.0);
    all.draw(&whole, 1.0);
    let mut differ = Vec::new();
    let mut touched = 0;
    for y in 0..100 {
        for x in 0..200 {
            if seen.at(x, y) != all.at(x, y) {
                differ.push((x, y));
            }
            touched += usize::from(seen.at(x, y).is_some_and(|(_, t)| t));
        }
    }
    assert!(differ.is_empty(), "{differ:?}");
    assert!(touched > 0, "the line is drawn");
    let away = egui::Rect::from_min_max(egui::pos2(-1.0e6, 300.0), egui::pos2(1.0e6, 330.0));
    assert_eq!(
        shadow_shape(away, corners, &layers, false, under(clip)),
        egui::Shape::Noop
    );
    Ok(())
}

/// E10's first measure (the 0.8.3 spec's E10, Settled, "Measure first"): one cache miss of
/// `shadow_shape` for K1's two layers (the menu's panel) under a box of 200 × 30 and K6's two
/// (an active window's frame) under 800 × 600, each with the corners' cuts summed near each
/// vertex and read from the corners' tables. Run in a release build:
/// `cargo test --release -p native-theme-egui --lib shadow::tests::a_cache_miss_is_timed -- --ignored --nocapture`.
#[test]
#[ignore = "a measure that prints; run in a release build with --ignored --nocapture"]
fn a_cache_miss_is_timed() -> Result<(), String> {
    let r = kde();
    let cases = [
        (
            "K1 menu.panel(NONE)",
            r.menu.panel(WidgetState::NONE),
            egui::vec2(200.0, 30.0),
        ),
        (
            "K6 window.frame(normal)",
            r.window.frame(WindowState::default()),
            egui::vec2(800.0, 600.0),
        ),
    ];
    for (name, part, size) in &cases {
        for cuts in [Cuts::Direct, Cuts::Tabulated] {
            // The first run warms the code; the second is the one printed.
            let _ = miss(part, *size, cuts)?;
            let (ms, vertices) = miss(part, *size, cuts)?;
            println!(
                "E10 measure: {name} under {} x {}, cuts {cuts:?}: {ms:.2} ms, {vertices} vertices",
                size.x, size.y
            );
        }
    }
    let (layers, corners, size) = pill();
    for cuts in [Cuts::Direct, Cuts::Tabulated] {
        let _ = pill_miss(&layers, corners, size, cuts)?;
        let (ms, vertices) = pill_miss(&layers, corners, size, cuts)?;
        println!(
            "E10 measure: a pill of radius {} under {} x {}, cuts {cuts:?}: {ms:.2} ms, {vertices} vertices",
            corners[0], size.x, size.y
        );
    }
    Ok(())
}

/// What [`TABLE_WORK`] is set from: for a corner's radius and a blur, the table's work and time,
/// and the time the four corners' places on the rings take summed near each.
#[test]
#[ignore = "a measure that prints; run in a release build with --ignored --nocapture"]
fn a_corners_table_is_timed_against_the_sum_near_each_place() {
    for sigma in [2.0, 4.0, 8.0, 16.0] {
        for radius in [
            2.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0,
        ] {
            let _ = Table::new(radius, sigma);
            let start = Instant::now();
            let table = Table::new(radius, sigma);
            let tabulated = start.elapsed().as_secs_f64() * 1000.0;
            let corner = Corner::new(radius, 0.0, 0.0, 1.0, 1.0);
            let profile = Profile::new(sigma);
            let step = RING_STEP * sigma;
            let rings = pieces(RING_REACH * sigma, step);
            let places = pieces((radius + RING_REACH * sigma) * FRAC_PI_2, step);
            let mut differ = 0.0_f64;
            let start = Instant::now();
            let mut sum = 0.0;
            for k in 0..=rings {
                let d = radius + step * f64::from(k);
                for i in 0..=places {
                    let angle = FRAC_PI_2 * f64::from(i) / f64::from(places);
                    let (u, v) = (d * angle.cos(), d * angle.sin());
                    sum += corner.near_cut(sigma, u, v, Some(&profile));
                }
            }
            let near = 4.0 * start.elapsed().as_secs_f64() * 1000.0;
            for i in 0..=places {
                let angle = FRAC_PI_2 * f64::from(i) / f64::from(places);
                let (u, v) = (radius * angle.cos(), radius * angle.sin());
                let exact = corner.near_cut(sigma, u, v, None);
                let read = corner.near_cut(sigma, u, v, Some(&profile));
                differ = differ.max((exact - read).abs());
            }
            println!(
                "sigma {sigma}, radius {radius}: table {:.1e} products, {tabulated:.2} ms; near {near:.2} ms \
                 ({} places, {:.1e} off the formula, sum {sum:.0})",
                (table.count * table.count * corner.nodes(sigma).len()) as f64,
                4 * (rings + 1) * (places + 1),
                differ
            );
        }
    }
}

/// A pill 320 points high, radius 160, under one layer of blur 4 (sigma 2): the corner whose
/// table would be the largest the cache holds (2048 places a side).
fn pill() -> (Vec<ShadowLayer>, [f32; 4], egui::Vec2) {
    let layer = ShadowLayer {
        offset_x: 0.0,
        offset_y: 0.0,
        blur: 4.0,
        spread: 0.0,
        color: native_theme::Color::new(0.0, 0.0, 0.0, 0.5),
        inset: false,
    };
    (vec![layer], [160.0; 4], egui::vec2(480.0, 320.0))
}

/// One mesh of the pill's layers at one pixel per point, computed afresh: its time in ms and its
/// vertices.
fn pill_miss(
    layers: &[ShadowLayer],
    corners: [f32; 4],
    size: egui::Vec2,
    cuts: Cuts,
) -> Result<(f64, usize), String> {
    let rect = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), size);
    emptied();
    let start = Instant::now();
    let corners = (corners, CornerCurve::Circular);
    let mesh = placed(rect, corners, layers, false, under_all(1.0), cuts).ok_or("no mesh")?;
    Ok((start.elapsed().as_secs_f64() * 1000.0, mesh.vertices.len()))
}

/// A large corner under a small blur builds no table, whose work would grow with the cube of the
/// radius over the blur, and its places, summed each near itself, stay within one step of the
/// formula: the pill, and one drawn in rings; kde-breeze's own corners keep their tables
/// ([`a_corners_table_is_kept`]).
#[test]
fn a_large_corner_under_a_small_blur_builds_no_table() -> Result<(), String> {
    let (mut layers, corners, size) = pill();
    let rect = egui::Rect::from_min_size(egui::pos2(37.0, 41.0), size);
    for blur in [4.0, 5.0] {
        for layer in &mut layers {
            layer.blur = blur;
        }
        emptied();
        let m = layers_against_formula(&layers, corners, rect, 1.0)?;
        assert!(m.worst <= 1.0, "blur {blur}: {:.3} steps", m.worst);
        let tables = in_cache(|cache| {
            cache
                .entries
                .values()
                .filter(|entry| matches!(entry.kept, Kept::Table(_)))
                .count()
        })?;
        assert_eq!(tables, 0, "blur {blur}");
    }
    Ok(())
}

/// No corner of a preset's shadow drawn in rings is summed without a table, at up to 4 pixels
/// per point: its products stay below a sixth of [`TABLE_WORK`].
#[test]
fn every_presets_corner_has_its_table() {
    let none = WidgetState::NONE;
    let (mut most, mut layers) = (0.0_f64, 0);
    for &preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(preset).resolve(&context);
            let parts = [
                r.button.body(none),
                r.card.container(none),
                r.checkbox.indicator(none),
                r.combo_box.field(none),
                r.dialog.panel.clone(),
                r.expander.container(none),
                r.input.field(none),
                r.list.container(none),
                r.menu.panel(none),
                r.popover.panel.clone(),
                r.progress_bar.track(none),
                r.radio.indicator(none),
                r.segmented_control.track(none),
                r.segmented_control.segment(none),
                r.sidebar.container(none),
                r.slider.thumb(none),
                r.status_bar.bar.clone(),
                r.switch.thumb(none),
                r.tooltip.panel.clone(),
                r.window.frame(WindowState::default()),
            ];
            for part in parts {
                // the corner as drawn fits its box ([`Shape::fitted`]), a pill's too, and the box
                // is no larger than the part's greatest size
                let radius = part
                    .max_size
                    .into_iter()
                    .flatten()
                    .map(|side| 0.5 * side)
                    .fold(crate::radius_of(&part).unwrap_or_default(), f32::min);
                let radius = f64::from(radius);
                for layer in part.shadows.as_deref().unwrap_or_default() {
                    for ppp in [1.0, 1.25, 1.5, 2.0, 3.0, 4.0] {
                        let sigma = 0.5 * f64::from(layer.blur) * ppp;
                        if layer.inset || sigma < RINGS_FROM {
                            continue;
                        }
                        let r = (radius + f64::from(layer.spread).max(0.0)) * ppp;
                        assert!(Table::fits(r, sigma), "{preset:?}: {r} under {sigma}");
                        most = most.max(Table::work(r, sigma));
                        layers += 1;
                    }
                }
            }
        }
    }
    assert!(layers > 0);
    assert!(most < TABLE_WORK / 6.0, "{most:.2e} products");
}

/// The cache's bound as its doc measures it: every kde-breeze part's mesh at 1, 1.25 and 2
/// pixels per point, kept twice, fits it.
#[test]
fn the_bound_holds_every_kde_mesh_twice() -> Result<(), String> {
    for ppp in [1.0, 1.25, 2.0] {
        let mut sum = 0_usize;
        for (name, part, size) in kde_cases() {
            let corners = round_of(name)
                .or_else(|| corners_of(&part))
                .ok_or("the part states no corners")?;
            let layers = part.shadows.clone().ok_or("the part states no shadows")?;
            let rect = egui::Rect::from_min_size(egui::pos2(37.0, 41.0), size);
            let shape = shadow_shape(rect, corners, &layers, false, under_all(ppp));
            let egui::Shape::Mesh(mesh) = shape else {
                return Err(format!("{name} at {ppp}: no mesh"));
            };
            sum += Kept::Mesh(mesh).bytes();
        }
        assert!(2 * sum <= CACHE_BOUND, "{sum} bytes at {ppp}");
    }
    Ok(())
}

/// A ringed layer that reaches past the clip, its part and its soft edge inside it, is drawn
/// whole, and moved by whole pixels it is computed once: the clip enters no key there. K6's
/// window frame, 50 points from the clip's right edge.
#[test]
fn a_ringed_layer_past_the_clip_is_whole_and_kept() -> Result<(), String> {
    let part = kde().window.frame(WindowState::default());
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    let clip = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0));
    let under = Under {
        clip,
        ..under_all(1.0)
    };
    emptied();
    for x in [650.0, 651.0, 652.0] {
        let rect = egui::Rect::from_min_size(egui::pos2(x, 100.0), egui::vec2(300.0, 200.0));
        let egui::Shape::Mesh(mesh) = shadow_shape(rect, corners, &layers, false, under) else {
            return Err(format!("no mesh at {x}"));
        };
        let whole = shadow_shape(rect, corners, &layers, false, under_all(1.0));
        assert_eq!(egui::Shape::Mesh(mesh.clone()), whole, "at {x}");
        assert!(mesh.calc_bounds().max.x > clip.max.x, "at {x}");
    }
    assert_eq!(computed()?, 1, "a move by whole pixels computed anew");
    Ok(())
}

/// A box a 64th of a pixel off the grid ([`EDGE_SLACK`]): every pixel outside it within one step
/// of the formula, none inside drawn, for K7's cells and K1's rings at 1 and 2 pixels per point.
#[test]
fn a_box_a_64th_of_a_pixel_off_the_grid_needs_nothing_more() -> Result<(), String> {
    use native_theme::ButtonVariant;
    let r = kde();
    let mut faults = Vec::new();
    for (name, part, size) in [
        (
            "K7 button",
            r.button.body(ButtonVariant::Standard),
            egui::vec2(100.0, 30.0),
        ),
        (
            "K1 menu",
            r.menu.panel(WidgetState::NONE),
            egui::vec2(200.0, 30.0),
        ),
    ] {
        let layers = part.shadows.clone().ok_or("the part states no shadows")?;
        let corners = corners_of(&part).ok_or("the part states no corners")?;
        for ppp in [1.0_f32, 2.0] {
            let off = (EDGE_SLACK as f32) / ppp;
            let rect = egui::Rect::from_min_size(egui::pos2(37.0 + off, 41.0 + off), size);
            let m = layers_against_formula(&layers, corners, rect, ppp)?;
            if m.worst > 1.0 || m.inside_drawn > 0 {
                faults.push(format!("{name} at {ppp}: {m:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// What a box draws over its edge's pixels: the fill by its share of them, under the line, a
/// line narrower than a pixel by its alpha times its share.
#[test]
fn an_edge_pixel_is_covered_by_what_is_drawn_there() {
    let half = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 128);
    let none = egui::Stroke::NONE;
    let line = |width| egui::Stroke::new(width, half);
    let a = 128.0 / 255.0;
    for (what, got, want) in [
        ("a fill alone", edge_cover(half, 0.0, none, 1.0), a),
        (
            "a line over the whole fill",
            edge_cover(half, 0.0, line(1.0), 1.0),
            1.0 - (1.0 - a) * (1.0 - a),
        ),
        (
            "a line over half the fill",
            edge_cover(half, 0.5, line(1.0), 1.0),
            1.0 - (1.0 - a / 2.0) * (1.0 - a),
        ),
        (
            "at two pixels per point its outer pixel lies beside the fill",
            edge_cover(half, 0.5, line(1.0), 2.0),
            a,
        ),
        (
            "a line beside the fill",
            edge_cover(half, 1.0, line(1.0), 1.0),
            a,
        ),
        (
            "half a pixel of a line over the whole fill",
            edge_cover(half, 0.0, line(0.5), 1.0),
            1.0 - (1.0 - a) * (1.0 - a / 2.0),
        ),
        (
            "nothing",
            edge_cover(egui::Color32::TRANSPARENT, 0.0, none, 1.0),
            0.0,
        ),
    ] {
        assert!((got - want).abs() < 1e-5, "{what}: {got}, not {want}");
    }
}

/// A carried frame's fill under lines side by side ends in from each lined side by the
/// alignment's share of that line, the corners' radii less by the wider of their two sides.
#[test]
fn a_carried_frames_fill_ends_under_its_sides() {
    use native_theme::{Color, Paint, Stroke, StrokeAlign, StrokeSide};
    let side = |width| StrokeSide {
        width,
        paint: Paint::Solid(Color::BLACK),
    };
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 50.0));
    let frame = egui::epaint::RectShape::filled(rect, 6, egui::Color32::WHITE);
    for (align, share) in [
        (StrokeAlign::Inside, 0.0),
        (StrokeAlign::Center, 0.5),
        (StrokeAlign::Outside, 1.0),
    ] {
        let mut part = kde().menu.panel(WidgetState::NONE);
        part.stroke = Stroke::sides(
            side(4.0),
            StrokeSide::default(),
            StrokeSide::default(),
            side(2.0),
            align,
        );
        part.stated |= PartStated::STROKE;
        let drawn = carrier::within_sides(&frame, rect, &part, None);
        let (top, left) = (4.0 * share, 2.0 * share);
        let want = egui::Rect::from_min_max(rect.min + egui::vec2(left, top), rect.max);
        assert_eq!(drawn.rect, want, "{align:?}");
        let radius = drawn.corner_radius;
        assert_eq!(
            [radius.nw, radius.ne, radius.se, radius.sw].map(f32::from),
            [6.0 - top, 6.0 - top, 6.0, 6.0 - left],
            "{align:?}"
        );
    }
}

/// Under a clip without bounds, a box past any screen with K1's layers takes no more than the
/// cache holds: it is drawn within the bound or not at all.
#[test]
fn an_unbounded_clip_and_a_huge_box_stay_within_the_bound() -> Result<(), String> {
    let part = kde().menu.panel(WidgetState::NONE);
    let layers = part.shadows.clone().ok_or("the part states no shadows")?;
    let corners = corners_of(&part).ok_or("the part states no corners")?;
    for side in [1.0e5_f32, 1.0e9, f32::MAX / 4.0] {
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(side, side));
        if let egui::Shape::Mesh(mesh) = shadow_shape(rect, corners, &layers, false, under_all(1.0))
        {
            assert!(Kept::Mesh(mesh).bytes() <= CACHE_BOUND, "{side}");
        }
    }
    Ok(())
}
