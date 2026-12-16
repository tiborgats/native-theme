//! G15's tests for the window's tooltips (0.8.3 spec, the gpui part, G15,
//! Tests): when one comes and goes by the theme's times, how it fades, and
//! what takes it away.

use std::time::Duration;

use gpui::{ScrollDelta, ScrollEvent, StatefulInteractiveElement as _, size};
use native_theme::ResolvedTheme;

use super::overlay::{fill_on, fills, shown};
use super::*;

/// Two controls with tooltips at either end of a row and gpui-component's
/// button between them, on a page that counts its clicks.
struct Page {
    first: bool,
    clicks: Rc<Cell<usize>>,
    focus: gpui::FocusHandle,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let control = |id: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                // gpui takes the pointer off a pressed control with one.
                .on_click(|_, _, _| {})
                .w(px(120.))
                .h(px(30.))
        };
        let first = self
            .first
            .then(|| hosted_tooltip(control("a"), "Saves the file", window, cx));
        let clicks = self.clicks.clone();
        div()
            .id("page")
            .track_focus(&self.focus)
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
            .size_full()
            .pt(px(60.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .children(first)
                    .child(
                        div().debug_selector(|| "theirs".into()).child(
                            gpui_component::button::Button::new("theirs")
                                .label("Theirs")
                                .tooltip("Prints the file"),
                        ),
                    )
                    .child(hosted_tooltip(control("b"), "Opens a file", window, cx)),
            )
    }
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

fn apply(cx: &mut gpui::App, r: &ResolvedTheme) {
    assert_eq!(crate::apply(r, cx), Ok(()), "the theme maps");
}

fn open(cx: &mut TestAppContext) -> (VisualTestContext, Entity<Page>) {
    let page = cx.update(|cx| {
        cx.new(|cx| Page {
            first: true,
            clicks: Rc::default(),
            focus: cx.focus_handle(),
        })
    });
    let shown = page.clone();
    let handle = cx.add_window(|window, cx| gpui_component::Root::new(shown, window, cx));
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(&mut cx);
    (cx, page)
}

/// [`Page`] in a window opened after `r` was applied.
fn hosted(cx: &mut TestAppContext, r: &ResolvedTheme) -> (VisualTestContext, Entity<Page>) {
    cx.update(|cx| {
        gpui_component::init(cx);
        apply(cx, r);
    });
    open(cx)
}

/// `ms` later on the test's clock, nothing drawn; what a frame asked of the
/// next one is heard, as GPUI Fast keeps a view's last render until it is
/// notified.
fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

/// Whether a tooltip stands `ms` later, one on its way out aside.
fn stands_in(cx: &mut VisualTestContext, ms: u64) -> bool {
    wait(cx, ms);
    redraw(cx);
    shown(cx, "native-tooltip")
}

fn vanishes(cx: &mut VisualTestContext) -> bool {
    shown(cx, "native-tooltip-vanishing")
}

fn point_at(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
}

/// The pointer where no control is.
fn point_away(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(500.), px(500.)), None, Modifiers::default());
}

/// The tooltip of `selector` up.
fn rested(cx: &mut VisualTestContext, selector: &'static str) {
    point_at(cx, selector);
    assert!(stands_in(cx, 700), "{selector}'s tooltip");
}

/// How much of `tooltip.panel`'s fill the panel `selector` is painted with;
/// `None` where the theme states no fill or none is painted.
fn share(cx: &mut VisualTestContext, selector: &'static str, r: &ResolvedTheme) -> Option<f32> {
    let whole = crate::fill(&r.tooltip.panel, "tooltip.panel.fill").ok()?;
    let panel = bounds(cx, selector);
    Some(fill_on(cx, panel)?.a / whole.a)
}

fn near(share: Option<f32>, want: f32) -> bool {
    share.is_some_and(|share| (share - want).abs() < 0.004)
}

/// K82: 700 ms to the first tooltip, 20 ms to the next while less than
/// 2000 ms have passed since the last was shown, the delay taken as the
/// pointer reaches the control and not as the control is painted.
#[gpui::test]
fn the_second_tooltip_comes_after_20_ms_within_2000_and_after_700_beyond(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    point_at(cx, "a");
    assert!(!stands_in(cx, 699));
    wait(cx, 1);
    // `b` was painted last before the first tooltip.
    point_at(cx, "b");
    wait(cx, 19);
    redraw(cx);
    assert!(!shown(cx, "native-tooltip"), "not before 20 ms");
    assert!(stands_in(cx, 1));
    let (tip, control) = (bounds(cx, "native-tooltip"), bounds(cx, "b"));
    assert!(tip.left() < control.right() && tip.right() > control.left());

    point_away(cx);
    wait(cx, 1999);
    point_at(cx, "a");
    assert!(stands_in(cx, 20), "1999 ms after the last was shown");
    point_away(cx);
    wait(cx, 2000);
    point_at(cx, "b");
    assert!(!stands_in(cx, 699), "2000 ms after it, the whole delay");
    assert!(stands_in(cx, 1));
}

/// A press takes the tooltip away, keeps it away until the pointer has left,
/// and ends the time in which the next comes sooner.
#[gpui::test]
fn a_click_ends_the_short_delay(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    assert!(stands_in(cx, 1000));
    let at = bounds(cx, "a").center();
    cx.simulate_click(at, Modifiers::default());
    redraw(cx);
    assert!(!shown(cx, "native-tooltip") && vanishes(cx));
    cx.simulate_mouse_move(at + point(px(3.), px(0.)), None, Modifiers::default());
    assert!(!stands_in(cx, 5000), "the pointer has not left");
    // Pressed, moved and pressed again on the same control.
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        at + point(px(5.), px(0.)),
        gpui::MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(at, None, Modifiers::default());
    assert!(!stands_in(cx, 5000), "nor now");

    point_at(cx, "b");
    assert!(stands_in(cx, 700));
    point_at(cx, "a");
    assert!(stands_in(cx, 20), "and back on the first, left since");
    cx.simulate_click(at, Modifiers::default());
    point_at(cx, "b");
    assert!(!stands_in(cx, 699), "the whole delay on the next");
    assert!(stands_in(cx, 1));
}

/// K98: 300 ms, and the pointer back on the control before them keeps it.
#[gpui::test]
fn the_tooltip_stays_just_under_300_ms_after_leaving_and_is_gone_after(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    point_away(cx);
    assert!(stands_in(cx, 299));
    point_at(cx, "a");
    assert!(stands_in(cx, 1000), "back on its control");
    point_away(cx);
    assert!(stands_in(cx, 299));
    assert!(!stands_in(cx, 1));
}

/// K82: 10 seconds under a resting pointer.
#[gpui::test]
fn a_tooltip_stays_ten_seconds(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    assert!(stands_in(cx, 9_999));
    assert!(!stands_in(cx, 1));
    assert!(vanishes(cx));
    assert!(!stands_in(cx, 5_000), "nor does it come again by itself");
}

/// gpui's own tooltip, with the theme's one delay, in a window whose `Root`
/// is older than the theme.
#[gpui::test]
fn a_window_without_a_host_shows_its_tooltip_after_700_ms(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let (mut cx, page) = open(cx);
    let cx = &mut cx;
    cx.update(|_, cx| apply(cx, &kde()));
    page.update(cx, |_, cx| cx.notify());
    redraw(cx);
    point_at(cx, "a");
    assert!(!stands_in(cx, 699));
    assert!(stands_in(cx, 1));
    assert_eq!(bounds(cx, "native-tooltip").size.height, px(26.));
}

/// K97: on the next control the tooltip stands at its place at once.
#[gpui::test]
fn the_tooltip_jumps(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    let first = bounds(cx, "native-tooltip");
    point_at(cx, "b");
    assert!(stands_in(cx, 20));
    let at_once = bounds(cx, "native-tooltip");
    assert!(stands_in(cx, 1000));
    assert_eq!(bounds(cx, "native-tooltip"), at_once);
    assert!(at_once.left() > first.right());
}

/// K59: 150 ms linear, and whole from then on.
#[gpui::test]
fn the_host_tooltip_fades_in_over_150_ms(cx: &mut TestAppContext) {
    let r = kde();
    let (mut cx, _) = hosted(cx, &r);
    let cx = &mut cx;
    rested(cx, "a");
    assert_eq!(share(cx, "native-tooltip", &r), None, "nothing at first");
    for (ms, want) in [(75, 0.5), (75, 1.), (1000, 1.)] {
        assert!(stands_in(cx, ms));
        let drawn = share(cx, "native-tooltip", &r);
        assert!(near(drawn, want), "{drawn:?} where {want} is due");
    }
}

/// 600 ms ease-out quart, half-way `0.5^4`; one that goes to the next
/// control does neither.
#[gpui::test]
fn it_fades_out_in_600_ms_and_a_moved_one_does_not(cx: &mut TestAppContext) {
    let r = kde();
    let (mut cx, _) = hosted(cx, &r);
    let cx = &mut cx;
    rested(cx, "a");
    assert!(stands_in(cx, 1000));
    point_at(cx, "b");
    redraw(cx);
    assert!(
        !shown(cx, "native-tooltip") && !vanishes(cx),
        "gone at once"
    );
    assert!(stands_in(cx, 20));
    assert!(near(share(cx, "native-tooltip", &r), 1.), "and whole");

    point_away(cx);
    for want in [1., 0.0625] {
        assert!(!stands_in(cx, 300));
        let drawn = share(cx, "native-tooltip-vanishing", &r);
        assert!(near(drawn, want), "{drawn:?} where {want} is due");
    }
    assert!(!stands_in(cx, 300));
    assert!(!vanishes(cx));
}

/// A tooltip on its way out takes no press from what lies under it.
#[gpui::test]
fn a_vanishing_tooltip_takes_no_press(cx: &mut TestAppContext) {
    let (mut cx, page) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    point_away(cx);
    assert!(!stands_in(cx, 300));
    let at = bounds(cx, "native-tooltip-vanishing").center();
    cx.simulate_click(at, Modifiers::default());
    assert_eq!(page.read_with(cx, |page, _| page.clicks.get()), 1);
}

/// `App::reduce_motion` and no stated transition: at once, both ways.
#[gpui::test]
fn a_tooltip_without_motion_comes_and_goes_at_once(cx: &mut TestAppContext) {
    let mut still = kde();
    still.tooltip.panel.transition = None;
    still.tooltip.exit_transition = None;
    for (r, reduced) in [(still, false), (kde(), true)] {
        let mut app = cx.new_app();
        app.update(|cx| {
            gpui_component::init(cx);
            if reduced {
                crate::set_motion_preference(gpui_base::ReduceMotionPreference::Reduce, cx);
            }
            apply(cx, &r);
        });
        let (mut cx, _) = open(&mut app);
        let cx = &mut cx;
        rested(cx, "a");
        assert!(near(share(cx, "native-tooltip", &r), 1.), "{reduced}");
        point_away(cx);
        assert!(!stands_in(cx, 300));
        assert!(!vanishes(cx), "{reduced}");
    }
}

/// A key, the wheel and a change of focus or of window take it away and end
/// the short delay, as a press does.
#[gpui::test]
fn a_key_the_wheel_and_the_focus_take_it_away(cx: &mut TestAppContext) {
    type Act = fn(&mut VisualTestContext, &Entity<Page>);
    let acts: [(&str, Act); 4] = [
        ("another window", |cx, _| cx.deactivate_window()),
        ("a key", |cx, _| activate_key(cx, "x")),
        ("the wheel", |cx, _| {
            let position = bounds(cx, "a").center();
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(-10.))),
                ..Default::default()
            });
        }),
        ("the focus", |cx, page| {
            let focus = page.read_with(cx, |page, _| page.focus.clone());
            cx.update(|window, cx| focus.focus(window, cx));
        }),
    ];
    for (what, act) in acts {
        let mut app = cx.new_app();
        let (mut cx, page) = hosted(&mut app, &kde());
        let cx = &mut cx;
        rested(cx, "a");
        assert!(stands_in(cx, 1000));
        act(cx, &page);
        redraw(cx);
        assert!(!stands_in(cx, 0), "{what}");
        assert!(vanishes(cx), "{what}: it fades");
        point_at(cx, "b");
        assert!(!stands_in(cx, 699), "{what}: the whole delay on the next");
        assert!(stands_in(cx, 1), "{what}");
    }
}

/// It goes with its control, and where its control moves from under the
/// pointer.
#[gpui::test]
fn a_tooltip_goes_with_its_control(cx: &mut TestAppContext) {
    let (mut cx, page) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    page.update(cx, |page, cx| {
        page.first = false;
        cx.notify();
    });
    redraw(cx);
    assert!(!stands_in(cx, 0));

    page.update(cx, |page, cx| {
        page.first = true;
        cx.notify();
    });
    redraw(cx);
    point_away(cx);
    wait(cx, 3000);
    rested(cx, "b");
    cx.simulate_resize(size(px(700.), px(600.)));
    redraw(cx);
    assert!(!stands_in(cx, 0), "moved from under the pointer");
}

/// A delay applied after the window was opened holds from the next frame on.
#[gpui::test]
fn a_new_themes_delay_holds_from_the_next_frame(cx: &mut TestAppContext) {
    let mut r = kde();
    let (mut cx, page) = hosted(cx, &r);
    let cx = &mut cx;
    r.timings.tooltip_show_ms = Some(1200);
    cx.update(|_, cx| apply(cx, &r));
    page.update(cx, |_, cx| cx.notify());
    redraw(cx);
    point_at(cx, "a");
    assert!(!stands_in(cx, 1199));
    assert!(stands_in(cx, 1));
}

/// kde.md B7: 26 for one line of text, its line included.
#[gpui::test]
fn a_hosted_tooltip_is_26_high(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    assert_eq!(bounds(cx, "native-tooltip").size.height, px(26.));
}

/// gpui-component's own tooltip comes as soon after one of ours, and its
/// delay is the theme's again once the time is over, a key ends it or the
/// window is closed.
#[gpui::test]
fn components_tooltip_comes_as_soon_after_ours(cx: &mut TestAppContext) {
    let delay = |cx: &gpui::App| gpui_base::TooltipDefaults::global(cx).show_delay();
    let ms = Duration::from_millis;
    let app = cx;
    let (mut cx, _) = hosted(app, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    point_at(cx, "theirs");
    wait(cx, 19);
    redraw(cx);
    let before = fills(cx).len();
    wait(cx, 1);
    redraw(cx);
    // It fades in from nothing.
    wait(cx, 100);
    redraw(cx);
    assert!(fills(cx).len() > before, "their tooltip after 20 ms");
    wait(cx, 1879);
    assert_eq!(cx.update(|_, cx| delay(cx)), ms(20));
    wait(cx, 1);
    assert_eq!(cx.update(|_, cx| delay(cx)), ms(700));

    rested(cx, "a");
    assert_eq!(cx.update(|_, cx| delay(cx)), ms(20));
    activate_key(cx, "x");
    assert_eq!(cx.update(|_, cx| delay(cx)), ms(700));

    point_away(cx);
    rested(cx, "a");
    cx.update(|window, _| window.remove_window());
    app.run_until_parked();
    assert_eq!(app.update(|cx| delay(cx)), ms(700));
}
