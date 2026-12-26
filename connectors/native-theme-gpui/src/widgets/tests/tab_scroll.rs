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
    Anchor, Paging, SCROLL_BACK_SELECTOR, SCROLL_FORWARD_SELECTOR, Strip, page_step,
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

/// A release over another element that takes it for itself (stopping its
/// propagation) still ends a held button's repeat.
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
                .flex()
                .flex_col()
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
                        .h(px(40.))
                        .debug_selector(|| "catcher".into())
                        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    repaint(cx);
    let at = bounds(cx, SCROLL_FORWARD_SELECTOR).center();
    let away = bounds(cx, "catcher").center();
    let offset = |handle: &gpui::ScrollHandle| f32::from(handle.offset().x);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(offset(&handle) < 0.0, "a step at the press");
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(away, MouseButton::Left, Modifiers::default());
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

/// A window of adwaita's light theme (`tab.layout` `GtkNotebook`) drawing
/// a bar of [`TAB_NAMES`]' eight tabs across the harness's 200px column,
/// settled: the buttons come in the frame after the one that finds the
/// tabs overflowing, and the row's height may change in the one after
/// that (`tab_bar::scroll::paging_probe`).
fn notebook_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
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
/// filled under the pointer as `tab.scroll_button(HOVER)` states.
#[gpui::test]
fn the_notebooks_forward_button_lights_under_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let lit = crate::fill_color(&r.tab.scroll_button(native_theme::WidgetState::HOVER));
    assert!(lit.is_some(), "adwaita states the hovered button's fill");
    let Some(lit) = lit else {
        return;
    };
    let cx = notebook_window(cx);
    let forward = bounds(cx, SCROLL_FORWARD_SELECTOR);
    let filled = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            super::scene_read::scene_quads(window).into_iter().any(|q| {
                q.background.as_solid() == Some(lit)
                    && near(q.bounds.origin.x.0, f32::from(forward.left()))
                    && near(q.bounds.size.width.0, f32::from(forward.size.width))
            })
        })
    };
    assert!(!filled(cx), "no fill at rest");
    cx.simulate_mouse_move(forward.center(), None, Modifiers::default());
    redraw(cx);
    assert!(filled(cx), "the hovered fill over the button");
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
