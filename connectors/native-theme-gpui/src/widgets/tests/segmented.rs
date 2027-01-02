//! G13's tests for the segmented control (0.8.3 spec, the gpui part, G13,
//! Tests): the order of painting, the outer corners in both directions, the
//! width, the keys, KDE's missing track and ring, and a click on the column
//! two neighbours share.

use std::time::Duration;

#[cfg(not(feature = "gpui-fast"))]
use gpui::MouseButton;
use native_theme::{Direction, GroupPosition, StyleQuery, WidgetState};

use super::*;

/// The labels of the three segments.
const LABELS: [&str; 3] = ["Day", "Week", "Month"];

/// The segments' selectors, by index.
const SEGMENTS: [&str; 3] = ["seg-0", "seg-1", "seg-2"];

/// The labels' selectors, by index.
const LABEL_SELECTORS: [&str; 3] = [
    "native-segment-label-0",
    "native-segment-label-1",
    "native-segment-label-2",
];

/// What a control's window keeps: the chosen index and every index chosen.
struct Chosen {
    selected: Rc<Cell<usize>>,
    log: Rc<RefCell<Vec<usize>>>,
}

/// A kde-breeze segmented control of three segments under `ctx`, the one
/// at `selected` chosen, the one at `disabled` disabled.
fn control_window(
    cx: &mut TestAppContext,
    ctx: ThemeContext,
    selected: usize,
    disabled: Option<usize>,
) -> (&mut VisualTestContext, Chosen) {
    let chosen = Chosen {
        selected: Rc::new(Cell::new(selected)),
        log: Rc::new(RefCell::new(Vec::new())),
    };
    let (s, l) = (chosen.selected.clone(), chosen.log.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ctx)),
        Box::new(move |_, _| {
            let (s2, l2) = (s.clone(), l.clone());
            div()
                .flex()
                .p(px(20.))
                .child(
                    SegmentedControl::new("seg")
                        .segments(LABELS.iter().enumerate().map(|(ix, label)| {
                            Segment::new(*label)
                                .disabled(Some(ix) == disabled)
                                .debug_selector(move || format!("seg-{ix}"))
                        }))
                        .selected(s.get())
                        .on_change(move |ix, window, _| {
                            s2.set(*ix);
                            l2.borrow_mut().push(*ix);
                            window.refresh();
                        }),
                )
                .into_any_element()
        }),
    );
    (cx, chosen)
}

/// Draws, lets every fade end, and draws again.
fn settle(cx: &mut VisualTestContext) {
    redraw(cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
}

/// The quads painted inside `b` (logical), in the scene's order.
fn quads_in(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<(usize, gpui::Quad)> {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        let within = |q: &gpui::Quad| {
            let tol = 0.01;
            q.bounds.origin.x.0 >= b.origin.x.0 - tol
                && q.bounds.origin.y.0 >= b.origin.y.0 - tol
                && q.bounds.origin.x.0 + q.bounds.size.width.0
                    <= b.origin.x.0 + b.size.width.0 + tol
                && q.bounds.origin.y.0 + q.bounds.size.height.0
                    <= b.origin.y.0 + b.size.height.0 + tol
        };
        part_quads(window)
            .into_iter()
            .enumerate()
            .filter(|(_, q)| within(q))
            .collect()
    })
}

/// The segment's outline: the largest quad inside it with a border.
fn outline(cx: &mut VisualTestContext, selector: &'static str) -> Option<gpui::Quad> {
    let b = bounds(cx, selector);
    quads_in(cx, b)
        .into_iter()
        .map(|(_, q)| q)
        .filter(|q| q.border_widths.top.0 > 0.)
        .max_by(|a, b| {
            let area = |q: &gpui::Quad| q.bounds.size.width.0 * q.bounds.size.height.0;
            area(a).total_cmp(&area(b))
        })
}

/// Where the theme outlines the track no segment draws a line of its own,
/// at rest, under the pointer or pressed, whichever it is, in every preset.
#[gpui::test]
fn in_an_outlined_track_no_segment_is_outlined(cx: &mut TestAppContext) {
    let mut told = 0;
    for &preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &context);
            if crate::SegmentedLook::of(&r).frame.is_none() {
                continue;
            }
            let segment = |state| r.segmented_control.segment(StyleQuery::new(state));
            let lines = [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| crate::stroke_width_of(&segment(state)));
            told += usize::from(lines.iter().flatten().any(|width| *width > 0.0));
            let mut app = TestAppContext::build(cx.dispatcher.clone(), None);
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(|_, _| {
                    let segments = LABELS.iter().enumerate().map(|(ix, label)| {
                        Segment::new(*label).debug_selector(move || format!("seg-{ix}"))
                    });
                    div()
                        .flex()
                        .p(px(20.))
                        .child(SegmentedControl::new("seg").segments(segments).selected(1))
                        .into_any_element()
                }),
            );
            settle(cx);
            for name in SEGMENTS {
                let what = format!("{preset:?} {:?}, {name}", context.scheme);
                let middle = bounds(cx, name).center();
                cx.simulate_mouse_move(middle, None, Modifiers::default());
                settle(cx);
                let line = outline(cx, name).map(|q| q.border_widths.top.0);
                assert_eq!(line, None, "{what}, hovered");
                cx.simulate_mouse_down(middle, gpui::MouseButton::Left, Modifiers::default());
                settle(cx);
                let line = outline(cx, name).map(|q| q.border_widths.top.0);
                assert_eq!(line, None, "{what}, pressed");
                cx.simulate_mouse_up(middle, gpui::MouseButton::Left, Modifiers::default());
            }
        }
    }
    assert!(told > 0, "precondition: a theme outlines both");
}

/// K25: a hovered, pressed, focused or selected segment is painted after
/// the others, the later one last. Official GPUI only: GPUI Fast's scene
/// is not in paint order (`scene_read.rs`).
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn highlighted_segments_are_painted_last(cx: &mut TestAppContext) {
    let (cx, _) = control_window(cx, ThemeContext::light(), 1, None);
    cx.simulate_mouse_move(point(px(900.), px(700.)), None, Modifiers::default());
    settle(cx);
    let last = |cx: &mut VisualTestContext| {
        SEGMENTS.map(|selector| {
            let b = bounds(cx, selector);
            quads_in(cx, b).last().map(|(ix, _)| *ix)
        })
    };
    let [a, b, c] = last(cx);
    assert!(b > a && b > c, "the selected one last: {a:?} {b:?} {c:?}");
    let third = bounds(cx, "seg-2");
    cx.simulate_mouse_move(centre(third), None, Modifiers::default());
    settle(cx);
    let [a, b, c] = last(cx);
    assert!(
        a < b && b < c,
        "the hovered one after the selected: {a:?} {b:?} {c:?}"
    );
    let first = bounds(cx, "seg-0");
    cx.simulate_mouse_move(centre(first), None, Modifiers::default());
    cx.simulate_mouse_down(centre(first), MouseButton::Left, Modifiers::default());
    settle(cx);
    let [a, b, c] = last(cx);
    assert!(
        c < a && a < b,
        "the pressed and the selected after the rest: {a:?} {b:?} {c:?}"
    );
    cx.simulate_mouse_up(centre(first), MouseButton::Left, Modifiers::default());
}

/// K25: a segment focused by a key is painted after those that show no
/// highlight, beside the selected one in index order. Official GPUI only,
/// as [`highlighted_segments_are_painted_last`].
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn a_key_focused_segment_is_painted_after_the_plain_ones(cx: &mut TestAppContext) {
    let (cx, _) = control_window(cx, ThemeContext::light(), 0, None);
    cx.simulate_mouse_move(point(px(900.), px(700.)), None, Modifiers::default());
    activate_key(cx, "right");
    for _ in 0..3 {
        focus_next(cx);
    }
    settle(cx);
    let [a, b, c] = SEGMENTS.map(|selector| {
        let bounds = bounds(cx, selector);
        quads_in(cx, bounds).last().map(|(ix, _)| *ix)
    });
    assert!(
        b < a && a < c,
        "the plain one, then the selected, then the focused: {a:?} {b:?} {c:?}"
    );
}

/// K26: the outer corners are the ends' only round ones, 6 on the outer
/// side, the middle square; right to left the first segment stands at the
/// right with its corners there.
#[gpui::test]
fn outer_corners_of_first_middle_last_in_both_directions(cx: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = ThemeContext::light().with_direction(direction);
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let radius = |at: GroupPosition| {
            crate::radius_of(
                &r.segmented_control
                    .segment(StyleQuery::new(WidgetState::NONE).position(at)),
            )
        };
        assert_eq!(radius(GroupPosition::Middle), Some(0.), "K26's middle");
        let (cx, _) = control_window(cx, ctx, 1, None);
        let mut by_x: Vec<(f32, &'static str)> = SEGMENTS
            .iter()
            .map(|s| (f32::from(bounds(cx, s).origin.x), *s))
            .collect();
        by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
        let order: Vec<&str> = by_x.iter().map(|(_, s)| *s).collect();
        let want = match direction {
            Direction::Rtl => ["seg-2", "seg-1", "seg-0"],
            _ => ["seg-0", "seg-1", "seg-2"],
        };
        assert_eq!(order, want, "{direction:?}: the order");
        let scale = cx.update(|window, _| window.scale_factor());
        let corners = |cx: &mut VisualTestContext, selector| {
            outline(cx, selector).map(|q| {
                let c = q.corner_radii;
                [c.top_left, c.top_right, c.bottom_right, c.bottom_left]
                    .map(|r| (r.0 / scale * 100.).round() / 100.)
            })
        };
        let [left, middle, right] = want;
        assert_eq!(corners(cx, left), Some([6., 0., 0., 6.]), "{direction:?}");
        assert_eq!(corners(cx, middle), Some([0.; 4]), "{direction:?}");
        assert_eq!(corners(cx, right), Some([0., 6., 6., 0.]), "{direction:?}");
    }
}

/// K27, K19: a segment is its label with 6 on each side (5 inside the
/// 1-wide line), the neighbours' lines share a column, and the control is
/// the label's line and 12 high.
#[gpui::test]
fn width_is_the_sum_of_segments_less_the_shared_lines(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.segmented_control.segment_gap, Some(-1.), "K19");
    let (cx, _) = control_window(cx, ThemeContext::light(), 0, None);
    let control = bounds(cx, "native-segmented");
    let labels: Vec<Bounds<Pixels>> = LABEL_SELECTORS.iter().map(|s| bounds(cx, s)).collect();
    let segments: f32 = labels.iter().map(|l| f32::from(l.size.width) + 12.).sum();
    assert!(
        (f32::from(control.size.width) - (segments - 2.)).abs() < 0.01,
        "{control:?} for labels {labels:?}"
    );
    let line = labels.first().map(|l| f32::from(l.size.height));
    assert_eq!(line.map(|l| l + 12.), Some(f32::from(control.size.height)));
    for (s, l) in SEGMENTS.iter().zip(&labels) {
        let segment = bounds(cx, s);
        assert!(
            (f32::from(segment.size.width) - f32::from(l.size.width) - 12.).abs() < 0.01,
            "{s}: {segment:?}"
        );
    }
}

/// K28: under kde-breeze (`segment_at_least_square` `Some(true)`) a segment
/// whose label is narrower than its line is as wide as it is high; a wider
/// one keeps its label and 12. Where the field is not `Some(true)` no least
/// width is set.
#[gpui::test]
fn a_narrow_segment_is_as_wide_as_it_is_high_under_kde(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.segmented_control.segment_at_least_square, Some(true));
    let mut look = crate::SegmentedLook::of(&r);
    assert!(look.at_least_square);
    look.at_least_square = false;
    assert_eq!(look.least_width(18., 1., px(16.)), None);
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| {
            div()
                .flex()
                .p(px(20.))
                .child(SegmentedControl::new("seg").segments(
                    ["i", "Month"].into_iter().enumerate().map(|(ix, label)| {
                        Segment::new(label).debug_selector(move || format!("seg-{ix}"))
                    }),
                ))
                .into_any_element()
        }),
    );
    let (narrow, wide) = (bounds(cx, "seg-0"), bounds(cx, "seg-1"));
    let label = bounds(cx, "native-segment-label-0");
    assert!(
        f32::from(label.size.width) + 12. < f32::from(narrow.size.height),
        "the label {label:?} is narrower than the segment is high"
    );
    assert!(
        (f32::from(narrow.size.width) - f32::from(narrow.size.height)).abs() < 0.01,
        "square: {narrow:?}"
    );
    let label = bounds(cx, "native-segment-label-1");
    assert!(
        (f32::from(wide.size.width) - f32::from(label.size.width) - 12.).abs() < 0.01,
        "the label and 12: {wide:?}"
    );
}

/// Q4 (2026-12-15): every enabled segment is a Tab stop of its own, in
/// index order, a disabled one none; Space chooses the focused one; the
/// arrow keys choose nothing.
#[gpui::test]
fn every_enabled_segment_is_a_tab_stop_and_arrows_choose_nothing(cx: &mut TestAppContext) {
    let (cx, chosen) = control_window(cx, ThemeContext::light(), 0, Some(1));
    focus_next(cx);
    activate_key(cx, "right");
    activate_key(cx, "left");
    redraw(cx);
    assert!(chosen.log.borrow().is_empty(), "the arrows choose nothing");
    focus_next(cx);
    activate_key(cx, "space");
    redraw(cx);
    assert_eq!(
        *chosen.log.borrow(),
        [2],
        "Space on the third: the second is no stop"
    );
    cx.update(|window, cx| window.focus_prev(cx));
    activate_key(cx, "space");
    redraw(cx);
    assert_eq!(*chosen.log.borrow(), [2, 0], "Space on the first");
    assert_eq!(chosen.selected.get(), 0);
    activate_key(cx, "space");
    redraw(cx);
    assert_eq!(
        *chosen.log.borrow(),
        [2, 0],
        "the chosen one again: nothing"
    );
}

/// Tab goes through the page in its order: the control in front, each
/// segment in index order, the chosen one too, which is painted last, and the
/// control behind; Shift+Tab back. In a tab group the segments come after the
/// control behind, and as the stops are painted the chosen one comes last.
#[gpui::test]
fn the_segments_stand_in_the_pages_tab_order(cx: &mut TestAppContext) {
    let handle = || cx.update(|cx| cx.focus_handle().tab_index(0).tab_stop(true));
    let (before, after) = (handle(), handle());
    let (first, last) = (before.clone(), after.clone());
    let log: Rc<RefCell<Vec<usize>>> = Rc::default();
    let chosen = log.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let chosen = chosen.clone();
            div()
                .child(div().id("before").track_focus(&first).size(px(10.)))
                .child(
                    SegmentedControl::new("seg")
                        .segments(LABELS.map(Segment::new))
                        .selected(1)
                        .on_change(move |ix, _, _| chosen.borrow_mut().push(*ix)),
                )
                .child(div().id("after").track_focus(&last).size(px(10.)))
                .into_any_element()
        }),
    );
    redraw(cx);
    // What Space chooses at each place: nothing outside of the control, nor
    // on the chosen segment.
    let here = |cx: &mut VisualTestContext| {
        redraw(cx);
        activate_key(cx, "space");
        let name = cx.update(|window, _| {
            if before.is_focused(window) {
                "before"
            } else if after.is_focused(window) {
                "after"
            } else {
                "a segment"
            }
        });
        (name, std::mem::take(&mut *log.borrow_mut()))
    };
    let order = [
        ("before", vec![]),
        ("a segment", vec![0]),
        ("a segment", vec![]),
        ("a segment", vec![2]),
        ("after", vec![]),
    ];
    for place in &order {
        focus_next(cx);
        assert_eq!(&here(cx), place, "Tab");
    }
    for place in order.iter().rev().skip(1) {
        cx.update(|window, cx| window.focus_prev(cx));
        assert_eq!(&here(cx), place, "Shift+Tab");
    }
}

/// Measured 2026-12-15 (`kde-measure/keys-and-marks`): a segment is a QQC2 `AbstractButton`,
/// pressed by Space on its release; Enter (gpui's name for Return too)
/// chooses nothing and goes on to a listener round the control.
#[gpui::test]
fn enter_chooses_no_segment_and_goes_on(cx: &mut TestAppContext) {
    let chosen = Rc::new(RefCell::new(Vec::new()));
    let enters = Rc::new(Cell::new(0usize));
    let (c, e) = (chosen.clone(), enters.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let (c, e, u) = (c.clone(), e.clone(), e.clone());
            div()
                .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                    if event.keystroke.key == "enter" {
                        e.set(e.get() + 1);
                    }
                })
                .on_key_up(move |event: &gpui::KeyUpEvent, _, _| {
                    if event.keystroke.key == "enter" {
                        u.set(u.get() + 10);
                    }
                })
                .child(
                    SegmentedControl::new("seg")
                        .segments(LABELS)
                        .on_change(move |ix, _, _| c.borrow_mut().push(*ix)),
                )
                .into_any_element()
        }),
    );
    focus_next(cx);
    focus_next(cx);
    activate_key(cx, "enter");
    redraw(cx);
    assert!(chosen.borrow().is_empty(), "Enter chooses nothing");
    assert_eq!(
        enters.get(),
        11,
        "Enter's press (1) and release (10) go on to the listener round it"
    );
    activate_key(cx, "space");
    redraw(cx);
    assert_eq!(*chosen.borrow(), [1], "Space chooses the second");
}

/// K18, K33, K24: kde-breeze draws no track round the segments and no ring
/// round a segment focused by a key, whose line turns DecorationFocus.
#[gpui::test]
fn kde_draws_no_track_and_no_ring(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, _) = control_window(cx, ThemeContext::light(), 1, None);
    cx.simulate_mouse_move(point(px(900.), px(700.)), None, Modifiers::default());
    activate_key(cx, "right");
    focus_next(cx);
    settle(cx);
    let control = bounds(cx, "native-segmented");
    let around = cx.update(|window, _| {
        let b = control.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .any(|q| q.bounds.size.width.0 >= b.size.width.0 - 0.01 && q.bounds.intersects(&b))
    });
    assert!(!around, "no quad as wide as the control: no track");
    let focused = r
        .segmented_control
        .segment(StyleQuery::new(WidgetState::FOCUS_VISIBLE).position(GroupPosition::First));
    let want = crate::stroke_color_of(&focused);
    assert!(want.is_some(), "K24 states the focused line");
    let first = bounds(cx, "seg-0");
    assert_eq!(
        outline(cx, "seg-0").map(|q| q.border_color),
        want,
        "the focused segment's line"
    );
    let outside = cx.update(|window, _| {
        let b = first.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            q.bounds.intersects(&b)
                && (q.bounds.origin.x.0 < b.origin.x.0 - 0.01
                    || q.bounds.origin.y.0 < b.origin.y.0 - 0.01)
                && q.bounds.size.width.0 < b.size.width.0 * 3.
        })
    });
    assert!(!outside, "no ring round the focused segment");
}

/// Q1 (2026-12-15): in the column two neighbours share a click chooses one
/// segment, the later.
#[gpui::test]
fn a_click_on_the_shared_column_chooses_one_segment(cx: &mut TestAppContext) {
    let (cx, chosen) = control_window(cx, ThemeContext::light(), 2, None);
    let (first, second) = (bounds(cx, "seg-0"), bounds(cx, "seg-1"));
    assert_eq!(
        first.origin.x + first.size.width - second.origin.x,
        px(1.),
        "one shared column"
    );
    let shared = point(second.origin.x + px(0.5), centre(second).y);
    cx.simulate_click(shared, Modifiers::default());
    redraw(cx);
    assert_eq!(*chosen.log.borrow(), [1]);
}

/// The fill of the largest quad painted inside the element `selector`, a
/// segment's frame; `None` where it is transparent or nothing is painted.
fn frame_fill(cx: &mut VisualTestContext, selector: &'static str) -> Option<Hsla> {
    let b = bounds(cx, selector);
    quads_in(cx, b)
        .into_iter()
        .map(|(_, q)| q)
        .max_by(|a, b| {
            let area = |q: &gpui::Quad| q.bounds.size.width.0 * q.bounds.size.height.0;
            area(a).total_cmp(&area(b))
        })
        .and_then(|q| q.background.as_solid())
        .filter(|c| c.a > 0.0)
}

/// A key pressed (`down`) or released on the focused element, and the
/// frame drawn after it.
fn key(cx: &mut VisualTestContext, name: &str, down: bool) {
    let keystroke = cx
        .update(|_, cx| gpui::Keystroke::parse_with_os(name, cx.platform_info().os))
        .expect("the key parses");
    if down {
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        });
    } else {
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
    }
    redraw(cx);
}

/// All-lanes items 1 and 8 (kirigami-addons' segments are QQC2
/// `AbstractButton`s, which press on Space's press and act at its release,
/// measured 2026-12-16): a focused segment held down by Space draws
/// `segmented_control.segment(PRESSED)`'s fill and is chosen at the release
/// alone; Escape while Space is held, or the focus leaving, lifts it to its
/// rest fill without choosing it.
#[gpui::test]
fn space_held_presses_the_segment_and_chooses_at_the_release(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let at = |s: WidgetState| {
        r.segmented_control
            .segment(StyleQuery::new(s).position(GroupPosition::First))
    };
    let visible =
        |part: native_theme::PartStyle| crate::fill_color(&part).filter(|c: &Hsla| c.a > 0.0);
    let (rest, pressed) = (
        visible(at(WidgetState::NONE)),
        visible(at(WidgetState::PRESSED)),
    );
    assert!(
        pressed.is_some() && rest != pressed,
        "kde-breeze no longer tells the pressed segment apart: {rest:?} {pressed:?}"
    );
    let same_fill = |a: Option<Hsla>, b: Option<Hsla>| match (a, b) {
        (Some(a), Some(b)) => {
            let bits = |c: Hsla| {
                let c = c.to_rgb();
                [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8)
            };
            bits(a) == bits(b)
        }
        (a, b) => a.is_none() && b.is_none(),
    };
    for ending in ["release", "escape", "focus"] {
        let (cx, chosen) = control_window(cx, ThemeContext::light(), 2, None);
        cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
        focus_next(cx);
        settle(cx);
        key(cx, "space", true);
        settle(cx);
        let held = frame_fill(cx, "seg-0");
        assert!(
            same_fill(held, pressed),
            "Space held draws the pressed fill: {held:?}"
        );
        assert!(chosen.log.borrow().is_empty(), "Space held chooses nothing");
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
        settle(cx);
        let want: &[usize] = if ending == "release" { &[0] } else { &[] };
        assert_eq!(
            *chosen.log.borrow(),
            want,
            "after {ending}, chosen by the release alone"
        );
        if ending != "release" {
            let lifted = frame_fill(cx, "seg-0");
            assert!(
                same_fill(lifted, rest),
                "after {ending}, lifted to the rest fill: {lifted:?}"
            );
        }
    }
}

/// The gpui audit's rows 1 to 3, gated: where the theme leaves
/// `button.interaction` unstated (kde-breeze's look kept), a segment takes
/// gpui-base's keys: Enter chooses it, and Space, held, draws no press and
/// chooses it at its release. Without the gate Enter chooses nothing. The
/// group's stop is the chosen segment, the third, whence Right wraps to the
/// first.
#[gpui::test]
fn without_qabstractbutton_enter_and_space_choose_as_gpui_bases(cx: &mut TestAppContext) {
    for ending in ["enter", "space"] {
        let (cx, log) = silent_window(cx, 2, None);
        focus_next(cx);
        settle(cx);
        key(cx, "right", true);
        key(cx, "right", false);
        settle(cx);
        if ending == "enter" {
            key(cx, "enter", true);
            key(cx, "enter", false);
        } else {
            let [rest, held] = super::button::space_held_look(cx);
            assert_eq!(held, rest, "Space held draws a press");
        }
        settle(cx);
        assert_eq!(*log.borrow(), [0], "{ending}");
    }
}

/// A kde-breeze segmented control of three segments whose theme leaves
/// `button.interaction` unstated, before a Tab stop of the window's own, the
/// segment at `selected` chosen, the one at `disabled` disabled; and every
/// index chosen.
fn silent_window(
    cx: &mut TestAppContext,
    selected: usize,
    disabled: Option<usize>,
) -> (&mut VisualTestContext, Rc<RefCell<Vec<usize>>>) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.button.interaction = None;
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let l = l.clone();
            div()
                .flex()
                .p(px(20.))
                .child(
                    SegmentedControl::new("seg")
                        .segments(LABELS.iter().enumerate().map(|(ix, label)| {
                            Segment::new(*label)
                                .disabled(Some(ix) == disabled)
                                .debug_selector(move || format!("seg-{ix}"))
                        }))
                        .selected(selected)
                        .on_change(move |ix, _, _| l.borrow_mut().push(*ix)),
                )
                .child(div().id("after").tab_index(0).size(px(10.)))
                .into_any_element()
        }),
    );
    (cx, log)
}

/// Where the theme leaves `button.interaction` unstated the control keeps
/// gpui-base's `ToggleGroup`: one Tab stop, the chosen segment, which the
/// next Tab leaves; Left, Right, Home and End move the focus past a disabled
/// segment and choose nothing. With a stop per segment the first Tab lands
/// on the first segment, and Enter after the arrows chooses it.
#[gpui::test]
fn without_qabstractbutton_the_control_is_one_tab_stop_with_arrows(cx: &mut TestAppContext) {
    let (cx, log) = silent_window(cx, 2, Some(1));
    let press = |cx: &mut VisualTestContext, name: &str| {
        activate_key(cx, name);
        redraw(cx);
    };
    focus_next(cx);
    redraw(cx);
    press(cx, "enter");
    assert!(
        log.borrow().is_empty(),
        "the stop is the chosen segment, which Enter does not choose again"
    );
    let taken = |cx: &mut VisualTestContext| {
        press(cx, "enter");
        std::mem::take(&mut *log.borrow_mut())
    };
    press(cx, "left");
    assert!(log.borrow().is_empty(), "Left chooses nothing");
    assert_eq!(taken(cx), [0], "Left passes the disabled second");
    press(cx, "right");
    assert!(taken(cx).is_empty(), "Right is back on the chosen third");
    press(cx, "home");
    assert_eq!(taken(cx), [0], "Home");
    press(cx, "end");
    assert!(taken(cx).is_empty(), "End");
    press(cx, "home");
    focus_next(cx);
    redraw(cx);
    assert!(taken(cx).is_empty(), "the next Tab leaves the control");
    cx.update(|window, cx| window.focus_prev(cx));
    redraw(cx);
    press(cx, "left");
    assert_eq!(
        taken(cx),
        [0],
        "Shift+Tab comes back on the chosen segment, whence Left goes to the first"
    );
}

/// A track gpui cannot draw (concentric corners, which no frame of its own
/// holds) turns the control into gpui-component's own, track included, as a
/// segment gpui cannot draw does, and is not left out.
#[gpui::test]
fn a_track_gpui_cannot_draw_falls_back_to_components_control(cx: &mut TestAppContext) {
    use native_theme::{CornerRadius, Corners, PartPatch, SegmentedControlRule, ThemePatch};
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().segmented_control(SegmentedControlRule::new().track(
            PartPatch::new().corners(Corners {
                radius: CornerRadius::Concentric {
                    inset: 2.,
                    min_radius: 1.,
                },
                ..Corners::NONE
            }),
        )),
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .flex()
                .p(px(20.))
                .child(
                    div().debug_selector(|| "holder".into()).child(
                        SegmentedControl::new("seg")
                            .segments(LABELS.iter().map(|label| Segment::new(*label)))
                            .selected(1),
                    ),
                )
                .into_any_element()
        }),
    );
    settle(cx);
    let holder = bounds(cx, "holder");
    let track = cx.update(|window, _| {
        let b = holder.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            q.bounds.size.width.0 >= b.size.width.0 * 0.9
                && q.bounds.intersects(&b)
                && q.background.as_solid().is_some_and(|fill| fill.a > 0.)
        })
    });
    assert!(track, "a filled quad as wide as the control: its track");
}
