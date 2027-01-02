//! `scene_read` over an area GPUI Fast draws as a composited scroll layer:
//! what the layer shows is read, and read once.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use gpui::{ScrollHandle, StatefulInteractiveElement as _};

use super::scene_read::scene_quads;
use super::*;

/// How many rows the area holds, each in a colour of its own.
const ROWS: u32 = 12;

/// An opaque area of 100 by 60 over twelve rows 20 high, the third of them a
/// rounded clip over a fill of its own, and under it a rounded clip that
/// scrolls nothing.
fn page(handle: &ScrollHandle) -> AnyElement {
    let rows = (0..ROWS).map(|row| {
        let fill = div()
            .size_full()
            .bg(gpui::rgb(0x10_1010 * (row % 8) + row + 1));
        let row_box = div().w(px(80.)).h(px(20.));
        if row == 2 {
            row_box.rounded(px(6.)).overflow_hidden().child(fill)
        } else {
            row_box.child(fill)
        }
    });
    div()
        .size(px(200.))
        .bg(gpui::white())
        .child(
            div()
                .id("scroll-layer-area")
                .w(px(100.))
                .h(px(60.))
                .bg(gpui::white())
                .overflow_y_scroll()
                .track_scroll(handle)
                .children(rows),
        )
        .child(
            div()
                .size(px(20.))
                .rounded(px(6.))
                .overflow_hidden()
                .child(div().size_full().bg(gpui::red())),
        )
        .into_any_element()
}

/// What shows of each quad the last frame painted and its fill, sorted.
fn shown_fills(cx: &mut VisualTestContext) -> Vec<String> {
    let quads = cx.update(|window, _| scene_quads(window));
    let mut fills: Vec<String> = quads
        .iter()
        .map(|quad| {
            let shows = quad.bounds.intersect(&quad.content_mask.bounds);
            format!("{shows:?} {:?}", quad.background)
        })
        .collect();
    fills.sort();
    fills
}

/// How many scroll layers the last frame composites, and how many copies of
/// them its clip groups hold.
fn layers(cx: &mut VisualTestContext) -> (usize, usize) {
    cx.update(|window, _| {
        let tiled = |scene: &gpui::Scene| {
            scene
                .layers
                .frames
                .iter()
                .filter(|frame| frame.tile_size != 0)
                .count()
        };
        let scene = window.painted_scene();
        let copies = scene
            .layers
            .frames
            .iter()
            .filter(|frame| frame.tile_size == 0)
            .filter_map(|frame| frame.content.scene())
            .map(tiled)
            .sum();
        (tiled(scene), copies)
    })
}

/// A frame that composites a scroll layer is read as the same frame drawn
/// without layers: every row that shows, once, where it shows, and none that
/// does not. Unread, as the layers were before, the rows are missing, and a
/// test that asserts something is not painted there passes over anything;
/// read from every scene that holds the layer, the clip group's copy gives
/// each row a second time.
#[gpui::test]
fn a_scroll_layer_is_read_as_the_frame_without_it(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let shared = handle.clone();
    let cx = window_with(cx, None, Box::new(move |_, _| page(&shared)));
    // An area gets its layer once it has scrolled on two frames in a row.
    for step in 1..=3_u8 {
        handle.set_offset(point(px(0.), px(-10. * f32::from(step))));
        redraw(cx);
    }
    let (composited, copies) = layers(cx);
    assert_eq!(composited, 1, "the scrolled area is a scroll layer");
    assert!(copies > 0, "the clip group beside it holds a copy of it");
    let layered = shown_fills(cx);

    cx.update(|window, _| window.set_scroll_layers(false));
    redraw(cx);
    assert_eq!(layers(cx), (0, 0), "no layer is left");
    let direct = shown_fills(cx);
    assert!(
        direct.len() > 5,
        "the rows that show are among the quads: {direct:?}"
    );
    assert_eq!(layered, direct);
}
