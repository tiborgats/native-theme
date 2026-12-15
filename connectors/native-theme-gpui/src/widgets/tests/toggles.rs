//! G14's tests for the check box, the radio and the switch (0.8.3 spec, the
//! gpui part, G14, Tests): the mark's place in the box, a checked box under
//! the pointer, the mark, the dot and the handle after half their time, and
//! the keys they answer.

use std::time::Duration;

use gpui::{Hsla, KeyDownEvent};
use native_theme::WidgetState;

use super::*;

/// A check box, radio or switch drawn checked or not, its clicks written
/// into the cell.
type Control = fn(bool, Rc<Cell<bool>>) -> AnyElement;

/// A kde-breeze window drawing one check box, radio or switch, checked as
/// `on` holds, its clicks written back into `on`.
fn toggle_window(
    cx: &mut TestAppContext,
    on: Rc<Cell<bool>>,
    build: Control,
) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| build(on.get(), on.clone())),
    )
}

fn checkbox(checked: bool, on: Rc<Cell<bool>>) -> AnyElement {
    Checkbox::new("c")
        .label("Label")
        .checked(checked)
        .on_change(move |next, window, _| {
            on.set(*next);
            window.refresh();
        })
        .into_any_element()
}

fn mixed(_: bool, _: Rc<Cell<bool>>) -> AnyElement {
    Checkbox::new("m")
        .label("Label")
        .indeterminate(true)
        .into_any_element()
}

fn radio(checked: bool, on: Rc<Cell<bool>>) -> AnyElement {
    Radio::new("r")
        .label("Label")
        .checked(checked)
        .on_change(move |next, window, _| {
            on.set(*next);
            window.refresh();
        })
        .into_any_element()
}

fn switch(checked: bool, on: Rc<Cell<bool>>) -> AnyElement {
    Switch::new("s")
        .label("Label")
        .checked(checked)
        .on_change(move |next, window, _| {
            on.set(*next);
            window.refresh();
        })
        .into_any_element()
}

/// Lets `ms` pass on the test clock and draws the frame then.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
}

/// The kde-breeze light theme.
fn breeze() -> native_theme::ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

/// The box a polyline through `points` covers, stroked `width` wide with
/// square ends and mitred corners: each piece's band, half the width out on
/// each side, the two ends carried half the width on, and each corner's
/// mitre point.
#[cfg(feature = "gpui-fast")]
fn stroked_box(points: &[[f32; 2]], width: f32) -> [f32; 4] {
    let h = width / 2.0;
    let unit = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        [dx / l, dy / l]
    };
    let mut corners = Vec::new();
    let pieces: Vec<_> = points.windows(2).map(|p| (p[0], p[1])).collect();
    for (i, &(a, b)) in pieces.iter().enumerate() {
        let d = unit(a, b);
        let n = [-d[1], d[0]];
        let (mut a, mut b) = (a, b);
        if i == 0 {
            a = [a[0] - d[0] * h, a[1] - d[1] * h];
        }
        if i + 1 == pieces.len() {
            b = [b[0] + d[0] * h, b[1] + d[1] * h];
        }
        for p in [a, b] {
            for s in [-1.0, 1.0] {
                corners.push([p[0] + s * n[0] * h, p[1] + s * n[1] * h]);
            }
        }
        if let Some(&(_, c)) = pieces.get(i + 1) {
            let e = unit(b, c);
            let (n1, n2) = ([-d[1], d[0]], [-e[1], e[0]]);
            let m = [n1[0] + n2[0], n1[1] + n2[1]];
            let ml = m[0].hypot(m[1]);
            let m = [m[0] / ml, m[1] / ml];
            let reach = h / (m[0] * n1[0] + m[1] * n1[1]);
            for s in [-1.0, 1.0] {
                corners.push([b[0] + s * m[0] * reach, b[1] + s * m[1] * reach]);
            }
        }
    }
    let fold =
        |f: fn(f32, f32) -> f32, i: usize, start: f32| corners.iter().map(|c| c[i]).fold(start, f);
    [
        fold(f32::min, 0, f32::MAX),
        fold(f32::min, 1, f32::MAX),
        fold(f32::max, 0, f32::MIN),
        fold(f32::max, 1, f32::MIN),
    ]
}

/// How far a path's painted box reaches past its outline: the anti-aliased
/// half pixel and the rasterizer's grid (gpui-fast 0.1.23
/// `src/path_winding.rs`, `MARGIN`, which `painted_bounds` dilates by).
#[cfg(feature = "gpui-fast")]
const PATH_MARGIN: f32 = 0.5 + 1.0 / 256.0;

/// The painted paths in `colour`, their outlines' device boxes as left,
/// top, right, bottom.
#[cfg(feature = "gpui-fast")]
fn paths_in(cx: &mut VisualTestContext, colour: Hsla) -> Vec<[f32; 4]> {
    cx.update(|window, _| {
        scene_read::scene_paths(window)
            .into_iter()
            .filter(|(_, c)| *c == Some(colour))
            .map(|(b, _)| {
                [
                    b.origin.x.0 + PATH_MARGIN,
                    b.origin.y.0 + PATH_MARGIN,
                    b.origin.x.0 + b.size.width.0 - PATH_MARGIN,
                    b.origin.y.0 + b.size.height.0 - PATH_MARGIN,
                ]
            })
            .collect()
    })
}

/// K36: the check mark is one line through (4, 8), (7, 11), (12.5, 5.5) of
/// the 16 px box, counted from the box's outer top left, pen 2, square ends,
/// mitred; K37: the mixed mark three squares of 2 at x 3, 7, 11, y 7. Read
/// at scale 1 and 2; a path's box on GPUI Fast alone, which hands paths out.
#[gpui::test]
fn the_kde_mark_lies_where_breeze_draws_it(cx: &mut TestAppContext) {
    let r = breeze();
    let colour = crate::hsla(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let checked = toggle_window(cx, Rc::new(Cell::new(true)), checkbox);
    for scale in [1.0_f32, 2.0] {
        checked.simulate_scale_factor_change(scale);
        redraw(checked);
        let origin = bounds(checked, "native-checkbox-indicator").origin;
        let (x0, y0) = (f32::from(origin.x), f32::from(origin.y));
        #[cfg(feature = "gpui-fast")]
        {
            let points = [[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]].map(|[x, y]| [x0 + x, y0 + y]);
            let want = stroked_box(&points, 2.0).map(|v| v * scale);
            let got = paths_in(checked, colour);
            assert_eq!(got.len(), 1, "one line at scale {scale}: {got:?}");
            for (g, w) in got[0].iter().zip(want) {
                assert!(
                    (g - w).abs() < 0.01,
                    "at scale {scale}: {got:?} against {want:?}"
                );
            }
        }
        let _ = (x0, y0, colour);
    }

    let mixed_colour = crate::hsla(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    let cx = toggle_window(cx, Rc::new(Cell::new(false)), mixed);
    for scale in [1.0_f32, 2.0] {
        cx.simulate_scale_factor_change(scale);
        after(cx, 200);
        let origin = bounds(cx, "native-checkbox-indicator").origin;
        let want: Vec<_> = [3.0, 7.0, 11.0]
            .map(|x| {
                Bounds::new(
                    point(origin.x + px(x), origin.y + px(7.0)),
                    gpui::size(px(2.0), px(2.0)),
                )
                .scale(scale)
            })
            .to_vec();
        let got: Vec<_> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| q.background.as_solid() == Some(mixed_colour))
                .filter(|q| q.bounds.size.width.0 <= 2.0 * scale + 0.01)
                .map(|q| q.bounds)
                .collect()
        });
        assert_eq!(got, want, "three squares at scale {scale}");
    }
}

/// The quad that paints the indicator's box: as large as it, with a line.
fn indicator_quad(cx: &mut VisualTestContext) -> gpui::Quad {
    let b = bounds(cx, "native-checkbox-indicator");
    let want = cx.update(|window, _| b.scale(window.scale_factor()));
    let found = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .rfind(|q| q.bounds == want && q.border_widths.top.0 > 0.0)
    });
    found.expect("the box is painted with its line")
}

/// K111: under the pointer, on the box or on its label, a box's line is the
/// hover line (DecorationFocus) and its fill stays, unchecked and checked
/// (both engines, after the hovered look's 100 ms).
#[gpui::test]
fn a_checked_box_under_the_pointer_changes_its_line_not_its_fill(cx: &mut TestAppContext) {
    let r = breeze();
    let unchecked = r.checkbox.indicator(WidgetState::NONE);
    let unchecked_hovered = r.checkbox.indicator(WidgetState::HOVER);
    assert_ne!(
        crate::stroke_color(&unchecked, "line").ok(),
        crate::stroke_color(&unchecked_hovered, "hover line").ok(),
        "the theme changes the line"
    );
    for checked in [false, true] {
        let at = if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        under_the_pointer(cx, &r, at, checked);
    }
}

/// [`a_checked_box_under_the_pointer_changes_its_line_not_its_fill`] for
/// one box, its state `at`.
fn under_the_pointer(
    cx: &mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    at: WidgetState,
    checked: bool,
) {
    let rest = r.checkbox.indicator(at);
    let hovered = r.checkbox.indicator(at | WidgetState::HOVER);
    let fill = crate::fill(&rest, "fill").expect("a fill");
    let line = crate::stroke_color(&rest, "line").expect("a line");
    let hover_line = crate::stroke_color(&hovered, "hover line").expect("a hover line");
    assert_eq!(crate::fill(&hovered, "hover fill").ok(), Some(fill));

    let cx = toggle_window(cx, Rc::new(Cell::new(checked)), checkbox);
    let away = || point(px(390.), px(390.));
    cx.simulate_mouse_move(away(), None, Modifiers::default());
    redraw(cx);
    after(cx, 150);
    let at_rest = indicator_quad(cx);
    assert!(
        at_rest.background.as_solid().is_some_and(|c| same(c, fill)),
        "checked({checked}): the fill at rest {at_rest:?}"
    );
    assert!(
        same(at_rest.border_color, line),
        "checked({checked}): the line at rest {at_rest:?}"
    );
    for selector in ["native-checkbox-label", "native-checkbox-indicator"] {
        let at = centre(bounds(cx, selector));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        redraw(cx);
        after(cx, 150);
        let under = indicator_quad(cx);
        assert!(
            under.background.as_solid().is_some_and(|c| same(c, fill)),
            "checked({checked}) {selector}: the fill {under:?}"
        );
        assert!(
            same(under.border_color, hover_line),
            "checked({checked}) {selector}: the line {under:?}"
        );
        cx.simulate_mouse_move(away(), None, Modifiers::default());
        redraw(cx);
        after(cx, 150);
    }
}

/// Whether two colours are one at 8 bits a channel.
fn same(a: Hsla, b: Hsla) -> bool {
    let bits = |c: Hsla| {
        let c = c.to_rgb();
        [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8)
    };
    bits(a) == bits(b)
}

/// K52, K53, K54: 50 ms after a click, half of the check mark's line is
/// drawn (GPUI Fast, which hands paths out), the radio's dot is half its 6
/// px, and 45 ms after it the switch's handle has gone half its way (90 ms,
/// quad in and out: half at half the time).
#[gpui::test]
fn the_mark_dot_and_handle_at_half_their_time(cx: &mut TestAppContext) {
    let r = breeze();
    let on = Rc::new(Cell::new(false));
    let boxed = toggle_window(cx, on.clone(), checkbox);
    let at = centre(bounds(boxed, "native-checkbox-indicator"));
    boxed.simulate_click(at, Modifiers::default());
    assert!(on.get(), "the click checks it");
    redraw(boxed);
    after(boxed, 50);
    #[cfg(feature = "gpui-fast")]
    {
        let colour = crate::hsla(r.checkbox.checkmark(WidgetState::CHECKED).color);
        let origin = bounds(boxed, "native-checkbox-indicator").origin;
        let (x0, y0) = (f32::from(origin.x), f32::from(origin.y));
        let line = [[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]].map(|[x, y]| [x0 + x, y0 + y]);
        let half = crate::widgets::mark::lines_drawn(vec![line.to_vec()], 0.5);
        let scale = boxed.update(|window, _| window.scale_factor());
        let want = stroked_box(&half[0], 2.0).map(|v| v * scale);
        let got = paths_in(boxed, colour);
        assert_eq!(got.len(), 1, "one line drawn: {got:?}");
        for (g, w) in got[0].iter().zip(want) {
            assert!(
                (g - w).abs() < 0.05,
                "half the line: {got:?} against {want:?}"
            );
        }
    }

    let on = Rc::new(Cell::new(false));
    let dot_cx = toggle_window(cx, on.clone(), radio);
    let at = centre(bounds(dot_cx, "native-checkbox-indicator"));
    dot_cx.simulate_click(at, Modifiers::default());
    assert!(on.get(), "the click selects it");
    let dot = crate::hsla(match r.radio.dot(WidgetState::CHECKED).fill {
        native_theme::Paint::Solid(c) => c,
        _ => panic!("a solid dot"),
    });
    redraw(dot_cx);
    after(dot_cx, 50);
    let sizes: Vec<f32> = dot_cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(dot))
            .map(|q| q.bounds.size.width.0 / window.scale_factor())
            .collect()
    });
    assert!(
        sizes.len() == 1 && (sizes[0] - 3.0).abs() < 0.01,
        "half the dot: {sizes:?}"
    );

    let on = Rc::new(Cell::new(false));
    let sw = toggle_window(cx, on.clone(), switch);
    let track = bounds(sw, "native-switch-track");
    let start = bounds(sw, "native-switch-thumb").origin.x;
    sw.simulate_click(centre(track), Modifiers::default());
    assert!(on.get(), "the click switches it on");
    redraw(sw);
    after(sw, 45);
    let half = bounds(sw, "native-switch-thumb").origin.x;
    after(sw, 200);
    let end = bounds(sw, "native-switch-thumb").origin.x;
    assert!(end != start, "the handle moved: {start:?} to {end:?}");
    let want = start + (end - start) * 0.5;
    assert!(
        (f32::from(half) - f32::from(want)).abs() < 0.5,
        "half way: {half:?} from {start:?} to {end:?}"
    );
}

/// Qt's buttons act on Space, on its release, and leave Enter to the
/// dialog: Space toggles the check box, the radio and the switch; Enter
/// toggles none and reaches a listener round them.
#[gpui::test]
fn space_toggles_and_enter_goes_on(cx: &mut TestAppContext) {
    let builds: [Control; 3] = [checkbox, radio, switch];
    for build in builds {
        let on = Rc::new(Cell::new(false));
        let enters = Rc::new(Cell::new(0usize));
        let (o, e) = (on.clone(), enters.clone());
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| {
                let e = e.clone();
                div()
                    .on_key_down(move |event: &KeyDownEvent, _, _| {
                        if event.keystroke.key == "enter" {
                            e.set(e.get() + 1);
                        }
                    })
                    .child(build(o.get(), o.clone()))
                    .into_any_element()
            }),
        );
        focus_next(cx);
        activate_key(cx, "enter");
        assert!(!on.get(), "Enter toggles nothing");
        assert_eq!(enters.get(), 1, "Enter goes on to the listener round it");
        redraw(cx);
        activate_key(cx, "space");
        assert!(on.get(), "Space toggles it");
    }
}
