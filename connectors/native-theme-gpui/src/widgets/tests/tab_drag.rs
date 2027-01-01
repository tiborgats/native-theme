//! A movable tab bar's drag under `tab.interaction` `QTabBar` (kde-breeze;
//! kde-more.md K1175, K1178, K1179): the press makes the tab current, the
//! swap comes as the dragged tab's leading edge passes the neighbour's
//! middle, the neighbour slides into the dragged tab's old slot over
//! `timings.tab_slide` on its curve, and the released tab slides into its
//! slot over the share of that time its distance is of its width.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{Modifiers, MouseButton, prelude::FluentBuilder as _};

use super::*;

/// The two tabs of [`drag_window`]'s bar, each its own debug selector.
const DRAG_NAMES: [&str; 2] = ["drag0", "drag1"];

/// The application's side of a bar: its tabs' order, the selected
/// index, the clicks and the moves it was handed, whether it makes the
/// moves, and the part of each tab the strip shows, as last told.
#[derive(Clone)]
struct Tabs {
    order: Rc<RefCell<Vec<&'static str>>>,
    selected: Rc<Cell<usize>>,
    clicks: Rc<RefCell<Vec<usize>>>,
    moves: Rc<RefCell<Vec<(usize, usize)>>>,
    follows: bool,
    /// Whether the bar is given an `on_reorder`.
    movable: bool,
    /// The bar's width, room for its tabs of kde-breeze's least width, 80
    /// (kde-more.md K257), and more; as wide as the harness's column of 200
    /// where `None`.
    wide: Option<f32>,
    /// The room left of the bar.
    inset: Rc<Cell<f32>>,
    seen: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
}

impl Tabs {
    /// [`DRAG_NAMES`]' tabs, moved by the application where it `follows`.
    fn new(follows: bool) -> Self {
        Self {
            follows,
            wide: None,
            ..Self::of(&DRAG_NAMES)
        }
    }

    /// The tabs `names`, moved by the application.
    fn of(names: &[&'static str]) -> Self {
        Self {
            order: Rc::new(RefCell::new(names.to_vec())),
            selected: Rc::default(),
            clicks: Rc::default(),
            moves: Rc::default(),
            follows: true,
            movable: true,
            wide: Some(360.0),
            inset: Rc::default(),
            seen: Rc::new(RefCell::new(vec![None; names.len()])),
        }
    }
}

/// A window drawing a bar of `tabs` in their order under `preset`'s light
/// theme, a click and, where it is movable, a move told to `tabs` as an
/// application keeps them.
fn drag_window<'a>(
    cx: &'a mut TestAppContext,
    preset: Preset,
    tabs: &Tabs,
) -> &'a mut VisualTestContext {
    let tabs = tabs.clone();
    let cx = window_with_next(
        cx,
        preset,
        &ThemeContext::light(),
        Box::new(move |_, _| {
            let (clicked, moved, told) = (tabs.clone(), tabs.clone(), tabs.clone());
            let names: Vec<&'static str> = tabs.order.borrow().clone();
            let bar = TabBar::new("t")
                .map(|bar| match tabs.wide {
                    Some(wide) => bar.w(px(wide)),
                    None => bar.w_full(),
                })
                .children(
                    names
                        .into_iter()
                        .map(|name| Tab::new(name).debug_selector(|| name.into())),
                )
                .selected_index(tabs.selected.get())
                .on_click(move |ix, _, _| {
                    clicked.clicks.borrow_mut().push(*ix);
                    clicked.selected.set(*ix);
                })
                .when(tabs.movable, |bar| {
                    bar.on_reorder(move |from, to, _, _| {
                        moved.moves.borrow_mut().push((from, to));
                        if !moved.follows {
                            return;
                        }
                        let mut order = moved.order.borrow_mut();
                        let tab = order.remove(from);
                        order.insert(to, tab);
                        if moved.selected.get() == from {
                            moved.selected.set(to);
                        }
                    })
                })
                .on_part_bounds(Rc::new(move |part, bounds, _, _| {
                    if let Part::TabSeen(ix) = part
                        && let Some(seen) = told.seen.borrow_mut().get_mut(ix)
                    {
                        *seen = Some(bounds);
                    }
                }));
            div().pl(px(tabs.inset.get())).child(bar).into_any_element()
        }),
    );
    repaint(cx);
    cx
}

/// `ms` milliseconds on, the tasks they wake run and the window drawn.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    repaint(cx);
}

fn press(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    repaint(cx);
}

/// The pointer at `at`, the left button held.
fn drag_to(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::default());
    repaint(cx);
}

fn release(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    repaint(cx);
}

fn left_of(cx: &mut VisualTestContext, selector: &'static str) -> f32 {
    f32::from(bounds(cx, selector).left())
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
    let slide = r
        .timings
        .tab_slide
        .expect("kde-breeze states the slide (K1178)");
    slide.duration_ms as f32
}

/// K1175, K1178, K1179: the second tab is pressed and current at the press;
/// dragged left in 2 px steps it swaps with the first at the step that
/// takes its left edge past the first's middle, not before; the first tab
/// then slides from where it stood into the second's old slot, half way at
/// half the slide's time on InOutQuad and there at its end; released, the
/// dragged tab slides from where it was dropped into its new slot over the
/// slide's time times the distance over its width. Without the drag every
/// tab stays where it is laid and no move is told.
#[gpui::test]
fn a_dragged_tab_swaps_and_the_tabs_slide_into_their_slots(cx: &mut TestAppContext) {
    let duration = slide_ms();
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let first = bounds(cx, "drag0");
    let second = bounds(cx, "drag1");
    let at = second.center();
    press(cx, at);
    assert_eq!(tabs.selected.get(), 1, "current at the press (K976)");
    // The step that takes the left edge past the first tab's middle.
    let middle = f32::from(first.center().x);
    let mut moved = 0.0_f32;
    while tabs.moves.borrow().is_empty() && moved < f32::from(second.size.width) {
        assert!(
            f32::from(second.left()) - moved >= middle,
            "no swap at {moved} left, the left edge past {middle}"
        );
        moved += 2.0;
        drag_to(cx, point(at.x - px(moved), at.y));
    }
    assert_eq!(*tabs.moves.borrow(), vec![(1, 0)], "one swap, 1 to 0");
    assert!(f32::from(second.left()) - moved < middle, "past the middle");
    assert_eq!(*tabs.order.borrow(), vec!["drag1", "drag0"]);
    assert_eq!(tabs.selected.get(), 0, "the current tab moved with it");
    // The first tab, now in slot 1, slides from its old place; the gap
    // between the tabs kept.
    let gap = f32::from(second.left()) - f32::from(first.right());
    let new_slot = f32::from(first.left()) + f32::from(second.size.width) + gap;
    let from = f32::from(first.left()) - new_slot;
    let drawn = left_of(cx, "drag0");
    assert!(
        (drawn - f32::from(first.left())).abs() <= 1.0,
        "at the swap where it stood: {drawn}"
    );
    let half = (duration / 2.0) as u64;
    after(cx, half);
    let expected = new_slot + from * (1.0 - quad(half as f32 / duration));
    let drawn = left_of(cx, "drag0");
    assert!(
        (drawn - expected).abs() <= 1.0,
        "half way at {half} ms: {drawn} against {expected}"
    );
    after(cx, duration as u64 - half);
    let drawn = left_of(cx, "drag0");
    assert!(
        (drawn - new_slot).abs() <= 1.0,
        "in its slot at the slide's end: {drawn}"
    );
    // The dragged tab, at index 0 now, its slot at the first's old left.
    let dropped = f32::from(second.left()) - moved;
    let slot = f32::from(first.left());
    let distance = dropped - slot;
    release(cx, point(at.x - px(moved), at.y));
    let drawn = left_of(cx, "drag1");
    assert!(
        (drawn - dropped).abs() <= 1.0,
        "at the release where it was dropped: {drawn}"
    );
    let share = duration * distance.abs() / f32::from(second.size.width);
    let quarter = (share / 4.0) as u64;
    after(cx, quarter);
    let expected = slot + distance * (1.0 - quad(quarter as f32 / share));
    let drawn = left_of(cx, "drag1");
    assert!(
        (drawn - expected).abs() <= 1.0,
        "a quarter in: {drawn} against {expected}"
    );
    after(cx, share.ceil() as u64);
    let drawn = left_of(cx, "drag1");
    assert!((drawn - slot).abs() <= 1.0, "in its slot: {drawn}");
    assert_eq!(
        *tabs.clicks.borrow(),
        vec![1],
        "one click, the press's: the release hands none"
    );
    assert_eq!(tabs.selected.get(), 0);
}

/// A press where the released tab slides over its neighbour is the released
/// tab's, drawn on top, which is current already: the neighbour under it is
/// not chosen. Where the tab on top lets the pointer through, the press
/// makes the neighbour current.
#[gpui::test]
fn a_press_on_the_released_tab_chooses_none_under_it(cx: &mut TestAppContext) {
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    let at = second.center();
    press(cx, at);
    // The left edge 2 px past the first tab's middle: one swap.
    let pointer = point(at.x - (second.left() - first.center().x) - px(2.0), at.y);
    drag_to(cx, pointer);
    assert_eq!(*tabs.moves.borrow(), vec![(1, 0)], "precondition");
    after(cx, slide_ms() as u64);
    release(cx, pointer);
    let (on_top, under) = (bounds(cx, "drag1"), bounds(cx, "drag0"));
    assert!(
        under.left() + px(4.0) < on_top.right(),
        "precondition: {on_top:?} over {under:?}"
    );
    let overlap = point((under.left() + on_top.right()) / 2., at.y);
    press(cx, overlap);
    assert_eq!(*tabs.clicks.borrow(), vec![1], "the first press alone");
    release(cx, overlap);
    assert_eq!(*tabs.clicks.borrow(), vec![1], "nor at the release");
    assert_eq!(tabs.selected.get(), 0);
}

/// Whether a quad filled with `colour` has its middle in `b`.
fn lit(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> bool {
    cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        scene_quads(window)
            .iter()
            .filter(|q| b.contains(&q.bounds.center()))
            .filter_map(|q| q.background.as_solid())
            .any(|painted| super::button::same(painted, colour))
    })
}

/// K1175: the other tabs stay as they are under a drag: a tab grabbed near
/// its left edge has the pointer over its neighbour, which is not lit. The
/// pointer there without a drag lights it.
#[gpui::test]
fn a_drag_grabbed_off_centre_lights_no_neighbour(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let hovered = crate::fill_of(&r.tab.tab(WidgetState::HOVER), "tab.tab")
        .ok()
        .flatten()
        .expect("kde-breeze fills a hovered tab");
    let tabs = Tabs::new(true);
    tabs.selected.set(1);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    let pointer = point(second.left() - px(12.0), second.center().y);
    assert!(first.contains(&pointer), "precondition: over the neighbour");
    // The hover fill's fade runs out within a second.
    cx.simulate_mouse_move(pointer, None, Modifiers::default());
    repaint(cx);
    after(cx, 1000);
    assert!(lit(cx, first, hovered), "precondition: lit without a drag");
    let grabbed = point(second.left() + px(4.0), pointer.y);
    press(cx, grabbed);
    after(cx, 1000);
    assert!(
        !lit(cx, first, hovered),
        "precondition: the pointer left it"
    );
    drag_to(cx, pointer);
    after(cx, 1000);
    let dragged = bounds(cx, "drag1");
    assert!(dragged.contains(&pointer), "precondition: {dragged:?}");
    assert!(tabs.moves.borrow().is_empty(), "precondition: no swap");
    assert!(!lit(cx, first, hovered), "the neighbour under the drag");
}

/// K1175: a press moved no farther than `timings.drag_threshold_px` starts
/// no drag: nothing moves and no swap is asked for. With gpui's own 2 px the
/// tab would follow the pointer.
#[gpui::test]
fn a_press_moved_within_the_drag_distance_moves_nothing(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let distance = r
        .timings
        .drag_threshold_px
        .expect("kde-breeze states the drag distance (K83)");
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let second = bounds(cx, "drag1");
    let at = second.center();
    press(cx, at);
    let pointer = point(at.x - px(distance), at.y);
    drag_to(cx, pointer);
    assert!(
        (left_of(cx, "drag1") - f32::from(second.left())).abs() < 0.01,
        "the tab stays in its slot"
    );
    release(cx, pointer);
    assert!(tabs.moves.borrow().is_empty());
}

/// The dragged tab keeps the focus it had at the press, its kept state going
/// with it: Right on the bar then makes the tab after its new place current.
/// Kept by index, the focus would stay at the place the tab left, the last
/// one, where Right does nothing.
#[gpui::test]
fn the_focus_goes_with_a_dragged_tab(cx: &mut TestAppContext) {
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    focus_next(cx);
    repaint(cx);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    let at = second.center();
    press(cx, at);
    let pointer = point(at.x - first.size.width, at.y);
    drag_to(cx, pointer);
    release(cx, pointer);
    after(cx, slide_ms() as u64);
    assert_eq!(*tabs.order.borrow(), vec!["drag1", "drag0"]);
    assert_eq!(tabs.selected.get(), 0);
    activate_key(cx, "right");
    assert_eq!(tabs.selected.get(), 1);
}

/// The dragged tab stays at the pointer in the very frame that lays the bar
/// elsewhere. Read from the slot of the frame before, its place would move
/// with the bar for that frame.
#[gpui::test]
fn a_dragged_tab_stays_at_the_pointer_where_the_bar_moves(cx: &mut TestAppContext) {
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    let at = second.center();
    press(cx, at);
    drag_to(cx, point(at.x - px(20.0), at.y));
    let drawn = left_of(cx, "drag1");
    tabs.inset.set(16.0);
    repaint(cx);
    let moved = left_of(cx, "drag0") - f32::from(first.left());
    assert!((moved - 16.0).abs() < 0.01, "precondition: {moved}");
    let now = left_of(cx, "drag1");
    assert!((now - drawn).abs() < 0.01, "at {now}, was at {drawn}");
}

/// The last tab dragged to the front keeps the focus when the tab now last
/// is closed: Right makes the tab after it current. Were the kept state cut
/// by its number, the front tab's, the highest, would go in the closed
/// tab's place and the focus with it, and Right would do nothing.
#[gpui::test]
fn the_focus_survives_a_tab_closed_after_a_drag(cx: &mut TestAppContext) {
    let tabs = Tabs::of(&["drag0", "drag1", "drag2"]);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    focus_next(cx);
    repaint(cx);
    let (first, last) = (bounds(cx, "drag0"), bounds(cx, "drag2"));
    let at = last.center();
    press(cx, at);
    let pointer = point(at.x - (last.left() - first.left()), at.y);
    drag_to(cx, pointer);
    release(cx, pointer);
    after(cx, slide_ms() as u64);
    assert_eq!(*tabs.order.borrow(), vec!["drag2", "drag0", "drag1"]);
    assert_eq!(tabs.selected.get(), 0);
    tabs.order.borrow_mut().pop();
    repaint(cx);
    activate_key(cx, "right");
    assert_eq!(tabs.selected.get(), 1);
}

/// An application that does not move its tab ends the drag: every tab in its
/// slot, and the next move asks for nothing. Kept, the drag would ask for
/// the same move at every step.
#[gpui::test]
fn a_move_the_application_does_not_make_ends_the_drag(cx: &mut TestAppContext) {
    let tabs = Tabs::new(false);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    let at = second.center();
    press(cx, at);
    drag_to(cx, point(at.x - first.size.width, at.y));
    drag_to(cx, point(at.x - first.size.width - px(2.0), at.y));
    assert_eq!(*tabs.moves.borrow(), vec![(1, 0)]);
    assert!((left_of(cx, "drag0") - f32::from(first.left())).abs() < 0.01);
    assert!((left_of(cx, "drag1") - f32::from(second.left())).abs() < 0.01);
}

/// A tab closed or added while another is dragged ends the drag: every tab
/// in its slot, and the pointer moved on with the button held moves none.
/// Kept, the drag would go on with slots that are no longer the bar's.
#[gpui::test]
fn a_tab_closed_or_added_under_a_drag_ends_it(cx: &mut TestAppContext) {
    for added in [false, true] {
        let tabs = Tabs::of(&["drag0", "drag1", "drag2"]);
        let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
        let second = bounds(cx, "drag1");
        let at = second.center();
        press(cx, at);
        drag_to(cx, point(at.x - px(20.0), at.y));
        assert!(
            (left_of(cx, "drag1") - f32::from(second.left()) + 20.0).abs() < 0.01,
            "precondition: dragged"
        );
        if added {
            tabs.order.borrow_mut().push("drag3");
        } else {
            tabs.order.borrow_mut().pop();
        }
        repaint(cx);
        for back in [0.0, f32::from(second.size.width)] {
            drag_to(cx, point(at.x - px(20.0 + back), at.y));
            assert!(
                (left_of(cx, "drag1") - f32::from(second.left())).abs() < 0.01,
                "added {added}: in its slot, the pointer {back} on"
            );
        }
        assert!(tabs.moves.borrow().is_empty(), "added {added}");
        release(cx, at);
    }
}

/// A release the window never heard, seen as a move without the button,
/// releases the tab: it slides into its slot and follows the pointer no
/// more.
#[gpui::test]
fn a_move_without_the_button_releases_the_tab(cx: &mut TestAppContext) {
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let second = bounds(cx, "drag1");
    let at = second.center();
    press(cx, at);
    drag_to(cx, point(at.x - px(20.0), at.y));
    for back in [22.0, f32::from(second.size.width)] {
        cx.simulate_mouse_move(
            point(at.x - px(back), at.y),
            None::<MouseButton>,
            Modifiers::default(),
        );
        repaint(cx);
        after(cx, slide_ms() as u64);
        assert!(
            (left_of(cx, "drag1") - f32::from(second.left())).abs() < 0.01,
            "in its slot, the pointer {back} away"
        );
    }
    assert!(tabs.moves.borrow().is_empty());
}

/// One fast move past two neighbours swaps the tab with each in turn, a
/// move told for each, and every tab ends in its slot.
#[gpui::test]
fn a_fast_move_swaps_past_every_tab_on_its_way(cx: &mut TestAppContext) {
    let tabs = Tabs::of(&["drag0", "drag1", "drag2"]);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, last) = (bounds(cx, "drag0"), bounds(cx, "drag2"));
    let at = first.center();
    press(cx, at);
    let pointer = point(at.x + (last.right() - first.right()), at.y);
    drag_to(cx, pointer);
    assert_eq!(*tabs.moves.borrow(), vec![(0, 1), (1, 2)]);
    assert_eq!(*tabs.order.borrow(), vec!["drag1", "drag2", "drag0"]);
    assert_eq!(tabs.selected.get(), 2, "the current tab moved with it");
    release(cx, pointer);
    after(cx, slide_ms() as u64);
    let [one, two, three] = ["drag1", "drag2", "drag0"].map(|name| bounds(cx, name));
    for (left, slot) in [
        (one.left(), first.left()),
        (two.left(), one.right()),
        (three.right(), last.right()),
    ] {
        assert!(
            (f32::from(left) - f32::from(slot)).abs() <= 1.0,
            "{one:?}, {two:?}, {three:?}"
        );
    }
}

/// Right to left the next tab lies to the left: the first one dragged left
/// swaps with the second and ends in the second's old place. Read left to
/// right, the bar would look for a tab before the first.
#[gpui::test]
fn right_to_left_a_drag_to_the_left_goes_to_the_next_tab(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    assert!(second.left() < first.left(), "precondition: right to left");
    let at = first.center();
    press(cx, at);
    let pointer = point(at.x - (first.left() - second.left()), at.y);
    drag_to(cx, pointer);
    assert_eq!(*tabs.moves.borrow(), vec![(0, 1)]);
    release(cx, pointer);
    after(cx, slide_ms() as u64);
    let drawn = left_of(cx, "drag0");
    assert!(
        (drawn - f32::from(second.left())).abs() <= 1.0,
        "in the second's place: {drawn}"
    );
}

/// In a strip scrolled to its last tab a drag swaps that tab by the places
/// the tabs are seen at, and the strip stays where it is: the current
/// tab's new index scrolls nothing.
#[gpui::test]
fn a_drag_in_a_scrolled_strip_leaves_the_strip(cx: &mut TestAppContext) {
    let tabs = Tabs {
        // Less than the five tabs' 400.
        wide: Some(240.0),
        ..Tabs::of(&["drag0", "drag1", "drag2", "drag3", "drag4"])
    };
    tabs.selected.set(4);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    repaint(cx);
    repaint(cx);
    let bar = bounds(cx, "native-tab-bar");
    let (zero, before, last) = (
        bounds(cx, "drag0"),
        bounds(cx, "drag3"),
        bounds(cx, "drag4"),
    );
    assert!(zero.left() < bar.left(), "precondition: scrolled");
    let seen = tabs.seen.borrow()[4].expect("the bar told what the strip shows");
    assert!(seen.size.width > px(4.0), "precondition: {seen:?}");
    let at = seen.center();
    press(cx, at);
    let pointer = point(at.x - (last.left() - before.center().x) - px(2.0), at.y);
    drag_to(cx, pointer);
    assert_eq!(*tabs.moves.borrow(), vec![(4, 3)]);
    repaint(cx);
    assert!(
        (left_of(cx, "drag0") - f32::from(zero.left())).abs() < 0.01,
        "the strip stays"
    );
    release(cx, pointer);
    after(cx, slide_ms() as u64);
    let place = left_of(cx, "drag4") - left_of(cx, "drag0");
    let slot = f32::from(before.left()) - f32::from(zero.left());
    assert!((place - slot).abs() <= 1.0, "at {place}, its slot {slot}");
}

/// The dragged tab is cut at the strip's end, as the tabs in their slots
/// are: dragged far past the bar, no part of it shows. gpui's own `deferred`
/// drops the strip's mask, so it would be drawn over what stands beside the
/// bar.
#[gpui::test]
fn a_dragged_tab_is_cut_at_the_strips_end(cx: &mut TestAppContext) {
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let bar = bounds(cx, "native-tab-bar");
    let second = bounds(cx, "drag1");
    let at = second.center();
    press(cx, at);
    drag_to(cx, point(at.x + bar.size.width, at.y));
    assert!(
        left_of(cx, "drag1") >= f32::from(bar.right()),
        "past the bar: {}",
        left_of(cx, "drag1")
    );
    let seen = tabs.seen.borrow()[1].expect("the bar told what the strip shows");
    assert_eq!(seen.size.width, px(0.0), "none of it shows: {seen:?}");
}

/// K976: under `QTabBar`'s rules a left press makes its tab current before
/// the release on a bar no drag moves too, a move onto another tab before
/// the release keeps it, the release hands no click of its own, and a
/// middle or a right press chooses none. Chosen by the click, the tab would
/// become current at a release on it alone, and here not at all.
#[gpui::test]
fn under_qtabbar_a_press_makes_the_tab_current_on_every_bar(cx: &mut TestAppContext) {
    let tabs = Tabs {
        movable: false,
        ..Tabs::new(true)
    };
    let cx = drag_window(cx, Preset::KdeBreeze, &tabs);
    let (first, second) = (bounds(cx, "drag0").center(), bounds(cx, "drag1").center());
    for button in [MouseButton::Middle, MouseButton::Right] {
        cx.simulate_mouse_down(second, button, Modifiers::default());
        cx.simulate_mouse_up(second, button, Modifiers::default());
        repaint(cx);
        assert!(tabs.clicks.borrow().is_empty(), "{button:?}");
    }
    press(cx, second);
    assert_eq!(*tabs.clicks.borrow(), vec![1], "at the press");
    drag_to(cx, first);
    release(cx, first);
    assert_eq!(*tabs.clicks.borrow(), vec![1], "moved off and released");
    press(cx, first);
    release(cx, first);
    assert_eq!(*tabs.clicks.borrow(), vec![1, 0], "one click a press");
}

/// A press and a release on the tab already selected: under `QTabBar`'s
/// rules, on a movable bar or not, no click is handed, as the docs of
/// `TabBar::on_click` say; under a theme that states none, one is.
#[gpui::test]
fn a_click_on_the_selected_tab_is_handed_where_the_release_chooses(cx: &mut TestAppContext) {
    let cases: [(Preset, bool, &[usize]); 3] = [
        (Preset::KdeBreeze, false, &[]),
        (Preset::KdeBreeze, true, &[]),
        (Preset::Material3, false, &[0]),
    ];
    for (preset, movable, clicks) in cases {
        let tabs = Tabs {
            movable,
            ..Tabs::new(true)
        };
        let cx = drag_window(cx, preset, &tabs);
        let first = bounds(cx, "drag0").center();
        press(cx, first);
        release(cx, first);
        assert_eq!(
            tabs.clicks.borrow().as_slice(),
            clicks,
            "{preset:?}, {movable}"
        );
    }
}

/// A theme that states no `QTabBar` interaction keeps the click: the tab
/// becomes current at the release on it, and not where the pointer left it
/// before.
#[gpui::test]
fn without_qtabbars_rules_the_release_makes_the_tab_current(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(r.tab.interaction, None, "precondition");
    let tabs = Tabs {
        movable: false,
        ..Tabs::new(true)
    };
    let cx = drag_window(cx, Preset::Material3, &tabs);
    let (first, second) = (bounds(cx, "drag0").center(), bounds(cx, "drag1").center());
    press(cx, second);
    drag_to(cx, first);
    release(cx, first);
    assert!(tabs.clicks.borrow().is_empty(), "released on another tab");
    press(cx, second);
    assert!(tabs.clicks.borrow().is_empty(), "not at the press");
    release(cx, second);
    assert_eq!(*tabs.clicks.borrow(), vec![1], "at the release");
}

/// Under a theme whose tabs state no `QTabBar` interaction a drag moves
/// nothing, and a press chooses at its release, as every tab there does.
#[gpui::test]
fn a_drag_moves_nothing_without_qtabbars_rules(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    assert_eq!(r.tab.interaction, None, "precondition");
    let tabs = Tabs::new(true);
    let cx = drag_window(cx, Preset::Material3, &tabs);
    let (first, second) = (bounds(cx, "drag0"), bounds(cx, "drag1"));
    let at = second.center();
    press(cx, at);
    assert_eq!(tabs.selected.get(), 0, "not at the press");
    let pointer = point(at.x - first.size.width, at.y);
    drag_to(cx, pointer);
    assert!((left_of(cx, "drag1") - f32::from(second.left())).abs() < 0.01);
    release(cx, pointer);
    assert!(tabs.moves.borrow().is_empty());
}
