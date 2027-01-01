//! A scrolled area's content fading at the edges it can be scrolled past
//! (`layout.scroll_edge_fade`).

use gpui::ScrollHandle;

use super::*;

const AREA: &str = "faded-area";

/// The area's side; its content is four times as high.
const SIDE: f32 = 200.0;

/// A [`crate::widgets::scroll_area`] under kde-breeze whose theme states
/// `fade`; its handle.
fn area(cx: &mut TestAppContext, fade: Option<bool>) -> (&mut VisualTestContext, ScrollHandle) {
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.layout.scroll_edge_fade = fade,
        Box::new(move |_, _| {
            let content = div().w_full().h(px(4.0 * SIDE));
            div()
                .debug_selector(|| AREA.into())
                .w(px(SIDE))
                .h(px(SIDE))
                .child(crate::widgets::scroll_area("area", &tracked, content))
                .into_any_element()
        }),
    );
    for _ in 0..2 {
        cx.run_until_parked();
        redraw(cx);
    }
    (cx, handle)
}

/// The tops and the bottoms of the gradients painted in the area, from the
/// area's top.
fn fades(cx: &mut VisualTestContext) -> Vec<(f32, f32)> {
    let area = bounds(cx, AREA);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut found: Vec<(f32, f32)> = scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid().is_none() && !q.background.is_transparent())
            .map(|q| {
                let top = q.bounds.origin.y.0 / scale - area.top().as_f32();
                (top, top + q.bounds.size.height.0 / scale)
            })
            .filter(|(top, foot)| *top >= -0.5 && *foot <= SIDE + 0.5)
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found
    })
}

/// At its start the content fades at the foot alone, in its middle at both
/// edges, at its end at the top alone, each 1.5 rem high. Without the reader
/// no edge has a fade.
#[gpui::test]
fn the_content_fades_at_the_edges_it_goes_on_past(cx: &mut TestAppContext) {
    let (cx, handle) = area(cx, Some(true));
    let reach = cx.update(|window, _| window.rem_size().as_f32()) * 1.5;
    let (top, foot) = ((0.0, reach), (SIDE - reach, SIDE));
    for (offset, expected) in [
        (0.0, vec![foot]),
        (-SIDE, vec![top, foot]),
        (-3.0 * SIDE, vec![top]),
    ] {
        handle.set_offset(point(px(0.0), px(offset)));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let found = fades(cx);
        let near =
            |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0;
        assert!(
            found.len() == expected.len() && found.iter().zip(&expected).all(|(a, b)| near(*a, *b)),
            "at {offset}: {found:?}, not {expected:?}"
        );
    }
}

/// A theme that states no fade, or that there is none, paints none.
#[gpui::test]
fn no_fade_where_the_theme_states_none(cx: &mut TestAppContext) {
    for fade in [None, Some(false)] {
        let (cx, handle) = area(cx, fade);
        handle.set_offset(point(px(0.0), px(-SIDE)));
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert!(fades(cx).is_empty(), "{fade:?}");
    }
}
