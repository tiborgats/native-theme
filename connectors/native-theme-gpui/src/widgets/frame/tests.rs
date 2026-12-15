//! The shadow trial (the plan's T1; the gpui part's *Open* 10): KDE's
//! layers painted by [`paint_outer_shadows`] on the engine's own headless
//! renderer, read back and compared per pixel with the formula of the
//! shared spec's "Shadows" (`native_theme_test_fixtures::shadow`), at
//! scale 1 and 2. A layer with no blur is tried both ways ([`Unblurred`]).
//!
//! The renderer needs a GPU adapter. Without one the test fails, unless
//! `NT_NO_GPU=1` says the machine has none (CI's step), where it is skipped.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::sync::Arc;

use gpui::{
    AppContext as _, Context, HeadlessAppContext, IntoElement, NoopTextSystem, ParentElement as _,
    Render, Styled as _, Window, canvas, div, point, px, size,
};
use native_theme::{Color, ShadowLayer};
use native_theme_test_fixtures::shadow::{Layer, Place, RoundedBox, Shadow};

use super::*;

/// The shared spec's bound: one step of 255.
const BOUND: f64 = 1.0;

/// The scales the trial draws at.
const SCALES: [f32; 2] = [1.0, 2.0];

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

    fn has_unblurred(&self) -> bool {
        self.layers.iter().any(|l| l.blur <= 0.0)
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

/// A white window with the case's part at its margin, painted by
/// [`paint_outer_shadows`]; the part itself is not drawn.
struct Trial {
    case: Case,
    unblurred: Unblurred,
}

impl Render for Trial {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let case = self.case.clone();
        let unblurred = self.unblurred;
        div().size_full().bg(gpui::white()).child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let margin = case.margin();
                    let part = RoundBox::new(
                        Bounds::new(
                            point(px(margin), px(margin)),
                            size(px(case.width), px(case.height)),
                        ),
                        [case.radius; 4],
                    );
                    paint_outer_shadows(part, &case.layers, unblurred, window);
                },
            )
            .size_full(),
        )
    }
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

/// `case` drawn at `scale` the way `unblurred` says, compared per pixel.
fn trial(case: &Case, unblurred: Unblurred, scale: f32) -> Steps {
    let margin = case.margin();
    let window_size = size(
        px(case.width + 2.0 * margin),
        px(case.height + 2.0 * margin),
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
                unblurred,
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
    let m = f64::from(margin) * s;
    let part = RoundedBox {
        x: m,
        y: m,
        width: f64::from(case.width) * s,
        height: f64::from(case.height) * s,
        radii: [f64::from(case.radius) * s; 4],
    };
    let layers: Vec<Layer> = case
        .layers
        .iter()
        .map(|l| Layer {
            offset_x: f64::from(l.offset_x) * s,
            offset_y: f64::from(l.offset_y) * s,
            blur: f64::from(l.blur) * s,
            spread: f64::from(l.spread) * s,
            color: [l.color.r, l.color.g, l.color.b, l.color.a].map(f64::from),
            inset: false,
        })
        .collect();
    let shadow = Shadow::new(part, &layers).expect("valid shadow numbers");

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
            let expected = match shadow.place(px_x, px_y) {
                Place::Edge => continue,
                Place::Inside => [1.0; 3],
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
/// part and white inside it, at scale 1 and 2, on the engine built; a layer
/// with no blur measured both ways. Run by name with `--run-ignored`: it
/// prints each case's worst step.
#[test]
#[ignore = "T1 trial: K1, K6, K8 and K11 miss one step on both engines and both ways; Open 10 decides"]
fn kde_shadows_within_one_step_of_the_formula() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    let engine = if cfg!(feature = "gpui-fast") {
        "GPUI Fast"
    } else {
        "GPUI"
    };
    let mut failed = Vec::new();
    for case in cases() {
        let routes: &[Unblurred] = if case.has_unblurred() {
            &[Unblurred::DropShadow, Unblurred::Path]
        } else {
            &[Unblurred::DropShadow]
        };
        for &route in routes {
            for scale in SCALES {
                let steps = trial(&case, route, scale);
                eprintln!(
                    "{engine}: {} {route:?} at {scale}: outside worst {:.2} at {:?}, {} over one; inside worst {:.2}",
                    case.name, steps.outside, steps.outside_at, steps.over_one, steps.inside
                );
                if steps.outside > BOUND || steps.inside > BOUND {
                    failed.push(format!("{} {route:?} at {scale}", case.name));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{engine}: over one step: {failed:?}");
}
