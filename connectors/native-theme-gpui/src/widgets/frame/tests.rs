//! The shadow trial (the plan's T1; the gpui part's *Open* 10): KDE's
//! layers painted by [`paint_outer_shadows`] on the engine's own headless
//! renderer, read back and compared per pixel with the formula of the
//! shared spec's "Shadows" (`native_theme_test_fixtures::shadow`), at
//! scale 1 and 2. gpui's own shadow missed by up to 4.58 steps at the
//! corners, and up to 26.17 for a layer with no blur moved by a fraction of a
//! pixel (K8); a corner radius fitted to its shader by up to 1.75; the mesh
//! ([`mesh`]) is within 0.71 on both engines.
//!
//! The renderer needs a GPU adapter. Without one the test fails, unless
//! `NT_NO_GPU=1` says the machine has none (CI's step), where it is skipped.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

mod curved;
mod desktops;
mod measured;

use std::sync::Arc;

use gpui::{AppContext as _, Context, HeadlessAppContext, NoopTextSystem, Render, canvas, size};
use native_theme::{Color, ShadowLayer};
use native_theme_test_fixtures::shadow::{Layer, Place, RoundedBox, Shadow};

use super::*;

/// The shared spec's bound: one step of 255.
const BOUND: f64 = 1.0;

/// The scales the trial draws at.
const SCALES: [f32; 2] = [1.0, 2.0];

/// The fractional scale the trial draws at too, with the part off the
/// device grid under a translucent fill (the G1 review's fixes, item 3).
const OFF_GRID_SCALE: f32 = 1.25;

/// A part's box and its layers (the front one first), in logical pixels.
#[derive(Clone, Debug)]
struct Case {
    name: &'static str,
    width: f32,
    height: f32,
    radius: f32,
    layers: Vec<ShadowLayer>,
}

impl Case {
    /// Room round the part for the formula's reach, seven standard
    /// deviations (`shadow.rs`, `REACH`), and the layers' offsets and
    /// spreads.
    fn margin(&self) -> f32 {
        let room = self
            .layers
            .iter()
            .map(|l| 3.5 * l.blur + l.offset_x.abs().max(l.offset_y.abs()) + l.spread.max(0.0))
            .fold(0.0, f32::max);
        (room + 2.0).ceil()
    }
}

/// A layer `(x, y, blur, spread)` of `color`.
fn layer(x: f32, y: f32, blur: f32, spread: f32, color: Color) -> ShadowLayer {
    ShadowLayer {
        offset_x: x,
        offset_y: y,
        blur,
        spread,
        color,
        inset: false,
    }
}

/// A black layer `(x, y, blur, spread, alpha)`.
fn black(x: f32, y: f32, blur: f32, spread: f32, alpha: f32) -> ShadowLayer {
    layer(x, y, blur, spread, Color::new(0.0, 0.0, 0.0, alpha))
}

/// KDE's layers of the shared spec's shadow test, each from its row of
/// `docs/todo_v0.8.3_correct-values-facts/kde-more.md`, the blurs of K11 to
/// K13 as the shared spec's "Shadows" fits them; the corners are
/// `Frame_FrameRadius` 5 (kde.md U25). The sizes of K1, K6 and K11 to K13
/// are those their rows fit at; a button's, a slider handle's and a
/// segment's are the trial's own. The same cases as iced's trial
/// (`examples/trial-shadow.rs`, `cases`).
fn cases() -> Vec<Case> {
    let case = |name, width, height, radius, layers| Case {
        name,
        width,
        height,
        radius,
        layers,
    };
    let grey = f32::from(0xe8_u8) / 255.0;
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
            vec![
                black(0.0, 2.0, 10.7, 0.0, 0.05),
                layer(0.0, 1.0, 0.0, 0.0, Color::new(grey, grey, grey, 0.6)),
            ],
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

/// How the part is placed and filled.
#[derive(Clone, Copy, Debug)]
struct Setting {
    /// Where the part lies past the margin, in logical pixels.
    past: (f32, f32),
    /// The fill painted over the part after its shadows, if any.
    fill: Option<Color>,
}

/// On the margin, with no fill: T1 as the plan first states it.
const PLAIN: Setting = Setting {
    past: (0.0, 0.0),
    fill: None,
};

/// A white window with the case's part past its margin, painted by
/// [`paint_outer_shadows`], and the setting's fill, if any, over the part
/// as [`PartFrame`] paints it.
struct Trial {
    case: Case,
    setting: Setting,
}

impl Render for Trial {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let case = self.case.clone();
        let setting = self.setting;
        div().size_full().bg(gpui::white()).child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let margin = case.margin();
                    let (x, y) = setting.past;
                    let bounds = Bounds::new(
                        point(px(margin + x), px(margin + y)),
                        size(px(case.width), px(case.height)),
                    );
                    let part = RoundBox::new(bounds, [case.radius; 4], true);
                    let under = setting.fill.map(|fill| fill.a);
                    paint_outer_shadows(part, &case.layers, under, 1.0, "trial", window);
                    if let Some(fill) = setting.fill {
                        window.paint_quad(
                            gpui::fill(bounds, crate::to_hsla(fill)).corner_radii(px(case.radius)),
                        );
                    }
                },
            )
            .size_full(),
        )
    }
}

/// `layers` in the formula's numbers, in device pixels at the scale `s`.
fn formula_layers(layers: &[ShadowLayer], s: f64) -> Vec<Layer> {
    layers
        .iter()
        .map(|l| Layer {
            offset_x: f64::from(l.offset_x) * s,
            offset_y: f64::from(l.offset_y) * s,
            blur: f64::from(l.blur) * s,
            spread: f64::from(l.spread) * s,
            color: [l.color.r, l.color.g, l.color.b, l.color.a].map(f64::from),
            inset: false,
        })
        .collect()
}

/// The worst differences, in steps of 255, over the pixels outside the
/// part, and over those inside it (which must stay white).
#[derive(Debug, Default)]
struct Steps {
    outside: f64,
    outside_at: (u32, u32),
    inside: f64,
    over_one: usize,
}

/// `case` drawn at `scale` as `setting` places and fills it, compared per
/// pixel: inside the part with its fill over white, if any.
fn trial(case: &Case, scale: f32, setting: Setting) -> Steps {
    let margin = case.margin();
    let (past_x, past_y) = setting.past;
    let window_size = size(
        px(case.width + 2.0 * margin + past_x.ceil()),
        px(case.height + 2.0 * margin + past_y.ceil()),
    );
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(NoopTextSystem),
        Arc::new(()),
        gpui::platform::current_headless_renderer,
    );
    let trial_case = case.clone();
    let handle = cx
        .open_window(window_size, move |_, cx| {
            cx.new(|_| Trial {
                case: trial_case,
                setting,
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

    let s = f64::from(scale);
    let part = RoundedBox {
        x: f64::from(margin + past_x) * s,
        y: f64::from(margin + past_y) * s,
        width: f64::from(case.width) * s,
        height: f64::from(case.height) * s,
        radii: [f64::from(case.radius) * s; 4],
    };
    let layers = formula_layers(&case.layers, s);
    let shadow = Shadow::new(part, &layers).expect("valid shadow numbers");

    let inside = match setting.fill {
        Some(fill) => {
            let a = f64::from(fill.a);
            [fill.r, fill.g, fill.b].map(|c| f64::from(c) * a + 1.0 - a)
        }
        None => [1.0; 3],
    };
    // gpui paints the fill's quad with each edge on a device pixel, rounded
    // half toward zero (gpui `util.rs` `round_half_toward_zero`,
    // `Window::snap_bounds`): a pixel its edge crosses, or that it leaves on
    // the other side of the part's edge, is neither the formula's inside nor
    // its outside.
    let snap = |logical: f32| {
        let device = logical * scale;
        f64::from((device.abs() - 0.5).ceil().copysign(device))
    };
    let filled = setting.fill.and_then(|_| {
        let (left, top) = (snap(margin + past_x), snap(margin + past_y));
        let right = snap(margin + past_x + case.width);
        let bottom = snap(margin + past_y + case.height);
        let drawn = RoundedBox {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
            radii: [f64::from(case.radius) * s; 4],
        };
        Shadow::new(drawn, &[]).ok()
    });
    assert_eq!(filled.is_some(), setting.fill.is_some(), "the fill's box");
    let (width, height) = image.dimensions();
    assert_eq!(
        (width, height),
        (
            (f32::from(window_size.width) * scale).round() as u32,
            (f32::from(window_size.height) * scale).round() as u32
        ),
        "{}: the capture is the window at scale {scale}",
        case.name
    );
    let mut steps = Steps::default();
    for y in 0..height {
        for x in 0..width {
            let drawn = image.get_pixel(x, y).0;
            let (px_x, px_y) = (x as i32, y as i32);
            if filled
                .as_ref()
                .is_some_and(|f| f.place(px_x, px_y) != shadow.place(px_x, px_y))
            {
                continue;
            }
            let expected = match shadow.place(px_x, px_y) {
                Place::Edge => continue,
                Place::Inside => inside,
                Place::Outside => shadow.over([1.0; 3], px_x, px_y).expect("an outside pixel"),
            };
            let worst = (0..3)
                .map(|c| (f64::from(drawn[c]) - expected[c] * 255.0).abs())
                .fold(0.0, f64::max);
            if shadow.place(px_x, px_y) == Place::Inside {
                steps.inside = steps.inside.max(worst);
                continue;
            }
            if worst > BOUND {
                steps.over_one += 1;
            }
            if worst > steps.outside {
                steps.outside = worst;
                steps.outside_at = (x, y);
            }
        }
    }
    steps
}

/// T1: every KDE case within one step of 255 of the formula outside its
/// part and white inside it, at scale 1 and 2, on the engine built; and at
/// 1.25 with the part off the device grid under a translucent fill, where
/// the pixels gpui's snapped fill and the part's edge disagree on are left
/// out with the edge's (the edge row itself is
/// [`edge_pixels_hold_the_shadow_by_the_share_the_box_leaves`]'s). It
/// prints each case's worst step (`--no-capture`).
#[test]
fn kde_shadows_within_one_step_of_the_formula() {
    assert_within_one_step(cases());
}

/// Each of `cases` within one step of 255 of the formula, as
/// [`kde_shadows_within_one_step_of_the_formula`] says.
fn assert_within_one_step(cases: Vec<Case>) {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    let engine = if cfg!(feature = "gpui-fast") {
        "GPUI Fast"
    } else {
        "GPUI"
    };
    let off_grid = Setting {
        past: (0.3, 0.7),
        fill: Some(Color::new(0.2, 0.4, 0.6, 0.5)),
    };
    let runs = SCALES
        .map(|scale| (scale, PLAIN))
        .into_iter()
        .chain([(OFF_GRID_SCALE, off_grid)]);
    // One case after the other took minutes, the formula being summed for
    // every pixel of every layer's reach.
    let trials: Vec<_> = cases
        .into_iter()
        .map(|case| {
            let runs = runs.clone();
            let name = case.name;
            let trials = std::thread::spawn(move || {
                runs.map(|(scale, setting)| {
                    let what = format!("{name} at {scale}, {setting:?}");
                    (what, trial(&case, scale, setting))
                })
                .collect::<Vec<_>>()
            });
            (name, trials)
        })
        .collect();
    let mut failed = Vec::new();
    for (name, trials) in trials {
        let Ok(trials) = trials.join() else {
            failed.push(format!("{name}: its trial stopped"));
            continue;
        };
        for (what, steps) in trials {
            eprintln!(
                "{engine}: {what}: outside worst {:.2} at {:?}, {} over one; inside worst {:.2}",
                steps.outside, steps.outside_at, steps.over_one, steps.inside
            );
            if steps.outside > BOUND || steps.inside > BOUND {
                failed.push(what);
            }
        }
    }
    assert!(failed.is_empty(), "{engine}: over one step: {failed:?}");
}

/// Every device pixel, for a clip that cuts nothing.
const EVERYWHERE: [f64; 4] = [
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
    f64::INFINITY,
    f64::INFINITY,
];

/// The patch that paints the device pixel `(x, y)`.
fn patch_at(patches: &[mesh::Patch], x: i32, y: i32) -> Option<mesh::Patch> {
    patches
        .iter()
        .find(|p| p.x0 <= x && x < p.x1 && p.y0 <= y && y < p.y1)
        .copied()
}

/// The pixels of the bottom edge's row of KDE's menu (K1) off the grid at
/// 1.25, away from its corners, under no fill, a fill of alpha 0.5 and an
/// opaque fill: each holds the layers' alpha `a` times `1 − c` with no
/// fill, times `(1 − c) / (1 − c·f)` under a fill of alpha `f`, and the
/// whole `a` under an opaque fill, within one step, `c` the share the box
/// covers. The formula leaves an edge pixel out, so `a` is read from a box
/// moved up by 3 px whose layers are moved down by as much: the same layers,
/// the pixel now outside the box (as iced's painter's test reads it).
#[test]
fn edge_pixels_hold_the_shadow_by_the_share_the_box_leaves() {
    let case = &cases()[0];
    let scale = OFF_GRID_SCALE;
    let s = f64::from(scale);
    let part = RoundBox::new(
        Bounds::new(
            point(px(case.margin() + 0.3), px(case.margin() + 0.7)),
            size(px(case.width), px(case.height)),
        ),
        [case.radius; 4],
        true,
    );
    let device = part.device(scale, [0.0; 2]);
    let layers = outer_layers(&case.layers, scale);
    let row = device.bottom.floor();
    let c = device.bottom - row;
    assert!(c > 0.1 && c < 0.9, "the bottom edge crosses its row: {c}");

    let shift = 3.0;
    let moved = RoundedBox {
        x: device.left,
        y: device.top - shift,
        width: device.right - device.left,
        height: device.bottom - device.top,
        radii: device.radii.map(|[across, _]| across),
    };
    let moved_layers: Vec<Layer> = formula_layers(&case.layers, s)
        .into_iter()
        .map(|l| Layer {
            offset_y: l.offset_y + shift,
            ..l
        })
        .collect();
    let formula = Shadow::new(moved, &moved_layers).ok();
    assert!(formula.is_some(), "valid shadow numbers");
    let Some(formula) = formula else { return };

    let y = row as i32;
    let corner = device.radii[3][0] + 2.0;
    let xs = (device.left + corner).ceil() as i32..(device.right - corner).floor() as i32;
    let mut worst = 0.0_f64;
    for under in [None, Some(0.5), Some(1.0)] {
        let patches = mesh::mesh(&device, &layers, under, EVERYWHERE);
        assert!(patches.is_ok(), "{under:?}: the mesh is built");
        let Ok(patches) = patches else { return };
        for x in xs.clone() {
            let over = formula.over([1.0; 3], x, y);
            assert!(over.is_some(), "({x}, {y}) is outside the moved box");
            let Some(over) = over else { return };
            // Black layers over white: what they leave of the white.
            let a = 1.0 - over[0];
            let want = match under {
                None => a * (1.0 - c),
                Some(f) if f < 1.0 => a * (1.0 - c) / (1.0 - c * f),
                Some(_) => a,
            };
            let patch = patch_at(&patches, x, y);
            assert!(patch.is_some(), "{under:?}: ({x}, {y}) is painted");
            let Some(patch) = patch else { return };
            let drawn = f64::from(patch.color[3]);
            let off = (drawn - want).abs() * 255.0;
            worst = worst.max(off);
            assert!(
                off <= BOUND,
                "{under:?} at ({x}, {y}): {drawn} against {want}"
            );
        }
    }
    eprintln!("the edge row within {worst:.3} steps of the share the box leaves");
}

/// A black layer of alpha 0.5, grown by `growth` and blurred by `sigma`
/// device pixels.
fn grown(growth: f64, sigma: f64) -> MeshLayer {
    MeshLayer {
        growth,
        dx: 0.0,
        dy: 0.0,
        sigma,
        color: [0.0, 0.0, 0.0, 0.5],
    }
}

/// A box of `width` by `height` device pixels at `(x, y)`, its corners
/// `radius`.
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

/// A mesh past [`mesh::BOUND`] or [`mesh::WORK`] is not built and leaves
/// the cache as it was: a spread of 1e4 px and a blur of 1e9 px over every
/// pixel, and a layer whose numbers are not finite; the same spread clipped
/// to a window of 200 by 200 device pixels is built, within it.
#[test]
fn a_mesh_past_the_bound_is_not_built_and_the_clip_bounds_it() {
    let part = device_box(0.0, 0.0, 100.0, 40.0, 5.0);
    let layer = grown;
    let before = mesh::cached_count();
    for (what, layers) in [
        ("spread 1e4", vec![layer(1e4, 0.0)]),
        ("blur 1e9", vec![layer(0.0, 0.5e9)]),
        ("an infinite box", vec![layer(f64::INFINITY, 0.0)]),
        ("a box not a number", vec![layer(f64::NAN, 0.0)]),
    ] {
        assert_eq!(
            mesh::mesh(&part, &layers, None, EVERYWHERE).err(),
            Some(mesh::TooLarge),
            "{what}"
        );
        assert_eq!(mesh::cached_count(), before, "{what}: nothing cached");
    }
    let clipped = mesh::mesh(
        &part,
        &[layer(1e4, 0.0)],
        None,
        [-50.0, -50.0, 150.0, 150.0],
    );
    assert!(clipped.is_ok(), "clipped to the window, it is built");
    let Ok(clipped) = clipped else { return };
    assert!(!clipped.is_empty(), "and painted");
    assert!(
        clipped
            .iter()
            .all(|p| p.x0 >= -50 && p.y0 >= -50 && p.x1 <= 150 && p.y1 <= 150),
        "within the window"
    );
}

/// A part of the fill `fill` and the line `line` (width, colour, alignment),
/// each where given.
fn part_of(fill: Option<Color>, line: Option<(f32, Color, StrokeAlign)>) -> PartStyle {
    let mut part = PartStyle::default();
    if let Some(fill) = fill {
        part.fill = native_theme::Paint::Solid(fill);
        part.stated |= PartStated::FILL;
    }
    if let Some((width, colour, align)) = line {
        part.stroke = Stroke::uniform_aligned(width, colour, align);
        part.stated |= PartStated::STROKE;
    }
    part
}

/// What lies over the share of an edge pixel the box covers, which the
/// outer shadows' edge cells are cut by (`Look::under`, the shared spec's
/// §4): a filled part with no line, its fill (the G11 G10 review, item 1:
/// it was lost there); an opaque line inside the edge on no fill and on a
/// translucent fill, the line whole; a translucent line inside over a
/// translucent fill, both composited, `1 − (1 − f)(1 − σ)`; a line centred
/// on the fill's edge, over the share of the pixel the fill reaches; a line
/// round the fill, its own alone; a line narrower than a device pixel, its
/// alpha by its share of the pixel; a line on one side alone, what lies on
/// the side that has least; neither fill nor line, nothing; a faded part,
/// its faded alphas.
#[test]
fn the_shadow_is_cut_by_all_that_lies_over_the_edge() {
    let half = |c: Color| Color { a: 0.5, ..c };
    let grey = Color::new(0.5, 0.5, 0.5, 1.0);
    let below = |align| {
        let none = native_theme::StrokeSide::default;
        let line = native_theme::StrokeSide {
            width: 1.0,
            paint: native_theme::Paint::Solid(grey),
        };
        let mut part = part_of(Some(half(grey)), None);
        part.stroke = Stroke::sides(none(), none(), line, none(), align);
        part.stated |= PartStated::STROKE;
        part
    };
    let cases: [(&str, PartStyle, f32, f32, Option<f32>); 14] = [
        (
            "filled, no line",
            part_of(Some(half(grey)), None),
            1.0,
            1.0,
            Some(0.5),
        ),
        (
            "opaque line inside, no fill",
            part_of(None, Some((1.0, grey, StrokeAlign::Inside))),
            1.0,
            1.0,
            Some(1.0),
        ),
        (
            "opaque line inside, translucent fill",
            part_of(Some(half(grey)), Some((1.0, grey, StrokeAlign::Inside))),
            1.0,
            1.0,
            Some(1.0),
        ),
        (
            "translucent line inside, translucent fill",
            part_of(
                Some(half(grey)),
                Some((1.0, half(grey), StrokeAlign::Inside)),
            ),
            1.0,
            1.0,
            Some(0.75),
        ),
        (
            "opaque line centred on the fill's edge",
            part_of(Some(half(grey)), Some((1.0, grey, StrokeAlign::Center))),
            1.0,
            1.0,
            Some(1.0),
        ),
        (
            "translucent line centred, the fill under half the pixel",
            part_of(
                Some(half(grey)),
                Some((1.0, half(grey), StrokeAlign::Center)),
            ),
            1.0,
            1.0,
            Some(0.625),
        ),
        (
            "translucent line centred, the fill a device pixel in",
            part_of(
                Some(half(grey)),
                Some((1.0, half(grey), StrokeAlign::Center)),
            ),
            1.0,
            2.0,
            Some(0.5),
        ),
        (
            "translucent line round the fill",
            part_of(
                Some(grey),
                Some((1.0, Color { a: 0.25, ..grey }, StrokeAlign::Outside)),
            ),
            1.0,
            1.0,
            Some(0.25),
        ),
        (
            "line half a device pixel wide",
            part_of(Some(half(grey)), Some((0.5, grey, StrokeAlign::Inside))),
            1.0,
            1.0,
            Some(0.75),
        ),
        (
            "line on the bottom alone, over the fill",
            below(StrokeAlign::Inside),
            1.0,
            1.0,
            Some(0.5),
        ),
        (
            "line on the bottom alone, round the fill",
            below(StrokeAlign::Outside),
            1.0,
            1.0,
            Some(0.5),
        ),
        ("neither", part_of(None, None), 1.0, 1.0, None),
        ("faded fill", part_of(Some(grey), None), 0.5, 1.0, Some(0.5)),
        (
            "faded line on a faded fill",
            part_of(Some(grey), Some((1.0, grey, StrokeAlign::Inside))),
            0.5,
            1.0,
            Some(0.75),
        ),
    ];
    for (what, part, fade, scale, want) in cases {
        let frame = PartFrame::new(&part, "test");
        assert!(frame.is_ok(), "{what}: the part maps");
        let Ok(frame) = frame else { return };
        let got = frame.rest().under(fade, scale);
        assert!(
            match (got, want) {
                (Some(got), Some(want)) => (got - want).abs() < 1e-6,
                (None, None) => true,
                _ => false,
            },
            "{what}: {got:?} against {want:?}"
        );
    }
}

/// A look's fill on its way from one to the next is mixed premultiplied in
/// sRGB: a translucent black and a white go to a blue through blues, and a
/// colour goes to none, and comes from none, in its own colour. By the hue
/// the black and the white passed green half way. At either end, and where a
/// curve passes it, the fill is the stated one itself.
#[test]
fn a_fill_goes_to_the_next_past_no_other_hue() {
    let bare = Look::of(&PartStyle::default(), "test").expect("a look");
    let filled = |fill: Option<[f32; 4]>| Look {
        fill: fill.map(|[r, g, b, a]| crate::hsla(Color::new(r, g, b, a))),
        ..bare.clone()
    };
    let (black, white) = ([0.0, 0.0, 0.0, 0.1], [1.0; 4]);
    let blue = [0.0, 0.5, 1.0, 1.0];
    for (from, to, t, want) in [
        // (0.1 x 0 + 1 x 0.5) / (0.1 + 1) and (0.1 x 0 + 1 x 1) / (0.1 + 1).
        (Some(black), Some(blue), 0.5, [0.0, 0.4545, 0.9091, 0.55]),
        (Some(white), Some(blue), 0.5, [0.5, 0.75, 1.0, 1.0]),
        (Some(blue), None, 0.25, [0.0, 0.5, 1.0, 0.75]),
        (None, Some(blue), 0.25, [0.0, 0.5, 1.0, 0.25]),
    ] {
        let (from, to) = (filled(from), filled(to));
        let drawn = from.interpolate(&to, t).fill.map(Hsla::to_rgb);
        assert!(
            drawn.is_some_and(|c| {
                [c.r, c.g, c.b, c.a]
                    .iter()
                    .zip(want)
                    .all(|(got, want)| (got - want).abs() < 0.001)
            }),
            "{t}: {drawn:?}, not {want:?}"
        );
    }
    let (from, to) = (filled(Some(black)), filled(Some(blue)));
    for (t, stated) in [(-0.1, &from), (0.0, &from), (1.0, &to), (1.1, &to)] {
        assert_eq!(from.interpolate(&to, t).fill, stated.fill, "at {t}");
    }
}

/// K199's gate (core round 63, item 5): an over-long radius is cut per
/// axis, a quarter ellipse, only where the theme states Qt's painter; under
/// adwaita, which states none, it is cut to half the shorter side on both
/// axes, as gpui fits a quad's radii, so the corner stays a quarter circle.
#[test]
fn an_over_long_radius_is_cut_per_axis_only_under_qts_painter() {
    use native_theme::{Preset, RasterRule, Theme, ThemeContext};
    let adwaita = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_ne!(
        adwaita.layout.raster_rule,
        Some(RasterRule::QtRaster),
        "precondition: adwaita states no Qt painter"
    );
    let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(8.0), px(32.0)));
    let toolkit = RoundBox::new(bounds, [10.0; 4], false);
    assert_eq!(toolkit.circular(), Some([4.0; 4]), "gpui's own fit");
    let qt = RoundBox::new(bounds, [10.0; 4], true);
    assert_eq!(qt.circular(), None, "Qt's cut: a quarter ellipse");
    assert_eq!(qt.radii, [[4.0, 10.0]; 4]);
}

/// kde-breeze's scroll bar thumb (review 23 of the gpui lane, S3; probe
/// FP2, core commit 9ddba2321): the path its line runs along is core's
/// `QtPath::rounded_box` with the connector's box and radii, and that is
/// the path `QtPath::rounded_rect` builds for Breeze's `drawRoundedRect`
/// at the stated corner less the line's centre, cut on each axis: quarter
/// ellipses 3.4995 across and 4.0 along the bar on FP2's 8 by 32 handle,
/// both orientations, every state, light and dark. The outline's corners
/// are 4.0 across and 4.5005 along, so neither is a quad's.
#[test]
fn the_scroll_bar_thumbs_corners_are_qts_quarter_ellipses() {
    use native_theme::{
        Orientation, Preset, QtBoxPath, QtPath, QtPathElement, StyleQuery, Theme, ThemeContext,
    };
    let points = |path: &QtPath| -> Vec<[f64; 2]> {
        path.elements()
            .iter()
            .flat_map(|element| match *element {
                QtPathElement::MoveTo(to) | QtPathElement::LineTo(to) => vec![to],
                QtPathElement::CubicTo(a, b, to) => vec![a, b, to],
                _ => vec![[f64::NAN; 2]],
            })
            .collect()
    };
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&context);
        for (orientation, [w, h], want) in [
            (Orientation::Vertical, [8.0, 32.0], [3.4995, 4.0]),
            (Orientation::Horizontal, [32.0, 8.0], [4.0, 3.4995]),
        ] {
            for state in [
                WidgetState::NONE,
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::DISABLED,
            ] {
                let what = format!("{orientation:?} {state:?}");
                let part = r
                    .scrollbar
                    .thumb(StyleQuery::new(state).orientation(orientation));
                let look = Look::of(&part, "scrollbar.thumb");
                assert!(look.is_ok(), "{what}: the thumb maps");
                let Ok(mut look) = look else { return };
                assert!(
                    r.layout.raster_rule == Some(native_theme::RasterRule::QtRaster),
                    "kde-breeze states Qt's painter"
                );
                look.qt_corners = true;
                let Some(Ring { width, .. }) = look.ring() else {
                    panic!("{what}: one line round the thumb");
                };
                let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(w), px(h)));
                let outline = RoundBox::new(bounds, look.radii, true);
                assert_eq!(outline.circular(), None, "{what}: the outline");
                let along = |[a, b]: [f32; 2]| if w < h { [a, b] } else { [b, a] };
                for radius in outline.radii {
                    let [across, down] = along(radius);
                    assert!(
                        (across - 4.0).abs() < 1e-5 && (down - 4.5005).abs() < 1e-5,
                        "{what}: outline {radius:?}"
                    );
                }
                let line = look.line_path(bounds, width);
                assert_eq!(line.circular(), None, "{what}: the line's path");
                let rect = [line.left, line.top, line.width(), line.height()].map(f64::from);
                let radii = line.radii.map(|radius| radius.map(f64::from));
                for radius in radii {
                    assert!(
                        (radius[0] - want[0]).abs() < 1e-5 && (radius[1] - want[1]).abs() < 1e-5,
                        "{what}: path {radius:?}"
                    );
                }
                let centre = f64::from(width) / 2.0;
                let stated = match part.corners.radius {
                    native_theme::CornerRadius::Uniform(r) => f64::from(r),
                    _ => f64::NAN,
                };
                let breeze = QtPath::rounded_rect(
                    [
                        centre,
                        centre,
                        f64::from(w) - 2.0 * centre,
                        f64::from(h) - 2.0 * centre,
                    ],
                    [stated - centre; 2],
                );
                let ours = QtPath::rounded_box(rect, radii, QtBoxPath::TopClockwise);
                let (Some(breeze), Some(ours)) = (breeze, ours) else {
                    panic!("{what}: both paths are built");
                };
                let (breeze, ours) = (points(&breeze), points(&ours));
                assert_eq!(breeze.len(), ours.len(), "{what}: the elements");
                for (b, o) in breeze.iter().zip(&ours) {
                    assert!(
                        (b[0] - o[0]).abs() < 1e-5 && (b[1] - o[1]).abs() < 1e-5,
                        "{what}: {o:?} against Breeze's {b:?}"
                    );
                }
            }
        }
    }
}
