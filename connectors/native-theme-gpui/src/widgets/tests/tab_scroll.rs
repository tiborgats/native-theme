//! The tab bar's scroll buttons under `tab.layout` `QTabBar` and their step
//! and hold under `tab.interaction` `QTabBar` (kde-more.md K815, K1000,
//! K1001).

use gpui::{Modifiers, MouseButton};

use super::*;
use crate::widgets::tab_bar::TAB_STRIP_SELECTOR;
use crate::widgets::tab_bar::scroll::{SCROLL_BACK_SELECTOR, SCROLL_FORWARD_SELECTOR, Strip};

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
