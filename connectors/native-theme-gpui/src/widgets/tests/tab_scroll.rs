//! The tab bar's scroll buttons under `tab.layout` `QTabBar` and their step
//! and hold under `tab.interaction` `QTabBar` (kde-more.md K815, K1000,
//! K1001); under `tab.layout` `GtkNotebook` their look and place and the
//! whole tabs between them (gnome-black-box.md GN-77), and under
//! `tab.interaction` `GtkNotebook` their press, the notebook's keys and
//! wheel, and the strip's motion (GN-81).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{Modifiers, MouseButton};

use super::*;
use crate::widgets::tab_bar::TAB_STRIP_SELECTOR;
use crate::widgets::tab_bar::scroll::{
    Anchor, Paging, SCROLL_ARROW_SELECTOR, SCROLL_BACK_SELECTOR, SCROLL_FORWARD_SELECTOR, Strip,
    page_step,
};

/// Eight tabs 100 wide side by side, in a strip 268 wide scrolled
/// `scrolled` from its start: 800 of tabs, so the strip scrolls 532 at
/// most.
fn strip(scrolled: f32) -> Strip {
    Strip {
        spans: (0..8u8)
            .map(|ix| (f32::from(ix) * 100.0, f32::from(ix) * 100.0 + 100.0))
            .collect(),
        scrolled,
        view: 268.0,
        end: 532.0,
    }
}

/// K1001: a press forward brings the next tab hidden in part to end at the
/// strip's end, first by what it is hidden, then a tab a press, the last
/// tab to the strip's end; a press back brings the tab before the strip's
/// start to 8 from its leading edge under `QTabBar`, to the edge itself
/// under gpui's own reveal, and the first tab to the start; the buttons at
/// the ends are disabled.
#[test]
fn a_strip_steps_as_qtabbars_buttons_say() {
    let qt = Some(8.0);
    assert_eq!(strip(0.0).step(true, qt), 32.0, "the tab hidden in part");
    assert_eq!(strip(32.0).step(true, qt), 132.0, "then a tab a press");
    assert_eq!(strip(432.0).step(true, qt), 532.0, "the last tab: the end");
    assert_eq!(strip(532.0).step(true, qt), 532.0, "at the end");
    assert_eq!(strip(132.0).step(false, qt), 92.0, "back: tab 1 at 8");
    assert_eq!(
        strip(92.0).step(false, qt),
        0.0,
        "back: the first tab, the start"
    );
    assert_eq!(strip(532.0).step(false, qt), 492.0, "back from the end");
    assert_eq!(
        strip(132.0).step(false, None),
        100.0,
        "gpui's reveal: at the edge"
    );
    assert!(
        !strip(0.0).can_scroll(false),
        "the back button at the start"
    );
    assert!(strip(0.0).can_scroll(true));
    assert!(
        !strip(532.0).can_scroll(true),
        "the forward button at the end"
    );
    assert!(strip(532.0).can_scroll(false));
}

/// A window of kde-breeze's light theme, `edit` applied, drawing a bar of
/// [`TAB_NAMES`]' eight tabs across the harness's 200px column, its scroll
/// tracked by `handle`, settled so that its scroll buttons stand.
fn scrolled_tab_window<'a>(
    cx: &'a mut TestAppContext,
    handle: &gpui::ScrollHandle,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> &'a mut VisualTestContext {
    let handle = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .track_scroll(&handle)
                .into_any_element()
        }),
    );
    redraw(cx);
    repaint(cx);
    cx
}

/// A left press and release at the centre of `selector`.
fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
}

/// `ms` milliseconds on, the tasks they wake run and the window drawn.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

/// K815, K1000: where the tabs do not fit, two buttons `tab.scroll_button`'s
/// width wide stand at the bar's trailing end, as high as the bar, the
/// forward one at the end over the back one's last column, and the strip
/// ends 1 before them; where the tabs fit, there are none.
#[gpui::test]
fn an_overflowing_bar_lays_qts_scroll_buttons(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let part = r.tab.scroll_button(native_theme::WidgetState::NONE);
    let width = part.min_size[0];
    assert!(width.is_some(), "kde-breeze states the button's width");
    let Some(width) = width else {
        return;
    };
    {
        let handle = gpui::ScrollHandle::new();
        let cx = scrolled_tab_window(cx, &handle, |_| {});
        let bar = bounds(cx, "native-tab-bar");
        let strip = bounds(cx, TAB_STRIP_SELECTOR);
        let back = bounds(cx, SCROLL_BACK_SELECTOR);
        let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
        for (b, which) in [(back, "back"), (forward, "forward")] {
            assert!(
                near(f32::from(b.size.width), width),
                "{which}: {:?} wide",
                b.size.width
            );
            assert!(
                near(f32::from(b.size.height), f32::from(bar.size.height)),
                "{which}: as high as the bar"
            );
        }
        assert!(near(f32::from(forward.right()), f32::from(bar.right())));
        assert!(
            near(f32::from(forward.left() - back.left()), width - 1.0),
            "the forward button over the back one's last column"
        );
        assert!(
            near(f32::from(strip.right()) + 1.0, f32::from(back.left())),
            "the strip ends 1 before the buttons"
        );
    }
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .child(Tab::new("One"))
                .child(Tab::new("Two"))
                .into_any_element()
        }),
    );
    redraw(cx);
    repaint(cx);
    assert!(
        cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_none()
            && cx.debug_bounds(SCROLL_BACK_SELECTOR).is_none(),
        "tabs that fit: no buttons"
    );
}

/// K1001: under `QTabBar`, a press forward ends the tab the strip's end
/// cuts at that end; a press back puts the tab before the strip's start 8
/// from its leading edge, or the strip at its start.
#[gpui::test]
fn a_press_on_a_scroll_button_steps_as_qtabbar(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let cx = scrolled_tab_window(cx, &handle, |_| {});
    let strip = bounds(cx, TAB_STRIP_SELECTOR);
    let cut = TAB_NAMES
        .into_iter()
        .find(|&name| {
            let tab = bounds(cx, name);
            tab.left() < strip.right() && tab.right() > strip.right()
        })
        .or_else(|| {
            TAB_NAMES
                .into_iter()
                .find(|&name| bounds(cx, name).left() >= strip.right())
        });
    assert!(cut.is_some(), "a tab past the strip's end");
    let Some(cut) = cut else {
        return;
    };
    click(cx, SCROLL_FORWARD_SELECTOR);
    assert!(
        near(f32::from(bounds(cx, cut).right()), f32::from(strip.right())),
        "forward: {cut} ends at the strip's end"
    );
    assert!(handle.offset().x < px(0.), "the strip scrolled");
    click(cx, SCROLL_BACK_SELECTOR);
    let at_eight = TAB_NAMES.into_iter().any(|name| {
        near(
            f32::from(bounds(cx, name).left()),
            f32::from(strip.left()) + 8.0,
        )
    });
    assert!(
        handle.offset().x == px(0.) || at_eight,
        "back: a tab 8 in, or the strip at its start ({:?})",
        handle.offset()
    );
}

/// K1000, K1001: under `QTabBar` a held button steps at the press, again
/// 300 ms after it and every 100 ms after that, until the button comes up.
#[gpui::test]
fn a_held_scroll_button_repeats_after_300_ms_every_100(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let cx = scrolled_tab_window(cx, &handle, |_| {});
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    let offset = |handle: &gpui::ScrollHandle| f32::from(handle.offset().x);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    let first = offset(&handle);
    assert!(first < 0.0, "a step at the press");
    after(cx, 299);
    assert!(near(offset(&handle), first), "no repeat before 300 ms");
    after(cx, 1);
    let second = offset(&handle);
    assert!(second < first, "the first repeat at 300 ms");
    after(cx, 99);
    assert!(near(offset(&handle), second), "none before 100 ms more");
    after(cx, 1);
    let third = offset(&handle);
    assert!(third < second, "the next 100 ms after");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    after(cx, 1000);
    assert!(near(offset(&handle), third), "the release ended the repeat");
}

/// A release on a held button that a layer painted over it takes for
/// itself (stopping its propagation, the layer not occluding the button,
/// so the press reached it) still ends the button's repeat.
#[gpui::test]
fn a_release_another_element_takes_ends_the_repeat(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            div()
                .relative()
                .child(
                    TabBar::new("t")
                        .w_full()
                        .children(
                            TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())),
                        )
                        .track_scroll(&tracked),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .debug_selector(|| "catcher".into())
                        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    repaint(cx);
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    let layer = bounds(cx, "catcher");
    assert!(
        layer.contains(&at),
        "precondition: the layer over the button"
    );
    let offset = |handle: &gpui::ScrollHandle| f32::from(handle.offset().x);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(offset(&handle) < 0.0, "a step at the press");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    let released = offset(&handle);
    after(cx, 1000);
    assert!(
        near(offset(&handle), released),
        "the release the catcher took ended the repeat"
    );
}

/// Under `tab.layout` `QTabBar` with no `tab.interaction`, the buttons stand
/// and a press reveals a tab as gpui does, the one before the strip's start
/// at its leading edge; a held button does not repeat.
#[gpui::test]
fn without_qtabbars_rules_a_press_reveals_as_gpui(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let cx = scrolled_tab_window(cx, &handle, |r| r.tab.interaction = None);
    let strip = bounds(cx, TAB_STRIP_SELECTOR);
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    let first = f32::from(handle.offset().x);
    assert!(first < 0.0, "a step at the press");
    after(cx, 1000);
    assert!(
        near(f32::from(handle.offset().x), first),
        "a held button does not repeat"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    click(cx, SCROLL_FORWARD_SELECTOR);
    click(cx, SCROLL_BACK_SELECTOR);
    let at_edge = TAB_NAMES
        .into_iter()
        .any(|name| near(f32::from(bounds(cx, name).left()), f32::from(strip.left())));
    assert!(at_edge, "back: a tab at the strip's leading edge");
}

/// Right to left the buttons stand at the bar's left end, the forward one
/// at the end, and a press forward ends the next tab the strip's left edge
/// cuts at that edge.
#[gpui::test]
fn right_to_left_the_scroll_buttons_stand_at_the_left(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let handle = gpui::ScrollHandle::new();
    let cx = scrolled_tab_window(cx, &handle, |_| {});
    let bar = bounds(cx, "native-tab-bar");
    let strip = bounds(cx, TAB_STRIP_SELECTOR);
    let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
    let back = bounds(cx, SCROLL_BACK_SELECTOR);
    assert!(near(f32::from(forward.left()), f32::from(bar.left())));
    assert!(back.left() > forward.left(), "the back one right of it");
    assert!(
        near(f32::from(strip.left()) - 1.0, f32::from(back.right())),
        "the strip starts 1 right of the buttons"
    );
    let cut = TAB_NAMES.into_iter().find(|&name| {
        let tab = bounds(cx, name);
        tab.left() < strip.left() && tab.right() > strip.left()
    });
    assert!(cut.is_some(), "a tab the strip's left edge cuts");
    let Some(cut) = cut else {
        return;
    };
    click(cx, SCROLL_FORWARD_SELECTOR);
    assert!(
        near(f32::from(bounds(cx, cut).left()), f32::from(strip.left())),
        "forward: {cut} ends at the strip's left edge"
    );
}

/// Right to left a bar opens with its first tab at the right edge where the
/// current tab, the second, shows from there, the scroll buttons taking
/// their room at the left; and a bar turned round while it stands begins at
/// its first tab again, either way.
#[gpui::test]
fn a_bar_begins_at_its_first_tab_in_either_direction(cx: &mut TestAppContext) {
    use gpui_base::LayoutDirection;
    cx.update(|cx| LayoutDirection::Rtl.set_global(cx));
    let handle = gpui::ScrollHandle::new();
    let tracked = handle.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let bar = TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(1)
                .track_scroll(&tracked);
            div().flex_none().w(px(300.)).child(bar).into_any_element()
        }),
    );
    let mut settle = |cx: &mut VisualTestContext| {
        for _ in 0..3 {
            repaint(cx);
            cx.update(|window, cx| window.simulate_next_frame(cx));
        }
        redraw(cx);
    };
    for direction in [
        LayoutDirection::Rtl,
        LayoutDirection::Ltr,
        LayoutDirection::Rtl,
    ] {
        cx.update(|_, cx| direction.set_global(cx));
        settle(cx);
        let strip = bounds(cx, TAB_STRIP_SELECTOR);
        let [first, second] = [TAB_NAMES[0], TAB_NAMES[1]].map(|name| bounds(cx, name));
        assert!(
            handle.max_offset().x > px(0.) && second.size.width * 2. < strip.size.width,
            "precondition: the tabs overflow, the second in view from the start"
        );
        let [at, edge] = if direction.is_rtl() {
            [first.right(), strip.right()]
        } else {
            [first.left(), strip.left()]
        };
        assert!(
            near(f32::from(at), f32::from(edge)),
            "{direction:?}: the first tab from {at:?}, the strip from {edge:?}"
        );
    }
}

/// The tabs a press moved stay where it left them: frames that change
/// nothing keep the strip's scroll.
#[gpui::test]
fn a_frame_after_a_step_keeps_the_strip_where_it_is(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let cx = scrolled_tab_window(cx, &handle, |_| {});
    click(cx, SCROLL_FORWARD_SELECTOR);
    let stepped = handle.offset();
    repaint(cx);
    repaint(cx);
    assert_eq!(handle.offset(), stepped, "the strip stayed");
}

/// The first sideways scroll over the strip stays where it left it: no
/// frame after it takes the strip's width for a changed one and brings the
/// current tab back.
#[gpui::test]
fn a_sideways_scroll_over_the_strip_stays(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let cx = scrolled_tab_window(cx, &handle, |_| {});
    assert_eq!(handle.offset().x, px(0.), "precondition: at the start");
    let at = bounds(cx, TAB_STRIP_SELECTOR).center();
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-40.), px(0.))),
        ..Default::default()
    });
    redraw(cx);
    let scrolled = handle.offset();
    assert!(scrolled.x < px(0.), "the wheel moved no strip");
    repaint(cx);
    repaint(cx);
    assert_eq!(handle.offset(), scrolled, "the strip jumped back");
}

/// A bar made narrower by its place alone, its owner drawing nothing anew
/// for it, shows its current tab again in the frame it asks for itself.
#[gpui::test]
fn a_narrower_bar_shows_its_current_tab_unasked(cx: &mut TestAppContext) {
    let handle = gpui::ScrollHandle::new();
    let width = Rc::new(Cell::new(1200.));
    let (tracked, laid) = (handle.clone(), width.clone());
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let bar = TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(7)
                .track_scroll(&tracked);
            div()
                .flex_none()
                .w(px(laid.get()))
                .child(bar)
                .into_any_element()
        }),
    );
    redraw(cx);
    repaint(cx);
    width.set(180.);
    // The frame of the change, and the one the bar asks for.
    repaint(cx);
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    let (tab, strip) = (bounds(cx, "tab7"), bounds(cx, TAB_STRIP_SELECTOR));
    assert!(
        tab.right() <= strip.right() + px(0.5),
        "the current tab ends at {:?}, past the strip's end {:?}",
        tab.right(),
        strip.right()
    );
}

/// GN-77, GN-81a: the back button while the first tab is current cannot
/// page, so it is insensitive: under the pointer and pressed it takes none
/// of the fills an enabled button takes.
#[gpui::test]
fn the_notebooks_back_button_at_the_start_does_not_light(cx: &mut TestAppContext) {
    let cx = notebook_window(cx);
    assert_eq!(
        button_lights(cx, SCROLL_BACK_SELECTOR),
        [false, false],
        "no hovered or pressed fill on the back button at the start"
    );
}

/// The fills adwaita's light theme states for an enabled scroll button
/// under the pointer and pressed.
fn lit_fills() -> [Option<gpui::Hsla>; 2] {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let fill = |at| crate::fill_color(&r.tab.scroll_button(at));
    let lit = [
        fill(native_theme::WidgetState::HOVER),
        fill(native_theme::WidgetState::PRESSED),
    ];
    assert!(
        lit.iter().all(Option::is_some),
        "precondition: adwaita states the enabled button's fills"
    );
    lit
}

/// Whether the scroll button `selector` takes one of [`lit_fills`] with
/// the pointer over it, and then pressed; released after.
fn button_lights(cx: &mut VisualTestContext, selector: &'static str) -> [bool; 2] {
    let lit = lit_fills();
    let button = bounds(cx, selector);
    let filled = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let box_ = button.scale(window.scale_factor());
            super::scene_read::scene_quads(window).into_iter().any(|q| {
                lit.contains(&q.background.as_solid())
                    && near(q.bounds.origin.x.0, box_.origin.x.0)
                    && near(q.bounds.size.width.0, box_.size.width.0)
            })
        })
    };
    cx.simulate_mouse_move(button.center(), None, Modifiers::default());
    redraw(cx);
    let hovered = filled(cx);
    cx.simulate_mouse_down(button.center(), MouseButton::Left, Modifiers::default());
    redraw(cx);
    let pressed = filled(cx);
    cx.simulate_mouse_up(button.center(), MouseButton::Left, Modifiers::default());
    redraw(cx);
    [hovered, pressed]
}

/// GN-81a: a notebook with no handler that makes a tab current pages by no
/// press, so both its buttons are insensitive.
#[gpui::test]
fn a_notebook_without_a_handler_draws_its_buttons_disabled(cx: &mut TestAppContext) {
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .into_any_element()
        }),
    );
    settle(cx);
    assert_eq!(
        button_lights(cx, SCROLL_FORWARD_SELECTOR),
        [false, false],
        "no hovered or pressed fill on the forward button"
    );
}

/// Tabs closed while a notebook's strip is held at its trailing end: the
/// strip is held to the last tab left, and where those left fit, the
/// buttons go and every tab shows.
#[gpui::test]
fn closing_tabs_past_a_notebooks_held_end_lays_the_tabs_left(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(TAB_NAMES.len()));
    let selected = Rc::new(Cell::new(TAB_NAMES.len() - 1));
    let (tabs, current) = (count.clone(), selected.clone());
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            TabBar::new("t")
                .w_full()
                .children(
                    TAB_NAMES
                        .into_iter()
                        .take(tabs.get())
                        .map(|name| Tab::new(name).debug_selector(|| name.into())),
                )
                .selected_index(current.get())
                .on_click(|_, _, _| {})
                .into_any_element()
        }),
    );
    settle(cx);
    settle(cx);
    let held = shown_names(cx);
    assert!(
        held.last() == TAB_NAMES.last() && !held.contains(&TAB_NAMES[0]),
        "precondition: the strip held at its trailing end: {held:?}"
    );
    // A tab before the first shown made current holds the strip to it at
    // its leading end.
    let first = TAB_NAMES
        .iter()
        .position(|name| held.first() == Some(name))
        .unwrap_or_default();
    let lead = first.saturating_sub(1);
    selected.set(lead);
    settle(cx);
    settle(cx);
    let led = shown_names(cx);
    assert_eq!(
        led.first(),
        TAB_NAMES.get(lead),
        "precondition: the strip held at its leading end: {led:?}"
    );
    count.set(2);
    selected.set(1);
    settle(cx);
    settle(cx);
    assert!(
        cx.debug_bounds(SCROLL_BACK_SELECTOR).is_none()
            && cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_none(),
        "the buttons gone once the tabs left fit"
    );
    assert_eq!(shown_names(cx), TAB_NAMES[..2], "both tabs left shown");
}

/// An adwaita window, `edit` applied, of a bar of the first `count` of
/// [`TAB_NAMES`], `selected` current, with a handler that changes nothing,
/// settled.
fn counted_notebook<'a>(
    cx: &'a mut TestAppContext,
    count: &Rc<Cell<usize>>,
    selected: &Rc<Cell<usize>>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> &'a mut VisualTestContext {
    let (tabs, current) = (count.clone(), selected.clone());
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            TabBar::new("t")
                .w_full()
                .children(
                    TAB_NAMES
                        .into_iter()
                        .take(tabs.get())
                        .map(|name| Tab::new(name).debug_selector(|| name.into())),
                )
                .selected_index(current.get())
                .on_click(|_, _, _| {})
                .into_any_element()
        }),
    );
    settle(cx);
    settle(cx);
    cx
}

/// Review 34's sequence (a): with `tab.interaction` unstated, the strip
/// scrolled by the buttons to its end, then back once, so held to a tab
/// at its leading end past the second, the current tab 0 throughout; cut
/// to two tabs, the strip lays both and the buttons go (without
/// `Paging::within` it lays none and stays stuck).
#[gpui::test]
fn a_notebook_cut_below_its_leading_tab_lays_the_tabs_left(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(TAB_NAMES.len()));
    let selected = Rc::new(Cell::new(0));
    let cx = counted_notebook(cx, &count, &selected, |r| r.tab.interaction = None);
    for _ in 0..TAB_NAMES.len() {
        click(cx, SCROLL_FORWARD_SELECTOR);
        settle(cx);
    }
    assert_eq!(
        shown_names(cx).last(),
        TAB_NAMES.last(),
        "precondition: the strip at its end"
    );
    click(cx, SCROLL_BACK_SELECTOR);
    settle(cx);
    settle(cx);
    let first = shown_names(cx)
        .first()
        .and_then(|name| TAB_NAMES.iter().position(|n| n == name));
    assert!(
        first.is_some_and(|first| first >= 2),
        "precondition: held to a tab past the second: {first:?}"
    );
    count.set(2);
    settle(cx);
    settle(cx);
    settle(cx);
    assert!(
        cx.debug_bounds(SCROLL_BACK_SELECTOR).is_none()
            && cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_none(),
        "the buttons gone once the tabs left fit"
    );
    assert_eq!(shown_names(cx), TAB_NAMES[..2], "both tabs left shown");
}

/// Review w7's MUST 2, review 34's sequence (b), under `tab.interaction`
/// `GtkNotebook`: a bar of n tabs of which k fit between the buttons, n =
/// 2k − 1; the last made current holds the strip at its trailing end, the
/// first one shown then made current moves nothing; the tabs after it
/// closed, the k left fit: the buttons go and every tab shows (without
/// `Paging::within` the stale anchor keeps both buttons over them).
#[gpui::test]
fn a_notebook_cut_after_its_shown_current_tab_drops_its_buttons(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(TAB_NAMES.len()));
    let selected = Rc::new(Cell::new(0));
    let cx = counted_notebook(cx, &count, &selected, |_| {});
    let fit = shown_names(cx).len();
    assert!(
        (2..TAB_NAMES.len()).contains(&fit) && 2 * fit - 1 <= TAB_NAMES.len(),
        "precondition: {fit} tabs fit"
    );
    let n = 2 * fit - 1;
    count.set(n);
    selected.set(n - 1);
    settle(cx);
    settle(cx);
    let held = shown_names(cx);
    assert!(
        held.last() == TAB_NAMES.get(n - 1) && held.len() == fit,
        "precondition: held at the trailing end: {held:?}"
    );
    let first = n - fit;
    assert_eq!(held.first(), TAB_NAMES.get(first), "precondition");
    selected.set(first);
    settle(cx);
    settle(cx);
    assert_eq!(
        shown_names(cx),
        held,
        "precondition: a shown tab moves nothing"
    );
    count.set(first + 1);
    settle(cx);
    settle(cx);
    settle(cx);
    assert!(
        cx.debug_bounds(SCROLL_BACK_SELECTOR).is_none()
            && cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_none(),
        "the buttons gone once the tabs left fit"
    );
    assert_eq!(shown_names(cx), TAB_NAMES[..=first], "every tab left shown");
}

/// gnome-black-box.md GN-82a to GN-82c: a held notebook arrow with the
/// pointer moved off it keeps its pressed look and its repeat runs on
/// unchanged; the release off the arrow ends the repeat and steps no page.
#[gpui::test]
fn a_held_notebook_arrow_left_by_the_pointer_repeats_on_pressed(cx: &mut TestAppContext) {
    let [_, pressed] = lit_fills();
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    let button = bounds(cx, SCROLL_FORWARD_SELECTOR);
    let off = point(button.center().x, button.bottom() + px(60.));
    assert!(
        !button.contains(&off),
        "precondition: the point lies off the arrow"
    );
    cx.simulate_mouse_down(button.center(), MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(*chosen.borrow(), [1], "the step at the press");
    cx.simulate_mouse_move(off, Some(MouseButton::Left), Modifiers::default());
    redraw(cx);
    let lit = |cx: &mut VisualTestContext| {
        let button = bounds(cx, SCROLL_FORWARD_SELECTOR);
        cx.update(|window, _| {
            let box_ = button.scale(window.scale_factor());
            super::scene_read::scene_quads(window).into_iter().any(|q| {
                q.background.as_solid() == pressed
                    && near(q.bounds.origin.x.0, box_.origin.x.0)
                    && near(q.bounds.size.width.0, box_.size.width.0)
            })
        })
    };
    assert!(
        lit(cx),
        "the pressed look kept with the pointer off the arrow"
    );
    after(cx, 500);
    assert_eq!(*chosen.borrow(), [1, 2], "the repeat runs on at 500 ms");
    after(cx, 250);
    assert_eq!(*chosen.borrow(), [1, 2, 3], "and 250 ms after");
    assert!(lit(cx), "still pressed while held off the arrow");
    cx.simulate_mouse_up(off, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(
        *chosen.borrow(),
        [1, 2, 3],
        "the release off the arrow steps no page"
    );
    after(cx, 1000);
    assert_eq!(*chosen.borrow(), [1, 2, 3], "the release ended the repeat");
    assert!(!lit(cx), "the pressed look gone after the release");
}

/// Review 34's MINOR 1: a held notebook arrow repeats no more once the bar
/// turns disabled, or once the theme states no notebook's press
/// (`tab.interaction` unstated); and a repeat steps within the tabs the
/// bar holds at that step: cut so the current tab is its last, the next
/// step there is none.
#[gpui::test]
fn a_held_notebook_arrow_ends_with_its_press_and_steps_within_the_tabs_left(
    base: &mut TestAppContext,
) {
    for case in ["disabled", "no interaction", "cut"] {
        let mut app = base.clone();
        let count = Rc::new(Cell::new(TAB_NAMES.len()));
        let selected = Rc::new(Cell::new(if case == "cut" { 5 } else { 0 }));
        let disabled = Rc::new(Cell::new(false));
        let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
        let (tabs, now, off, seen) = (
            count.clone(),
            selected.clone(),
            disabled.clone(),
            chosen.clone(),
        );
        let cx = window_with_resolved(
            &mut app,
            Preset::Adwaita,
            ThemeContext::light(),
            |_| {},
            Box::new(move |_, _| {
                let (now, seen) = (now.clone(), seen.clone());
                TabBar::new("t")
                    .w_full()
                    .children(
                        TAB_NAMES
                            .into_iter()
                            .take(tabs.get())
                            .map(|name| Tab::new(name).debug_selector(|| name.into())),
                    )
                    .selected_index(now.get())
                    .disabled(off.get())
                    .on_click(move |ix, _, _| {
                        now.set(*ix);
                        seen.borrow_mut().push(*ix);
                    })
                    .into_any_element()
            }),
        );
        settle(cx);
        settle(cx);
        let first = selected.get() + 1;
        let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        redraw(cx);
        assert_eq!(*chosen.borrow(), [first], "{case}: the step at the press");
        match case {
            "disabled" => disabled.set(true),
            "no interaction" => {
                let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
                r.tab.interaction = None;
                let applied = cx.update(|_, cx| crate::apply(&r, cx));
                assert_eq!(applied, Ok(()), "the theme maps");
            }
            _ => count.set(first + 1),
        }
        settle(cx);
        if case == "cut" {
            assert!(
                cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_some(),
                "precondition: the cut strip still pages"
            );
        }
        after(cx, 1000);
        assert_eq!(*chosen.borrow(), [first], "{case}: no step after it");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        redraw(cx);
    }
}

/// A held notebook button whose strip stops paging, here as the bar is
/// widened until its tabs fit, repeats no more.
#[gpui::test]
fn a_held_notebook_button_stops_once_its_strip_stops_paging(cx: &mut TestAppContext) {
    let width = Rc::new(Cell::new(200.0_f32));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let (wide, seen) = (width.clone(), chosen.clone());
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let seen = seen.clone();
            TabBar::new("t")
                .w(px(wide.get()))
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .on_click(move |ix, _, _| seen.borrow_mut().push(*ix))
                .into_any_element()
        }),
    );
    settle(cx);
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(*chosen.borrow(), [1], "precondition: the step at the press");
    width.set(2000.0);
    settle(cx);
    assert!(
        cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_none(),
        "precondition: the buttons gone"
    );
    after(cx, 1000);
    assert_eq!(
        *chosen.borrow(),
        [1],
        "no repeat once the strip stopped paging"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
}

/// Without `tab.interaction` `GtkNotebook` a notebook's keys are
/// gpui-base's `Tabs`', which move the focus and make no tab current.
#[gpui::test]
fn without_a_notebooks_rule_its_keys_choose_no_tab(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |r| r.tab.interaction = None);
    focus_next(cx);
    repaint(cx);
    for key in [
        "right",
        "left",
        "end",
        "home",
        "ctrl-pagedown",
        "ctrl-pageup",
    ] {
        cx.simulate_keystrokes(key);
        repaint(cx);
        assert!(chosen.borrow().is_empty(), "{key}: no tab made current");
    }
}

/// GN-77: the notebook's arrow is laid at the size `tab.scroll_arrow`
/// states, adwaita stating no stroke and no mark for it, so gpui-component's
/// chevron stands for it.
/// The size is patched to 20, not gpui-component's own 16, so a chevron
/// laid at its own size fails.
#[gpui::test]
fn the_notebooks_arrow_takes_the_stated_size(cx: &mut TestAppContext) {
    use native_theme::{IconPatch, TabRule, ThemePatch};
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let arrow = r.tab.scroll_arrow(native_theme::WidgetState::NONE);
    assert!(
        arrow.stated.contains(native_theme::IconStated::SIZE),
        "precondition: adwaita states the arrow's size"
    );
    let size = 20.0;
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        move |r| {
            r.apply_patch(
                &ThemePatch::new().tab(TabRule::new().scroll_arrow(IconPatch::new().size(size))),
            );
        },
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .on_click(|_, _, _| {})
                .into_any_element()
        }),
    );
    settle(cx);
    settle(cx);
    let laid = bounds(cx, SCROLL_ARROW_SELECTOR);
    assert!(
        near(f32::from(laid.size.width), size) && near(f32::from(laid.size.height), size),
        "the arrow {:?}, stated {size}",
        laid.size
    );
}

/// Review 34's S2: a `tab.bar` stroke whose bottom is a paint gpui cannot
/// draw as one colour (a gradient of no stops) leaves the bar to
/// gpui-component's, under `tab.layout` `QTabBar` (kde-breeze) and
/// `GtkNotebook` (adwaita), as any look gpui cannot draw (`BarLine::of`).
#[gpui::test]
fn an_undrawable_bar_line_leaves_the_bar_to_gpui_component(base: &mut TestAppContext) {
    use native_theme::{
        BlendMode, Paint, PaintLayer, PartPatch, Stroke, StrokeAlign, StrokeSide, TabRule,
        ThemePatch,
    };
    let gradient = Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 90.0,
        stops: Vec::new().into(),
        blend: BlendMode::Normal,
    }]);
    let side = |paint: Paint| StrokeSide { width: 1.0, paint };
    let stroke = Stroke::sides(
        side(Paint::None),
        side(Paint::None),
        side(gradient),
        side(Paint::None),
        StrokeAlign::default(),
    );
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        for undrawable in [false, true] {
            let stroke = stroke.clone();
            let mut app = base.clone();
            let cx = window_with_resolved(
                &mut app,
                preset,
                ThemeContext::light(),
                move |r| {
                    if undrawable {
                        r.apply_patch(
                            &ThemePatch::new()
                                .tab(TabRule::new().bar(PartPatch::new().stroke(stroke))),
                        );
                    }
                },
                Box::new(|_, _| {
                    TabBar::new("t")
                        .w_full()
                        .children(
                            TAB_NAMES
                                .into_iter()
                                .take(2)
                                .map(|name| Tab::new(name).debug_selector(|| name.into())),
                        )
                        .selected_index(0)
                        .into_any_element()
                }),
            );
            settle(cx);
            assert_eq!(
                cx.debug_bounds("native-tab-bar").is_some(),
                !undrawable,
                "{preset:?}, undrawable {undrawable}: the connector's bar"
            );
            assert!(
                cx.debug_bounds(TAB_NAMES[0]).is_some(),
                "{preset:?}, undrawable {undrawable}: the tabs drawn"
            );
        }
    }
}

/// Review 34's S2: under any other layout a notebook's paging is
/// forgotten. With `tab.interaction` unstated, adwaita's strip scrolled by
/// its buttons to its end, the current tab 0 kept; kde-breeze installed
/// and adwaita again, the strip starts from its first tab.
#[gpui::test]
fn another_layout_forgets_a_notebooks_paging(cx: &mut TestAppContext) {
    let count = Rc::new(Cell::new(TAB_NAMES.len()));
    let selected = Rc::new(Cell::new(0));
    let cx = counted_notebook(cx, &count, &selected, |r| r.tab.interaction = None);
    for _ in 0..TAB_NAMES.len() {
        click(cx, SCROLL_FORWARD_SELECTOR);
        settle(cx);
    }
    assert_eq!(
        shown_names(cx).last(),
        TAB_NAMES.last(),
        "precondition: the strip at its end"
    );
    let install = |cx: &mut VisualTestContext, preset: Preset| {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        r.tab.interaction = None;
        let applied = cx.update(|_, cx| crate::apply(&r, cx));
        assert_eq!(applied, Ok(()), "{preset:?} maps");
        cx.update(|window, _| window.refresh());
        settle(cx);
        settle(cx);
    };
    assert_eq!(
        preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
            .tab
            .layout,
        Some(native_theme::TabLayout::QTabBar),
        "precondition: kde-breeze lays a QTabBar"
    );
    install(cx, Preset::KdeBreeze);
    install(cx, Preset::Adwaita);
    assert_eq!(
        shown_names(cx).first(),
        TAB_NAMES.first(),
        "the strip from its first tab again"
    );
}

/// Ruling R-1 refined (2026-12-26 07:35): the notebook's arrows are core's
/// icons for `IconRole::NavBack` and `NavForward` in the chosen set
/// (`native_theme::icons::icon_name(role, set)`), as egui and iced draw
/// them, not gpui-component's chevrons: Material's `arrow_back` and
/// `arrow_forward`, Lucide's `chevron-left` and `chevron-right`, each
/// drawn at the left and the right end.
#[gpui::test]
fn the_notebooks_arrows_are_cores_nav_back_and_forward_of_the_set(cx: &mut TestAppContext) {
    use native_theme::icons::IconSet;
    for (set, back, forward) in [
        (
            IconSet::Material,
            "native-tab-arrow-arrow_back",
            "native-tab-arrow-arrow_forward",
        ),
        (
            IconSet::Lucide,
            "native-tab-arrow-chevron-left",
            "native-tab-arrow-chevron-right",
        ),
    ] {
        let mut app = cx.clone();
        let cx = notebook_window_edited(&mut app, &ThemeContext::light(), |r| {
            r.icons.set = set;
        });
        let (left, right) = (cx.debug_bounds(back), cx.debug_bounds(forward));
        let back_button = bounds(cx, SCROLL_BACK_SELECTOR);
        let forward_button = bounds(cx, SCROLL_FORWARD_SELECTOR);
        assert!(
            left.is_some_and(|b| back_button.contains(&b.center()))
                && right.is_some_and(|b| forward_button.contains(&b.center())),
            "{set:?}: {back} {left:?} in {back_button:?}, {forward} {right:?} in {forward_button:?}"
        );
    }
}

/// Review 36's S1: a set whose NavBack and NavForward are raster icons (SF
/// Symbols', Segoe Fluent's, `IconData::Rgba`) has them drawn as their
/// images, as iced and egui draw them, not left out. The arrows loaded
/// under Material are swapped for a 2 x 2 image, as such a set would give
/// them, and the bar drawn again: each image lies in its button.
#[gpui::test]
fn the_notebooks_arrows_of_a_raster_set_are_drawn(cx: &mut TestAppContext) {
    use crate::widgets::tab_bar::scroll::{ArrowIcon, NavArrows};
    use native_theme::icons::{IconData, IconSet};
    let cx = notebook_window_edited(cx, &ThemeContext::light(), |r| {
        r.icons.set = IconSet::Material;
    });
    let raster = IconData::rgba(2, 2, [255u8, 0, 0, 255].repeat(4));
    let icon = raster.and_then(ArrowIcon::of);
    assert!(
        matches!(icon, Some(ArrowIcon::Raster(_))),
        "an RGBA icon is an image"
    );
    cx.update(|_, cx| {
        for held in cx.default_global::<NavArrows>().0.values_mut() {
            *held = icon.clone();
        }
    });
    redraw(cx);
    repaint(cx);
    let back = cx.debug_bounds("native-tab-arrow-arrow_back");
    let forward = cx.debug_bounds("native-tab-arrow-arrow_forward");
    let back_button = bounds(cx, SCROLL_BACK_SELECTOR);
    let forward_button = bounds(cx, SCROLL_FORWARD_SELECTOR);
    for (arrow, button, what) in [
        (back, back_button, "back"),
        (forward, forward_button, "forward"),
    ] {
        assert!(
            arrow.is_some_and(|b| button.contains(&b.center()) && f32::from(b.size.width) > 0.0),
            "the {what} image {arrow:?} in {button:?}"
        );
        // Review 37a A MINOR 1: the image is painted, a sprite in the button
        // (GPUI Fast alone gives a test the scene's images).
        #[cfg(feature = "gpui-fast")]
        {
            let painted = cx.update(|window, _| {
                let button = button.scale(window.scale_factor());
                scene_read::scene_images(window)
                    .into_iter()
                    .any(|(image, opacity)| opacity > 0.0 && button.contains(&image.center()))
            });
            assert!(painted, "the {what} image painted in its button");
        }
    }
}

/// Review 36's MINOR 2: the arrows' cache holds the theme shown alone: each
/// install counts as a theme of its own (`theme_shown`), and the arrows of
/// the one before are dropped when the new one's are loaded, so the cache
/// does not grow with every install (an OS change under `watch`).
#[gpui::test]
fn the_notebooks_arrow_cache_keeps_the_theme_shown_alone(cx: &mut TestAppContext) {
    use crate::widgets::tab_bar::scroll::NavArrows;
    let cx = notebook_window_edited(cx, &ThemeContext::light(), |_| {});
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    for install in 0..3 {
        let applied = cx.update(|_, cx| crate::apply(&r, cx));
        assert_eq!(applied, Ok(()), "install {install}: the theme maps");
        redraw(cx);
        repaint(cx);
        let (shown, keys) = cx.update(|_, cx| {
            let shown = crate::widgets::frame::theme_shown(cx);
            let keys: Vec<_> = cx
                .try_global::<NavArrows>()
                .map(|arrows| arrows.0.keys().map(|key| key.0).collect())
                .unwrap_or_default();
            (shown, keys)
        });
        assert!(
            !keys.is_empty() && keys.iter().all(|key| *key == shown),
            "install {install}: the cache holds {keys:?}, the theme shown is {shown:?}"
        );
    }
}

/// GN-77: adwaita's notebook arrow is the window text (#000006 at 0.8 /
/// #ffffff) at rest, hovered and pressed, and the disabled one the same
/// under an opacity 0.3 (`tab.scroll_arrow(DISABLED)`), light and dark, on
/// an enabled bar and a disabled one.
#[test]
fn the_notebooks_arrow_takes_its_stated_colour_and_disabled_opacity() {
    use crate::widgets::tab_bar::scroll::ButtonsLook;
    for (ctx, ink) in [
        (ThemeContext::light(), gpui::rgba(0x0000_06cc)),
        (ThemeContext::dark(), gpui::rgba(0xffff_ffff)),
    ] {
        let r = preset_resolved(Preset::Adwaita, &ctx);
        let ink = gpui::Hsla::from(ink);
        let faded = gpui::Hsla {
            a: ink.a * 0.3,
            ..ink
        };
        for disabled in [false, true] {
            let look = ButtonsLook::of(&r, disabled);
            let colours = look.map(|look| look.colours);
            let want = if disabled {
                [Some(faded); 4]
            } else {
                [Some(ink), Some(ink), Some(ink), Some(faded)]
            };
            let same_all = colours.is_some_and(|colours| {
                colours
                    .iter()
                    .zip(want)
                    .all(|(got, want)| match (got, want) {
                        (Some(g), Some(w)) => super::button::same(*g, w),
                        _ => false,
                    })
            });
            assert!(same_all, "{ctx:?}, disabled {disabled}: {colours:?}");
        }
    }
}

/// Review 35's S4 (GN-77): the arrows as drawn, light: the forward one at
/// rest in the window text (#000006 at 0.8), the back one at the strip's
/// start (its end) at 0.3 of that, and on a disabled bar both at 0.3 of it.
/// GPUI Fast alone, whose scene a test reads an SVG's sprite from.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_notebooks_arrows_are_drawn_in_their_stated_colours(cx: &mut TestAppContext) {
    let ink = gpui::Hsla::from(gpui::rgba(0x0000_06cc));
    let faded = gpui::Hsla {
        a: ink.a * 0.3,
        ..ink
    };
    let drawn = |cx: &mut VisualTestContext, selector: &'static str| -> Vec<gpui::Hsla> {
        let b = bounds(cx, selector);
        cx.update(|window, _| {
            let b = b.scale(window.scale_factor());
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(_, c)| c)
                .collect()
        })
    };
    let all_in = |colours: &[gpui::Hsla], want: gpui::Hsla| {
        !colours.is_empty() && colours.iter().all(|c| super::button::same(*c, want))
    };
    let mut app = cx.clone();
    let enabled = notebook_window(&mut app);
    let (back, forward) = (
        drawn(enabled, SCROLL_BACK_SELECTOR),
        drawn(enabled, SCROLL_FORWARD_SELECTOR),
    );
    assert!(
        all_in(&forward, ink),
        "the forward arrow at rest: {forward:?}"
    );
    assert!(all_in(&back, faded), "the back arrow at its end: {back:?}");
    let disabled = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .disabled(true)
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .on_click(|_, _, _| {})
                .into_any_element()
        }),
    );
    redraw(disabled);
    redraw(disabled);
    redraw(disabled);
    repaint(disabled);
    for selector in [SCROLL_BACK_SELECTOR, SCROLL_FORWARD_SELECTOR] {
        let colours = drawn(disabled, selector);
        assert!(
            all_in(&colours, faded),
            "a disabled bar's {selector}: {colours:?}"
        );
    }
}

/// GN-77, GN-80: a bar whose tabs overflowed and then fit once it is
/// widened drops its scroll buttons and lays the bar's padding at its sides
/// again, the first tab from the leading padding `tab.bar` states.
#[gpui::test]
fn a_widened_notebook_drops_its_buttons_and_lays_its_padding_again(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let [_, _, _, lead] = crate::padding_of(&r.tab.bar(native_theme::WidgetState::NONE));
    let width = Rc::new(Cell::new(200.0_f32));
    let wide = width.clone();
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            TabBar::new("t")
                .w(px(wide.get()))
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .into_any_element()
        }),
    );
    let settle = |cx: &mut VisualTestContext| {
        redraw(cx);
        redraw(cx);
        redraw(cx);
        repaint(cx);
    };
    settle(cx);
    assert!(
        cx.debug_bounds(SCROLL_BACK_SELECTOR).is_some(),
        "precondition: the tabs overflow 200"
    );
    width.set(2000.0);
    repaint(cx);
    settle(cx);
    assert!(
        cx.debug_bounds(SCROLL_BACK_SELECTOR).is_none()
            && cx.debug_bounds(SCROLL_FORWARD_SELECTOR).is_none(),
        "the buttons gone once the tabs fit"
    );
    let bar = bounds(cx, "native-tab-bar");
    let first = bounds(cx, TAB_NAMES[0]);
    assert!(
        near(
            f32::from(first.left()),
            f32::from(bar.left()) + lead.unwrap_or(0.0)
        ),
        "the first tab from the bar's leading padding {lead:?}: {first:?}, {bar:?}"
    );
    assert_eq!(shown_tabs(cx).len(), TAB_NAMES.len(), "every tab shown");
}

/// A window of adwaita's light theme (`tab.layout` `GtkNotebook`) drawing
/// a bar of [`TAB_NAMES`]' eight tabs across the harness's 200px column,
/// the first current and a handler that changes nothing, so the buttons
/// take presses, settled: the buttons come in the frame after the one that
/// finds the tabs overflowing, and the row's height may change in the one
/// after that (`tab_bar::scroll::paging_probe`).
fn notebook_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    notebook_window_in(cx, &ThemeContext::light())
}

/// [`notebook_window`] under adwaita's theme for `context`.
fn notebook_window_in<'a>(
    cx: &'a mut TestAppContext,
    context: &ThemeContext,
) -> &'a mut VisualTestContext {
    notebook_window_edited(cx, context, |_| {})
}

/// [`notebook_window_in`] under adwaita's theme for `context` as `edit`
/// changes it.
fn notebook_window_edited<'a>(
    cx: &'a mut TestAppContext,
    context: &ThemeContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> &'a mut VisualTestContext {
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        context.clone(),
        edit,
        Box::new(|_, _| {
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(0)
                .on_click(|_, _, _| {})
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    redraw(cx);
    repaint(cx);
    cx
}

/// The tabs of [`notebook_window`]'s bar in view: those laid out whose top
/// lies above the strip's bottom, the rest wrapped to rows under it.
fn shown_tabs(cx: &mut VisualTestContext) -> Vec<(&'static str, Bounds<Pixels>)> {
    let strip = bounds(cx, TAB_STRIP_SELECTOR);
    TAB_NAMES
        .into_iter()
        .filter_map(|name| cx.debug_bounds(name).map(|tab| (name, tab)))
        .filter(|(_, tab)| f32::from(tab.top()) < f32::from(strip.bottom()) - 1e-3)
        .collect()
}

/// GN-77, `TabLayout::GtkNotebook`: an overflowing bar lays one scroll
/// button at each end, `tab.scroll_button`'s width wide and the bar's full
/// height, the back one at the leading end, the bar's padding laid at
/// neither; between them only whole tabs show, from the first, the first
/// running 1 under the back button and the last, the tabs widened to share
/// the room, 1 under the forward one; the rest are out of view.
#[gpui::test]
fn an_overflowing_notebook_shows_whole_tabs_between_a_button_at_each_end(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(
        r.tab.layout,
        Some(native_theme::TabLayout::GtkNotebook),
        "precondition: adwaita lays GTK's notebook"
    );
    let width = r
        .tab
        .scroll_button(native_theme::WidgetState::NONE)
        .min_size[0];
    assert!(width.is_some(), "adwaita states the button's width");
    let Some(width) = width else {
        return;
    };
    let cx = notebook_window(cx);
    let bar = bounds(cx, "native-tab-bar");
    let back = bounds(cx, SCROLL_BACK_SELECTOR);
    let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
    for (b, which) in [(back, "back"), (forward, "forward")] {
        assert!(
            near(f32::from(b.size.width), width),
            "{which}: {:?} wide",
            b.size.width
        );
        assert!(
            near(f32::from(b.top()), f32::from(bar.top()))
                && near(f32::from(b.bottom()), f32::from(bar.bottom())),
            "{which}: the bar's full height"
        );
    }
    assert!(
        near(f32::from(back.left()), f32::from(bar.left())),
        "the back button at the bar's leading edge, no padding before it"
    );
    assert!(
        near(f32::from(forward.right()), f32::from(bar.right())),
        "the forward button at the bar's trailing edge, no padding after it"
    );
    let shown = shown_tabs(cx);
    assert!(
        !shown.is_empty() && shown.len() < TAB_NAMES.len(),
        "some tabs shown, not all: {shown:?}"
    );
    let names: Vec<&str> = shown.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        TAB_NAMES[..shown.len()].to_vec(),
        "the strip at its start"
    );
    let (Some((_, first)), Some((_, last))) = (shown.first(), shown.last()) else {
        return;
    };
    assert!(
        near(f32::from(first.left()), f32::from(back.right()) - 1.0),
        "the first tab 1 under the back button: {first:?}, {back:?}"
    );
    assert!(
        near(f32::from(last.right()), f32::from(forward.left()) + 1.0),
        "the last tab widened to 1 under the forward button: {last:?}, {forward:?}"
    );
    for (name, tab) in &shown {
        assert!(
            f32::from(tab.left()) >= f32::from(back.right()) - 1.0 - 1e-3
                && f32::from(tab.right()) <= f32::from(forward.left()) + 1.0 + 1e-3,
            "{name}: whole, between the buttons"
        );
    }
}

/// GN-77: right to left the back button stands at the bar's right end and
/// the forward one at its left, the first tab 1 under the back one.
#[gpui::test]
fn right_to_left_the_notebooks_back_button_stands_at_the_right(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let cx = notebook_window(cx);
    let bar = bounds(cx, "native-tab-bar");
    let back = bounds(cx, SCROLL_BACK_SELECTOR);
    let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
    assert!(near(f32::from(back.right()), f32::from(bar.right())));
    assert!(near(f32::from(forward.left()), f32::from(bar.left())));
    let first = shown_tabs(cx)
        .into_iter()
        .find(|(name, _)| *name == TAB_NAMES[0]);
    assert!(first.is_some(), "the first tab shown");
    if let Some((_, first)) = first {
        assert!(
            near(f32::from(first.right()), f32::from(back.left()) + 1.0),
            "the first tab 1 under the back button: {first:?}, {back:?}"
        );
    }
}

/// GN-77: the forward button of a strip at its start, which can scroll, is
/// filled over its whole box, square, under the pointer as
/// `tab.scroll_button(HOVER)` states and pressed as `PRESSED` does, in
/// light and dark; at rest it has no fill.
#[gpui::test]
fn the_notebooks_forward_button_lights_under_the_pointer(cx: &mut TestAppContext) {
    for dark in [false, true] {
        let context = if dark {
            ThemeContext::dark()
        } else {
            ThemeContext::light()
        };
        let r = preset_resolved(Preset::Adwaita, &context);
        let fill = |at| crate::fill_color(&r.tab.scroll_button(at));
        let fills = (
            fill(native_theme::WidgetState::HOVER),
            fill(native_theme::WidgetState::PRESSED),
        );
        assert!(
            fills.0.is_some() && fills.1.is_some(),
            "adwaita states the hovered and pressed button's fills (dark {dark})"
        );
        let (Some(hovered), Some(pressed)) = fills else {
            return;
        };
        let cx = notebook_window_in(cx, &context);
        let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
        let filled = |cx: &mut VisualTestContext, colour: gpui::Hsla| {
            cx.update(|window, _| {
                let box_ = forward.scale(window.scale_factor());
                super::scene_read::scene_quads(window).into_iter().any(|q| {
                    q.background.as_solid() == Some(colour)
                        && near(q.bounds.origin.x.0, box_.origin.x.0)
                        && near(q.bounds.origin.y.0, box_.origin.y.0)
                        && near(q.bounds.size.width.0, box_.size.width.0)
                        && near(q.bounds.size.height.0, box_.size.height.0)
                        && q.corner_radii.top_left.0 == 0.0
                        && q.corner_radii.top_right.0 == 0.0
                        && q.corner_radii.bottom_right.0 == 0.0
                        && q.corner_radii.bottom_left.0 == 0.0
                })
            })
        };
        assert!(!filled(cx, hovered), "no fill at rest (dark {dark})");
        cx.simulate_mouse_move(forward.center(), None, Modifiers::default());
        redraw(cx);
        assert!(
            filled(cx, hovered),
            "the hovered fill over the button (dark {dark})"
        );
        cx.simulate_mouse_down(forward.center(), MouseButton::Left, Modifiers::default());
        redraw(cx);
        assert!(
            filled(cx, pressed),
            "the pressed fill over the button (dark {dark})"
        );
        cx.simulate_mouse_up(forward.center(), MouseButton::Left, Modifiers::default());
        redraw(cx);
    }
}

/// A window of adwaita's light theme (`tab.layout` and `tab.interaction`
/// `GtkNotebook`), `edit` applied, drawing a notebook of [`TAB_NAMES`]'
/// eight tabs across the harness's 200px column, the tab `selected` holds
/// current; a tab the bar makes current is stored there and pushed onto
/// `chosen`. Settled ([`settle`]).
fn paging_window<'a>(
    cx: &'a mut TestAppContext,
    selected: &Rc<Cell<usize>>,
    chosen: &Rc<RefCell<Vec<usize>>>,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> &'a mut VisualTestContext {
    let (selected, chosen) = (selected.clone(), chosen.clone());
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            let (now, chosen) = (selected.clone(), chosen.clone());
            TabBar::new("t")
                .w_full()
                .children(TAB_NAMES.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(selected.get())
                .on_click(move |ix, _, _| {
                    now.set(*ix);
                    chosen.borrow_mut().push(*ix);
                })
                .into_any_element()
        }),
    );
    settle(cx);
    cx
}

/// Frames enough for a notebook's strip to settle: its buttons, its row's
/// height and the tabs it shows are each read after the frame that lays
/// them (`tab_bar::scroll::paging_probe`), and a current tab it does not
/// show yet is followed once they are (`Paging::follow`). Each frame paints
/// anew, as the page reads `Rc`s gpui is not told of ([`repaint`]).
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        repaint(cx);
    }
}

/// The names of the tabs [`shown_tabs`] gives, in tab order.
fn shown_names(cx: &mut VisualTestContext) -> Vec<&'static str> {
    shown_tabs(cx).into_iter().map(|(name, _)| name).collect()
}

/// Whether `names` are whole tabs side by side in tab order, none left out
/// between them.
fn side_by_side(names: &[&str]) -> bool {
    let at: Vec<Option<usize>> = names
        .iter()
        .map(|name| TAB_NAMES.iter().position(|tab| tab == name))
        .collect();
    !at.is_empty()
        && at.windows(2).all(|pair| match pair {
            [Some(a), Some(b)] => *b == a + 1,
            _ => false,
        })
        && at.iter().all(Option::is_some)
}

/// A press and a release of `button` at the centre of `selector`, the
/// window drawn after it.
fn click_with(cx: &mut VisualTestContext, selector: &'static str, button: MouseButton) {
    let at = bounds(cx, selector).center();
    cx.simulate_mouse_down(at, button, Modifiers::default());
    cx.simulate_mouse_up(at, button, Modifiers::default());
    redraw(cx);
}

/// A left press on the notebook's forward button (`forward`) or its back
/// one makes the next or the previous tab current, never going round, the
/// next or the previous step as [`page_step`] gives it.
#[test]
fn a_notebook_steps_one_tab_and_never_goes_round() {
    assert_eq!(page_step(0, 8, true), Some(1));
    assert_eq!(page_step(5, 8, false), Some(4));
    assert_eq!(page_step(0, 8, false), None, "back from the first tab");
    assert_eq!(page_step(7, 8, true), None, "forward from the last tab");
    assert_eq!(page_step(0, 0, true), None, "no tabs");
}

/// `TabLayout::GtkNotebook`, "The strip's motion" (GN-81a): a new current
/// tab the strip shows moves nothing; one before the first shown holds the
/// strip to it at its leading end, one past the last at its trailing end;
/// until the strip has been read since it moved, it waits, and a strip that
/// is not paging does not move.
#[test]
fn a_notebooks_strip_follows_only_a_hidden_current_tab() {
    let shown = Paging {
        shown: true,
        seen: Some((2, 5)),
        anchor: Anchor::Lead(2),
        followed: Some(2),
        ..Paging::default()
    };
    let kept = shown.follow(4, 8);
    assert_eq!(kept.anchor, Anchor::Lead(2), "tab 4 shown: no motion");
    assert_eq!(kept.seen, Some((2, 5)));
    assert_eq!(kept.followed, Some(4));
    let forward = shown.follow(6, 8);
    assert_eq!(forward.anchor, Anchor::Trail(6), "tab 6 in at the end");
    assert_eq!(forward.seen, None, "read again once laid");
    let back = shown.follow(1, 8);
    assert_eq!(back.anchor, Anchor::Lead(1), "tab 1 in at the start");
    let unread = Paging {
        seen: None,
        ..shown
    };
    assert_eq!(unread.follow(6, 8), unread, "waits for the strip's read");
    let flat = Paging::default();
    assert_eq!(flat.follow(6, 8), flat, "no paging: no motion");
    assert_eq!(shown.follow(8, 8), shown, "no such tab");
}

/// GN-81a, `TabInteraction::GtkNotebook`: a left press on the forward
/// button makes the next tab current at the press, before the release, and
/// one on the back button the previous tab; at the first tab the back
/// button, at the last the forward one, changes no tab, so nothing goes
/// round.
#[gpui::test]
fn a_press_on_a_notebooks_arrow_steps_one_tab_at_the_press(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(
        r.tab.interaction,
        Some(native_theme::TabInteraction::GtkNotebook),
        "precondition: adwaita answers as GTK's notebook"
    );
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    click(cx, SCROLL_BACK_SELECTOR);
    assert!(
        chosen.borrow().is_empty(),
        "the back button at the first tab"
    );
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    assert_eq!(*chosen.borrow(), [1], "forward: the next tab, at the press");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    click(cx, SCROLL_BACK_SELECTOR);
    assert_eq!(*chosen.borrow(), [1, 0], "back: the previous tab");
    let last = TAB_NAMES.len() - 1;
    selected.set(last);
    settle(cx);
    chosen.borrow_mut().clear();
    click(cx, SCROLL_FORWARD_SELECTOR);
    assert!(
        chosen.borrow().is_empty(),
        "the forward button at the last tab: no going round"
    );
    click(cx, SCROLL_BACK_SELECTOR);
    assert_eq!(*chosen.borrow(), [last - 1]);
}

/// GN-81b: a held left press on the forward button steps at the press,
/// again 500 ms after it and then every 250 ms, until the release; held
/// near the last tab it stops there.
#[gpui::test]
fn a_held_notebook_arrow_repeats_after_500_ms_then_every_250(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(*chosen.borrow(), [1], "the first step at the press");
    after(cx, 499);
    assert_eq!(*chosen.borrow(), [1], "no repeat before 500 ms");
    after(cx, 1);
    assert_eq!(*chosen.borrow(), [1, 2], "the first repeat at 500 ms");
    after(cx, 249);
    assert_eq!(*chosen.borrow(), [1, 2], "none before 250 ms more");
    after(cx, 1);
    assert_eq!(*chosen.borrow(), [1, 2, 3], "the next 250 ms after");
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    after(cx, 1000);
    assert_eq!(*chosen.borrow(), [1, 2, 3], "the release ended the repeat");

    selected.set(5);
    settle(cx);
    chosen.borrow_mut().clear();
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    after(cx, 500);
    after(cx, 1000);
    assert_eq!(*chosen.borrow(), [6, 7], "the repeat stops at the last tab");
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
}

/// GN-81a, GN-81c: every press on a scroll button gives the focus to the
/// notebook on its current tab, the new one where the press made one
/// current, and shows no ring: after a left press forward Right makes the
/// tab after the new one current; after a left press on the disabled back
/// button, and after a middle press, which changes no tab, Right makes the
/// tab after the first current.
#[gpui::test]
fn a_press_on_a_notebooks_arrow_gives_the_notebook_the_focus(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    assert!(!anything_focused(cx), "precondition: no focus");
    click(cx, SCROLL_FORWARD_SELECTOR);
    assert_eq!(*chosen.borrow(), [1]);
    assert!(
        cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
            .is_none(),
        "no ring after a press"
    );
    cx.simulate_keystrokes("right");
    repaint(cx);
    assert_eq!(*chosen.borrow(), [1, 2], "the focus on the new current tab");

    for (selector, button, what) in [
        (
            SCROLL_BACK_SELECTOR,
            MouseButton::Left,
            "the disabled back button",
        ),
        (
            SCROLL_FORWARD_SELECTOR,
            MouseButton::Middle,
            "a middle press",
        ),
    ] {
        let selected = Rc::new(Cell::new(0));
        let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
        let cx = paging_window(cx, &selected, &chosen, |_| {});
        assert!(!anything_focused(cx), "{what}: precondition, no focus");
        click_with(cx, selector, button);
        assert!(chosen.borrow().is_empty(), "{what}: no tab made current");
        cx.simulate_keystrokes("right");
        repaint(cx);
        assert_eq!(*chosen.borrow(), [1], "{what}: the focus on the first tab");
    }
}

/// GN-81c: a right press on the forward button makes the last tab current
/// at once, on the back button the first; on a disabled button nothing.
#[gpui::test]
fn a_right_press_on_a_notebooks_arrow_makes_an_end_tab_current(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    let last = TAB_NAMES.len() - 1;
    click_with(cx, SCROLL_BACK_SELECTOR, MouseButton::Right);
    assert!(
        chosen.borrow().is_empty(),
        "the back button at the first tab"
    );
    click_with(cx, SCROLL_FORWARD_SELECTOR, MouseButton::Right);
    assert_eq!(*chosen.borrow(), [last], "forward: the last tab at once");
    click_with(cx, SCROLL_FORWARD_SELECTOR, MouseButton::Right);
    assert_eq!(
        *chosen.borrow(),
        [last],
        "the forward button at the last tab"
    );
    click_with(cx, SCROLL_BACK_SELECTOR, MouseButton::Right);
    assert_eq!(*chosen.borrow(), [last, 0], "back: the first tab at once");
}

/// Each of `steps`' keys pressed in turn, the window drawn after it, and
/// the tab it names the last one `chosen` holds.
fn press_keys(
    cx: &mut VisualTestContext,
    chosen: &Rc<RefCell<Vec<usize>>>,
    steps: &[(&str, usize)],
) {
    for &(key, tab) in steps {
        cx.simulate_keystrokes(key);
        repaint(cx);
        assert_eq!(chosen.borrow().last().copied(), Some(tab), "{key}");
    }
}

/// GN-81e: with the focus on the notebook, Left and Right make the previous
/// and the next tab current and go round at the ends, Control with Page Up
/// and Page Down the same in tab order, Home the first tab and End the
/// last; right to left Left and Right are swapped, Page Up and Page Down
/// are not.
#[gpui::test]
fn the_notebooks_keys_change_the_current_tab_and_go_round(cx: &mut TestAppContext) {
    let last = TAB_NAMES.len() - 1;
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    focus_next(cx);
    repaint(cx);
    press_keys(
        cx,
        &chosen,
        &[
            ("left", last),
            ("right", 0),
            ("right", 1),
            ("end", last),
            ("home", 0),
            ("ctrl-pageup", last),
            ("ctrl-pagedown", 0),
            ("ctrl-pagedown", 1),
        ],
    );

    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    focus_next(cx);
    repaint(cx);
    press_keys(
        cx,
        &chosen,
        &[
            ("left", 1),
            ("right", 0),
            ("right", last),
            ("ctrl-pagedown", 0),
            ("ctrl-pageup", last),
        ],
    );
}

/// GN-81d: the wheel over a notebook's tabs, up, down and sideways, makes
/// no tab current and moves no strip.
#[gpui::test]
fn the_wheel_over_a_notebook_chooses_no_tab_and_moves_no_strip(cx: &mut TestAppContext) {
    use gpui::ScrollDelta::Lines;
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    let start = shown_names(cx);
    let at = bounds(cx, TAB_STRIP_SELECTOR).center();
    for delta in [
        Lines(point(0., -3.)),
        Lines(point(0., 3.)),
        Lines(point(-3., 0.)),
        Lines(point(3., 0.)),
    ] {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta,
            ..Default::default()
        });
        cx.run_until_parked();
        repaint(cx);
    }
    assert!(chosen.borrow().is_empty(), "no tab made current");
    assert_eq!(shown_names(cx), start, "the strip stayed");
}

/// `TabLayout::GtkNotebook`, "The strip's motion" (GN-81a, GN-81f): a new
/// current tab the strip shows moves nothing; the next one past the last
/// shown moves it by whole tabs, as far as puts that tab in the trailing
/// slot, in the frame that draws it; the last tab made current shows the
/// strip's last tabs, the first and the last of them 1 under the buttons;
/// a tab before the first shown comes in at the leading slot; the first
/// tab made current shows the strip's first tabs.
#[gpui::test]
fn the_notebooks_strip_moves_by_whole_tabs_to_show_a_hidden_current_tab(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    let start = shown_names(cx);
    let n = start.len();
    assert!(
        !start.is_empty() && n < TAB_NAMES.len(),
        "precondition: some tabs shown, not all: {start:?}"
    );
    assert_eq!(start, TAB_NAMES[..n].to_vec(), "the strip at its start");
    for to in 1..n {
        click(cx, SCROLL_FORWARD_SELECTOR);
        assert_eq!(selected.get(), to);
        assert_eq!(shown_names(cx), start, "tab {to} was shown: no motion");
    }
    click(cx, SCROLL_FORWARD_SELECTOR);
    assert_eq!(selected.get(), n);
    let moved = shown_names(cx);
    assert_eq!(
        moved.last(),
        Some(&TAB_NAMES[n]),
        "the new tab in the trailing slot, in the frame that drew it: {moved:?}"
    );
    assert!(side_by_side(&moved), "whole tabs: {moved:?}");
    assert_ne!(
        moved.first(),
        Some(&TAB_NAMES[0]),
        "the strip moved: {moved:?}"
    );
    click(cx, SCROLL_BACK_SELECTOR);
    assert_eq!(selected.get(), n - 1);
    assert_eq!(shown_names(cx), moved, "tab {} was shown: no motion", n - 1);

    let last = TAB_NAMES.len() - 1;
    selected.set(last);
    repaint(cx);
    let end = shown_names(cx);
    assert_eq!(end.last(), Some(&TAB_NAMES[last]), "the strip's last tabs");
    assert!(side_by_side(&end), "whole tabs: {end:?}");
    let back = bounds(cx, SCROLL_BACK_SELECTOR);
    let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
    let tabs = shown_tabs(cx);
    if let (Some((_, first)), Some((_, last_tab))) = (tabs.first(), tabs.last()) {
        assert!(
            near(f32::from(first.left()), f32::from(back.right()) - 1.0),
            "the first tab shown 1 under the back button: {first:?}, {back:?}"
        );
        assert!(
            near(f32::from(last_tab.right()), f32::from(forward.left()) + 1.0),
            "the last tab 1 under the forward button: {last_tab:?}, {forward:?}"
        );
    }
    let Some(first_shown) = end
        .first()
        .and_then(|name| TAB_NAMES.iter().position(|tab| tab == name))
    else {
        return;
    };
    if let Some(before) = first_shown.checked_sub(1) {
        selected.set(before);
        repaint(cx);
        let earlier = shown_names(cx);
        assert_eq!(
            earlier.first(),
            Some(&TAB_NAMES[before]),
            "the tab before the first shown in the leading slot: {earlier:?}"
        );
        assert!(side_by_side(&earlier), "whole tabs: {earlier:?}");
    }
    selected.set(0);
    repaint(cx);
    assert_eq!(shown_names(cx), start, "the strip's first tabs");
}

/// GN-77, GN-81a: right to left, the strip held at its trailing end shows
/// the last tab at the left, 1 under the forward button, the tabs before it
/// running to the right.
#[gpui::test]
fn right_to_left_the_notebooks_last_tab_lies_at_the_forward_button(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |_| {});
    let last = TAB_NAMES.len() - 1;
    selected.set(last);
    repaint(cx);
    let end = shown_names(cx);
    assert_eq!(end.last(), Some(&TAB_NAMES[last]), "the strip's last tabs");
    assert!(side_by_side(&end), "whole tabs: {end:?}");
    let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
    let tab = bounds(cx, TAB_NAMES[last]);
    assert!(
        near(f32::from(tab.left()), f32::from(forward.right()) - 1.0),
        "the last tab 1 under the forward button at the left: {tab:?}, {forward:?}"
    );
    let tabs = shown_tabs(cx);
    assert!(
        tabs.windows(2)
            .all(|pair| pair[1].1.left() < pair[0].1.left()),
        "each tab left of the one before it: {tabs:?}"
    );
}

/// Under `tab.layout` `GtkNotebook` with no `tab.interaction`, a left
/// press on a scroll button makes no tab current: it scrolls the strip by
/// a tab, the forward one bringing the tab after the last shown in at the
/// trailing end, the back one the tab before the first at the leading end,
/// and the back one at the strip's start does nothing.
#[gpui::test]
fn without_a_notebooks_press_a_press_scrolls_the_strip_by_a_tab(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(0));
    let chosen: Rc<RefCell<Vec<usize>>> = Rc::default();
    let cx = paging_window(cx, &selected, &chosen, |r| r.tab.interaction = None);
    let start = shown_names(cx);
    let n = start.len();
    assert!(
        !start.is_empty() && n < TAB_NAMES.len(),
        "precondition: some tabs shown, not all: {start:?}"
    );
    click(cx, SCROLL_BACK_SELECTOR);
    assert_eq!(
        shown_names(cx),
        start,
        "the back button at the strip's start"
    );
    click(cx, SCROLL_FORWARD_SELECTOR);
    assert!(chosen.borrow().is_empty(), "no tab made current");
    let moved = shown_names(cx);
    assert_eq!(
        moved.last(),
        Some(&TAB_NAMES[n]),
        "the next tab in at the trailing end: {moved:?}"
    );
    assert!(side_by_side(&moved), "whole tabs: {moved:?}");
    let Some(first) = moved
        .first()
        .and_then(|name| TAB_NAMES.iter().position(|tab| tab == name))
    else {
        return;
    };
    assert!(first > 0, "the strip moved: {moved:?}");
    repaint(cx);
    click(cx, SCROLL_BACK_SELECTOR);
    assert!(chosen.borrow().is_empty(), "no tab made current");
    let back = shown_names(cx);
    assert_eq!(
        back.first(),
        Some(&TAB_NAMES[first - 1]),
        "the tab before the first in at the leading end: {back:?}"
    );
}
