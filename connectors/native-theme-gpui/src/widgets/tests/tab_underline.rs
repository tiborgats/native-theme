//! The line kde-breeze's focused tab draws under its label (kde-more.md
//! K164, `FocusKind::Underline`).

use std::cell::RefCell;
use std::rc::Rc;

use gpui::Modifiers;
use native_theme::{FocusKind, Stroke};

use super::scene_read::scene_quads;
use super::*;
use crate::widgets::tab_bar::TAB_FOCUS_UNDERLINE_SELECTOR;

/// A kde-breeze tab bar of [`TAB_NAMES`], the first tab selected, in the
/// scheme `ctx`.
fn underline_tab_window(cx: &mut TestAppContext, ctx: ThemeContext) -> &mut VisualTestContext {
    let activated: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ctx,
        |_| {},
        Box::new(move |_, _| {
            let activated = activated.clone();
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .on_click(move |ix, _, _| activated.borrow_mut().push(*ix))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    cx
}

/// Under kde-breeze, light and dark, no tab draws the line at rest; after an
/// arrow key the focused tab draws it under its label, the label's box each
/// edge moved out to a whole logical pixel, `stroke.width` high, `offset`
/// below the box, from its left edge to `stroke.width` past its right; a
/// click, as kde-breeze says keyboard only, leaves none.
#[gpui::test]
fn a_keyboard_focused_tab_draws_the_line_under_its_label(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let tab = r.tab.tab(WidgetState::FOCUS_VISIBLE);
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
        let label = bounds(cx, TAB_FOCUS_UNDERLINE_SELECTOR);
        assert!(
            bounds(cx, "tab1").contains(&label.center()),
            "the line is under the focused tab's label"
        );
        let left = f32::from(label.left()).floor();
        let right = f32::from(label.right()).ceil();
        let top = f32::from(label.bottom()).ceil() + offset;
        let want = Bounds::new(
            point(px(left), px(top)),
            gpui::size(px(right - left + width), px(width)),
        );
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), scene_quads(window)));
        let want = want.scale(scale);
        // The selected tab's indicator is drawn in the same colour.
        let tab1 = bounds(cx, "tab1").scale(scale);
        let lines: Vec<_> = quads
            .iter()
            .filter(|q| q.background.as_solid() == Some(color) && q.bounds.intersects(&tab1))
            .map(|q| q.bounds)
            .collect();
        assert_eq!(
            lines,
            [want],
            "{:?}: one line, placed as the model says",
            ctx.scheme
        );

        // Tab 2 runs past the bar's right edge: the click lands on its
        // visible part.
        let (tab2, bar) = (bounds(cx, "tab2"), bounds(cx, "native-tab-bar"));
        let visible = point((tab2.left() + bar.right()) / 2., tab2.center().y);
        cx.simulate_click(visible, Modifiers::default());
        redraw(cx);
        assert!(
            cx.debug_bounds(TAB_FOCUS_UNDERLINE_SELECTOR).is_none(),
            "{:?}: no line after a click, keyboard only",
            ctx.scheme
        );
    }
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
/// next tab current, stopping at the ends (qtbase v6.12.1 `qtabbar.cpp`,
/// `QTabBar::keyPressEvent`), so under kde-breeze an arrow selects the tab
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
/// (`QTabBar::keyPressEvent`, `isRightToLeft()`): under kde-breeze in a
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
