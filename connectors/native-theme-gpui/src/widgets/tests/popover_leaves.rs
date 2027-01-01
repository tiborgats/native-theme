//! A popover on its way out (`popover.exit_transition`): what it still draws,
//! that it hears nothing, and where it goes on from when opened again.

use std::time::Duration;

use gpui::{FocusHandle, MouseButton, StatefulInteractiveElement as _};
use gpui_component::searchable_list::SearchableVec;
use native_theme::{PartPatch, PopoverPatch, ResolvedTheme, ThemePatch, Timing, Transition};

use super::overlay::{fills, later, settle, shown};
use super::*;

const PANEL: &str = "native-popover-panel";

/// What a page of [`page`] has heard, and its focus handles: one before the
/// popover, one after it and one inside it.
struct Page {
    under: Rc<Cell<usize>>,
    inside: Rc<Cell<usize>>,
    before: FocusHandle,
    after: FocusHandle,
    within: FocusHandle,
}

fn linear(duration_ms: u32) -> Transition {
    Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Linear,
    }
}

/// Adwaita, whose popover states no transition, with one of 200 ms in and one
/// of 200 ms out.
fn fading() -> ResolvedTheme {
    let patch = PopoverPatch::new()
        .panel(PartPatch::new().transition(Some(linear(200))))
        .exit_transition(linear(200));
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().widget_rules(native_theme::WidgetPatchMap::new().popover(patch)),
    );
    r
}

/// A page under `r`: a control, a closed popover on a trigger 80 by 30 whose
/// content scrolls, a second control, and under where the popover opens a
/// field that counts the presses it gets.
fn page<'a>(cx: &'a mut TestAppContext, r: &ResolvedTheme) -> (&'a mut VisualTestContext, Page) {
    let handle = || cx.update(|cx| cx.focus_handle().tab_stop(true));
    let page = Page {
        before: handle(),
        after: handle(),
        within: handle(),
        under: Rc::default(),
        inside: Rc::default(),
    };
    let (before, after, within) = (page.before.clone(), page.after.clone(), page.within.clone());
    let (under, inside) = (page.under.clone(), page.inside.clone());
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            let (under, inside, within) = (under.clone(), inside.clone(), within.clone());
            div()
                .w(px(600.))
                .h(px(400.))
                .flex()
                .flex_col()
                .items_start()
                .child(div().id("before").track_focus(&before).size(px(20.)))
                .child(
                    Popover::new("p")
                        .trigger_with(|_, _, _| {
                            div()
                                .debug_selector(|| "trigger".into())
                                .w(px(80.))
                                .h(px(30.))
                                .into_any_element()
                        })
                        .content(move |_, _, _| {
                            div()
                                .id("rows")
                                .track_focus(&within)
                                .w(px(160.))
                                .h(px(60.))
                                .overflow_y_scroll()
                                .on_mouse_down(MouseButton::Left, move |_, _, _| {
                                    inside.set(inside.get() + 1);
                                })
                                .child(
                                    div()
                                        .debug_selector(|| "row".into())
                                        .w(px(100.))
                                        .h(px(300.)),
                                )
                        }),
                )
                .child(div().id("after").track_focus(&after).size(px(5.)))
                .child(
                    div()
                        .absolute()
                        .top(px(60.))
                        .left_0()
                        .w(px(600.))
                        .h(px(340.))
                        .on_mouse_down(MouseButton::Left, move |_, _, _| {
                            under.set(under.get() + 1);
                        }),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    (cx, page)
}

fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_click(at, Modifiers::default());
    redraw(cx);
}

/// Opened by its trigger, with `page.before` in focus, and the focus then
/// inside it.
fn opened(cx: &mut VisualTestContext, page: &Page) -> Bounds<Pixels> {
    cx.update(|window, cx| page.before.focus(window, cx));
    redraw(cx);
    let trigger = bounds(cx, "trigger").center();
    click(cx, trigger);
    settle(cx);
    cx.update(|window, cx| page.within.focus(window, cx));
    redraw(cx);
    bounds(cx, PANEL)
}

/// The alpha of the fill `r` states for the popover's panel, painted on `b`,
/// `None` where none is.
pub(super) fn alpha(
    cx: &mut VisualTestContext,
    r: &ResolvedTheme,
    b: Bounds<Pixels>,
) -> Option<f32> {
    let fill = crate::fill(&r.popover.panel, "popover.panel.fill").ok()?;
    fills(cx)
        .into_iter()
        .rfind(|(q, colour)| {
            let off = [
                q.left() - b.left(),
                q.top() - b.top(),
                q.right() - b.right(),
                q.bottom() - b.bottom(),
            ];
            (colour.l - fill.l).abs() < 0.01 && off.iter().all(|d| f32::from(*d).abs() <= 1.1)
        })
        .map(|(_, colour)| colour.a)
}

fn asked(cx: &mut VisualTestContext) -> usize {
    redraw(cx);
    next_frame(cx)
}

/// Closed, the panel stands where it stood with its content scrolled as it
/// was, half drawn half way through the 200 ms, is gone after them and asks
/// for no more frames: under a patch and as kde-breeze states it
/// (kde-more.md K60, ease-in-out, whose middle is a half too). Without the
/// leaving layer it is gone in the first frame; laid under another name its
/// content would be back at its top.
#[gpui::test]
fn a_closed_popover_fades_out_where_it_stood(cx: &mut TestAppContext) {
    for r in [
        fading(),
        preset_resolved(Preset::KdeBreeze, &ThemeContext::light()),
    ] {
        assert_eq!(
            r.popover.exit_transition.map(|t| t.duration_ms),
            Some(200),
            "precondition"
        );
        let mut app = cx.clone();
        let (cx, page) = page(&mut app, &r);
        let panel = opened(cx, &page);
        assert!(alpha(cx, &r, panel).is_some_and(|a| a == 1.), "whole");
        let top = bounds(cx, "row").top();
        cx.simulate_event(gpui::ScrollEvent {
            position: panel.center(),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        });
        redraw(cx);
        let row = bounds(cx, "row").top();
        assert!(row < top, "precondition: scrolled from {top:?} to {row:?}");

        activate_key(cx, "escape");
        redraw(cx);
        later(cx, 100);
        assert_eq!(bounds(cx, PANEL), panel, "where it stood");
        assert_eq!(bounds(cx, "row").top(), row, "scrolled as it was");
        let half = alpha(cx, &r, panel);
        assert!(
            half.is_some_and(|a| (a - 0.5).abs() < 0.01),
            "half way: {half:?}"
        );
        later(cx, 101);
        later(cx, 1);
        assert!(!shown(cx, PANEL), "gone after 200 ms");
        assert_eq!(asked(cx), 0, "no frame asked for after the end");
    }
}

/// On its way out the focus is back where it was, a press goes to what lies
/// under it and Tab passes it by. Without the mask the popover's own content
/// would take the press, without its handle kept out of the focus Tab would
/// stop in it.
#[gpui::test]
fn a_leaving_popover_hears_nothing(cx: &mut TestAppContext) {
    let (cx, page) = page(cx, &fading());
    let panel = opened(cx, &page);
    click(cx, panel.center());
    assert_eq!(
        (page.inside.get(), page.under.get()),
        (1, 0),
        "open, the press is the popover's"
    );

    activate_key(cx, "escape");
    redraw(cx);
    let focused = |cx: &mut VisualTestContext, handle: &FocusHandle| {
        cx.update(|window, _| handle.is_focused(window))
    };
    assert!(focused(cx, &page.before), "the focus is back at once");
    later(cx, 20);
    assert!(shown(cx, PANEL), "precondition: on its way out");
    click(cx, panel.center());
    assert_eq!(
        (page.inside.get(), page.under.get()),
        (1, 1),
        "leaving, the press goes under it"
    );
    for _ in 0..4 {
        focus_next(cx);
        cx.run_until_parked();
        redraw(cx);
        cx.run_until_parked();
        assert!(!focused(cx, &page.within), "Tab stops in it");
        assert!(
            focused(cx, &page.before) || focused(cx, &page.after),
            "Tab leaves the page's own stops"
        );
    }
    assert!(shown(cx, PANEL), "precondition: still on its way out");
}

/// A popover its application closes gives the focus back while its panel is
/// still drawn. Were the panel laid out without the popover's own focus
/// handle, the focus would stay in it: what had none before it opened is
/// given none.
#[gpui::test]
fn a_popover_the_application_closes_leaves_the_same_way(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let inner = cx.update(|cx| cx.focus_handle());
    let (is_open, within) = (open.clone(), inner.clone());
    let cx = window_with_preset_resolved(
        cx,
        &fading(),
        Box::new(move |_, _| {
            let within = within.clone();
            Popover::new("p")
                .open(is_open.get())
                .trigger_with(|_, _, _| div().w(px(80.)).h(px(30.)).into_any_element())
                .content(move |_, _, _| div().track_focus(&within).w(px(160.)).h(px(60.)))
                .into_any_element()
        }),
    );
    settle(cx);
    cx.update(|window, cx| inner.focus(window, cx));
    repaint(cx);
    assert!(shown(cx, PANEL), "precondition");

    open.set(false);
    repaint(cx);
    cx.run_until_parked();
    assert!(shown(cx, PANEL), "on its way out");
    assert!(
        cx.update(|window, cx| window.focused(cx)).is_none(),
        "the focus is out of it"
    );
    later(cx, 201);
    later(cx, 1);
    assert!(!shown(cx, PANEL), "gone");
}

/// How a test's popover is opened, and then closed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    /// A click on its trigger, and Escape.
    Trigger,
    /// `default_open`, and a press beside it.
    Default,
    /// The application's `open`, both ways.
    Application,
}

/// Opened in each of the three ways, it fades out, counts as an open popup
/// until it is closed and no longer, and what its content keeps by name is
/// kept through both. Read under a name of the connector's own, gpui-base's
/// state is a second one: opened by `default_open` that one never closes, so
/// the panel would be gone without a fade and its popup counted for good; and
/// a content built under another name would begin its state anew as it leaves.
#[gpui::test]
fn a_popover_keeps_one_state_however_it_is_opened(cx: &mut TestAppContext) {
    for by in [By::Trigger, By::Default, By::Application] {
        let mut app = cx.clone();
        let open = Rc::new(Cell::new(by == By::Application));
        let begun = Rc::new(Cell::new(0));
        let (is_open, begins) = (open.clone(), begun.clone());
        let cx = window_with_preset_resolved(
            &mut app,
            &fading(),
            Box::new(move |_, _| {
                let begins = begins.clone();
                let popover = Popover::new("p")
                    .trigger_with(|_, _, _| {
                        div()
                            .debug_selector(|| "trigger".into())
                            .w(px(80.))
                            .h(px(30.))
                            .into_any_element()
                    })
                    .content(move |_, window, cx| {
                        window.use_keyed_state("kept", cx, |_, _| begins.set(begins.get() + 1));
                        div().w(px(160.)).h(px(60.))
                    });
                match by {
                    By::Trigger => popover,
                    By::Default => popover.default_open(true),
                    By::Application => popover.open(is_open.get()),
                }
                .into_any_element()
            }),
        );
        if by == By::Trigger {
            let trigger = bounds(cx, "trigger").center();
            click(cx, trigger);
        }
        settle(cx);
        let counted = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| gpui_base::GlobalState::is_in_deferred_context(cx))
        };
        assert!(shown(cx, PANEL), "{by:?}: open");
        assert!(counted(cx), "{by:?}: an open popup");
        assert_eq!(begun.get(), 1, "{by:?}: one state while open");

        match by {
            By::Trigger => activate_key(cx, "escape"),
            By::Default => click(cx, point(px(380.), px(380.))),
            By::Application => {
                open.set(false);
                repaint(cx);
            }
        }
        redraw(cx);
        later(cx, 100);
        assert!(shown(cx, PANEL), "{by:?}: on its way out");
        assert!(!counted(cx), "{by:?}: no longer open");
        assert_eq!(begun.get(), 1, "{by:?}: the same state as it leaves");
        later(cx, 101);
        later(cx, 1);
        assert!(!shown(cx, PANEL), "{by:?}: gone");
    }
}

/// A popup a test opens inside a popover.
#[derive(Clone, Copy, Debug)]
enum Within {
    Popover,
    DropDown,
    Menu,
}

/// A popover, a list and a menu open inside a popover leave with it: none is
/// an open popup any more, each is still drawn on its own way out, and a
/// press where it stands goes to the page under it. Left open, each would
/// take that press in its own layer, over the mask that keeps the popover's
/// panel from it.
#[gpui::test]
fn a_popup_open_in_a_leaving_popover_leaves_too(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for (within, leaving) in [
        (Within::Popover, "inner"),
        (Within::DropDown, "native-drop-down-vanishing"),
        (Within::Menu, "native-menu-vanishing-0"),
    ] {
        let mut app = cx.clone();
        let open = Rc::new(Cell::new(true));
        let under = Rc::new(Cell::new(0));
        let (is_open, presses) = (open.clone(), under.clone());
        let cx = window_with_preset_resolved(
            &mut app,
            &r,
            Box::new(move |window, cx| {
                let list = window.use_keyed_state("list", cx, |window, cx| {
                    let rows = ["First", "Second", "Third"].to_vec();
                    DropDownState::new(SearchableVec::new(rows), Vec::new(), window, cx)
                });
                let presses = presses.clone();
                div()
                    .w(px(600.))
                    .h(px(400.))
                    .child(
                        div()
                            .absolute()
                            .top(px(60.))
                            .left_0()
                            .w(px(600.))
                            .h(px(340.))
                            .on_mouse_down(MouseButton::Left, move |_, _, _| {
                                presses.set(presses.get() + 1);
                            }),
                    )
                    .child(
                        Popover::new("outer")
                            .open(is_open.get())
                            .trigger_with(|_, _, _| div().w(px(80.)).h(px(30.)).into_any_element())
                            .content(move |_, _, _| {
                                let control = match within {
                                    Within::Popover => Popover::new("nested")
                                        .trigger_with(|_, _, _| {
                                            div().w(px(80.)).h(px(30.)).into_any_element()
                                        })
                                        .content(|_, _, _| {
                                            div()
                                                .debug_selector(|| "inner".into())
                                                .w(px(120.))
                                                .h(px(60.))
                                        })
                                        .into_any_element(),
                                    Within::DropDown => DropDown::new(&list).into_any_element(),
                                    Within::Menu => Button::new("opens")
                                        .label("Opens")
                                        .menu(|rows| rows.item(MenuItem::new("First")))
                                        .into_any_element(),
                                };
                                div()
                                    .w(px(160.))
                                    .h(px(60.))
                                    .flex()
                                    .items_start()
                                    .child(div().debug_selector(|| "control".into()).child(control))
                            }),
                    )
                    .into_any_element()
            }),
        );
        settle(cx);
        let control = bounds(cx, "control").center();
        click(cx, control);
        settle(cx);
        let counted = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| gpui_base::GlobalState::is_in_deferred_context(cx))
        };
        assert!(counted(cx), "{within:?}: open");

        open.set(false);
        repaint(cx);
        cx.run_until_parked();
        later(cx, 20);
        assert!(!counted(cx), "{within:?}: closed with its popover");
        assert!(shown(cx, leaving), "{within:?}: on its way out");
        let at = bounds(cx, leaving).center();
        let before = under.get();
        click(cx, at);
        assert_eq!(under.get(), before + 1, "{within:?}: heard under it");
        assert!(shown(cx, leaving), "{within:?}: still on its way out");
    }
}

/// Opened again half way out, it goes on from a half, neither from nothing
/// nor whole, and ends whole. With a fade of its own for each opening it
/// would start at nothing.
#[gpui::test]
fn a_popover_opened_as_it_leaves_goes_on_from_where_it_stands(cx: &mut TestAppContext) {
    let r = fading();
    let (cx, page) = page(cx, &r);
    let panel = opened(cx, &page);
    activate_key(cx, "escape");
    redraw(cx);
    later(cx, 100);
    let trigger = bounds(cx, "trigger").center();
    click(cx, trigger);
    let turned = alpha(cx, &r, panel);
    assert!(
        turned.is_some_and(|a| (a - 0.5).abs() < 0.01),
        "turned round at {turned:?}"
    );
    later(cx, 50);
    let on = alpha(cx, &r, panel);
    assert!(on.is_some_and(|a| a > 0.6 && a < 1.), "on its way: {on:?}");
    later(cx, 200);
    later(cx, 1);
    assert_eq!(alpha(cx, &r, panel), Some(1.), "whole");
    assert_eq!(asked(cx), 0, "still");
    let inside = page.inside.get();
    click(cx, panel.center());
    assert_eq!(page.inside.get(), inside + 1, "it hears again");
}

/// Its two ways as unlike as a theme may state them, 200 ms at an even pace
/// in and 400 ms beginning slowly out, it turns round at the share it stands
/// at, out of the way in and into it again. Taken over from one motion to the
/// other by the time passed, the share would jump at both turns.
#[gpui::test]
fn a_popover_turns_round_between_two_unlike_motions(cx: &mut TestAppContext) {
    let mut r = fading();
    let out = Transition {
        duration_ms: 400,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.42, 0., 1., 1.),
    };
    let patch = PopoverPatch::new().exit_transition(out);
    r.apply_patch(
        &ThemePatch::new().widget_rules(native_theme::WidgetPatchMap::new().popover(patch)),
    );
    let (cx, _page) = page(cx, &r);
    let trigger = bounds(cx, "trigger").center();
    click(cx, trigger);
    later(cx, 100);
    let panel = bounds(cx, PANEL);
    let share =
        |cx: &mut VisualTestContext| alpha(cx, &r, panel).expect("the panel's fill is painted");
    let coming = share(cx);
    assert!((coming - 0.5).abs() < 0.01, "half way in: {coming}");

    activate_key(cx, "escape");
    redraw(cx);
    let turned = share(cx);
    assert!((turned - coming).abs() < 0.01, "out from {turned}");
    later(cx, 50);
    let going = share(cx);
    assert!(going > 0. && going < turned, "on its way out: {going}");

    click(cx, trigger);
    let back = share(cx);
    assert!((back - going).abs() < 0.01, "in again from {back}");
    later(cx, 50);
    let on = share(cx);
    assert!(on > back && on < 1., "on its way in: {on}");
    settle(cx);
    assert_eq!(alpha(cx, &r, panel), Some(1.), "whole");
}

/// Under reduced motion, and under a theme that states no way out, a closed
/// popover is gone in the next frame, which asks for none.
#[gpui::test]
fn a_popover_without_a_way_out_is_gone_at_once(cx: &mut TestAppContext) {
    let silent = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert_eq!(silent.popover.exit_transition, None, "precondition");
    for (r, reduced) in [(fading(), true), (silent, false)] {
        let mut app = cx.clone();
        app.update(|cx| cx.set_reduce_motion(reduced));
        let (cx, page) = page(&mut app, &r);
        opened(cx, &page);
        cx.executor().advance_clock(Duration::from_millis(1000));
        activate_key(cx, "escape");
        redraw(cx);
        assert!(!shown(cx, PANEL), "reduced {reduced}: gone");
        assert_eq!(asked(cx), 0, "reduced {reduced}: still");
    }
    cx.update(|cx| cx.set_reduce_motion(false));
}

/// An open popover has the keyboard; Escape closes it and gives the focus
/// back to the control that had it, under a theme with a way out and under
/// one without. Were the focus left in it, nothing on the page would hear the
/// next key.
#[gpui::test]
fn escape_closes_a_popover_and_gives_the_focus_back(cx: &mut TestAppContext) {
    let silent = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    for (r, leaves) in [(silent, false), (fading(), true)] {
        let mut app = cx.clone();
        let (cx, page) = page(&mut app, &r);
        let on_the_page =
            |cx: &mut VisualTestContext| cx.update(|window, _| page.before.is_focused(window));
        cx.update(|window, cx| page.before.focus(window, cx));
        redraw(cx);
        let trigger = bounds(cx, "trigger").center();
        click(cx, trigger);
        settle(cx);
        assert!(shown(cx, PANEL), "leaves {leaves}: open");
        assert!(!on_the_page(cx), "leaves {leaves}: the keys are its own");
        activate_key(cx, "escape");
        redraw(cx);
        assert!(on_the_page(cx), "leaves {leaves}: given back");
        settle(cx);
        assert!(!shown(cx, PANEL), "leaves {leaves}: closed");
        assert!(on_the_page(cx), "leaves {leaves}: and kept there");
    }
}

/// The popover's place in its parent is the trigger's alone, leaving or not:
/// in a row it is stretched as high as the row, and its panel stands under
/// that, gpui-component's 0.25 rem from it where the theme states no arrow.
/// In a box of its own beside the leaving layer it would be as high as the
/// trigger.
#[gpui::test]
fn a_popover_takes_the_room_of_its_trigger(cx: &mut TestAppContext) {
    let mut r = fading();
    r.popover.arrow = native_theme::PartStyle::default();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .flex()
                .child(
                    Popover::new("p")
                        .default_open(true)
                        .trigger_with(|_, _, _| {
                            div()
                                .debug_selector(|| "trigger".into())
                                .w(px(80.))
                                .h(px(30.))
                                .into_any_element()
                        })
                        .content(|_, _, _| div().w(px(160.)).h(px(60.))),
                )
                .child(
                    div()
                        .debug_selector(|| "beside".into())
                        .w(px(20.))
                        .h(px(70.)),
                )
                .into_any_element()
        }),
    );
    settle(cx);
    let (panel, beside) = (bounds(cx, PANEL), bounds(cx, "beside"));
    assert_eq!(panel.top() - beside.bottom(), px(4.), "under the row");
    click(cx, point(px(380.), px(380.)));
    later(cx, 50);
    assert_eq!(bounds(cx, PANEL), panel, "leaving");
    assert_eq!(bounds(cx, "beside"), beside, "nothing beside it moves");
}
