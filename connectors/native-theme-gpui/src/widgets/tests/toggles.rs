//! G14's tests for the check box, the radio and the switch (0.8.3 spec, the
//! gpui part, G14, Tests): the mark's place in the box, a checked box under
//! the pointer, the mark, the dot and the handle after half their time, and
//! the keys they answer.

use std::time::Duration;

use gpui::{Hsla, KeyDownEvent, MouseButton};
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

/// Backlog 3055: a label colour the theme states for a check box is the one
/// its label is lettered in, unchecked and checked. No preset's is used: the
/// one stated here is unlike the window's text, which gpui-component's own
/// `Checkbox` letters every label in (1.2.0 `checkbox.rs`). GPUI Fast alone,
/// whose scene a test can read the glyphs of ([`scene_read::scene_glyphs`]).
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_check_boxs_label_is_in_the_stated_colour(base: &mut TestAppContext) {
    use native_theme::{CheckboxRule, Color, TextPatch, ThemePatch};

    let stated = Color::new(1.0, 0.0, 1.0, 1.0);
    let mut r = breeze();
    r.apply_patch(
        &ThemePatch::new().checkbox(CheckboxRule::new().label(TextPatch::new().color(stated))),
    );
    for checked in [false, true] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(scene_read::PaintedGlyphs),
        );
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| checkbox(checked, Rc::new(Cell::new(checked)))),
        );
        after(cx, 1000);
        let (row, indicator) = (
            bounds(cx, "native-checkbox-row"),
            bounds(cx, "native-checkbox-indicator"),
        );
        let glyphs = cx.update(|window, _| {
            let scale = window.scale_factor();
            let (row, indicator) = (row.scale(scale), indicator.scale(scale));
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| row.contains(&g.center()) && !indicator.contains(&g.center()))
                .map(|(_, c)| c)
                .collect::<Vec<_>>()
        });
        assert!(
            !glyphs.is_empty(),
            "checked {checked}: the label is painted"
        );
        let want = crate::hsla(stated);
        assert!(
            glyphs.iter().all(|c| *c == want),
            "checked {checked}: the label in the stated colour: {glyphs:?}"
        );
    }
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
pub(super) fn paths_in(cx: &mut VisualTestContext, colour: Hsla) -> Vec<[f32; 4]> {
    paths_near(cx, colour, 0.0)
}

/// The painted paths in `colour`, each channel within `tolerance`, their
/// outlines' device boxes as left, top, right, bottom.
#[cfg(feature = "gpui-fast")]
fn paths_near(cx: &mut VisualTestContext, colour: Hsla, tolerance: f32) -> Vec<[f32; 4]> {
    let near = move |c: Hsla| {
        [
            c.h - colour.h,
            c.s - colour.s,
            c.l - colour.l,
            c.a - colour.a,
        ]
        .iter()
        .all(|d| d.abs() <= tolerance)
    };
    cx.update(|window, _| {
        scene_read::scene_paths(window)
            .into_iter()
            .filter(|(_, c)| c.is_some_and(near))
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

/// The indicator's box as its passes lay it, read as one quad: its fills,
/// each over those before it, and its lines likewise, on their outer half,
/// which no fill reaches (kde-more.md K211).
fn indicator_quad(cx: &mut VisualTestContext) -> gpui::Quad {
    indicator_quad_by(cx, repaint)
}

/// [`indicator_quad`] off the frame `draw` draws.
fn indicator_quad_by(cx: &mut VisualTestContext, draw: fn(&mut VisualTestContext)) -> gpui::Quad {
    let (lines, fills) = indicator_passes_by(cx, draw);
    let laid = |colours: &[Hsla]| colours.iter().copied().reduce(crate::colors::over);
    let colours: Vec<Hsla> = lines.iter().map(|q| q.border_color).collect();
    let mut quad = *lines.last().expect("the box is painted with its line");
    quad.border_color = laid(&colours).expect("a line");
    quad.background = laid(&fills).unwrap_or_default().into();
    quad
}

/// The indicator's lines, each a quad as large as its box, and the fills
/// under them, each in the order it is painted: the fills painted as
/// quads, then those painted as paths, which end within a device pixel
/// (`frame::take_fill_paths`, read off a frame painted anew, [`repaint`]).
fn indicator_passes(cx: &mut VisualTestContext) -> (Vec<gpui::Quad>, Vec<Hsla>) {
    indicator_passes_by(cx, repaint)
}

/// [`indicator_passes`] off the frame `draw` draws.
fn indicator_passes_by(
    cx: &mut VisualTestContext,
    draw: fn(&mut VisualTestContext),
) -> (Vec<gpui::Quad>, Vec<Hsla>) {
    let b = bounds(cx, "native-checkbox-indicator");
    crate::widgets::frame::take_fill_paths();
    draw(cx);
    let paths = crate::widgets::frame::take_fill_paths();
    let mut quads = cx.update(|window, _| scene_quads(window));
    quads.sort_by_key(|q| q.order);
    let want = cx.update(|window, _| b.scale(window.scale_factor()));
    let lined = |q: &gpui::Quad| q.border_widths.top.0 > 0.0;
    let within = |at: &gpui::Bounds<gpui::ScaledPixels>| {
        let gaps = [
            at.left().0 - want.left().0,
            at.top().0 - want.top().0,
            want.right().0 - at.right().0,
            want.bottom().0 - at.bottom().0,
        ];
        gaps.iter().all(|gap| (0.0..=2.0).contains(gap))
    };
    let fills = quads
        .iter()
        .filter(|q| within(&q.bounds))
        .filter_map(|q| q.background.as_solid())
        .chain(
            paths
                .iter()
                .filter(|(at, _)| within(at))
                .map(|(_, colour)| *colour),
        )
        .filter(|c| c.a > 0.0)
        .collect();
    quads.retain(|q| q.bounds == want && lined(q));
    (quads, fills)
}

/// K211: a checked box's line is laid twice, the hover line over the line
/// in a pass of its own, and it stays while the mouse presses the box; an
/// unchecked box's line is laid once. A radio's the same.
#[gpui::test]
fn an_indicators_line_is_laid_in_breezes_passes(cx: &mut TestAppContext) {
    let r = breeze();
    let builds: [(Control, &str); 2] = [(checkbox, "check box"), (radio, "radio")];
    for (build, what) in builds {
        let part = |s: WidgetState| {
            if what == "radio" {
                r.radio.indicator(s)
            } else {
                r.checkbox.indicator(s)
            }
        };
        let line = |s: WidgetState| crate::stroke_color_of(&part(s)).expect("a line");
        for checked in [false, true] {
            let at = if checked {
                WidgetState::CHECKED
            } else {
                WidgetState::NONE
            };
            let mut want = vec![line(at)];
            if checked {
                want.push(line(at));
            }
            let cx = toggle_window(cx, Rc::new(Cell::new(checked)), build);
            let drawn = |cx: &mut VisualTestContext, want: &[Hsla], when: &str| {
                after(cx, 150);
                let (lines, fills) = indicator_passes(cx);
                let got: Vec<Hsla> = lines.iter().map(|q| q.border_color).collect();
                assert!(
                    got.len() == want.len() && got.iter().zip(want).all(|(g, w)| same(*g, *w)),
                    "{what}, checked {checked}, {when}: {got:?} against {want:?}"
                );
                assert_eq!(
                    fills.len(),
                    1,
                    "{what}, checked {checked}, {when}: one fill"
                );
                fills[0]
            };
            cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
            redraw(cx);
            drawn(cx, &want, "at rest");
            want.push(line(at | WidgetState::HOVER));
            let on_it = centre(bounds(cx, "native-checkbox-indicator"));
            cx.simulate_mouse_move(on_it, None, Modifiers::default());
            redraw(cx);
            drawn(cx, &want, "under the pointer");
            cx.simulate_mouse_down(on_it, MouseButton::Left, Modifiers::default());
            redraw(cx);
            let fill = drawn(cx, &want, "pressed");
            let pressed = part(at | WidgetState::HOVER | WidgetState::PRESSED);
            let pressed = crate::fill(&pressed, "fill").expect("a pressed fill");
            assert!(same(fill, pressed), "{what}, checked {checked}: {fill:?}");
        }
    }
}

/// K208, K211: half-way through a check the unchecked box is drawn, its line
/// laid again at the check's progress over the checked line's colour at
/// `checked_fill_alpha`.
#[gpui::test]
fn a_checking_box_lays_the_checked_fill_over_the_unchecked(cx: &mut TestAppContext) {
    let r = breeze();
    let alpha = r.checkbox.checked_fill_alpha.expect("a stated alpha");
    let part = |s: WidgetState| r.checkbox.indicator(s);
    let line = |s: WidgetState| crate::stroke_color_of(&part(s)).expect("a line");
    let (off, on) = (line(WidgetState::NONE), line(WidgetState::CHECKED));
    let bare = crate::fill(&part(WidgetState::NONE), "fill").expect("a fill");
    let state = Rc::new(Cell::new(0));
    let cx = tri_window(cx, state.clone());
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    after(cx, 200);
    set_state(cx, &state, 2);
    after(cx, 50);
    let (lines, fills) = indicator_passes(cx);
    let lines: Vec<Hsla> = lines.iter().map(|q| q.border_color).collect();
    let alike = |got: &[Hsla], want: &[Hsla]| {
        got.len() == want.len() && got.iter().zip(want).all(|(g, w)| same(*g, *w))
    };
    assert!(
        alike(&lines, &[off, off.opacity(0.5)]),
        "the lines: {lines:?}"
    );
    assert!(
        alike(&fills, &[bare, on.opacity(alpha * 0.5)]),
        "the fills: {fills:?}"
    );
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

/// A kde-breeze window drawing one check box unchecked (0), partly checked
/// (1) or checked (2), as `state` holds.
fn tri_window(cx: &mut TestAppContext, state: Rc<Cell<u8>>) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let s = state.get();
            Checkbox::new("t")
                .label("Label")
                .checked(s == 2)
                .indeterminate(s == 1)
                .into_any_element()
        }),
    )
}

/// Puts the check box of [`tri_window`] in `to` and draws the frame then,
/// at once: the window is refreshed, as GPUI Fast draws a view again only
/// when told.
fn set_state(cx: &mut VisualTestContext, state: &Cell<u8>, to: u8) {
    state.set(to);
    cx.update(|window, _| window.refresh());
    redraw(cx);
}

/// How many of the partial mark's squares are painted, in `colour`.
fn squares(cx: &mut VisualTestContext, colour: Hsla) -> usize {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(colour))
            .filter(|q| q.bounds.size.width.0 <= 2.0 * scale + 0.01)
            .count()
    })
}

/// K37, K52: from unchecked the partial mark's squares stand only at the
/// end of the indicator's transition, none half-way, all three at its end
/// and after.
#[gpui::test]
fn the_partial_mark_appears_at_the_end(cx: &mut TestAppContext) {
    let r = breeze();
    let colour = crate::hsla(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    let duration = r
        .checkbox
        .indicator(WidgetState::INDETERMINATE)
        .transition
        .map(|t| u64::from(t.duration_ms))
        .expect("kde-breeze states the indicator's transition");
    assert!(duration > 0);
    let state = Rc::new(Cell::new(0));
    let cx = tri_window(cx, state.clone());
    after(cx, 200);
    set_state(cx, &state, 1);
    after(cx, duration / 2);
    assert_eq!(squares(cx, colour), 0, "half-way: none");
    after(cx, duration - duration / 2);
    assert_eq!(squares(cx, colour), 3, "at the end: three");
    after(cx, 200);
    assert_eq!(squares(cx, colour), 3, "after: three");
}

/// Measured 2026-12-15 (`kde-measure/keys-and-marks`): between partly
/// checked and checked the other mark stands whole in the first frame,
/// neither drawn along nor faded in, as Breeze starts no animation between
/// two states that are not off.
#[gpui::test]
fn between_partial_and_checked_the_mark_changes_at_once(cx: &mut TestAppContext) {
    let r = breeze();
    let mixed = crate::hsla(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    let state = Rc::new(Cell::new(1));
    let cx = tri_window(cx, state.clone());
    after(cx, 200);
    assert_eq!(squares(cx, mixed), 3, "partly checked");
    set_state(cx, &state, 2);
    assert_eq!(squares(cx, mixed), 0, "checked: the squares gone at once");
    #[cfg(feature = "gpui-fast")]
    {
        let check = crate::hsla(r.checkbox.checkmark(WidgetState::CHECKED).color);
        let origin = bounds(cx, "native-checkbox-indicator").origin;
        let (x0, y0) = (f32::from(origin.x), f32::from(origin.y));
        let line = [[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]].map(|[x, y]| [x0 + x, y0 + y]);
        let scale = cx.update(|window, _| window.scale_factor());
        let want = stroked_box(&line, 2.0).map(|v| v * scale);
        let got = paths_in(cx, check);
        assert_eq!(got.len(), 1, "the whole check at full strength: {got:?}");
        for (g, w) in got[0].iter().zip(want) {
            assert!(
                (g - w).abs() < 0.01,
                "the whole line: {got:?} against {want:?}"
            );
        }
    }
    set_state(cx, &state, 1);
    assert_eq!(squares(cx, mixed), 3, "partly checked again: at once");
}

/// Measured 2026-12-15 (`kde-measure/keys-and-marks`): unchecking, the
/// mark is gone in the first frame, checked or partly checked, while the
/// fill fades out over the indicator's transition; the line is the
/// unchecked one at once on unchecking and the checked one only at the end
/// on checking.
#[gpui::test]
fn unchecking_drops_the_mark_at_once_and_fades_the_fill(cx: &mut TestAppContext) {
    let r = breeze();
    let paint = |s: WidgetState| {
        let part = r.checkbox.indicator(s);
        (
            crate::fill(&part, "fill").expect("a fill"),
            crate::stroke_color(&part, "line").expect("a line"),
        )
    };
    let (off_fill, off_line) = paint(WidgetState::NONE);
    let (on_fill, on_line) = paint(WidgetState::CHECKED);
    assert!(!same(off_fill, on_fill) && !same(off_line, on_line));
    let duration = r
        .checkbox
        .indicator(WidgetState::NONE)
        .transition
        .map(|t| u64::from(t.duration_ms))
        .expect("kde-breeze states the indicator's transition");
    let mixed = crate::hsla(r.checkbox.checkmark(WidgetState::INDETERMINATE).color);
    let state = Rc::new(Cell::new(2));
    let cx = tri_window(cx, state.clone());
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    after(cx, 200);
    let drawn = indicator_quad(cx);
    assert!(same(drawn.border_color, on_line), "checked: {drawn:?}");

    set_state(cx, &state, 0);
    #[cfg(feature = "gpui-fast")]
    {
        // The check at any opacity of its fade; the box's fill, a path too
        // where it ends within a device pixel, is another colour.
        let check = crate::hsla(r.checkbox.checkmark(WidgetState::CHECKED).color);
        let checks: Vec<Hsla> = cx.update(|window, _| {
            scene_read::scene_paths(window)
                .into_iter()
                .filter_map(|(_, colour)| colour)
                .filter(|c| {
                    [c.h - check.h, c.s - check.s, c.l - check.l]
                        .iter()
                        .all(|d| d.abs() <= 0.01)
                })
                .collect()
        });
        assert!(checks.is_empty(), "no check in the first frame: {checks:?}");
    }
    let drawn = indicator_quad(cx);
    assert!(
        same(drawn.border_color, off_line),
        "the line at once: {drawn:?}"
    );
    after(cx, duration / 2);
    let drawn = indicator_quad(cx);
    let fill = drawn.background.as_solid();
    assert!(
        fill.is_some_and(|c| !same(c, off_fill) && !same(c, on_fill)),
        "half-way the fill between the two: {drawn:?}"
    );
    assert!(same(drawn.border_color, off_line), "the line: {drawn:?}");
    after(cx, 200);
    let drawn = indicator_quad(cx);
    assert!(
        drawn
            .background
            .as_solid()
            .is_some_and(|c| same(c, off_fill))
    );

    set_state(cx, &state, 2);
    after(cx, duration / 2);
    let drawn = indicator_quad(cx);
    assert!(
        same(drawn.border_color, off_line),
        "checking: the line still the unchecked one half-way: {drawn:?}"
    );
    after(cx, 200);
    let drawn = indicator_quad(cx);
    assert!(same(drawn.border_color, on_line), "at the end: {drawn:?}");

    set_state(cx, &state, 1);
    after(cx, 200);
    assert_eq!(squares(cx, mixed), 3, "partly checked");
    set_state(cx, &state, 0);
    assert_eq!(squares(cx, mixed), 0, "the squares gone in the first frame");

    // The radio's circle likewise (K179): the unchecked line in the first
    // frame on unchecking, the checked one only at the end on checking.
    let circle =
        |s: WidgetState| crate::stroke_color(&r.radio.indicator(s), "radio line").expect("a line");
    let (off_circle, on_circle) = (circle(WidgetState::NONE), circle(WidgetState::CHECKED));
    assert!(!same(off_circle, on_circle));
    let duration = r
        .radio
        .indicator(WidgetState::NONE)
        .transition
        .map(|t| u64::from(t.duration_ms))
        .expect("kde-breeze states the radio's transition");
    let on = Rc::new(Cell::new(true));
    let cx = toggle_window(cx, on.clone(), radio);
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    after(cx, 200);
    let drawn = indicator_quad(cx);
    assert!(
        same(drawn.border_color, on_circle),
        "radio checked: {drawn:?}"
    );
    on.set(false);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    let drawn = indicator_quad(cx);
    assert!(
        same(drawn.border_color, off_circle),
        "radio: the line at once: {drawn:?}"
    );
    after(cx, 200);
    on.set(true);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    after(cx, duration / 2);
    let drawn = indicator_quad(cx);
    assert!(
        same(drawn.border_color, off_circle),
        "radio checking: the unchecked line half-way: {drawn:?}"
    );
    after(cx, 200);
    let drawn = indicator_quad(cx);
    assert!(
        same(drawn.border_color, on_circle),
        "radio at the end: {drawn:?}"
    );
}

/// A kde-breeze window drawing one disabled check box, or a radio where
/// `round`, checked as `on` holds.
fn disabled_window(
    cx: &mut TestAppContext,
    on: Rc<Cell<bool>>,
    round: bool,
) -> &mut VisualTestContext {
    window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            if round {
                Radio::new("r")
                    .label("Label")
                    .checked(on.get())
                    .disabled(true)
                    .into_any_element()
            } else {
                Checkbox::new("c")
                    .label("Label")
                    .checked(on.get())
                    .disabled(true)
                    .into_any_element()
            }
        }),
    )
}

/// K319 (M41): a disabled box checked and unchecked by code fades its
/// check as an enabled one: half-way through the indicator's transition
/// its fill lies between the disabled unchecked fill and the disabled
/// checked one (K319's light check box centre #f0f0f0, #dcddde, #d2d2d4 …),
/// and at the end it is the other; a check box and a radio, both ways.
#[gpui::test]
fn a_disabled_box_fades_its_check_as_an_enabled_one(base: &mut TestAppContext) {
    let r = breeze();
    for round in [false, true] {
        let part = |s: WidgetState| {
            if round {
                r.radio.indicator(s)
            } else {
                r.checkbox.indicator(s)
            }
        };
        let fill = |s: WidgetState| crate::fill(&part(s), "fill").expect("a fill");
        let off = fill(WidgetState::DISABLED);
        let on = fill(WidgetState::DISABLED | WidgetState::CHECKED);
        assert!(!same(off, on), "round {round}: the two fills differ");
        let duration = part(WidgetState::DISABLED | WidgetState::CHECKED)
            .transition
            .map(|t| u64::from(t.duration_ms))
            .expect("kde-breeze states the disabled indicator's transition");
        assert!(duration > 0);
        let mut app = base.clone();
        let checked = Rc::new(Cell::new(false));
        let cx = disabled_window(&mut app, checked.clone(), round);
        after(cx, 200);
        for (to, from, want) in [(true, off, on), (false, on, off)] {
            checked.set(to);
            cx.update(|window, _| window.refresh());
            redraw(cx);
            after(cx, duration / 2);
            let drawn = indicator_quad(cx);
            assert!(
                drawn
                    .background
                    .as_solid()
                    .is_some_and(|c| !same(c, from) && !same(c, want)),
                "round {round}, checked {to}: half-way the fill between the two: {drawn:?}"
            );
            after(cx, 200);
            let drawn = indicator_quad(cx);
            assert!(
                drawn.background.as_solid().is_some_and(|c| same(c, want)),
                "round {round}, checked {to}: at the end: {drawn:?}"
            );
        }
    }
}

/// A preset whose check box and radio state no fades for their indicator,
/// the lines and fills checked and unchecked told apart, given a
/// transition, so the box is drawn by it (`Passes` none): without `checkbox.check_reveal`
/// and `radio.dot_reveal` (the review of round 28, S2; the gpui audit's row
/// 16) the box's and the circle's line change with their fill while the
/// check comes, half-way no longer the unchecked line; with them stated, as
/// kde-breeze states them, the unchecked line stays (K179); the fill between
/// the two either way.
#[gpui::test]
fn without_the_reveals_the_line_changes_with_the_fill(cx: &mut TestAppContext) {
    use native_theme::{
        CheckboxRule, DotReveal, MarkReveal, PartPatch, RadioRule, ThemePatch, Timing, Transition,
    };
    let drawn_by_transition = |r: &native_theme::ResolvedTheme| {
        [
            r.checkbox.indicator(WidgetState::NONE),
            r.radio.indicator(WidgetState::NONE),
        ]
        .iter()
        .all(|part| part.stated_fades().is_none())
            && [
                r.checkbox.indicator(WidgetState::CHECKED),
                r.radio.indicator(WidgetState::CHECKED),
            ]
            .iter()
            .zip([
                r.checkbox.indicator(WidgetState::NONE),
                r.radio.indicator(WidgetState::NONE),
            ])
            .all(|(on, off)| {
                let line = |p: &native_theme::PartStyle| crate::stroke_color(p, "line").ok();
                let fill = |p: &native_theme::PartStyle| crate::fill(p, "fill").ok();
                matches!((line(on), line(&off)), (Some(a), Some(b)) if !same(a, b))
                    && matches!((fill(on), fill(&off)), (Some(a), Some(b)) if !same(a, b))
            })
    };
    let found = native_theme::Preset::ALL
        .iter()
        .map(|&preset| preset_resolved(preset, &ThemeContext::light()))
        .find(|r| drawn_by_transition(r));
    assert!(found.is_some(), "a preset whose indicators state no fades");
    let Some(mut base) = found else {
        return;
    };
    // The indicators' transition, a test's own, where the preset states
    // none.
    let transition = || {
        PartPatch::new().transition(Some(Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: Timing::Linear,
        }))
    };
    base.apply_patch(
        &ThemePatch::new()
            .checkbox(CheckboxRule::new().indicator(transition()))
            .radio(RadioRule::new().indicator(transition())),
    );
    for reveals in [false, true] {
        let mut r = base.clone();
        r.checkbox.check_reveal = reveals.then_some(MarkReveal::DrawnAlong);
        r.radio.dot_reveal = reveals.then_some(DotReveal::BreezeGrow);
        let mut app = cx.clone();
        changing_line(&mut app, &r, reveals);
    }
}

/// [`without_the_reveals_the_line_changes_with_the_fill`] under `r`: the
/// line half-way the unchecked one where `kept`.
fn changing_line(cx: &mut TestAppContext, r: &native_theme::ResolvedTheme, kept: bool) {
    for (build, round) in [(checkbox as Control, false), (radio as Control, true)] {
        let indicator = |s: WidgetState| {
            if round {
                r.radio.indicator(s)
            } else {
                r.checkbox.indicator(s)
            }
        };
        let rest = indicator(WidgetState::NONE);
        let checked = indicator(WidgetState::CHECKED);
        let off_line = crate::stroke_color(&rest, "line").expect("a line");
        let [off_fill, on_fill] =
            [&rest, &checked].map(|p| crate::fill(p, "fill").expect("a fill"));
        assert!(!same(
            off_line,
            crate::stroke_color(&checked, "line").expect("a line")
        ));
        let duration = rest
            .transition
            .map(|t| u64::from(t.duration_ms))
            .expect("kde-breeze states the indicator's transition");
        let on = Rc::new(Cell::new(false));
        let shown = on.clone();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(move |_, _| build(shown.get(), shown.clone())),
        );
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        after(cx, 200);
        on.set(true);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        after(cx, duration / 2);
        let drawn = indicator_quad(cx);
        assert_eq!(
            same(drawn.border_color, off_line),
            kept,
            "round {round}, kept {kept}: half-way the line: {drawn:?}"
        );
        let fill = drawn.background.as_solid();
        assert!(
            fill.is_some_and(|c| !same(c, off_fill) && !same(c, on_fill)),
            "round {round}: half-way the fill between the two: {drawn:?}"
        );
    }
}

/// A theme switch snaps: the frame right after kde-breeze dark is installed
/// over light draws the check box's and the radio's box in dark's colours,
/// not on their way there over the box's `transition`, as Breeze repaints a
/// colour scheme change at once and animates only a widget's own change of
/// state.
#[gpui::test]
fn a_theme_switch_draws_the_new_colours_at_once(cx: &mut TestAppContext) {
    let dark = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let controls: [(Control, native_theme::PartStyle); 2] = [
        (checkbox, dark.checkbox.indicator(WidgetState::NONE)),
        (radio, dark.radio.indicator(WidgetState::NONE)),
    ];
    for (control, indicator) in controls {
        assert!(
            indicator.transition.is_some_and(|t| t.duration_ms > 0),
            "the box states a fade to switch past"
        );
        let fill = crate::fill(&indicator, "fill").expect("a fill");
        let line = crate::stroke_color(&indicator, "line").expect("a line");
        let cx = toggle_window(cx, Rc::new(Cell::new(false)), control);
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        after(cx, 150);
        // The first frame drawn after `apply`, which refreshes the windows
        // itself, not one the test refreshes (the review of round 27, minor
        // 3); on GPUI Fast it may be drawn as the update ends, so its fills
        // are read from before `apply`.
        let drawn = indicator_quad_by(cx, |cx| {
            let dark = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
            let applied = cx.update(|_, cx| crate::apply(&dark, cx));
            assert_eq!(applied, Ok(()), "dark maps");
            redraw(cx);
        });
        assert!(
            drawn.background.as_solid().is_some_and(|c| same(c, fill)),
            "the fill right after the switch: {drawn:?}"
        );
        assert!(
            same(drawn.border_color, line),
            "the line right after the switch: {drawn:?}"
        );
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

/// K178's gate: where the theme leaves `checkbox.check_reveal` unstated
/// (kde-breeze's indicator transition kept), the check mark is the whole
/// line at its full strength in the first frame after a click, neither drawn
/// along it nor faded, while the box behind it still changes, and gone in
/// the first after the next (gnome-rows.md GN-92.9; GPUI Fast, which hands
/// paths out).
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn without_a_stated_reveal_the_mark_is_whole_at_once(cx: &mut TestAppContext) {
    let mut r = breeze();
    r.checkbox.check_reveal = None;
    let on = Rc::new(Cell::new(false));
    let shown = on.clone();
    let boxed = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| checkbox(shown.get(), shown.clone())),
    );
    let at = centre(bounds(boxed, "native-checkbox-indicator"));
    boxed.simulate_click(at, Modifiers::default());
    assert!(on.get(), "the click checks it");
    redraw(boxed);
    let colour = crate::hsla(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let origin = bounds(boxed, "native-checkbox-indicator").origin;
    let (x0, y0) = (f32::from(origin.x), f32::from(origin.y));
    let line = [[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]].map(|[x, y]| [x0 + x, y0 + y]);
    let scale = boxed.update(|window, _| window.scale_factor());
    let want = stroked_box(&line, 2.0).map(|v| v * scale);
    let got = paths_near(boxed, colour, 0.01);
    assert_eq!(got.len(), 1, "one mark at its full strength: {got:?}");
    for (g, w) in got[0].iter().zip(want) {
        assert!(
            (g - w).abs() < 0.05,
            "the whole line: {got:?} against {want:?}"
        );
    }
    after(boxed, 1000);
    boxed.simulate_click(at, Modifiers::default());
    assert!(!on.get(), "the next click unchecks it");
    redraw(boxed);
    let hue = Hsla { a: 0.5, ..colour };
    let left = paths_near(boxed, hue, 0.5);
    assert!(left.is_empty(), "gone at once: {left:?}");
}

/// A radio's dot whose `radio.dot` transition takes no time, with no
/// `radio.dot_reveal` (adwaita, gnome-rows.md GN-92.8), is whole at its full
/// strength in the first frame after a click, and gone in the first after it
/// is off. Without the 0 ms gpui-component's spring fades it.
#[gpui::test]
fn a_dot_that_takes_no_time_is_whole_at_once(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, RadioRule, ThemePatch, Timing, Transition};
    for at_once in [true, false] {
        let mut r = breeze();
        r.radio.dot_reveal = None;
        let none = at_once.then_some(Transition {
            duration_ms: 0,
            delay_ms: 0,
            timing: Timing::Linear,
        });
        let dot = PartPatch::new().transition(none);
        r.apply_patch(&ThemePatch::new().radio(RadioRule::new().dot(dot)));
        let dot = crate::fill(&r.radio.dot(WidgetState::CHECKED), "dot").expect("a fill");
        let on = Rc::new(Cell::new(false));
        let shown = on.clone();
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| radio(shown.get(), shown.clone())),
        );
        let alphas = |cx: &mut VisualTestContext| -> Vec<f32> {
            cx.update(|window, _| {
                let most = 6.0 * window.scale_factor() + 0.01;
                scene_quads(window)
                    .into_iter()
                    .filter(|q| q.bounds.size.width.0 <= most)
                    .filter_map(|q| q.background.as_solid())
                    .filter(|c| same(Hsla { a: dot.a, ..*c }, dot) && c.a > 0.0)
                    .map(|c| c.a / dot.a)
                    .collect()
            })
        };
        let whole = |found: &[f32]| found.len() == 1 && found.iter().all(|a| *a > 0.99);
        let at = centre(bounds(cx, "native-checkbox-indicator"));
        cx.simulate_click(at, Modifiers::default());
        assert!(on.get(), "the click selects it");
        redraw(cx);
        let found = alphas(cx);
        assert_eq!(whole(&found), at_once, "the first frame: {found:?}");
        after(cx, 1000);
        on.set(false);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let found = alphas(cx);
        assert_eq!(found.is_empty(), at_once, "the first frame off: {found:?}");
    }
}

/// windows.md E146: under a `checkbox.check_reveal_transition` of 200 ms the
/// mark is a quarter drawn 50 ms after the click, at its full strength, and
/// unchecked it is whole and fades with the box's fill, half gone at half its
/// 100 ms; the box's line changes with the fill. Without the reader the mark
/// is half drawn at half its strength.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_mark_is_drawn_in_its_own_time(cx: &mut TestAppContext) {
    let mut r = breeze();
    r.checkbox.check_reveal_transition = Some(native_theme::Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: native_theme::Timing::Linear,
    });
    let on = Rc::new(Cell::new(false));
    let shown = on.clone();
    let boxed = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| checkbox(shown.get(), shown.clone())),
    );
    let at = centre(bounds(boxed, "native-checkbox-indicator"));
    boxed.simulate_click(at, Modifiers::default());
    assert!(on.get(), "the click checks it");
    redraw(boxed);
    after(boxed, 50);
    let colour = crate::hsla(r.checkbox.checkmark(WidgetState::CHECKED).color);
    let origin = bounds(boxed, "native-checkbox-indicator").origin;
    let (x0, y0) = (f32::from(origin.x), f32::from(origin.y));
    let line = [[4.0, 8.0], [7.0, 11.0], [12.5, 5.5]].map(|[x, y]| [x0 + x, y0 + y]);
    let quarter = crate::widgets::mark::lines_drawn(vec![line.to_vec()], 0.25);
    let scale = boxed.update(|window, _| window.scale_factor());
    let drawn = |cx: &mut VisualTestContext, points: &[[f32; 2]], colour: Hsla, what: &str| {
        let want = stroked_box(points, 2.0).map(|v| v * scale);
        let got = paths_near(cx, colour, 0.01);
        assert_eq!(got.len(), 1, "{what}: {got:?}");
        for (g, w) in got[0].iter().zip(want) {
            assert!((g - w).abs() < 0.05, "{what}: {got:?} against {want:?}");
        }
    };
    drawn(boxed, &quarter[0], colour, "a quarter, at full strength");
    after(boxed, 1000);
    drawn(boxed, &line, colour, "whole");

    boxed.simulate_click(at, Modifiers::default());
    assert!(!on.get(), "the next click unchecks it");
    redraw(boxed);
    after(boxed, 50);
    drawn(boxed, &line, colour.opacity(0.5), "half gone, whole still");
    after(boxed, 1000);
    let hue = Hsla { a: 0.5, ..colour };
    assert!(paths_near(boxed, hue, 0.5).is_empty(), "gone");
}

/// K52, K53, K54: 50 ms after a click, half of the check mark's line is
/// drawn, at half its strength, as Breeze fades the mark in while drawing
/// it (measured 2026-12-15, `kde-measure/keys-and-marks`; GPUI Fast, which
/// hands paths out), the radio's dot is half its 6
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
        assert!(
            paths_in(boxed, colour).is_empty(),
            "not yet at full strength"
        );
        let got = paths_near(boxed, colour.opacity(0.5), 0.01);
        assert_eq!(got.len(), 1, "one line drawn, half faded in: {got:?}");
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
    // The dot's size and its alpha against the stated one: it shrinks and
    // fades together, both ways (measured 2026-12-15,
    // `kde-measure/keys-and-marks`).
    let dots = |cx: &mut VisualTestContext| -> Vec<(f32, f32)> {
        cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter_map(|q| {
                    let c = q.background.as_solid()?;
                    let hue = (c.h - dot.h).abs() < 0.01
                        && (c.s - dot.s).abs() < 0.01
                        && (c.l - dot.l).abs() < 0.01;
                    let small = q.bounds.size.width.0 <= 6.0 * window.scale_factor() + 0.01;
                    (hue && small && c.a > 0.0)
                        .then(|| (q.bounds.size.width.0 / window.scale_factor(), c.a / dot.a))
                })
                .collect()
        })
    };
    let half = |sizes: &[(f32, f32)]| {
        sizes.len() == 1
            && sizes
                .iter()
                .all(|(size, alpha)| (size - 3.0).abs() < 0.01 && (alpha - 0.5).abs() < 0.01)
    };
    let sizes = dots(dot_cx);
    assert!(half(&sizes), "half the dot at half its strength: {sizes:?}");
    after(dot_cx, 200);
    on.set(false);
    dot_cx.update(|window, _| window.refresh());
    redraw(dot_cx);
    after(dot_cx, 50);
    let sizes = dots(dot_cx);
    assert!(
        half(&sizes),
        "going: half the dot at half its strength: {sizes:?}"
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

/// K190: while the switch's thumb slides, the track is the unchecked fill
/// and the checked fill lies over it from the track's leading end to the
/// thumb's far edge, both ways; at rest the track is the state's alone.
#[gpui::test]
fn the_checked_fill_follows_the_thumb(cx: &mut TestAppContext) {
    let r = breeze();
    let looks = (
        crate::widgets::SwitchLook::of(&r, true, false),
        crate::widgets::SwitchLook::of(&r, false, false),
    );
    assert!(looks.0.is_ok() && looks.1.is_ok(), "{looks:?}");
    let (Ok(on), Ok(off)) = looks else {
        return;
    };
    assert!(!same(on.track, off.track), "the two fills differ");
    // The left and right edges of the quads filled `colour`.
    let fills = |cx: &mut VisualTestContext, colour: Hsla| -> Vec<(f32, f32)> {
        cx.update(|window, _| {
            let s = window.scale_factor();
            scene_quads(window)
                .into_iter()
                .filter(|q| q.background.as_solid().is_some_and(|c| same(c, colour)))
                .map(|q| {
                    let left = q.bounds.origin.x.0;
                    (left / s, (left + q.bounds.size.width.0) / s)
                })
                .collect()
        })
    };
    let flag = Rc::new(Cell::new(false));
    let sw = toggle_window(cx, flag.clone(), switch);
    let track = bounds(sw, "native-switch-track");
    let away = track.origin + point(px(300.), px(300.));
    let rest = fills(sw, off.track);
    assert_eq!((rest.len(), fills(sw, on.track).len()), (1, 0), "{rest:?}");
    let whole = rest[0];
    for to in [true, false] {
        sw.simulate_click(centre(track), Modifiers::default());
        assert_eq!(flag.get(), to);
        sw.simulate_mouse_move(away, None, Modifiers::default());
        redraw(sw);
        after(sw, 45);
        let thumb = bounds(sw, "native-switch-thumb");
        let end = f32::from(thumb.origin.x + thumb.size.width);
        let under = fills(sw, off.track);
        let over = fills(sw, on.track);
        assert_eq!(under, vec![whole], "the unchecked fill under it ({to})");
        assert_eq!(over.len(), 1, "{over:?} ({to})");
        assert_eq!(over[0].0, whole.0, "from the leading end ({to})");
        let short = f32::from(track.origin.x + track.size.width) - whole.1;
        assert!(
            (over[0].1 - (end - short)).abs() < 0.01,
            "to the thumb's far edge at {end}: {over:?} ({to})"
        );
        after(sw, 200);
        let (on_fills, off_fills) = (fills(sw, on.track), fills(sw, off.track));
        let (stays, gone) = if to {
            (on_fills, off_fills)
        } else {
            (off_fills, on_fills)
        };
        assert_eq!((stays, gone), (vec![whole], vec![]), "at rest ({to})");
    }
}

/// kde-breeze's look with `switch.slide_fill` taken away: while the thumb
/// slides the track is the state's fill at once, as gpui-component's, one
/// quad across the whole track, no checked fill laid up to the thumb.
#[gpui::test]
fn without_slide_fill_the_track_is_the_states_at_once(cx: &mut TestAppContext) {
    let mut r = breeze();
    r.switch.slide_fill = None;
    let looks = (
        crate::widgets::SwitchLook::of(&r, true, false),
        crate::widgets::SwitchLook::of(&r, false, false),
    );
    assert!(looks.0.is_ok() && looks.1.is_ok(), "{looks:?}");
    let (Ok(on), Ok(off)) = looks else {
        return;
    };
    let count = |cx: &mut VisualTestContext, colour: Hsla| {
        cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| q.background.as_solid().is_some_and(|c| same(c, colour)))
                .count()
        })
    };
    let flag = Rc::new(Cell::new(false));
    let shown = flag.clone();
    let sw = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| switch(shown.get(), shown.clone())),
    );
    let track = bounds(sw, "native-switch-track");
    sw.simulate_click(centre(track), Modifiers::default());
    assert!(flag.get());
    sw.simulate_mouse_move(
        track.origin + point(px(300.), px(300.)),
        None,
        Modifiers::default(),
    );
    redraw(sw);
    after(sw, 45);
    let thumb = bounds(sw, "native-switch-thumb");
    assert!(thumb.origin.x > track.origin.x, "the thumb on its way");
    assert_eq!(
        (count(sw, on.track), count(sw, off.track)),
        (1, 0),
        "the checked track alone, at once"
    );
}

/// macos-rows.md MAC-60.39, MAC-60.40: a switch's track goes from colour to
/// colour over `switch.track`'s transition of the state it goes to, not of
/// the one it leaves; a press whose transition is stated at once is drawn in
/// its first frame. At its end no frame is asked for, and under reduced
/// motion the track is the state's at once. Without the transition read it
/// was so always. Half way from white to a blue it is the lighter blue
/// between them; mixed by the hue it was green.
#[gpui::test]
fn a_switchs_track_goes_by_its_own_transition(cx: &mut TestAppContext) {
    use native_theme::{Color, Paint, PartPatch, SwitchRule, ThemePatch, Timing, Transition};
    let [off, on, between, pressed] = [
        Color::new(1.0, 1.0, 1.0, 1.0),
        Color::new(0.2, 0.6, 1.0, 1.0),
        Color::new(0.6, 0.8, 1.0, 1.0),
        Color::new(0.5, 1.0, 0.0, 1.0),
    ];
    let track = |colour: Color, duration_ms: u32| {
        PartPatch::new()
            .fill(Paint::Solid(colour))
            .transition(Some(Transition {
                duration_ms,
                delay_ms: 0,
                timing: Timing::Linear,
            }))
    };
    let mut r = breeze();
    r.switch.slide_fill = None;
    r.apply_patch(
        &ThemePatch::new()
            .switch(SwitchRule::new().track(track(off, 200)))
            .switch(
                SwitchRule::new()
                    .states(WidgetState::CHECKED)
                    .track(track(on, 100)),
            )
            .switch(
                SwitchRule::new()
                    .states(WidgetState::PRESSED)
                    .track(track(pressed, 0)),
            ),
    );
    let [off, on, between, pressed] = [off, on, between, pressed].map(crate::hsla);
    for reduced in [false, true] {
        let mut app = cx.clone();
        app.update(|cx| cx.set_reduce_motion(reduced));
        let flag = Rc::new(Cell::new(false));
        let shown = flag.clone();
        let sw = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| switch(shown.get(), shown.clone())),
        );
        let b = bounds(sw, "native-switch-track");
        assert!(fades::filled(sw, b, off), "reduced {reduced}: off at rest");
        for (to, goes, ms) in [(true, on, 100), (false, off, 200)] {
            flag.set(to);
            sw.update(|window, _| window.refresh());
            redraw(sw);
            after(sw, ms / 2);
            let drawn = if reduced { goes } else { between };
            assert!(
                fades::filled(sw, b, drawn),
                "reduced {reduced}, to {to}: after half its {ms} ms"
            );
            after(sw, ms);
            assert!(
                fades::filled(sw, b, goes),
                "reduced {reduced}, to {to}: its end"
            );
            after(sw, 400);
            assert_eq!(next_frame(sw), 0, "reduced {reduced}, to {to}: still");
            redraw(sw);
        }
        sw.simulate_mouse_move(centre(b), None, Modifiers::default());
        after(sw, 400);
        sw.simulate_mouse_down(centre(b), MouseButton::Left, Modifiers::default());
        after(sw, 0);
        assert!(
            fades::filled(sw, b, pressed),
            "reduced {reduced}: pressed at once"
        );
    }
    cx.update(|cx| cx.set_reduce_motion(false));
    let undrawable = PartPatch::new().transition(Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Steps(0),
    }));
    r.apply_patch(&ThemePatch::new().switch(SwitchRule::new().track(undrawable)));
    let homes: Vec<_> = crate::widgets::transitions_unmapped(&r)
        .iter()
        .map(crate::Unmapped::home)
        .collect();
    assert_eq!(homes, ["switch.track.transition"]);
}

/// Qt's buttons act on Space, on its release, and leave Enter to the
/// dialog: Space toggles the check box, the radio and the switch on its
/// release, not on its press; Enter toggles none, and its press and its
/// release both reach a listener round them.
#[gpui::test]
fn space_toggles_and_enter_goes_on(cx: &mut TestAppContext) {
    let builds: [Control; 3] = [checkbox, radio, switch];
    for build in builds {
        let on = Rc::new(Cell::new(false));
        let enters = Rc::new(Cell::new((0usize, 0usize)));
        let (o, e) = (on.clone(), enters.clone());
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| {
                let (down, up) = (e.clone(), e.clone());
                div()
                    .on_key_down(move |event: &KeyDownEvent, _, _| {
                        if event.keystroke.key == "enter" {
                            let (d, u) = down.get();
                            down.set((d + 1, u));
                        }
                    })
                    .on_key_up(move |event: &gpui::KeyUpEvent, _, _| {
                        if event.keystroke.key == "enter" {
                            let (d, u) = up.get();
                            up.set((d, u + 1));
                        }
                    })
                    .child(build(o.get(), o.clone()))
                    .into_any_element()
            }),
        );
        focus_next(cx);
        activate_key(cx, "enter");
        assert!(!on.get(), "Enter toggles nothing");
        assert_eq!(
            enters.get(),
            (1, 1),
            "Enter's press and release go on to the listener round it"
        );
        redraw(cx);
        let space = cx
            .update(|_, cx| gpui::Keystroke::parse_with_os("space", cx.platform_info().os))
            .expect("space parses");
        cx.simulate_event(KeyDownEvent {
            keystroke: space.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        assert!(!on.get(), "Space's press toggles nothing yet");
        cx.simulate_event(gpui::KeyUpEvent { keystroke: space });
        assert!(on.get(), "Space toggles it on its release");
    }
}

/// The gpui audit, row 1: Enter going on to the dialog is kde-breeze's
/// alone (`button.interaction`, K177, K234). Under adwaita without it,
/// gpui-base's check box, radio and switch toggle on Enter.
#[gpui::test]
fn without_interaction_enter_toggles(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.button.interaction = None;
    let builds: [(Control, &str); 3] = [
        (checkbox, "check box"),
        (radio, "radio"),
        (switch, "switch"),
    ];
    for (build, what) in builds {
        let on = Rc::new(Cell::new(false));
        let o = on.clone();
        let cx =
            window_with_preset_resolved(cx, &r, Box::new(move |_, _| build(o.get(), o.clone())));
        focus_next(cx);
        activate_key(cx, "enter");
        assert!(on.get(), "{what}: Enter toggles it");
    }
}

/// The gpui audit's row 1, the Space hold gated: where the theme leaves
/// `button.interaction` unstated (kde-breeze's look kept), a check box and
/// a radio are gpui-base's: Space, held, draws no press, and its release
/// toggles them.
#[gpui::test]
fn without_qabstractbutton_space_held_draws_no_press(cx: &mut TestAppContext) {
    let mut r = breeze();
    r.button.interaction = None;
    let builds: [(Control, &str); 2] = [(checkbox, "check box"), (radio, "radio")];
    for (build, what) in builds {
        let on = Rc::new(Cell::new(false));
        let o = on.clone();
        let cx =
            window_with_preset_resolved(cx, &r, Box::new(move |_, _| build(o.get(), o.clone())));
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        focus_next(cx);
        let [rest, held] = super::button::space_held_look(cx);
        assert_eq!(held, rest, "{what}: Space held draws a press");
        assert!(on.get(), "{what}: the release toggles it");
    }
}

/// A key pressed (`down`) or released on the focused element, and the
/// frame drawn after it.
fn key(cx: &mut VisualTestContext, name: &str, down: bool) {
    let keystroke = cx
        .update(|_, cx| gpui::Keystroke::parse_with_os(name, cx.platform_info().os))
        .expect("the key parses");
    if down {
        cx.simulate_event(KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        });
    } else {
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
    }
    redraw(cx);
}

/// All-lanes item 8 (QAbstractButton's Space, measured 2026-12-16): under
/// kde-breeze a focused, unchecked check box and radio held down by Space
/// draw their indicator's pressed fill, `checkbox.indicator(PRESSED)`
/// (`radio.indicator(PRESSED)`), and toggle at the release alone; Escape
/// while Space is held, or the focus leaving, lifts it to its rest fill
/// without toggling.
#[gpui::test]
fn space_held_presses_the_box_and_toggles_at_the_release(cx: &mut TestAppContext) {
    let r = breeze();
    let builds: [(Control, &str); 2] = [(checkbox, "check box"), (radio, "radio")];
    for (build, what) in builds {
        let part = |s: WidgetState| {
            if what == "radio" {
                r.radio.indicator(s)
            } else {
                r.checkbox.indicator(s)
            }
        };
        let rest = crate::fill(&part(WidgetState::NONE), "fill").expect("a rest fill");
        let pressed = crate::fill(&part(WidgetState::PRESSED), "fill").expect("a pressed fill");
        assert!(
            !same(rest, pressed),
            "{what}: kde-breeze no longer tells the pressed fill apart"
        );
        let line = crate::stroke_color_of(&part(WidgetState::NONE)).expect("a resting line");
        let hover_line = crate::stroke_color_of(&part(WidgetState::PRESSED | WidgetState::HOVER))
            .expect("a pressed and hovered line");
        assert!(
            !same(line, hover_line),
            "{what}: kde-breeze no longer tells the hover line apart"
        );
        let fill = |cx: &mut VisualTestContext| indicator_quad(cx).background.as_solid();
        for ending in ["release", "escape", "focus"] {
            let on = Rc::new(Cell::new(false));
            let cx = window_with(
                cx,
                Some((Preset::KdeBreeze, ThemeContext::light())),
                Box::new({
                    let on = on.clone();
                    move |_, _| {
                        div()
                            .child(build(on.get(), on.clone()))
                            .child(Button::new("next").label("Next"))
                            .into_any_element()
                    }
                }),
            );
            cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
            focus_next(cx);
            after(cx, 150);
            assert!(
                fill(cx).is_some_and(|c| same(c, rest)),
                "{what}: focused, at rest"
            );
            key(cx, "space", true);
            after(cx, 150);
            assert!(
                fill(cx).is_some_and(|c| same(c, pressed)),
                "{what}: Space held draws the pressed fill"
            );
            let edge = indicator_quad(cx).border_color;
            assert!(
                same(edge, line),
                "{what}: Space held with the pointer away keeps the resting line (item 8a): {edge:?}"
            );
            assert!(!on.get(), "{what}: Space held toggles nothing");
            match ending {
                "escape" => {
                    key(cx, "escape", true);
                    key(cx, "space", false);
                    key(cx, "escape", false);
                }
                "focus" => {
                    focus_next(cx);
                    redraw(cx);
                    key(cx, "space", false);
                }
                _ => key(cx, "space", false),
            }
            after(cx, 150);
            assert_eq!(
                on.get(),
                ending == "release",
                "{what}: after {ending}, toggled only by the release"
            );
            if ending != "release" {
                assert!(
                    fill(cx).is_some_and(|c| same(c, rest)),
                    "{what}: after {ending}, lifted to the rest fill"
                );
            }
        }
    }
}

/// kde-more.md K205: under kde-breeze (`button.interaction`
/// `QAbstractButton`) a press on a check box gives it the focus, before the
/// release, and so under adwaita (`GtkButton`, GN-89.25: the focus comes at
/// the press); a press past its text and on a disabled one, and under
/// material-3, which states no interaction, gpui-component's own, leaves the
/// window's focus where it was.
#[gpui::test]
fn a_press_on_a_check_box_focuses_it_only_where_the_theme_says(cx: &mut TestAppContext) {
    for (preset, off, past, takes) in [
        (Preset::KdeBreeze, false, false, true),
        (Preset::KdeBreeze, false, true, false),
        (Preset::KdeBreeze, true, false, false),
        (Preset::Adwaita, false, false, true),
        (Preset::Adwaita, true, false, false),
        (Preset::Material3, false, false, false),
    ] {
        let mut app = cx.clone();
        let cx = window_with(
            &mut app,
            Some((preset, ThemeContext::light())),
            Box::new(move |_, _| {
                Checkbox::new("c")
                    .w(px(200.))
                    .label("Label")
                    .disabled(off)
                    .on_change(|_, _, _| {})
                    .into_any_element()
            }),
        );
        redraw(cx);
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        let at = if past {
            let row = bounds(cx, "native-checkbox-row");
            point(row.right() - px(5.), row.center().y)
        } else {
            bounds(cx, "native-checkbox-label").center()
        };
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
        let focused = cx.update(|window, cx| window.focused(cx).is_some());
        assert_eq!(
            focused, takes,
            "{preset:?}, disabled: {off}, past the text: {past}"
        );
    }
}

/// kde-more.md K1072: under kde-breeze (`button.interaction`
/// `QAbstractButton`) a click past a check box's text, inside its row 200
/// wide, does not toggle it, and a click on the text does; under adwaita,
/// gpui-component's own, the click past the text toggles it too.
#[gpui::test]
fn a_click_past_a_check_boxs_text_toggles_it_only_where_the_theme_says(cx: &mut TestAppContext) {
    for (preset, past) in [(Preset::KdeBreeze, false), (Preset::Adwaita, true)] {
        let on = Rc::new(Cell::new(false));
        let held = on.clone();
        let mut app = cx.clone();
        let cx = window_with(
            &mut app,
            Some((preset, ThemeContext::light())),
            Box::new(move |_, _| {
                let on = held.clone();
                Checkbox::new("c")
                    .w(px(200.))
                    .label("Label")
                    .checked(on.get())
                    .on_change(move |next, window, _| {
                        on.set(*next);
                        window.refresh();
                    })
                    .into_any_element()
            }),
        );
        redraw(cx);
        let (row, label) = (
            bounds(cx, "native-checkbox-row"),
            bounds(cx, "native-checkbox-label"),
        );
        assert!(
            label.right() + px(20.) < row.right(),
            "{preset:?}: precondition: room past the text: {label:?} in {row:?}"
        );
        cx.simulate_click(
            point(row.right() - px(5.), row.center().y),
            Modifiers::default(),
        );
        redraw(cx);
        assert_eq!(on.get(), past, "{preset:?}: a click past the text");
        on.set(false);
        redraw(cx);
        cx.simulate_click(label.center(), Modifiers::default());
        redraw(cx);
        assert!(on.get(), "{preset:?}: a click on the text");
    }
}
