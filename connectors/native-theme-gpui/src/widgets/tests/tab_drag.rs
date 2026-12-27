//! A movable tab bar's drag under `tab.interaction` `QTabBar` (kde-breeze;
//! kde-more.md K1175, K1178, K1179): the press makes the tab current, the
//! swap comes as the dragged tab's leading edge passes the neighbour's
//! middle, the neighbour slides into the dragged tab's old slot over
//! `timings.tab_slide` on its curve, and the released tab slides into its
//! slot over the share of that time its distance is of its width.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{Modifiers, MouseButton};

use super::*;

/// The two tabs of [`drag_window`]'s bar, each its own debug selector.
const DRAG_NAMES: [&str; 2] = ["drag0", "drag1"];

/// The application's side of a movable bar: its tabs' order, the selected
/// index and the swaps it was handed.
#[derive(Clone, Default)]
struct Tabs {
    order: Rc<RefCell<Vec<&'static str>>>,
    selected: Rc<Cell<usize>>,
    moves: Rc<RefCell<Vec<(usize, usize)>>>,
}

/// A window drawing a kde-breeze bar of [`DRAG_NAMES`]' tabs in `tabs`'
/// order, movable, a click and a swap told to `tabs` as an application
/// keeps them.
fn drag_window<'a>(cx: &'a mut TestAppContext, tabs: &Tabs) -> &'a mut VisualTestContext {
    tabs.order.borrow_mut().extend(DRAG_NAMES);
    let tabs = tabs.clone();
    let cx = window_with_next(
        cx,
        native_theme::Preset::KdeBreeze,
        &native_theme::ThemeContext::light(),
        Box::new(move |_, _| {
            let (clicked, moved) = (tabs.clone(), tabs.clone());
            let names: Vec<&'static str> = tabs.order.borrow().clone();
            TabBar::new("t")
                .w_full()
                .children(
                    names
                        .into_iter()
                        .map(|name| Tab::new(name).debug_selector(|| name.into())),
                )
                .selected_index(tabs.selected.get())
                .on_click(move |ix, _, _| clicked.selected.set(*ix))
                .on_move(move |from, to, _, _| {
                    moved.order.borrow_mut().swap(*from, *to);
                    moved.moves.borrow_mut().push((*from, *to));
                    if moved.selected.get() == *from {
                        moved.selected.set(*to);
                    }
                })
                .into_any_element()
        }),
    );
    repaint(cx);
    cx
}

/// `ms` milliseconds on, the tasks they wake run and the window drawn.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

/// Qt's `easeInOutQuad` at `t`.
fn quad(t: f32) -> f32 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (2.0 - 2.0 * t).powi(2) / 2.0
    }
}

/// kde-breeze's `timings.tab_slide`, in ms, which this test reads the
/// positions by.
fn slide_ms() -> f32 {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let slide = r.timings.tab_slide;
    assert!(slide.is_some(), "kde-breeze states the slide (K1178)");
    slide.map_or(f32::NAN, |slide| slide.duration_ms as f32)
}

/// K1175, K1178, K1179: the second tab is pressed and current at the press;
/// dragged left in 2 px steps it swaps with the first at the step that
/// takes its left edge past the first's middle, not before; the first tab
/// then slides from where it stood into the second's old slot, half way at
/// half the slide's time on InOutQuad and there at its end; released, the
/// dragged tab slides from where it was dropped into its new slot over the
/// slide's time times the distance over its width.
#[gpui::test]
fn a_dragged_tab_swaps_and_the_tabs_slide_into_their_slots(cx: &mut TestAppContext) {
    let duration = slide_ms();
    let tabs = Tabs::default();
    let cx = drag_window(cx, &tabs);
    let first = bounds(cx, "drag0");
    let second = bounds(cx, "drag1");
    let at = second.center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(tabs.selected.get(), 1, "current at the press (K976)");
    // The step that takes the left edge past the first tab's middle.
    let middle = f32::from(first.center().x);
    let mut moved = 0.0_f32;
    let mut swapped_at = None;
    while moved < f32::from(second.size.width) {
        moved += 2.0;
        let pointer = point(at.x - px(moved), at.y);
        cx.simulate_mouse_move(pointer, Some(MouseButton::Left), Modifiers::default());
        redraw(cx);
        if !tabs.moves.borrow().is_empty() {
            swapped_at = Some(moved);
            break;
        }
        assert!(
            f32::from(second.left()) - moved >= middle,
            "no swap while the left edge stands at or right of {middle}"
        );
    }
    assert_eq!(*tabs.moves.borrow(), vec![(1, 0)], "one swap, 1 to 0");
    let Some(moved) = swapped_at else {
        return;
    };
    assert!(f32::from(second.left()) - moved < middle, "past the middle");
    assert_eq!(*tabs.order.borrow(), vec!["drag1", "drag0"]);
    assert_eq!(tabs.selected.get(), 0, "the current tab moved with it");
    // The first tab, now in slot 1, slides from its old place; the gap
    // between the tabs kept.
    let gap = f32::from(second.left()) - f32::from(first.right());
    let new_slot = f32::from(first.left()) + f32::from(second.size.width) + gap;
    let from = f32::from(first.left()) - new_slot;
    let drawn = |cx: &mut VisualTestContext| f32::from(bounds(cx, "drag0").left());
    assert!(
        (drawn(cx) - f32::from(first.left())).abs() <= 1.0,
        "at the swap where it stood: {}",
        drawn(cx)
    );
    let half = (duration / 2.0) as u64;
    after(cx, half);
    let expected = new_slot + from * (1.0 - quad(half as f32 / duration));
    assert!(
        (drawn(cx) - expected).abs() <= 1.0,
        "half way at {half} ms: {} against {expected}",
        drawn(cx)
    );
    after(cx, duration as u64 - half);
    assert!(
        (drawn(cx) - new_slot).abs() <= 1.0,
        "in its slot at the slide's end: {}",
        drawn(cx)
    );
    // The dragged tab, at index 0 now, its slot at the first's old left.
    let dropped = f32::from(second.left()) - moved;
    let slot = f32::from(first.left());
    let distance = dropped - slot;
    let pointer = point(at.x - px(moved), at.y);
    cx.simulate_mouse_up(pointer, MouseButton::Left, Modifiers::default());
    redraw(cx);
    let dragged = |cx: &mut VisualTestContext| f32::from(bounds(cx, "drag1").left());
    assert!(
        (dragged(cx) - dropped).abs() <= 1.0,
        "at the release where it was dropped: {}",
        dragged(cx)
    );
    let share = duration * distance.abs() / f32::from(second.size.width);
    let quarter = (share / 4.0) as u64;
    after(cx, quarter);
    let expected = slot + distance * (1.0 - quad(quarter as f32 / share));
    assert!(
        (dragged(cx) - expected).abs() <= 1.0,
        "a quarter in: {} against {expected}",
        dragged(cx)
    );
    after(cx, share.ceil() as u64);
    assert!(
        (dragged(cx) - slot).abs() <= 1.0,
        "in its slot: {}",
        dragged(cx)
    );
    assert_eq!(
        tabs.selected.get(),
        0,
        "the release's click chose nothing more"
    );
}

/// K1175: a press moved no farther than `timings.drag_threshold_px` starts
/// no drag: nothing moves and no swap is asked for.
#[gpui::test]
fn a_press_moved_within_the_drag_distance_moves_nothing(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let distance = r.timings.drag_threshold_px;
    assert!(
        distance.is_some(),
        "kde-breeze states the drag distance (K83)"
    );
    let Some(distance) = distance else {
        return;
    };
    let tabs = Tabs::default();
    let cx = drag_window(cx, &tabs);
    let second = bounds(cx, "drag1");
    let at = second.center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    let pointer = point(at.x - px(distance), at.y);
    cx.simulate_mouse_move(pointer, Some(MouseButton::Left), Modifiers::default());
    redraw(cx);
    assert!(
        (f32::from(bounds(cx, "drag1").left()) - f32::from(second.left())).abs() < 0.01,
        "the tab stays in its slot"
    );
    cx.simulate_mouse_up(pointer, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(tabs.moves.borrow().is_empty());
}
