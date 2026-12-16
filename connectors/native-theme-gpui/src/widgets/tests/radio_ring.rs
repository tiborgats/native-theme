//! The radio's 1 px ring beside Breeze's (0.8.3 spec, the gpui part, G18,
//! item 2; exception 698), on the engine's own headless renderer: drawn by
//! [`Radio`], by quads whose fill ends at the line's middle, and as a path
//! of two discs. Breeze's pixels are read at scale 1 alone.
//!
//! The renderer needs a GPU adapter; `NT_NO_GPU=1` says the machine has none
//! (CI's step) and skips the test.

use std::sync::Arc;

use gpui::{HeadlessAppContext, NoopTextSystem, PathBuilder, canvas, size};

use super::*;

/// The upper left quarter of Breeze's circle, 16 px across, as `0xrrggbb`,
/// row by row; the other three mirror it within one step of 255. Measured
/// 2026-12-15 (offscreen, Breeze 6.8.4, scale 1; kde-more.md K165, K166).
type Quarter = [[u32; 8]; 8];

const LIGHT: Quarter = [
    [
        0xeff0f1, 0xeff0f1, 0xeff0f1, 0xeff0f1, 0xe9eaeb, 0xd9dbdb, 0xcecfd0, 0xc9cbcc,
    ],
    [
        0xeff0f1, 0xeff0f1, 0xeeeff0, 0xd9dbdc, 0xcbcdce, 0xe2e3e3, 0xf3f3f3, 0xf9f9f9,
    ],
    [
        0xeff0f1, 0xeeeff0, 0xd3d5d6, 0xd8dada, 0xfafafa, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc,
    ],
    [
        0xeff0f1, 0xd9dbdc, 0xd8dada, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc,
    ],
    [
        0xe9eaeb, 0xcbcdce, 0xfafafa, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc,
    ],
    [
        0xd9dbdb, 0xe2e3e3, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc,
    ],
    [
        0xcecfd0, 0xf3f3f3, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc,
    ],
    [
        0xc9cbcc, 0xf9f9f9, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc, 0xfcfcfc,
    ],
];

const DARK: Quarter = [
    [
        0x202326, 0x202326, 0x202326, 0x202326, 0x262a2c, 0x393b3e, 0x45484a, 0x4a4c4f,
    ],
    [
        0x202326, 0x202326, 0x202326, 0x383b3e, 0x474a4d, 0x393c40, 0x303236, 0x2b2e32,
    ],
    [
        0x202326, 0x202326, 0x3f4144, 0x3f4144, 0x2a2d31, 0x292c30, 0x292c30, 0x292c30,
    ],
    [
        0x202326, 0x383b3e, 0x3f4144, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30,
    ],
    [
        0x262a2c, 0x474a4d, 0x2a2d31, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30,
    ],
    [
        0x393b3e, 0x393c40, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30,
    ],
    [
        0x45484a, 0x303236, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30,
    ],
    [
        0x4a4c4f, 0x2b2e32, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30, 0x292c30,
    ],
];

/// Checked, the dot's pixels ([`DOT`]) left 0: the dot is not compared.
const LIGHT_CHECKED: Quarter = [
    [
        0xeff0f1, 0xeff0f1, 0xeff0f1, 0xeff0f1, 0xbddeef, 0x60bcea, 0x41b0ea, 0x3daee9,
    ],
    [
        0xeff0f1, 0xeff0f1, 0xe9eef1, 0x63bbeb, 0x3faee9, 0x61bcec, 0x96d2f2, 0xb4dff5,
    ],
    [
        0xeff0f1, 0xe9eef1, 0x4db4ea, 0x4eb5eb, 0xb7e0f4, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6,
    ],
    [
        0xeff0f1, 0x63bbeb, 0x4eb5eb, 0xc0e4f6, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6,
    ],
    [
        0xbddeef, 0x3faee9, 0xb7e0f4, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6,
    ],
    [0x60bcea, 0x61bcec, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6, 0, 0, 0],
    [0x41b0ea, 0x96d2f2, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6, 0, 0, 0],
    [0x3daee9, 0xb4dff5, 0xc2e4f6, 0xc2e4f6, 0xc2e4f6, 0, 0, 0],
];

const DARK_CHECKED: Quarter = [
    [
        0x202326, 0x202326, 0x202326, 0x202326, 0x284a5c, 0x3793c2, 0x3caae4, 0x3daee9,
    ],
    [
        0x202326, 0x202326, 0x20272c, 0x3790c1, 0x3dace6, 0x3994c5, 0x337092, 0x305d74,
    ],
    [
        0x202326, 0x20272c, 0x3aa2d8, 0x3ba2d8, 0x305b72, 0x2f5368, 0x2f5368, 0x2f5368,
    ],
    [
        0x202326, 0x3790c1, 0x3ba2d8, 0x2f5469, 0x2f5368, 0x2f5368, 0x2f5368, 0x2f5368,
    ],
    [
        0x284a5c, 0x3dace6, 0x305b72, 0x2f5368, 0x2f5368, 0x2f5368, 0x2f5368, 0x2f5368,
    ],
    [0x3793c2, 0x3994c5, 0x2f5368, 0x2f5368, 0x2f5368, 0, 0, 0],
    [0x3caae4, 0x337092, 0x2f5368, 0x2f5368, 0x2f5368, 0, 0, 0],
    [0x3daee9, 0x305d74, 0x2f5368, 0x2f5368, 0x2f5368, 0, 0, 0],
];

/// The first row and column of a [`Quarter`] that the dot reaches.
const DOT: usize = 5;

/// The circle's diameter and the line's width, in logical pixels.
const CIRCLE: f32 = 16.0;
const LINE: f32 = 1.0;

/// How the circle is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ring {
    /// As [`Radio`] draws it.
    Ours,
    /// The fill's quad ending at the line's middle, and the line's quad.
    TwoQuads,
    /// The fill as a disc ending at the line's middle and the line as the
    /// path between two discs.
    Discs,
}

/// A circle of radius `r` round `c`, two half arcs.
fn circle(path: &mut PathBuilder, c: gpui::Point<Pixels>, r: f32) {
    let radii = point(px(r), px(r));
    let (left, right) = (point(c.x - px(r), c.y), point(c.x + px(r), c.y));
    path.move_to(left);
    path.arc_to(radii, px(0.), false, true, right);
    path.arc_to(radii, px(0.), false, true, left);
    path.close();
}

struct Page {
    ring: Ring,
    checked: bool,
    ground: gpui::Hsla,
    fill: gpui::Hsla,
    line: gpui::Hsla,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (ring, fill, line) = (self.ring, self.fill, self.line);
        let page = div().size_full().p(px(4.)).bg(self.ground);
        if ring == Ring::Ours {
            return page.child(Radio::new("r").checked(self.checked));
        }
        page.child(
            canvas(
                |_, _, _| (),
                move |at, (), window, _| {
                    let quad = |inset: f32, background: gpui::Hsla, width: f32| {
                        let side = px(CIRCLE - 2.0 * inset);
                        gpui::quad(
                            Bounds::new(
                                point(at.left() + px(inset), at.top() + px(inset)),
                                size(side, side),
                            ),
                            px(CIRCLE / 2.0 - inset),
                            background,
                            px(width),
                            line,
                            gpui::BorderStyle::Solid,
                        )
                    };
                    match ring {
                        Ring::Ours => {}
                        Ring::TwoQuads => {
                            window.paint_quad(quad(LINE / 2.0, fill, 0.0));
                            window.paint_quad(quad(0.0, gpui::transparent_black(), LINE));
                        }
                        Ring::Discs => {
                            let r = CIRCLE / 2.0;
                            let c = point(at.left() + px(r), at.top() + px(r));
                            for (radii, colour) in
                                [(vec![r - LINE / 2.0], fill), (vec![r, r - LINE], line)]
                            {
                                let mut path = PathBuilder::fill();
                                for r in radii {
                                    circle(&mut path, c, r);
                                }
                                let built = path.build();
                                assert!(built.is_ok(), "the discs build");
                                if let Ok(path) = built {
                                    window.paint_path(path, colour);
                                }
                            }
                        }
                    }
                },
            )
            .size(px(CIRCLE)),
        )
    }
}

/// The largest difference of `ring` from `breeze` under `ctx`, in steps of
/// 255.
fn steps(ring: Ring, ctx: &ThemeContext, checked: bool, breeze: &Quarter) -> u32 {
    let r = preset_resolved(Preset::KdeBreeze, ctx);
    let look = CheckboxLook::radio(&r, checked, false).expect("the radio maps");
    let ground = ground_of(&r).expect("the theme states the window's ground");
    let mut cx = HeadlessAppContext::with_platform(
        Arc::new(NoopTextSystem),
        Arc::new(()),
        gpui::platform::current_headless_renderer,
    );
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let page = Page {
        ring,
        checked,
        ground,
        fill: look.fill,
        line: look.border,
    };
    let handle = cx
        .open_window(size(px(40.), px(40.)), move |_, cx| cx.new(|_| page))
        .expect("a headless window");
    cx.simulate_window_scale_factor_change(handle.into(), 1.0);
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .expect("a drawn frame");
    let image = cx
        .capture_screenshot(handle.into())
        .expect("the headless renderer needs a GPU adapter; NT_NO_GPU=1 skips this test");
    let at = |x: u32, y: u32| {
        let p = image.get_pixel(x, y).0;
        [u32::from(p[0]), u32::from(p[1]), u32::from(p[2])]
    };
    // The circle's box: every pixel that is not the ground.
    let bare = at(0, 0);
    let (mut left, mut top) = (u32::MAX, u32::MAX);
    for y in 0..image.height() {
        for x in 0..image.width() {
            if at(x, y) != bare {
                (left, top) = (left.min(x), top.min(y));
            }
        }
    }
    assert!(left < 24 && top < 24, "the circle is drawn");
    let mut worst = 0;
    for y in 0..16_usize {
        for x in 0..16_usize {
            let (row, column) = (y.min(15 - y), x.min(15 - x));
            if checked && row >= DOT && column >= DOT {
                continue;
            }
            let rgb = breeze[row][column];
            let rule = [rgb >> 16, (rgb >> 8) & 0xff, rgb & 0xff];
            let drawn = at(left + x as u32, top + y as u32);
            let off = (0..3).map(|c| drawn[c].abs_diff(rule[c])).max();
            let off = off.unwrap_or(u32::MAX);
            worst = worst.max(off);
        }
    }
    worst
}

/// The ring [`Radio`] draws is nearer Breeze's than either other drawing,
/// and no further from it than measured on 2026-12-16 on both engines.
/// Checked, the line is laid twice as Breeze lays it (kde-more.md K211), and
/// the engine's own share of a pixel at the ring's rim weighs twice too: the
/// largest differences are the fifth pixel of the top row and its mirrors;
/// every other pixel is at most 9 steps off.
#[test]
fn the_radio_ring_against_breeze() {
    if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
        eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
        return;
    }
    for (ctx, checked, breeze, measured) in [
        (ThemeContext::light(), false, &LIGHT, 3),
        (ThemeContext::dark(), false, &DARK, 4),
        (ThemeContext::light(), true, &LIGHT_CHECKED, 21),
        (ThemeContext::dark(), true, &DARK_CHECKED, 24),
    ] {
        let [ours, quads, discs] = [Ring::Ours, Ring::TwoQuads, Ring::Discs]
            .map(|ring| steps(ring, &ctx, checked, breeze));
        assert!(
            ours <= measured && ours <= quads && ours <= discs,
            "{:?}, checked {checked}: {ours} steps off Breeze's, {measured} as measured; as two \
             quads {quads}, as discs {discs}",
            ctx.scheme
        );
    }
}
