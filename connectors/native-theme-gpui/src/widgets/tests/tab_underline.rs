//! The line kde-breeze's focused tab draws under its label (kde-more.md
//! K164, `FocusKind::Underline`), and the selected tab's foot below scale 1
//! (probe G1, K440).

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Modifiers, ScaledPixels};
use native_theme::{FocusKind, Stroke};

use super::scene_read::scene_quads;
use super::*;
use crate::widgets::tab_bar::{TAB_FOCUS_UNDERLINE_SELECTOR, TAB_STRIP_SELECTOR};

/// A kde-breeze tab bar of [`TAB_NAMES`], the first tab selected at first,
/// then the one last activated, in the scheme `ctx`.
fn underline_tab_window(cx: &mut TestAppContext, ctx: ThemeContext) -> &mut VisualTestContext {
    let selected: Rc<RefCell<usize>> = Rc::default();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ctx,
        |_| {},
        Box::new(move |_, _| {
            let selected = selected.clone();
            let at = *selected.borrow();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(at)
                .on_click(move |ix, _, _| *selected.borrow_mut() = *ix)
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    // The scroll buttons come in the frame after the one that finds the
    // tabs overflowing (`tab_bar::scroll::overflow_probe`).
    repaint(cx);
    cx
}

/// The line's fade, 100 ms (K203), has ended.
fn settle(cx: &mut VisualTestContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
}

/// Under kde-breeze, light and dark, no tab draws the line at rest; after an
/// arrow key the focused tab, selected, draws the line the core states at
/// `tab.tab(SELECTED|FOCUS_VISIBLE)` under its label (design run 9 ruling
/// 5): the label's box each edge moved out to a whole logical pixel, the
/// line `stroke.width` thick, its centre `offset` below the box, reaching
/// half the width past the box on either side, each edge times the scale
/// rounded to a whole device pixel, halves up, and clipped to the tab's box
/// so rounded. A click on another tab of the focused bar moves the line
/// under it, the bar keeping the focus; a click on a bar with no focus
/// gives it none, and draws no line (kde-more.md K1009: under `QTabBar` the
/// bar takes the focus by Tab and the application's call, never a click,
/// and draws its line for every focus).
#[gpui::test]
fn a_keyboard_focused_tab_draws_the_line_under_its_label(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let tab = r
            .tab
            .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
        let indicator = crate::widgets::part_focus(&r, &tab, crate::widgets::RingHomes::TAB)
            .map(|(f, _)| (f.kind, f.stroke.clone(), f.offset));
        assert!(
            matches!(
                indicator,
                Some((FocusKind::Underline, Stroke::Uniform { .. }, _))
            ),
            "kde-breeze states the tab's underline (K164): {indicator:?}"
        );
        let Some((_, Stroke::Uniform { width, color, .. }, offset)) = indicator else {
            continue;
        };
        let color = crate::hsla(color);
        let cx = underline_tab_window(cx, ctx.clone());
        assert!(
            cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_none(),
            "no line at rest"
        );

        focus_next(cx);
        cx.simulate_keystrokes("right");
        redraw(cx);
        settle(cx);
        let label = bounds(cx, TAB_FOCUS_UNDERLINE_SELECTOR);
        assert!(
            bounds(cx, "tab1").contains(&label.center()),
            "the line is under the focused tab's label"
        );
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), scene_quads(window)));
        let device = |logical: f32| (logical * scale + 0.5).floor();
        let tab1 = bounds(cx, "tab1");
        let centre = f32::from(label.bottom()).ceil() + offset;
        let want = Bounds::from_corners(
            point(
                ScaledPixels(
                    device(f32::from(label.left()).floor() - width / 2.)
                        .max(device(f32::from(tab1.left()))),
                ),
                ScaledPixels(device(centre - width / 2.).max(device(f32::from(tab1.top())))),
            ),
            point(
                ScaledPixels(
                    device(f32::from(label.right()).ceil() + width / 2.)
                        .min(device(f32::from(tab1.right()))),
                ),
                ScaledPixels(device(centre + width / 2.).min(device(f32::from(tab1.bottom())))),
            ),
        );
        assert!(
            want.size.width.0 > 0. && want.size.height.0 > 0.,
            "the clip leaves the line: {want:?}"
        );
        // The selected tab's indicator is drawn in the same colour, along
        // its top edge, above the label: what is drawn from the label's top
        // down is the focus line alone.
        let tab1 = tab1.scale(scale);
        let label_top = ScaledPixels(f32::from(label.top()) * scale);
        let lines: Vec<_> = quads
            .iter()
            .filter(|q| {
                q.background.as_solid() == Some(color)
                    && q.bounds.intersects(&tab1)
                    && shown(q).bottom() > label_top
            })
            .map(|q| q.bounds)
            .collect();
        assert_eq!(
            lines,
            [want],
            "{:?}: one line, placed as the model says",
            ctx.scheme
        );

        // Tab 2 runs past the strip's right edge: the click lands on its
        // visible part.
        let (tab2, bar) = (bounds(cx, "tab2"), bounds(cx, TAB_STRIP_SELECTOR));
        let visible = point((tab2.left() + bar.right()) / 2., tab2.center().y);
        cx.simulate_click(visible, Modifiers::default());
        redraw(cx);
        settle(cx);
        let line = cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR);
        assert!(
            line.is_some_and(|line| bounds(cx, "tab2").contains(&line.center())),
            "{:?}: the bar keeps the focus, the line under the tab clicked current",
            ctx.scheme
        );

        // A click on a bar that has no focus gives it none (K1009).
        let cx = underline_tab_window(cx, ctx.clone());
        let tab1 = bounds(cx, "tab1");
        cx.simulate_click(tab1.center(), Modifiers::default());
        redraw(cx);
        settle(cx);
        assert!(
            cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_none(),
            "{:?}: no line after a click, which gives no focus",
            ctx.scheme
        );
    }
}

/// KQ-29.18 (probe Q29, refuting K441's one reading without it): at 0.2
/// KDE draws the focus line at every font from 7 to 14 pt, on the window's
/// device row floor(s y) + 4 at 7 to 7.75 pt, + 5 at 8 to 12.25 pt and + 6
/// at 12.5 to 14 pt, y the bar's top 50. Under the keyboard-focused
/// selected tab the connector draws it as one row at the share s of the
/// line's colour on KDE's row at every one of these fonts, placed from the
/// tab's top and its label's place as the theme states them, not from the
/// tab gpui lays 30 high on whole device pixels, which put it on row 15 at
/// 7 and 7.75 pt and cut it away at 10 to 14 pt.
#[gpui::test]
fn at_a_fifth_the_focus_line_is_one_row_at_the_share_of_the_scale(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    const SCALE: f32 = 0.2;
    let mut off = Vec::new();
    for (points, below) in [
        (7.0_f32, 4.0_f32),
        (7.75, 4.0),
        (8.0, 5.0),
        (10.0, 5.0),
        (12.25, 5.0),
        (12.5, 6.0),
        (13.5, 6.0),
        (13.75, 6.0),
        (14.0, 6.0),
    ] {
        let r = breeze_spaced(points, 0);
        let tab = r
            .tab
            .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
        let Some((_, Stroke::Uniform { color, .. }, _)) =
            crate::widgets::part_focus(&r, &tab, crate::widgets::RingHomes::TAB)
                .map(|(f, _)| (f.kind, f.stroke.clone(), f.offset))
        else {
            panic!("kde-breeze states the tab's underline");
        };
        let colour = crate::hsla(color);
        let shared = colour.opacity(SCALE);
        let mut app = base.clone();
        let selected: Rc<RefCell<usize>> = Rc::default();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                let selected = selected.clone();
                let at = *selected.borrow();
                div()
                    .pl(px(10.))
                    .pt(px(50.))
                    .child(
                        TabBar::new("t")
                            .children(
                                TAB_NAMES[..2]
                                    .iter()
                                    .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                            )
                            .selected_index(at)
                            .on_click(move |ix, _, _| *selected.borrow_mut() = *ix),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        focus_next(cx);
        cx.simulate_keystrokes("right");
        redraw(cx);
        cx.simulate_scale_factor_change(SCALE);
        redraw(cx);
        settle(cx);
        let line = cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR);
        let tab1 = bounds(cx, "tab1").scale(SCALE);
        let rows: Vec<f32> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| {
                    q.background.as_solid().is_some_and(|c| {
                        [c.h, c.s, c.l, c.a]
                            .iter()
                            .zip([shared.h, shared.s, shared.l, shared.a])
                            .all(|(a, b)| (a - b).abs() < 1e-4)
                    })
                })
                .map(|q| q.bounds.top().0)
                .collect()
        });
        let want = (SCALE * 50.0).floor() + below;
        if line.is_none() || rows != [want] {
            off.push(format!(
                "{points} pt: rows {rows:?}, KDE's {want}, the tab's {:?} to {:?}, line {line:?}",
                tab1.top(),
                tab1.bottom()
            ));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// The focus line's colour at the share 0.2 of kde-breeze's tab underline at
/// `points` pt.
fn fifth_share(points: f32) -> (native_theme::ResolvedTheme, gpui::Hsla) {
    let r = super::rounding::baselines::breeze_spaced(points, 0);
    let tab = r
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
    let Some(Stroke::Uniform { color, .. }) =
        crate::widgets::part_focus(&r, &tab, crate::widgets::RingHomes::TAB)
            .map(|(f, _)| f.stroke.clone())
    else {
        panic!("kde-breeze states the tab's underline");
    };
    (r, crate::hsla(color).opacity(0.2))
}

/// The part of `quad`'s box its content mask shows: the selected tab's
/// indicator is the tab's shape, shown on the line's rows alone.
fn shown(quad: &gpui::Quad) -> Bounds<ScaledPixels> {
    quad.bounds.intersect(&quad.content_mask.bounds)
}

/// The painted quads of `colour`, read from `window`'s last frame.
fn quads_of(window: &Window, colour: gpui::Hsla) -> Vec<gpui::Quad> {
    scene_quads(window)
        .into_iter()
        .filter(|q| {
            q.background.as_solid().is_some_and(|c| {
                [c.h, c.s, c.l, c.a]
                    .iter()
                    .zip([colour.h, colour.s, colour.l, colour.a])
                    .all(|(a, b)| (a - b).abs() < 1e-4)
            })
        })
        .collect()
}

/// The review of round 37j, M1: at 0.2 a focus line under the tab gpui lays
/// is drawn past the tab row's mask only where that mask ends at the laid
/// tab's foot: in a view 20 high cutting through the tab, and in one the
/// tab lies wholly below, kde-breeze's line at 12.5 pt (row 16) lies outside
/// the view and is not drawn.
#[gpui::test]
fn at_a_fifth_no_focus_line_is_drawn_outside_a_view_that_cuts_the_tab(base: &mut TestAppContext) {
    let (r, shared) = fifth_share(12.5);
    for (what, below) in [("through the tab", 0.0_f32), ("above the tab", 40.0)] {
        let mut app = base.clone();
        let selected: Rc<RefCell<usize>> = Rc::default();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                let selected = selected.clone();
                let at = *selected.borrow();
                let bar = TabBar::new("t")
                    .children(
                        TAB_NAMES[..2]
                            .iter()
                            .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                    )
                    .selected_index(at)
                    .on_click(move |ix, _, _| *selected.borrow_mut() = *ix);
                div()
                    .pl(px(10.))
                    .pt(px(50.))
                    .child(
                        div()
                            .h(px(20.))
                            .overflow_hidden()
                            .child(div().mt(px(below)).child(bar)),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        focus_next(cx);
        cx.simulate_keystrokes("right");
        redraw(cx);
        cx.simulate_scale_factor_change(0.2);
        redraw(cx);
        settle(cx);
        let drawn = cx.update(|window, _| quads_of(window, shared));
        assert!(drawn.is_empty(), "{what}: drawn {drawn:?}");
    }
}

/// The review of round 37j, S2: the tab's stated height places the line
/// only under Qt's raster rule, as its one row at the share of the scale
/// does; under kde-breeze at 12.5 pt with no `layout.raster_rule`, at 0.6,
/// 0.75 and 0.9, where gpui lays the tab 30 high on fewer device rows than
/// 30 times the scale, the line at every offset from 2 to 12 below the
/// label lies inside the tab gpui lays, not on the row below it that the
/// stated height reaches into.
#[gpui::test]
fn without_qts_raster_rule_the_line_keeps_to_the_laid_tab(base: &mut TestAppContext) {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    let (stated, shared) = fifth_share(12.5);
    let tab = stated
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
    let Some((focus, _)) =
        crate::widgets::part_focus(&stated, &tab, crate::widgets::RingHomes::TAB)
    else {
        panic!("kde-breeze states the tab's underline");
    };
    let mut out = Vec::new();
    let mut seen = 0;
    for offset in (4..=24).map(|half| half as f32 / 2.0) {
        let mut r = stated.clone();
        r.layout.raster_rule = None;
        let mut moved = focus.clone();
        moved.offset = offset;
        r.apply_patch(
            &ThemePatch::new()
                .tab(TabRule::new().tab(PartPatch::new().focus(Some(std::sync::Arc::new(moved))))),
        );
        for scale in [0.6_f32, 0.75, 0.9] {
            let mut app = base.clone();
            let (tab, drawn) = laid_tab_and_hue(&mut app, &r, shared, scale);
            seen += drawn.len();
            out.extend(
                drawn
                    .into_iter()
                    .filter(|q| q.bounds.bottom().0 > tab.bottom().0 + 1e-3)
                    .map(|q| (offset, scale, tab, q.bounds)),
            );
        }
    }
    assert!(seen > 0, "nothing of the line's colour is drawn");
    assert!(out.is_empty(), "drawn below the tab: {out:?}");
}

/// Under `r` at `scale`, the second tab of a bar focused and selected by the
/// keyboard: its box and every quad of `shared`'s hue, in device pixels.
fn laid_tab_and_hue(
    base: &mut TestAppContext,
    r: &native_theme::ResolvedTheme,
    shared: gpui::Hsla,
    scale: f32,
) -> (Bounds<ScaledPixels>, Vec<gpui::Quad>) {
    let selected: Rc<RefCell<usize>> = Rc::default();
    let cx = window_with_preset_resolved(
        base,
        r,
        Box::new(move |_, _| {
            let selected = selected.clone();
            let at = *selected.borrow();
            div()
                .pl(px(10.))
                .pt(px(50.))
                .child(
                    TabBar::new("t")
                        .children(
                            TAB_NAMES[..2]
                                .iter()
                                .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                        )
                        .selected_index(at)
                        .on_click(move |ix, _, _| *selected.borrow_mut() = *ix),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    settle(cx);
    let tab = bounds(cx, "tab1").scale(scale);
    let hue = |c: gpui::Hsla| [c.h, c.s, c.l];
    let drawn: Vec<_> = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.background.as_solid().is_some_and(|c| {
                    hue(c)
                        .iter()
                        .zip(hue(shared))
                        .all(|(a, b)| (a - b).abs() < 1e-4)
                })
            })
            .collect()
    });
    (tab, drawn)
}

/// The review of round 37j, S1: at 0.2 a focused tab bar in a dialog draws
/// kde-breeze's focus line at 12.5 pt (below the tab gpui lays) over the
/// dialog's panel, not under it.
#[gpui::test]
fn at_a_fifth_a_dialogs_tab_bar_draws_its_line_over_the_dialog(base: &mut TestAppContext) {
    let (r, shared) = fifth_share(12.5);
    let applied = base.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let handle = base.add_window(|window, cx| {
        let page = cx.new(|_| Blank);
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), base);
    cx.simulate_resize(gpui::size(px(900.), px(700.)));
    let selected: Rc<RefCell<usize>> = Rc::default();
    cx.update(|window, cx| {
        let shown = crate::widgets::open_dialog(window, cx, move |dialog, _, _| {
            let selected = selected.clone();
            let at = *selected.borrow();
            dialog.child(
                TabBar::new("t")
                    .children(
                        TAB_NAMES[..2]
                            .iter()
                            .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                    )
                    .selected_index(at)
                    .on_click(move |ix, _, _| *selected.borrow_mut() = *ix),
            )
        });
        assert_eq!(shown, crate::widgets::Shown::Ours);
    });
    super::overlay::settle(&mut cx);
    // Tab goes round the dialog's parts to the bar, whose Right selects
    // the second tab and shows the line.
    for _ in 0..6 {
        cx.simulate_keystrokes("tab right");
        redraw(&mut cx);
        settle(&mut cx);
        if cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_some() {
            break;
        }
    }
    assert!(
        cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_some(),
        "the bar took the focus and shows its line"
    );
    cx.simulate_scale_factor_change(0.2);
    redraw(&mut cx);
    settle(&mut cx);
    let (line, top) = cx.update(|window, _| {
        let line = quads_of(window, shared);
        // GPUI Fast records its quads out of paint order; on official
        // GPUI, whose orders are all equal, the last one is on top.
        let top = line.first().and_then(|line| {
            let at = line.bounds.center();
            scene_quads(window)
                .into_iter()
                .filter(|q| shown(q).contains(&at) && !q.background.is_transparent())
                .max_by_key(|q| q.order)
                .map(|q| (q.bounds, q.background))
        });
        (line, top)
    });
    assert_eq!(line.len(), 1, "one line: {line:?}");
    assert_eq!(
        top,
        line.first().map(|line| (line.bounds, line.background)),
        "the line is under another quad"
    );
}

/// An empty page.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

/// Under `tab.interaction` `QTabBar` (kde-breeze's) Home and End do
/// nothing (K231, K936): the focused tab stays selected, its line under its
/// label; Right selects the next one. Under adwaita with its
/// `tab.interaction` taken away, so stating none, gpui-base's `Tabs`:
/// Right moves the focus and selects nothing.
#[gpui::test]
fn home_and_end_do_nothing_under_qtabbar(cx: &mut TestAppContext) {
    for (preset, keys) in [
        (
            Preset::KdeBreeze,
            [
                ("right", "tab1", vec![1]),
                ("end", "tab1", vec![1]),
                ("home", "tab1", vec![1]),
                ("right", "tab2", vec![1, 2]),
                ("end", "tab2", vec![1, 2]),
            ],
        ),
        (
            Preset::Adwaita,
            [
                ("right", "", vec![]),
                ("right", "", vec![]),
                ("left", "", vec![]),
                ("end", "", vec![]),
                ("home", "", vec![]),
            ],
        ),
    ] {
        let mut app = cx.clone();
        selecting_keys(&mut app, preset, &keys);
    }
}

/// Presses `keys` on a tab bar under `preset`, the first tab selected and
/// focused, and checks the tabs asked for after each and, where a name is
/// given, that its label has the line. Under adwaita its `tab.interaction`
/// is taken away.
fn selecting_keys(
    cx: &mut TestAppContext,
    preset: Preset,
    keys: &[(&str, &'static str, Vec<usize>)],
) {
    let asked: Rc<RefCell<Vec<usize>>> = Rc::default();
    let log = asked.clone();
    let cx = window_with_resolved(
        cx,
        preset,
        ThemeContext::light(),
        move |r| {
            if preset == Preset::Adwaita {
                r.tab.interaction = None;
            }
        },
        Box::new(move |_, _| {
            let log = log.clone();
            let at = log.borrow().last().copied();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(at.unwrap_or_default())
                .on_click(move |ix, _, _| log.borrow_mut().push(*ix))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    focus_next(cx);
    for (key, name, all) in keys {
        cx.simulate_keystrokes(key);
        redraw(cx);
        settle(cx);
        assert_eq!(
            *asked.borrow(),
            *all,
            "{preset:?} {key}: the tabs asked for"
        );
        if name.is_empty() {
            continue;
        }
        let label = cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR);
        assert!(
            label.is_some_and(|label| bounds(cx, name).contains(&label.center())),
            "{key}: the line under {name}'s label: {label:?}"
        );
    }
}

/// kde-breeze states no indicator for a tab that is not selected
/// (`drawTabBarTabLabelControl` draws the line under the selected tab alone,
/// K164, K203), and its `QTabBar` keys select the tab they go to, Home and
/// End doing nothing (K936); each frame with a focused tab draws the line
/// under it, the first after the key included; a ring is never drawn.
#[gpui::test]
fn no_frame_shows_a_focused_tab_without_its_line(cx: &mut TestAppContext) {
    let last = TAB_NAMES.len() - 1;
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let cx = underline_tab_window(cx, ctx);
        cx.simulate_keystrokes("tab");
        focus_next(cx);
        let mut keys = vec![("right", 1), ("end", 1)];
        keys.extend((2..=last).map(|ix| ("right", ix)));
        keys.extend([("right", last), ("home", last), ("left", last - 1)]);
        for (key, ix) in keys {
            cx.simulate_keystrokes(key);
            for frame in ["the first frame", "the fade's end"] {
                redraw(cx);
                let line = bounds(cx, TAB_FOCUS_UNDERLINE_SELECTOR);
                let tab = bounds(cx, TAB_NAMES[ix]);
                assert!(
                    tab.contains(&line.center()),
                    "{key}, {frame}: the line is not under tab {ix}"
                );
                settle(cx);
            }
            assert!(
                cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
                    .is_none(),
                "{key}: no ring"
            );
        }
    }
}

/// Where the application itself selects another tab while one has the focus
/// by key, the focused tab is no longer the selected one, and kde-breeze
/// states no indicator for it (`drawTabBarTabLabelControl` draws the line
/// under the selected tab alone, K164, K203): neither the line nor a ring
/// is drawn.
#[gpui::test]
fn an_unselected_focused_tab_draws_no_line_and_no_ring(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let selected: Rc<RefCell<usize>> = Rc::default();
        let app = selected.clone();
        let cx = window_with_resolved(
            cx,
            Preset::KdeBreeze,
            ctx,
            |_| {},
            Box::new(move |_, _| {
                TabBar::new("t")
                    .w_full()
                    .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                    .selected_index(*app.borrow())
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        cx.simulate_keystrokes("tab");
        focus_next(cx);
        redraw(cx);
        settle(cx);
        assert!(
            cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_some(),
            "the line under the selected tab"
        );
        *selected.borrow_mut() = 1;
        cx.update(|window, _| window.refresh());
        redraw(cx);
        settle(cx);
        assert!(
            cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_none(),
            "no line under a tab that is not selected"
        );
        assert!(
            cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
                .is_none(),
            "no ring"
        );
    }
}

/// Under a theme that states a focus indicator for an unselected tab too,
/// and no `tab.interaction`, the keys are gpui-base's: they move the focus,
/// round the ends, and select nothing.
#[gpui::test]
fn the_keys_move_the_focus_alone_where_an_unselected_tab_shows_it(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let told = activated.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            r.tab.interaction = None;
            let ring = std::sync::Arc::new(r.focus_ring.clone());
            let tab = TabRule::new().tab(PartPatch::new().focus(Some(ring)));
            r.apply_patch(&ThemePatch::new().tab(tab));
        },
        Box::new(move |_, _| {
            let told = told.clone();
            TabBar::new("t")
                .children(TAB_NAMES.map(Tab::new))
                .on_click(move |ix, _, _| told.borrow_mut().push(*ix))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    focus_next(cx);
    let last = TAB_NAMES.len() - 1;
    for (key, ix) in [
        ("right", 1),
        ("left", 0),
        ("left", last),
        ("right", 0),
        ("end", last),
        ("home", 0),
    ] {
        cx.simulate_keystrokes(key);
        redraw(cx);
        assert!(activated.borrow().is_empty(), "{key} selects nothing");
        assert_eq!(focused_tab(cx, &activated), Some(ix), "{key}");
    }
}

/// kde-breeze's line on the boxes of K164's measured bar, at its scale 2:
/// "First", 26 wide by the 18 of the default font's text line (K173),
/// centred in the tab 255 by 30, its line on device rows 51 and 52, columns
/// 227 to 282.
#[gpui::test]
fn the_tabs_line_is_the_measured_one_at_scale_2(_: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let line = crate::widgets::underline::Underline::shown(
        &r,
        true,
        WidgetState::SELECTED,
        crate::widgets::RingHomes::TAB,
        |r, s| r.tab.tab(s),
    )
    .expect("kde-breeze states the tab's underline");
    let tab = Bounds::new(point(px(0.), px(0.)), gpui::size(px(255.), px(30.)));
    let label = Bounds::new(point(px(114.5), px(6.)), gpui::size(px(26.), px(18.)));
    let (rect, share) = line.rect(label, tab, 2.).expect("the clip leaves the line");
    let device = [rect.left(), rect.right(), rect.top(), rect.bottom()].map(|v| f32::from(v) * 2.);
    assert_eq!(device, [227., 283., 51., 53.], "columns, then rows");
    assert_eq!(share, 1.0, "the whole colour");
}

/// The pen rule below scale 1 is the one rule of every thin line: an
/// underline narrower than a device pixel above scale 1, 0.5 wide at 1.5,
/// is drawn at its whole colour on the device rows its edges round to, as a
/// separator or a grid line is (rulings 'below scale 1', rule A); below 1
/// at the pen's share.
#[test]
fn an_underline_narrower_than_a_device_pixel_above_scale_one_is_drawn_whole() {
    use native_theme::{Color, FocusIndicator};
    let thin = FocusIndicator::new(
        FocusKind::Underline,
        Stroke::uniform(0.5, Color::new(0.1, 0.2, 0.9, 1.0)),
        Stroke::None,
        2.25,
        None,
        None,
    );
    use crate::widgets::underline::Underline;
    let line =
        Underline::of(&thin, Some(native_theme::RasterRule::QtRaster)).expect("an underline");
    let tab = Bounds::new(point(px(0.), px(0.)), gpui::size(px(80.), px(30.)));
    let label = Bounds::new(point(px(20.), px(6.)), gpui::size(px(26.), px(18.)));
    let (rect, share) = line.rect(label, tab, 1.5).expect("the line");
    let rows = [rect.top(), rect.bottom()].map(|v| f32::from(v) * 1.5);
    assert_eq!((rows, share), ([39., 40.], 1.0), "26 to 26.5 at 1.5");
    let (_, share) = line.rect(label, tab, 0.75).expect("the line below 1");
    assert_eq!(share, 0.375, "below 1 the pen's share");
    // A theme that states no raster rule gets no thin pen: the line is laid
    // on the device rows its edges round to, whole, none where they meet.
    let plain = Underline::of(&thin, None).expect("an underline");
    for scale in [0.75_f32, 0.5] {
        if let Some((_, share)) = plain.rect(label, tab, scale) {
            assert_eq!(share, 1.0, "at {scale}: no pen's share without Qt's rule");
        }
    }
}

/// Below scale 1 kde-breeze's tab line is one device row at the scale's
/// share of its colour, on floor(s × c), c its row at scale 1 (kde-more.md
/// K252's rows 24, 25, 26, 28, 31 and 32 give 18, 18, 19, 21, 23, 24 at 0.75
/// and 12, 12, 13, 14, 15, 16 at 0.5; K164's 26 gives 18 at 0.7 and 15 at
/// 0.6), from column floor(s × L) to floor(s × R) (K341's box 26 to 54: 19
/// to 40, 13 to 27, 18 to 37, 15 to 32), cut to the widget's device box
/// (K341 right to left at the bar's end: a box 500 to 560 at 0.9 gives 450
/// to 503); rulings 'below scale 1', parts 1 and 2. Today's rule drew the
/// whole colour, and at 0.5 no row.
#[gpui::test]
fn below_scale_one_the_tabs_line_is_one_device_row_at_the_scale(_: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let line = crate::widgets::underline::Underline::shown(
        &r,
        true,
        WidgetState::SELECTED,
        crate::widgets::RingHomes::TAB,
        |r, s| r.tab.tab(s),
    )
    .expect("kde-breeze states the tab's underline");
    let tab = Bounds::new(point(px(0.), px(0.)), gpui::size(px(560.), px(60.)));
    let label_at = |top: f32| Bounds::new(point(px(26.), px(top)), gpui::size(px(28.), px(18.)));
    let (at_one, _) = line.rect(label_at(6.), tab, 1.).expect("the line at 1");
    let below_label = f32::from(at_one.top()) - 6.0;
    let device = |rect: Bounds<Pixels>, scale: f32| {
        [rect.left(), rect.right(), rect.top(), rect.bottom()]
            .map(|v| (f32::from(v) * scale).round())
    };
    let ends = [
        (0.75, 19., 41.),
        (0.5, 13., 28.),
        (0.7, 18., 38.),
        (0.6, 15., 33.),
    ];
    for (row, rows) in [
        (24., [18., 12.]),
        (25., [18., 12.]),
        (26., [19., 13.]),
        (28., [21., 14.]),
        (31., [23., 15.]),
        (32., [24., 16.]),
    ] {
        let label = label_at(row - below_label);
        let (one, _) = line.rect(label, tab, 1.).expect("the line at 1");
        assert_eq!(f32::from(one.top()), row, "the row at 1");
        let mut expected = vec![(0.75, rows[0]), (0.5, rows[1])];
        if row == 26. {
            expected.extend([(0.7, 18.), (0.6, 15.)]);
        }
        for (scale, at) in expected {
            let (rect, share) = line.rect(label, tab, scale).expect("a row inside the tab");
            let (_, first, after) = ends
                .into_iter()
                .find(|(s, _, _)| *s == scale)
                .expect("the ends at the scale");
            assert_eq!(
                device(rect, scale),
                [first, after, at, at + 1.],
                "row {row} at {scale}: columns, then rows"
            );
            assert_eq!(share, scale, "row {row} at {scale}: the share");
        }
    }
    let end = Bounds::new(point(px(500.), px(6.)), gpui::size(px(60.), px(18.)));
    let (rect, _) = line.rect(end, tab, 0.9).expect("the line at the bar's end");
    let [left, right, ..] = device(rect, 0.9);
    assert_eq!((left, right - 1.), (450., 503.), "K341 at the bar's end");
}

/// Below scale 1 the tab's line keeps its row under a tab gpui lays lower:
/// gpui gives the tab's top as its device row over the scale in `f32`, so at
/// 0.75 a tab on device row 2 has its top at 2.6666667 and K252's row 24 lies
/// on device row 2 + 18 = 20, where floor(0.75 × 26.666666) put it on 19
/// (review 15, M1: 133 of 400 tops at 0.75). Every device row k from 0 to
/// 199, rows 24 (K252) at 0.75 and 0.6, 25 at 0.6, 20 at 0.9 and 30 at 0.7
/// below the tab's top; the label's bottom a whole number of logical pixels
/// below the top, which `f32` gives a few bits over at some tops.
#[gpui::test]
fn below_scale_one_the_tabs_line_keeps_its_row_under_a_lower_tab(_: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let line = crate::widgets::underline::Underline::shown(
        &r,
        true,
        WidgetState::SELECTED,
        crate::widgets::RingHomes::TAB,
        |r, s| r.tab.tab(s),
    )
    .expect("kde-breeze states the tab's underline");
    let tab = |top: f32| Bounds::new(point(px(0.), px(top)), gpui::size(px(560.), px(60.)));
    let label_at = |top: f32| Bounds::new(point(px(26.), px(top)), gpui::size(px(28.), px(18.)));
    let (at_one, _) = line.rect(label_at(6.), tab(0.), 1.).expect("the line at 1");
    let below_label = f32::from(at_one.top()) - 6.0;
    let mut wrong = Vec::new();
    for (scale, row) in [
        (0.75_f32, 24.0_f32),
        (0.9, 20.),
        (0.7, 30.),
        (0.6, 25.),
        (0.6, 24.),
    ] {
        let below = (crate::widgets::frame::device_scale(scale) * f64::from(row)).floor() as f32;
        for k in 0..200_u16 {
            let top = f32::from(k) / scale;
            let label = label_at(top + (row - below_label));
            let Some((rect, _)) = line.rect(label, tab(top), scale) else {
                wrong.push((scale, k, None));
                continue;
            };
            let got = (f32::from(rect.top()) * scale).round();
            if got != f32::from(k) + below {
                wrong.push((scale, k, Some(got)));
            }
        }
    }
    assert!(wrong.is_empty(), "rows off: {wrong:?}");
}

/// kde-more.md K252 at every measured size and at scales 1, 1.25, 1.5 and
/// 2: the tab is H = max(30, F + 8) high, F the font height, a device pixel
/// off at 1.25 and 1.5 where gpui snaps it; the line's row Y is the tab's
/// top plus the measured row (7 pt 24, 8 pt 25, 9 pt 26, 10 pt 26, 11 pt
/// 28, 12 pt 28, 13.5 pt 31, 14 pt 32, which is ceil((H + L) / 2) + 2, L
/// the text line), its columns x0 = floor(tx + (tw - W) / 2) to x1 =
/// ceil(tx + (tw + W) / 2), tx the tab's x + 8, tw its width - 16, W the
/// label's width; drawn on the device pixels whose centre lies inside
/// [x0 - 0.5, x1 + 0.5] x [Y - 0.5, Y + 0.5] times the scale (K164's scale
/// 2 rows 51 and 52, columns 227 to 282).
#[gpui::test]
fn the_tabs_line_follows_k252_at_every_size(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    let mut off = Vec::new();
    for (points, row) in [
        (7.0_f32, 24.0_f32),
        (8.0, 25.0),
        (9.0, 26.0),
        (10.0, 26.0),
        (11.0, 28.0),
        (12.0, 28.0),
        (13.5, 31.0),
        (14.0, 32.0),
    ] {
        let r = breeze_spaced(points, 0);
        let font = r.input.text(WidgetState::NONE).line_height;
        let high = font.max(22.0) + 8.0;
        let Some((_, Stroke::Uniform { color, .. })) = crate::widgets::part_focus(
            &r,
            &r.tab
                .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE),
            crate::widgets::RingHomes::TAB,
        )
        .map(|(f, _)| (f.kind, f.stroke.clone())) else {
            panic!("kde-breeze states the tab's underline (K164)");
        };
        let color = crate::hsla(color);
        let selected: Rc<RefCell<usize>> = Rc::default();
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                let selected = selected.clone();
                let at = *selected.borrow();
                TabBar::new("t")
                    .w_full()
                    .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                    .selected_index(at)
                    .on_click(move |ix, _, _| *selected.borrow_mut() = *ix)
                    .into_any_element()
            }),
        );
        redraw(cx);
        focus_next(cx);
        cx.simulate_keystrokes("right");
        redraw(cx);
        settle(cx);
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            settle(cx);
            let (tab, label) = (bounds(cx, "tab1"), bounds(cx, TAB_FOCUS_UNDERLINE_SELECTOR));
            let (x, y, w, h) = (
                f32::from(tab.left()),
                f32::from(tab.top()),
                f32::from(tab.size.width),
                f32::from(tab.size.height),
            );
            if (h - high).abs() * scale > 0.51 {
                off.push(format!(
                    "{points} pt at {scale}: the tab {h} high, not {high}"
                ));
            }
            let width = f32::from(label.size.width);
            let (tx, tw) = (x + 8.0, w - 16.0);
            let (x0, x1) = (
                (tx + (tw - width) / 2.0).floor(),
                (tx + (tw + width) / 2.0).ceil(),
            );
            let line = y + row;
            let device = |logical: f32| ScaledPixels((logical * scale + 0.5).floor());
            let want = Bounds::from_corners(
                point(device(x0 - 0.5), device(line - 0.5)),
                point(device(x1 + 0.5), device(line + 0.5)),
            );
            let label_top = ScaledPixels(f32::from(label.top()) * scale);
            let drawn: Vec<_> = cx.update(|window, _| {
                let tab = tab.scale(window.scale_factor());
                scene_quads(window)
                    .into_iter()
                    .filter(|q| {
                        q.background.as_solid() == Some(color)
                            && q.bounds.intersects(&tab)
                            && shown(q).bottom() > label_top
                    })
                    .map(|q| q.bounds)
                    .collect()
            });
            if drawn != [want] {
                off.push(format!("{points} pt at {scale}: {drawn:?}, not {want:?}"));
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// kde-more.md K252 and the core's `TabWidget`: every kde-breeze tab keeps the
/// room of the selected tab's line, its padding (7 at the sides) counted from
/// that line's inner edge, so a label stands 8 from its tab's left and right
/// edges, the selected tab's and a resting one's alike, within half a device
/// pixel, and the two labels' boxes, under which the focus line is centred,
/// as far below their tabs' tops and as high, at 7 to 14 pt and scales 1,
/// 1.25 and 2; labels long enough that the tab is wider than its least 80.
#[gpui::test]
fn a_tabs_label_stands_8_from_its_sides_resting_and_selected(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    const NAMES: [&str; 2] = ["A selected tab's label", "A resting tab's label"];
    const LABELS: [&str; 2] = [
        "A selected tab's label-label",
        "A resting tab's label-label",
    ];
    let mut off = Vec::new();
    for points in [7.0_f32, 8.0, 9.0, 10.0, 11.0, 12.0, 13.5, 14.0] {
        let r = breeze_spaced(points, 0);
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                TabBar::new("t")
                    .children(NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                    .selected_index(0)
                    .into_any_element()
            }),
        );
        redraw(cx);
        for scale in [1.0_f32, 1.25, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let mut below = Vec::new();
            for (name, label) in NAMES.into_iter().zip(LABELS) {
                let tab = bounds(cx, name);
                let label = bounds(cx, label);
                let sides = [
                    f32::from(label.left() - tab.left()),
                    f32::from(tab.right() - label.right()),
                ];
                if f32::from(tab.size.width) <= 80.0
                    || sides.iter().any(|side| (side - 8.0).abs() * scale > 0.51)
                {
                    off.push(format!(
                        "{points} pt at {scale}, {name:?}: {sides:?} from the sides of a tab \
                         {:?} wide",
                        tab.size.width
                    ));
                }
                below.push((label.top() - tab.top(), label.size.height));
            }
            if below.first() != below.last() {
                off.push(format!(
                    "{points} pt at {scale}: the labels' tops and heights {below:?} differ"
                ));
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// A patch that changes the theme's face takes away the tab's padding above
/// and below its label (K182, K252; core `ResolvedTheme::apply_patch`),
/// keeping the sides: the tab stays at least its least height, the label
/// 8 from its sides and its box centred in the tab, as Qt centres the text
/// rect in the tab (K252, K259: the tab inset 4 at top and bottom), within
/// half a device pixel, at scales 1, 1.25 and 2.
#[gpui::test]
fn a_face_patch_leaves_the_label_centred_in_its_tab(base: &mut TestAppContext) {
    const NAMES: [&str; 2] = ["A selected tab's label", "A resting tab's label"];
    const LABELS: [&str; 2] = [
        "A selected tab's label-label",
        "A resting tab's label-label",
    ];
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(&native_theme::ThemePatch::new().font_family("Some Other Sans"));
    let rest = r.tab.tab(WidgetState::NONE);
    let [top, _, bottom, _] = crate::padding_of(&rest);
    assert_eq!((top, bottom), (None, None), "precondition");
    let least = rest.min_size[1].map_or(px(0.), px);
    let mut app = base.clone();
    let cx = window_with_preset_resolved(
        &mut app,
        &r,
        Box::new(|_, _| {
            TabBar::new("t")
                .children(NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .into_any_element()
        }),
    );
    redraw(cx);
    let mut off = Vec::new();
    for scale in [1.0_f32, 1.25, 2.0] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        for (name, label) in NAMES.into_iter().zip(LABELS) {
            let (tab, label) = (bounds(cx, name), bounds(cx, label));
            let gaps = [
                f32::from(label.top() - tab.top()),
                f32::from(tab.right() - label.right()),
                f32::from(tab.bottom() - label.bottom()),
                f32::from(label.left() - tab.left()),
            ];
            let [above, right, below, left] = gaps;
            // gpui lays the least height on a device pixel, halves toward
            // zero (29.6 for 30 at 1.25).
            if f32::from(least - tab.size.height) * scale > 0.51
                || ((above - below) / 2.0).abs() * scale > 0.51
                || [right, left]
                    .iter()
                    .any(|side| (side - 8.0).abs() * scale > 0.51)
            {
                off.push(format!("{name:?} at {scale}: {gaps:?} in a tab {tab:?}"));
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// The gate of K252's centring (the gpui audit's minor 2): where the theme
/// states no `layout.raster_rule` `QtRaster`, an unstated padding evens up
/// no line, so the label lies inside the tab's lines at another place than
/// under Qt's centring.
#[gpui::test]
fn without_qts_raster_an_unstated_padding_evens_up_no_line(base: &mut TestAppContext) {
    const NAME: &str = "A resting tab's label";
    const LABEL: &str = "A resting tab's label-label";
    let gap = |raster: Option<native_theme::RasterRule>| {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.apply_patch(&native_theme::ThemePatch::new().font_family("Some Other Sans"));
        r.layout.raster_rule = raster;
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                TabBar::new("t")
                    .children(
                        ["A selected tab's label", NAME]
                            .map(|name| Tab::new(name).debug_selector(|| name.into())),
                    )
                    .selected_index(0)
                    .into_any_element()
            }),
        );
        redraw(cx);
        let (tab, label) = (bounds(cx, NAME), bounds(cx, LABEL));
        (label.top() - tab.top()) - (tab.bottom() - label.bottom())
    };
    let qt = gap(Some(native_theme::RasterRule::QtRaster));
    assert!(qt.abs() < px(0.51), "precondition: Qt's centring, {qt:?}");
    let none = gap(None);
    assert!(
        none.abs() >= px(0.51),
        "centred without Qt's raster: {none:?}"
    );
}

/// K257: a kde-breeze tab's label is as wide as Qt's natural width of its
/// text, W, and a text-only tab max(80, W + 16) wide (80 for "First",
/// "Second" and "Third" up to 13.5 pt, "Second" 82 at 14), at 7 to 14 pt and
/// scales 1, 1.25 and 2, within half a device pixel, where gpui puts a box;
/// skipped where the system's face is not static Noto Sans Regular, its
/// reason printed after "K257 gpui tab check skipped:", on which
/// `scripts/check_release.sh` fails.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn a_tabs_label_is_qts_natural_width_from_7_to_14_pt(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::bounding::tests::{K257, noto_sans};
    if let Err(reason) = noto_sans() {
        println!("K257 gpui tab check skipped: {reason}");
        return;
    }
    const LABELS: [&str; 3] = ["First", "Second", "Third"];
    let mut off = Vec::new();
    for (points, widths, _) in K257 {
        let r = breeze_spaced(points, 0);
        assert_eq!(r.typography.font_whole_pixels, Some(true));
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                TabBar::new("t")
                    .w_full()
                    .children(LABELS.map(|name| Tab::new(name).debug_selector(|| name.into())))
                    .selected_index(0)
                    .into_any_element()
            }),
        );
        for scale in [1.0_f32, 1.25, 2.0] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            settle(cx);
            let labels = ["First-label", "Second-label", "Third-label"];
            for ((name, label), w) in LABELS.into_iter().zip(labels).zip(widths) {
                let label = f32::from(bounds(cx, label).size.width);
                let tab = f32::from(bounds(cx, name).size.width);
                // gpui puts each box on whole device pixels.
                let near = |a: f32, b: f32| (a - b).abs() * scale <= 0.51;
                if !near(label, w) || !near(tab, (w + 16.0).max(80.0)) {
                    off.push(format!(
                        "{name:?} at {points} pt, {scale}: the label {label}, the tab {tab}; Qt {w}, {}",
                        (w + 16.0).max(80.0)
                    ));
                }
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// K257's natural width is Qt's measure, `typography.text_metrics`
/// `QtFontMetrics`, kde-breeze's alone: with it unstated the same tabs'
/// labels are as wide as gpui lays their text out, which is not Qt's
/// natural width for every label of K257 at 1; skipped as the test above.
#[cfg(all(
    feature = "system-fonts",
    any(target_os = "linux", target_os = "freebsd")
))]
#[gpui::test]
fn without_qts_text_metrics_a_tabs_label_is_as_gpui_lays_it(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::bounding::tests::{K257, noto_sans};
    if let Err(reason) = noto_sans() {
        println!("K257 gpui tab check skipped: {reason}");
        return;
    }
    const LABELS: [&str; 3] = ["First", "Second", "Third"];
    let mut differ = 0;
    for (points, widths, _) in K257 {
        let mut r = breeze_spaced(points, 0);
        r.typography.text_metrics = None;
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |_, _| {
                TabBar::new("t")
                    .w_full()
                    .children(LABELS.map(|name| Tab::new(name).debug_selector(|| name.into())))
                    .selected_index(0)
                    .into_any_element()
            }),
        );
        redraw(cx);
        settle(cx);
        let labels = ["First-label", "Second-label", "Third-label"];
        for (label, w) in labels.into_iter().zip(widths) {
            let laid = f32::from(bounds(cx, label).size.width);
            if (laid - w).abs() > 0.51 {
                differ += 1;
            }
        }
    }
    assert!(
        differ > 0,
        "every label as wide as Qt's without its metrics"
    );
}

/// The tab's indicator the tab bar cannot draw is named at its home: an
/// underline's stroke stated per side, and a fill; kde-breeze's underline
/// is drawn, so nothing is named.
#[test]
fn an_underline_or_a_fill_the_tab_cannot_draw_is_unmapped() {
    use native_theme::{Color, FocusIndicator, Paint, StrokeAlign, StrokeSide};
    let unmapped = |r: &native_theme::ResolvedTheme| {
        TabLook::ring_unmapped(r, &r.tab.tab(WidgetState::FOCUSED))
    };
    let blue = Color::new(0.1, 0.2, 0.9, 1.0);
    let indicator = |kind, stroke| {
        std::sync::Arc::new(FocusIndicator::new(
            kind,
            stroke,
            Stroke::None,
            2.0,
            None,
            None,
        ))
    };
    let side = |width| StrokeSide {
        width,
        paint: Paint::Solid(blue),
    };
    let per_side = Stroke::sides(
        side(0.0),
        side(0.0),
        side(1.0),
        side(0.0),
        StrokeAlign::Inside,
    );
    assert_eq!(
        unmapped(&preset_resolved(Preset::KdeBreeze, &ThemeContext::light())),
        []
    );
    assert_eq!(
        unmapped(&with_own_tab_ring(indicator(
            FocusKind::Underline,
            Stroke::uniform(1.0, blue)
        ))),
        []
    );
    assert_eq!(
        unmapped(&with_own_tab_ring(indicator(
            FocusKind::Underline,
            per_side
        ))),
        [Unmapped("tab.tab(FOCUSED).focus.stroke.color")]
    );
    assert_eq!(
        unmapped(&with_own_tab_ring(indicator(
            FocusKind::Fill,
            Stroke::uniform(1.0, blue)
        ))),
        [Unmapped("tab.tab(FOCUSED).focus.kind")]
    );
}

/// The selected tab of the bar [`arrow_tab_window`] draws, and which tab
/// holds the focus line.
fn selected_and_lined(cx: &mut VisualTestContext, selected: &Rc<RefCell<usize>>) -> (usize, usize) {
    redraw(cx);
    let line = bounds(cx, TAB_FOCUS_UNDERLINE_SELECTOR);
    let lined = TAB_NAMES
        .iter()
        .position(|name| bounds(cx, name).contains(&line.center()))
        .unwrap_or(usize::MAX);
    (*selected.borrow(), lined)
}

/// Item 3 of the gpui leftovers of G2 G3: QTabBar's Left and Right make the
/// next tab current, stopping at the ends (kde-more.md K231), so under
/// kde-breeze an arrow selects the tab
/// beside the focused one and the focus line stands on it, the current tab;
/// at the last tab Right and at the first Left change nothing.
#[gpui::test]
fn the_arrows_select_the_tab_beside_and_stop_at_the_ends(cx: &mut TestAppContext) {
    let selected: Rc<RefCell<usize>> = Rc::default();
    let s = selected.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let s = s.clone();
            let at = *s.borrow();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(at)
                .on_click(move |ix, _, _| *s.borrow_mut() = *ix)
                .into_any_element()
        }),
    );
    redraw(cx);
    // The harness binds no Tab: the key is pressed, and the focus moved as
    // the key would move it.
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    cx.simulate_keystrokes("left");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (0, 0),
        "Left at the first tab"
    );
    cx.simulate_keystrokes("right");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (1, 1),
        "Right selects the next"
    );
    cx.simulate_keystrokes("right");
    assert_eq!(selected_and_lined(cx, &selected), (2, 2));
    cx.simulate_keystrokes("left");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (1, 1),
        "Left selects the previous"
    );
    let last = TAB_NAMES.len() - 1;
    for _ in 1..last {
        cx.simulate_keystrokes("right");
    }
    assert_eq!(selected_and_lined(cx, &selected), (last, last));
    cx.simulate_keystrokes("right");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (last, last),
        "Right at the last tab, no wrap"
    );
}

/// Review of G3b, item 4: right to left QTabBar mirrors the arrows
/// (kde-more.md K231): under kde-breeze in a
/// right-to-left layout Left selects the next tab and Right the previous,
/// stopping at the ends.
#[gpui::test]
fn right_to_left_the_arrows_are_mirrored(cx: &mut TestAppContext) {
    let selected: Rc<RefCell<usize>> = Rc::default();
    let s = selected.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let s = s.clone();
            let at = *s.borrow();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(at)
                .on_click(move |ix, _, _| *s.borrow_mut() = *ix)
                .into_any_element()
        }),
    );
    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    redraw(cx);
    assert!(
        bounds(cx, TAB_NAMES[0]).left() > bounds(cx, TAB_NAMES[1]).left(),
        "the first tab does not stand right of the second right to left"
    );
    cx.simulate_keystrokes("tab");
    focus_next(cx);
    cx.simulate_keystrokes("right");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (0, 0),
        "Right at the first tab, right to left"
    );
    cx.simulate_keystrokes("left");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (1, 1),
        "Left selects the next, right to left"
    );
    cx.simulate_keystrokes("right");
    assert_eq!(
        selected_and_lined(cx, &selected),
        (0, 0),
        "Right selects the previous, right to left"
    );
}

/// The wheel turned by `delta` over the bar of [`wheel_tab_window`],
/// Control held where `control`.
fn wheel_over_bar(cx: &mut VisualTestContext, delta: gpui::ScrollDelta, control: bool) {
    // Over the strip, which scrolls a chosen tab into view, and not over
    // its scroll buttons.
    let at = centre(bounds(cx, crate::widgets::tab_bar::TAB_STRIP_SELECTOR));
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta,
        modifiers: if control {
            Modifiers::control()
        } else {
            Modifiers::default()
        },
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    cx.run_until_parked();
    redraw(cx);
}

/// A bar of [`TAB_NAMES`] under `preset`, the first tab selected at first,
/// then the one last chosen, which `selected` holds.
fn wheel_tab_window(
    cx: &mut TestAppContext,
    preset: Preset,
    selected: Rc<RefCell<usize>>,
) -> &mut VisualTestContext {
    let cx = window_with_resolved(
        cx,
        preset,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let s = selected.clone();
            let at = *s.borrow();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(at)
                .on_click(move |ix, _, _| *s.borrow_mut() = *ix)
                .into_any_element()
        }),
    );
    redraw(cx);
    cx
}

/// Under `tab.interaction` `QTabBar` (kde-breeze) a notch of the wheel over
/// the bar, 3 of gpui's lines, makes the next tab current turned down and
/// the one before turned up, stopping at the ends, Control or not; two half
/// notches add up to one; sideways it does the same where it turns neither
/// up nor down; a touchpad's scroll up or down chooses none (kde-more.md
/// K937).
#[gpui::test]
fn under_qtabbar_a_notch_of_the_wheel_chooses_the_tab_beside(cx: &mut TestAppContext) {
    use gpui::ScrollDelta::{Lines, Pixels};
    let selected: Rc<RefCell<usize>> = Rc::default();
    let cx = wheel_tab_window(cx, Preset::KdeBreeze, selected.clone());
    let chosen = |selected: &Rc<RefCell<usize>>| *selected.borrow();
    wheel_over_bar(cx, Lines(point(0., 3.)), false);
    assert_eq!(chosen(&selected), 0, "a notch up at the first tab");
    wheel_over_bar(cx, Lines(point(0., -3.)), false);
    assert_eq!(chosen(&selected), 1, "a notch down chooses the next");
    wheel_over_bar(cx, Lines(point(0., -1.5)), false);
    assert_eq!(chosen(&selected), 1, "half a notch alone chooses none");
    wheel_over_bar(cx, Lines(point(0., -1.5)), false);
    assert_eq!(chosen(&selected), 2, "two halves add up to a notch");
    wheel_over_bar(cx, Lines(point(0., 3.)), true);
    assert_eq!(chosen(&selected), 1, "Control changes nothing");
    wheel_over_bar(cx, Lines(point(-3., 0.)), false);
    assert_eq!(chosen(&selected), 2, "sideways, as up and down");
    wheel_over_bar(cx, Pixels(point(px(0.), px(-12.))), false);
    assert_eq!(chosen(&selected), 2, "a touchpad's scroll chooses none");
    let last = TAB_NAMES.len() - 1;
    wheel_over_bar(cx, Lines(point(0., -3. * 8.)), false);
    assert_eq!(chosen(&selected), last, "past the last tab, no wrap");
}

/// Under `tab.interaction` `GtkNotebook` (adwaita) the wheel over the bar
/// chooses no tab (gnome-black-box.md GN-81d), as gpui-base's `Tabs` takes
/// none.
#[gpui::test]
fn without_qtabbar_the_wheel_chooses_no_tab(cx: &mut TestAppContext) {
    let selected: Rc<RefCell<usize>> = Rc::default();
    let cx = wheel_tab_window(cx, Preset::Adwaita, selected.clone());
    wheel_over_bar(cx, gpui::ScrollDelta::Lines(point(0., -3.)), false);
    assert_eq!(*selected.borrow(), 0);
}

/// Probe G1's readings this test compares with (`tab_foot_below_one.txt`).
const TAB_FOOT: &str = include_str!("tab_foot_below_one.txt");

/// A recorded bar's scheme and scale.
type FootCase = (&'static str, f32);

/// A recorded row: the row, the end of the bar's device rows, the colour
/// at Qt's quarter column.
type FootRow = (i64, i64, String);

/// The colour of column `x` in a recorded row's runs (`5-104 #eff0f1, 105
/// #dedfe0`).
fn run_colour(runs: &str, x: i64) -> Option<String> {
    runs.split(", ").find_map(|run| {
        let (span, colour) = run.trim().split_once(' ')?;
        let (from, to) = span.split_once('-').unwrap_or((span, span));
        let (from, to) = (from.parse::<i64>().ok()?, to.parse::<i64>().ok()?);
        (from..=to).contains(&x).then(|| colour.to_owned())
    })
}

/// K249's current tab below 1 is laid as Breeze's Qt lays it only where
/// the theme paints by Qt's raster engine (`layout.raster_rule`
/// `QtRaster`): kde-breeze's tab at 0.5 is, and the same tab with the rule
/// unstated is not, nor kde-breeze's at 1.
#[test]
fn the_current_tab_is_laid_as_qts_where_the_theme_states_its_raster_rule() {
    use crate::widgets::tab_bar::{TabLook, laid_as_qt};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Ok(look) = TabLook::of(&r) else {
        panic!("kde-breeze's tabs map");
    };
    assert!(laid_as_qt(&look, 0.5), "kde-breeze at 0.5");
    assert!(!laid_as_qt(&look, 1.0), "kde-breeze at 1");
    r.layout.raster_rule = None;
    let Ok(plain) = TabLook::of(&r) else {
        panic!("the tabs map");
    };
    assert!(!laid_as_qt(&plain, 0.5), "no raster rule at 0.5");
}

/// Probe G1 (K440): below scale 1 the selected tab is Breeze's one
/// antialiased path, its brush to the line's centre and its line by Qt's
/// thin drawer, the foot of its path below the bar, so the line's band lies
/// on the bar's last device row. A kde-breeze bar at (10, 50), 30 high as
/// Breeze's at 10 pt, light and dark, at the scales where its device rows
/// are whole (0.2, 0.4, 0.5, 0.6, 0.8): at a column a quarter into the
/// selected first tab, clear of its sides and its label, the bar's last
/// three device rows are the colours G1 recorded at Qt's quarter column
/// (light 0.4: #eff0f1, #eff0f1, #ebeced), the pen's band on the last row
/// alone, and on the window's row below the bar nothing of the tab laid:
/// 40 of 40 exactly, with kde-breeze's pen at Breeze's 1.001 (K440; at 1
/// the two last rows at 0.5 were a step off).
#[gpui::test]
fn below_scale_one_the_current_tabs_foot_is_qts_pen(base: &mut TestAppContext) {
    let mut readings = 0;
    let mut off = Vec::new();
    let mut scheme_scale: Option<(&str, f32)> = None;
    let mut by_case: Vec<(FootCase, Vec<FootRow>)> = Vec::new();
    let mut ten = false;
    for line in TAB_FOOT.lines().filter(|l| !l.starts_with('#')) {
        let tag = line.split(']').next().map(|t| t.trim_start_matches('['));
        if line.contains("| Window ") {
            let Some((scheme, scale)) = tag.and_then(|t| t.split_once("_x")) else {
                panic!("a tag: {line}");
            };
            let scale: f32 = scale.parse().expect("a scale");
            scheme_scale = Some((if scheme == "dark" { "dark" } else { "light" }, scale));
            continue;
        }
        if line.contains("pt, drawBase False") {
            // The 13.5 and 14 pt bars are the test after this one's.
            ten = line.contains("== 10 pt,");
            continue;
        }
        let Some((_, rest)) = line.split_once("window row ") else {
            continue;
        };
        if !ten {
            continue;
        }
        let (row, runs) = rest.split_once(": ").expect("a row's runs");
        let row: i64 = row
            .split(' ')
            .next()
            .and_then(|r| r.parse().ok())
            .expect("a row");
        let bottom: i64 = row_bar_end(line).expect("the bar's device rows");
        let (scheme, scale) = scheme_scale.expect("a row before its window");
        let column = (f64::from(scale) * (10.0 + 255.0 / 4.0)).floor() as i64;
        let colour = run_colour(runs, column).expect("the column's colour");
        match by_case
            .iter_mut()
            .find(|(case, _)| *case == (scheme, scale))
        {
            Some((_, rows)) => rows.push((row, bottom, colour)),
            None => by_case.push(((scheme, scale), vec![(row, bottom, colour)])),
        }
    }
    assert_eq!(by_case.len(), 10, "two schemes at five scales");
    for ((scheme, scale), rows) in by_case {
        let ctx = if scheme == "dark" {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        let mut app = base.clone();
        let cx = window_with_resolved(
            &mut app,
            Preset::KdeBreeze,
            ctx.clone(),
            |_| {},
            Box::new(|_, _| {
                div()
                    .pl(px(10.))
                    .pt(px(50.))
                    .w(px(800.))
                    .child(
                        TabBar::new("t")
                            .w_full()
                            .children(
                                TAB_NAMES[..3]
                                    .iter()
                                    .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                            )
                            .selected_index(0),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        redraw(cx);
        let tab = bounds(cx, TAB_NAMES[0]);
        let s = f64::from(scale);
        assert_eq!(
            [tab.top(), tab.bottom()].map(|v| (f64::from(f32::from(v)) * s).round() as i64),
            [(50.0 * s).round() as i64, (80.0 * s).round() as i64],
            "{scheme} {scale}: the tab on Breeze's device rows"
        );
        let column = (s
            * (f64::from(f32::from(tab.left())) + f64::from(f32::from(tab.size.width)) / 4.0))
            .floor() as f32;
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let bar = crate::colors::hsla_to_hex(
            crate::widgets::TabLook::of(&r)
                .map(|look| look.bar)
                .expect("kde-breeze's tab look"),
        );
        for (row, bottom, want) in rows {
            // The tab's own quads are one device row high; where none lies,
            // the bar's fill shows.
            let laid = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| {
                        let b = q.bounds;
                        (b.size.height.0 - 1.0).abs() < 0.01
                            && b.origin.x.0 <= column + 0.5
                            && column + 0.5 < b.origin.x.0 + b.size.width.0
                            && (b.origin.y.0 - row as f32).abs() < 0.01
                    })
                    .filter_map(|q| q.background.as_solid())
                    .next_back()
                    .map(crate::colors::hsla_to_hex)
            });
            if row >= bottom {
                // Below the bar the window, which the tab lays nothing on.
                if let Some(got) = laid {
                    off.push(format!(
                        "{scheme} {scale}: row {row} below the bar's rows to {bottom}: {got} laid"
                    ));
                }
                readings += 1;
                continue;
            }
            let got = laid.unwrap_or_else(|| bar.clone());
            if got != want {
                off.push(format!(
                    "{scheme} {scale}: row {row} of the bar's rows to {bottom}: {got}, Qt {want}"
                ));
            }
            readings += 1;
        }
    }
    assert_eq!(readings, 40, "four rows of ten bars");
    assert_eq!(off, Vec::<String>::new(), "the readings off Qt's");
}

/// Review 24 minor 3: below scale 1 the selected tab's path lies at the
/// inset `tab.tab(SELECTED).stroke_inset` states, half the line only where
/// it states none, as kde-breeze does: a patch stating half its pen lays
/// the same pixels, one stating 0 other ones.
#[gpui::test]
fn below_scale_one_the_selected_tab_lies_at_its_stated_inset(base: &mut TestAppContext) {
    use native_theme::{PartPatch, TabRule, ThemePatch, WidgetState};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let look = crate::widgets::TabLook::of(&r).expect("kde-breeze's tab look");
    let half = f32::from(look.border_width) / 2.0;
    assert_eq!(look.stroke_inset, None, "kde-breeze states no inset");
    let laid = |inset: Option<f32>| {
        let mut app = base.clone();
        let cx = window_with_resolved(
            &mut app,
            Preset::KdeBreeze,
            ThemeContext::light(),
            move |r| {
                if let Some(inset) = inset {
                    let tab = TabRule::new()
                        .states(WidgetState::SELECTED)
                        .tab(PartPatch::new().stroke_inset(inset));
                    r.apply_patch(&ThemePatch::new().tab(tab));
                }
            },
            Box::new(|_, _| {
                div()
                    .pl(px(10.))
                    .pt(px(50.))
                    .w(px(800.))
                    .child(
                        TabBar::new("t")
                            .w_full()
                            .children(
                                TAB_NAMES[..3]
                                    .iter()
                                    .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                            )
                            .selected_index(0),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(0.5);
        redraw(cx);
        redraw(cx);
        let tab = bounds(cx, TAB_NAMES[0]);
        let column = 0.5 * (f32::from(tab.left()) + f32::from(tab.size.width) / 4.0);
        let mut rows: Vec<(i64, String)> = cx.update(|window, _| {
            scene_quads(window)
                .into_iter()
                .filter(|q| {
                    let b = q.bounds;
                    (b.size.height.0 - 1.0).abs() < 0.01
                        && b.origin.x.0 <= column
                        && column < b.origin.x.0 + b.size.width.0
                })
                .filter_map(|q| {
                    let colour = q.background.as_solid().map(crate::colors::hsla_to_hex)?;
                    Some((q.bounds.origin.y.0.round() as i64, colour))
                })
                .collect()
        });
        rows.sort();
        rows
    };
    let unpatched = laid(None);
    assert!(!unpatched.is_empty(), "no row of the tab's path laid");
    assert_eq!(laid(Some(half)), unpatched, "half the pen stated again");
    assert_ne!(
        laid(Some(0.0)),
        unpatched,
        "the inset 0 laid as half the pen"
    );
}

/// Review 20 of the gpui lane, S2: G1's 13.5 pt bars at 0.4 and 0.6 and its
/// 14 pt bars at 0.3 and 0.6, light and dark (K440), the bar at (10, 50)
/// under kde-breeze with Noto Sans at that size as the system's UI font: at
/// Qt's quarter column of the selected first tab, each recorded row of the
/// bar is G1's colour, the row a 13.5 pt bar ends inside at 0.4 (row 32:
/// light #e8eaea, dark #272a2d) among them, and on the rows below the bar's
/// last nothing of the tab is laid (at 0.6 row 49, which the 13.5 pt bar
/// covers a fifth of, left untouched).
#[gpui::test]
fn below_scale_one_the_current_tabs_foot_at_13_5_and_14_pt(base: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced_in;
    // (scheme, scale, points, the bar's height in Qt, the rows).
    type Bar = (&'static str, f32, f32, f32, Vec<(i64, f64, String)>);
    let mut bars: Vec<Bar> = Vec::new();
    let mut scheme_scale: Option<(&str, f32)> = None;
    for line in TAB_FOOT.lines().filter(|l| !l.starts_with('#')) {
        let tag = line.split(']').next().map(|t| t.trim_start_matches('['));
        if line.contains("| Window ") {
            let Some((scheme, scale)) = tag.and_then(|t| t.split_once("_x")) else {
                panic!("a tag: {line}");
            };
            let scale: f32 = scale.parse().expect("a scale");
            scheme_scale = Some((if scheme == "dark" { "dark" } else { "light" }, scale));
            continue;
        }
        if let Some((_, rest)) = line.split_once("== ") {
            let points = rest.split(' ').next().and_then(|p| p.parse::<f32>().ok());
            let height = line
                .split_once("bar in the window L(")
                .and_then(|(_, b)| b.split_once(" h "))
                .and_then(|(_, h)| h.split(')').next())
                .and_then(|h| h.parse::<f32>().ok());
            let (Some(points), Some(height), Some((scheme, scale))) =
                (points, height, scheme_scale)
            else {
                panic!("a bar's line: {line}");
            };
            if points != 10.0 {
                bars.push((scheme, scale, points, height, Vec::new()));
            }
            continue;
        }
        let Some((_, rest)) = line.split_once("window row ") else {
            continue;
        };
        let Some((_, _, points, _, rows)) = bars.last_mut() else {
            continue;
        };
        if *points == 10.0 {
            continue;
        }
        let (row, runs) = rest.split_once(": ").expect("a row's runs");
        let row: i64 = row
            .split(' ')
            .next()
            .and_then(|r| r.parse().ok())
            .expect("a row");
        let end = line
            .split_once("bar device rows ")
            .and_then(|(_, r)| r.split_once(')'))
            .and_then(|(r, _)| r.split_once(".."))
            .and_then(|(_, e)| e.parse::<f64>().ok())
            .expect("the bar's device rows");
        let (_, scale) = scheme_scale.expect("a row after its window");
        let column = (f64::from(scale) * (10.0 + 255.0 / 4.0)).floor() as i64;
        rows.push((
            row,
            end,
            run_colour(runs, column).expect("the column's colour"),
        ));
    }
    assert_eq!(bars.len(), 8, "two schemes, two sizes at two scales each");
    let mut off = Vec::new();
    let mut readings = 0;
    for (scheme, scale, points, height, rows) in bars {
        let ctx = if scheme == "dark" {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        let r = breeze_spaced_in(points, 0, &ctx);
        let mut app = base.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(|_, _| {
                div()
                    .pl(px(10.))
                    .pt(px(50.))
                    .w(px(800.))
                    .child(
                        TabBar::new("t")
                            .w_full()
                            .children(
                                TAB_NAMES[..3]
                                    .iter()
                                    .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                            )
                            .selected_index(0),
                    )
                    .into_any_element()
            }),
        );
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        redraw(cx);
        let tab = bounds(cx, TAB_NAMES[0]);
        let s = f64::from(scale);
        let laid_rows =
            [tab.top(), tab.bottom()].map(|v| (f64::from(f32::from(v)) * s).round() as i64);
        let qt_rows = [
            (50.0 * s).round() as i64,
            ((50.0 + f64::from(height)) * s).round() as i64,
        ];
        if laid_rows != qt_rows {
            off.push(format!(
                "{scheme} {scale} {points} pt: the tab on device rows {laid_rows:?}, Qt's bar {qt_rows:?}"
            ));
        }
        let column = (s
            * (f64::from(f32::from(tab.left())) + f64::from(f32::from(tab.size.width)) / 4.0))
            .floor() as f32;
        let bar = crate::colors::hsla_to_hex(
            crate::widgets::TabLook::of(&r)
                .map(|look| look.bar)
                .expect("kde-breeze's tab look"),
        );
        for (row, end, want) in rows {
            let laid = cx.update(|window, _| {
                scene_quads(window)
                    .into_iter()
                    .filter(|q| {
                        let b = q.bounds;
                        (b.size.height.0 - 1.0).abs() < 0.01
                            && b.origin.x.0 <= column + 0.5
                            && column + 0.5 < b.origin.x.0 + b.size.width.0
                            && (b.origin.y.0 - row as f32).abs() < 0.01
                    })
                    .filter_map(|q| q.background.as_solid())
                    .next_back()
                    .map(crate::colors::hsla_to_hex)
            });
            readings += 1;
            if row as f64 >= end.ceil() {
                // Below the bar the window, which the tab lays nothing on.
                if let Some(got) = laid {
                    off.push(format!(
                        "{scheme} {scale} {points} pt: row {row} below the bar's rows to {end}: {got} laid"
                    ));
                }
                continue;
            }
            let got = laid.unwrap_or_else(|| bar.clone());
            if got != want {
                off.push(format!(
                    "{scheme} {scale} {points} pt: row {row}, the bar's rows to {end}: {got}, Qt {want}"
                ));
            }
        }
    }
    assert_eq!(readings, 32, "four rows of eight bars");
    assert_eq!(off, Vec::<String>::new(), "the readings off Qt's");
}

/// Review 20 of the gpui lane, S1: in a bar that wraps, which lays no
/// content mask, the selected tab's Qt path below 1 is cut to its own row:
/// nothing of it, one device row high, lies below the tab, in the gap
/// before the next row or on that row's tabs.
#[gpui::test]
fn below_scale_one_a_wrapped_bars_selected_tab_stays_in_its_row(cx: &mut TestAppContext) {
    let scale = 0.4_f32;
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(|_, _| {
            div()
                .pl(px(10.))
                .pt(px(50.))
                .w(px(200.))
                .child(
                    TabBar::new("t")
                        .wrap()
                        .w_full()
                        .children(
                            TAB_NAMES[..3]
                                .iter()
                                .map(|name| Tab::new(*name).debug_selector(|| (*name).into())),
                        )
                        .selected_index(0),
                )
                .into_any_element()
        }),
    );
    cx.simulate_scale_factor_change(scale);
    redraw(cx);
    redraw(cx);
    let (tab, next) = (bounds(cx, TAB_NAMES[0]), bounds(cx, TAB_NAMES[2]));
    assert!(
        next.top() >= tab.bottom(),
        "the bar wraps: {tab:?}, {next:?}"
    );
    // The bar's own line, under its last row and across it (`TabLayout`
    // `QTabBar`, kde-more.md K813), is no tab's.
    let bar = bounds(cx, "native-tab-bar");
    let below: Vec<_> = cx.update(|window, _| {
        let tab = tab.scale(window.scale_factor());
        let bar = bar.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                let b = q.bounds;
                (b.size.height.0 - 1.0).abs() < 0.01
                    && b.size.width < bar.size.width
                    && b.top() >= tab.bottom()
                    && b.left() < tab.right()
                    && tab.left() < b.right()
                    && q.background.as_solid().is_some_and(|c| c.a > 0.0)
            })
            .map(|q| q.bounds)
            .collect()
    });
    assert!(below.is_empty(), "laid below the tab {tab:?}: {below:?}");
}

/// The end of the bar's device rows in a recorded row's line (`window row 31
/// (bar device rows 20..32)`).
fn row_bar_end(line: &str) -> Option<i64> {
    let (_, rest) = line.split_once("bar device rows ")?;
    let (range, _) = rest.split_once(')')?;
    range.split_once("..")?.1.parse().ok()
}
