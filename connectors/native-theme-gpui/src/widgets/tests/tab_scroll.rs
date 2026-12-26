//! The tab bar's scroll buttons under `tab.layout` `QTabBar` and their step
//! and hold under `tab.interaction` `QTabBar` (kde-more.md K815, K1000,
//! K1001); under `tab.layout` `GtkNotebook` their look and place and the
//! whole tabs between them (gnome-black-box.md GN-77), not yet a press,
//! which GNOME probe GN-81 measures.

use gpui::{Modifiers, MouseButton};

use super::*;
use crate::widgets::tab_bar::TAB_STRIP_SELECTOR;
use crate::widgets::tab_bar::scroll::{
    SCROLL_ARROW_SELECTOR, SCROLL_BACK_SELECTOR, SCROLL_FORWARD_SELECTOR, Strip,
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

/// GN-77: the back button of a strip at its start cannot scroll, so it is
/// insensitive: under the pointer and pressed it takes none of the fills
/// an enabled button takes.
#[gpui::test]
fn the_notebooks_back_button_at_the_start_does_not_light(cx: &mut TestAppContext) {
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
    let cx = notebook_window(cx);
    let back = bounds(cx, SCROLL_BACK_SELECTOR);
    let filled = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let box_ = back.scale(window.scale_factor());
            super::scene_read::scene_quads(window).into_iter().any(|q| {
                lit.contains(&q.background.as_solid())
                    && near(q.bounds.origin.x.0, box_.origin.x.0)
                    && near(q.bounds.size.width.0, box_.size.width.0)
            })
        })
    };
    cx.simulate_mouse_move(back.center(), None, Modifiers::default());
    redraw(cx);
    assert!(
        !filled(cx),
        "no hovered fill on the back button at the start"
    );
    cx.simulate_mouse_down(back.center(), MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert!(
        !filled(cx),
        "no pressed fill on the back button at the start"
    );
    cx.simulate_mouse_up(back.center(), MouseButton::Left, Modifiers::default());
    redraw(cx);
}

/// GN-77: the notebook's arrow is laid at the size `tab.scroll_arrow`
/// states, adwaita stating no stroke and no mark for it, so gpui-component's
/// chevron stands for it.
#[gpui::test]
fn the_notebooks_arrow_takes_the_stated_size(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let arrow = r.tab.scroll_arrow(native_theme::WidgetState::NONE);
    assert!(
        arrow.stated.contains(native_theme::IconStated::SIZE),
        "precondition: adwaita states the arrow's size"
    );
    let cx = notebook_window(cx);
    let laid = bounds(cx, SCROLL_ARROW_SELECTOR);
    assert!(
        near(f32::from(laid.size.width), arrow.size)
            && near(f32::from(laid.size.height), arrow.size),
        "the arrow {:?}, stated {}",
        laid.size,
        arrow.size
    );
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
/// settled: the buttons come in the frame after the one that finds the
/// tabs overflowing, and the row's height may change in the one after
/// that (`tab_bar::scroll::paging_probe`).
fn notebook_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    notebook_window_in(cx, &ThemeContext::light())
}

/// [`notebook_window`] under adwaita's theme for `context`.
fn notebook_window_in<'a>(
    cx: &'a mut TestAppContext,
    context: &ThemeContext,
) -> &'a mut VisualTestContext {
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        context.clone(),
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
/// lies inside the strip, the rest wrapped to rows above or under it.
fn shown_tabs(cx: &mut VisualTestContext) -> Vec<(&'static str, Bounds<Pixels>)> {
    let strip = bounds(cx, TAB_STRIP_SELECTOR);
    TAB_NAMES
        .into_iter()
        .filter_map(|name| cx.debug_bounds(name).map(|tab| (name, tab)))
        .filter(|(_, tab)| {
            f32::from(tab.top()) >= f32::from(strip.top()) - 1e-3
                && f32::from(tab.top()) < f32::from(strip.bottom()) - 1e-3
        })
        .collect()
}

/// GN-77: a tab hidden in a later row of whole tabs that takes the focus,
/// here by Right from the first tab to the seventh, brings its row into
/// view, whole tabs only; the strip no longer at its start, the back button
/// then lights under the pointer.
#[gpui::test]
fn a_notebook_tab_focused_in_a_hidden_row_is_brought_into_view(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let lit = crate::fill_color(&r.tab.scroll_button(native_theme::WidgetState::HOVER));
    assert!(
        lit.is_some(),
        "precondition: adwaita states the hovered fill"
    );
    let cx = notebook_window(cx);
    let target = TAB_NAMES[6];
    assert!(
        !shown_tabs(cx).iter().any(|(name, _)| *name == target),
        "precondition: {target} hidden at the start"
    );
    let first = bounds(cx, TAB_NAMES[0]);
    cx.simulate_click(first.center(), Modifiers::default());
    redraw(cx);
    for _ in 0..6 {
        cx.simulate_keystrokes("right");
        redraw(cx);
        redraw(cx);
        redraw(cx);
    }
    let shown = shown_tabs(cx);
    assert!(
        shown.iter().any(|(name, _)| *name == target),
        "{target} shown: {shown:?}"
    );
    let strip = bounds(cx, TAB_STRIP_SELECTOR);
    for (name, tab) in &shown {
        assert!(
            f32::from(tab.bottom()) <= f32::from(strip.bottom()) + 1e-3,
            "{name}: whole, inside the strip"
        );
    }
    let back = bounds(cx, SCROLL_BACK_SELECTOR);
    cx.simulate_mouse_move(back.center(), None, Modifiers::default());
    redraw(cx);
    let lit_back = cx.update(|window, _| {
        let box_ = back.scale(window.scale_factor());
        super::scene_read::scene_quads(window).into_iter().any(|q| {
            q.background.as_solid() == lit
                && near(q.bounds.origin.x.0, box_.origin.x.0)
                && near(q.bounds.size.width.0, box_.size.width.0)
        })
    });
    assert!(
        lit_back,
        "the back button enabled once the strip left its start"
    );
}

/// GN-77, `TabLayout::GtkNotebook`: an overflowing bar lays one scroll
/// button at each end, `tab.scroll_button`'s width wide and the bar's full
/// height, the back one at the leading end, the bar's padding laid at
/// neither; between them only whole tabs show, from the first, the first
/// running 1 under the back button and the last, the tabs widened to share
/// the room, 1 under the forward one; the rest are out of view. No press is
/// made: what one does is GN-81's to measure.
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
