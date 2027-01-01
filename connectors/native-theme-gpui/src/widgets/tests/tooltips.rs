//! G15's tests for the window's tooltips (0.8.3 spec, the gpui part, G15,
//! Tests): when one comes and goes by the theme's times, how it fades, and
//! what takes it away.

use std::time::Duration;

use gpui::{ScrollDelta, ScrollEvent, StatefulInteractiveElement as _, size};
use native_theme::{ResolvedTheme, TooltipDismissal};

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

/// Where `timings.tooltip_reshow_from` is `Closed` (gnome-rows.md GN-92.12; kde-breeze's other
/// times kept: 300 ms until a tooltip left closes), the 2000 ms count from the closing: they do
/// not run out while the tooltip stands, and from the showing they would have.
#[gpui::test]
fn the_short_delay_counts_from_the_closing(cx: &mut TestAppContext) {
    let mut r = kde();
    r.timings.tooltip_reshow_from = Some(native_theme::TooltipReshowFrom::Closed);
    let (mut cx, _) = hosted(cx, &r);
    let cx = &mut cx;
    rested(cx, "a");
    assert!(stands_in(cx, 3000));
    point_at(cx, "b");
    assert!(stands_in(cx, 20), "the one before stood until now");

    assert!(stands_in(cx, 3000));
    point_away(cx);
    wait(cx, 300);
    redraw(cx);
    assert!(!shown(cx, "native-tooltip"), "closed");
    wait(cx, 1999);
    point_at(cx, "a");
    assert!(stands_in(cx, 20), "1999 ms after the closing");

    point_away(cx);
    wait(cx, 300);
    wait(cx, 2000);
    point_at(cx, "b");
    assert!(!stands_in(cx, 699), "2000 ms after it, the whole delay");
    assert!(stands_in(cx, 1));

    let at = bounds(cx, "b").center();
    cx.simulate_click(at, Modifiers::default());
    point_at(cx, "a");
    assert!(!stands_in(cx, 699), "a press ends the short delay");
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

/// Under adwaita a tooltip goes as the pointer leaves its control
/// (gnome-rows.md GN-84.2, GN-84.3). With `timings.tooltip_linger_ms`
/// unstated it stood for gpui-base's own 300 ms.
#[gpui::test]
fn adwaitas_tooltip_goes_with_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (mut cx, _) = hosted(cx, &r);
    let cx = &mut cx;
    point_at(cx, "a");
    assert!(stands_in(cx, 500));
    point_away(cx);
    assert!(!stands_in(cx, 1));
    assert!(!vanishes(cx), "nor does it fade");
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

/// K82: 40 ms longer for each UTF-16 unit of its text beyond 100; where the
/// theme states no such time, the plain 10 seconds.
#[gpui::test]
fn a_long_tip_stays_longer(cx: &mut TestAppContext) {
    let mut plain = kde();
    plain.timings.tooltip_hide_per_char = None;
    // A floppy disk is one character of two units.
    let long = || format!("{}\u{1f4be}", "i".repeat(148));
    for (r, text, stay) in [
        (kde(), "i".repeat(100), 10_000),
        (kde(), long(), 12_000),
        (plain, long(), 10_000),
    ] {
        let mut app = cx.new_app();
        let build: Build = Box::new(move |window, cx| {
            div()
                .pt(px(60.))
                .child(hosted_tooltip(
                    control("a", 120., 30.),
                    text.clone(),
                    window,
                    cx,
                ))
                .into_any_element()
        });
        let mut cx = hosted_in(&mut app, &r, build);
        let cx = &mut cx;
        rested(cx, "a");
        assert!(stands_in(cx, stay - 1), "1 ms before {stay}");
        assert!(!stands_in(cx, 1), "{stay} ms after it was shown");
        assert!(vanishes(cx));
    }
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

/// The wheel and a change of focus take it away and end the short delay, as
/// a press does.
#[gpui::test]
fn the_wheel_and_the_focus_take_it_away(cx: &mut TestAppContext) {
    type Act = fn(&mut VisualTestContext, &Entity<Page>);
    let acts: [(&str, Act); 2] = [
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

/// Shift alone, pressed and released.
fn shift(cx: &mut VisualTestContext) {
    cx.simulate_modifiers_change(Modifiers::shift());
    cx.simulate_modifiers_change(Modifiers::default());
}

const KEYS: [(&str, fn(&mut VisualTestContext)); 3] = [
    ("a letter", |cx| activate_key(cx, "x")),
    ("Escape", |cx| activate_key(cx, "escape")),
    ("Shift alone", shift),
];

/// K930, K931: under `QToolTip` a key leaves a shown tooltip and ends the
/// short delay; where the theme states no dismissal it takes it away, and the
/// short delay goes on: it ended there too. Without the reader of
/// `tooltip.dismissal` it goes under both.
#[gpui::test]
fn a_key_leaves_a_q_tool_tip_and_ends_the_short_delay(cx: &mut TestAppContext) {
    for stated in [true, false] {
        for (what, press) in KEYS {
            let mut r = kde();
            assert_eq!(r.tooltip.dismissal, Some(TooltipDismissal::QToolTip));
            if !stated {
                r.tooltip.dismissal = None;
            }
            let mut app = cx.new_app();
            let (mut cx, _) = hosted(&mut app, &r);
            let cx = &mut cx;
            rested(cx, "a");
            assert!(stands_in(cx, 500));
            press(cx);
            redraw(cx);
            assert_eq!(stands_in(cx, 0), stated, "{what}");
            assert_eq!(vanishes(cx), !stated, "{what}");
            assert_eq!(stands_in(cx, 500), stated, "{what}: later");
            point_at(cx, "b");
            let next = if stated { 700 } else { 20 };
            assert!(!stands_in(cx, next - 1), "{what}: {next} ms on the next");
            assert!(stands_in(cx, 1), "{what}");
        }
    }
}

/// K1284: under `QToolTip` a key pressed before the tooltip came cancels it,
/// Shift alone, held still, too; it comes the whole delay after the pointer
/// has moved. Without the reader the move inside the control brings none.
#[gpui::test]
fn a_key_cancels_a_q_tool_tip_to_come_until_the_pointer_moves(cx: &mut TestAppContext) {
    let held: fn(&mut VisualTestContext) = |cx| cx.simulate_modifiers_change(Modifiers::shift());
    for (what, press) in KEYS.into_iter().chain([("Shift held", held)]) {
        let mut app = cx.new_app();
        let (mut cx, _) = hosted(&mut app, &kde());
        let cx = &mut cx;
        point_at(cx, "a");
        assert!(!stands_in(cx, 400));
        press(cx);
        assert!(!stands_in(cx, 300), "{what}: not at its time");
        assert!(!stands_in(cx, 5000), "{what}: nor later");
        let at = bounds(cx, "a").center() + point(px(3.), px(0.));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        assert!(!stands_in(cx, 699), "{what}: the whole delay");
        assert!(stands_in(cx, 1), "{what}: after the move");
    }
}

/// K974, K1063: under `QToolTip` a tooltip the window's going inactive took
/// away stays away as the window comes back with the pointer at rest, and
/// comes the whole delay after the first move, soon after the last one was
/// shown too; a move in the inactive window shows none and stands in for no
/// later one. So does one whose control the pointer reached meanwhile.
/// Without the reader the move inside the control brings none, and the
/// control reached meanwhile shows its own in the inactive window.
#[gpui::test]
fn after_the_window_was_inactive_a_q_tool_tip_waits_for_a_move(cx: &mut TestAppContext) {
    for came_meanwhile in [false, true] {
        for rest in [300, 5000] {
            let mut app = cx.new_app();
            let (mut cx, _) = hosted(&mut app, &kde());
            let cx = &mut cx;
            let at = bounds(cx, "a").center();
            let move_by = |cx: &mut VisualTestContext, by: f32| {
                cx.simulate_mouse_move(at + point(px(by), px(0.)), None, Modifiers::default());
            };
            rested(cx, if came_meanwhile { "b" } else { "a" });
            // It has begun to fade in by then, so there is some to fade out.
            assert!(stands_in(cx, 500));
            cx.deactivate_window();
            redraw(cx);
            assert!(!stands_in(cx, 0) && vanishes(cx), "it goes, fading");
            move_by(cx, 3.);
            assert!(!stands_in(cx, rest), "in the inactive window");
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            assert!(!stands_in(cx, rest), "at rest in the active one");
            move_by(cx, 4.);
            assert!(!stands_in(cx, 699), "the whole delay");
            assert!(stands_in(cx, 1), "after the move");
        }
    }
}

/// The click or the wheel on a control that comes as its window becomes the
/// active one keeps the tooltip away until the pointer has left the control,
/// whether the window hears of it first or of its being active. Without the
/// press kept through the activation the next small move brought the
/// tooltip up over the control just clicked.
#[gpui::test]
fn the_click_that_activates_the_window_brings_no_tooltip(cx: &mut TestAppContext) {
    let press: fn(&mut VisualTestContext) = |cx| {
        let at = bounds(cx, "a").center();
        cx.simulate_click(at, Modifiers::default());
    };
    let wheel: fn(&mut VisualTestContext) = |cx| {
        let position = bounds(cx, "a").center();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-10.))),
            ..Default::default()
        });
    };
    for (what, act) in [("the click", press), ("the wheel", wheel)] {
        for first in [true, false] {
            let mut app = cx.new_app();
            let (mut cx, _) = hosted(&mut app, &kde());
            let cx = &mut cx;
            rested(cx, "a");
            cx.deactivate_window();
            // gpui asks the platform for the pointer as a window's being
            // active changes, and the test platform has it at the origin.
            point_at(cx, "a");
            wait(cx, 3000);
            if first {
                act(cx);
            }
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            point_at(cx, "a");
            if !first {
                act(cx);
            }
            let at = bounds(cx, "a").center() + point(px(3.), px(0.));
            cx.simulate_mouse_move(at, None, Modifiers::default());
            assert!(!stands_in(cx, 5000), "{what}, {first}: after a move");
            point_away(cx);
            point_at(cx, "a");
            assert!(!stands_in(cx, 699), "{what}, {first}");
            assert!(stands_in(cx, 1), "{what}, {first}: come back");
        }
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

/// gpui-component's own tooltip comes after the theme's whole delay, after
/// one of ours too: by then ours has gone and no two stand together.
#[gpui::test]
fn components_tooltip_waits_the_whole_delay_after_ours(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &kde());
    let cx = &mut cx;
    rested(cx, "a");
    assert!(stands_in(cx, 1000));
    point_at(cx, "theirs");
    assert!(!stands_in(cx, 300), "ours left");
    wait(cx, 399);
    redraw(cx);
    let before = fills(cx).len();
    wait(cx, 1);
    redraw(cx);
    wait(cx, 100);
    redraw(cx);
    assert!(fills(cx).len() > before, "theirs after 700 ms");
    // What is left of our fade then (`it_fades_out_in_600_ms…`).
    assert!(vanishes(cx));
    assert!(!stands_in(cx, 100) && !vanishes(cx));
}

/// `build` in a window 1000 by 600 opened after `r` was applied.
fn hosted_in(cx: &mut TestAppContext, r: &ResolvedTheme, build: Build) -> VisualTestContext {
    cx.update(|cx| {
        gpui_component::init(cx);
        apply(cx, r);
    });
    let handle = cx.add_window(|window, cx| {
        let view = cx.new(|_| Harness { build });
        gpui_component::Root::new(view, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    cx.simulate_resize(size(px(1000.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(&mut cx);
    cx
}

/// A control `w` by `h` named `id`.
fn control(id: &'static str, w: f32, h: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .w(px(w))
        .h(px(h))
}

/// What takes a tooltip away also ends the delay of one that is to come.
#[gpui::test]
fn a_tooltip_to_come_does_not(cx: &mut TestAppContext) {
    let (mut cx, page) = hosted(cx, &kde());
    let cx = &mut cx;
    point_at(cx, "a");
    wait(cx, 400);
    cx.deactivate_window();
    assert!(!stands_in(cx, 5000), "another window");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    point_away(cx);
    point_at(cx, "a");
    wait(cx, 400);
    let focus = page.read_with(cx, |page, _| page.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    redraw(cx);
    assert!(!stands_in(cx, 5000), "the focus");
}

/// The wheel is heard over an area that scrolls, which keeps it from what
/// lies round it.
///
/// The next one waits the whole delay under `QToolTip` alone. WinUI's goes as
/// its control moves, and not with the wheel (W-125).
#[gpui::test]
fn the_wheel_over_a_scroll_area_takes_it_away(cx: &mut TestAppContext) {
    for (r, next) in [
        (kde(), 700),
        (closed_by(TooltipDismissal::GtkTooltip), 20),
        (closed_by(TooltipDismissal::WinUiToolTip), 20),
    ] {
        let rule = r.tooltip.dismissal;
        let handle = gpui::ScrollHandle::new();
        let tracked = handle.clone();
        let build: Build = Box::new(move |window, cx| {
            let rows = div().h(px(800.)).child(hosted_tooltip(
                control("a", 120., 30.),
                "Saves",
                window,
                cx,
            ));
            div()
                .flex()
                .pt(px(60.))
                .gap(px(40.))
                .child(
                    div()
                        .size(px(200.))
                        .child(crate::widgets::scroll_area("area", &tracked, rows)),
                )
                .child(hosted_tooltip(control("b", 120., 30.), "Opens", window, cx))
                .into_any_element()
        });
        let mut app = cx.new_app();
        let mut cx = hosted_in(&mut app, &r, build);
        let cx = &mut cx;
        rested(cx, "a");
        assert!(stands_in(cx, 1000));
        let position = bounds(cx, "a").center();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-10.))),
            ..Default::default()
        });
        assert!(handle.offset().y < px(0.), "the area scrolled");
        redraw(cx);
        assert!(!stands_in(cx, 0), "{rule:?}: taken away");
        point_at(cx, "b");
        assert!(!stands_in(cx, next - 1), "{rule:?}: the next one");
        assert!(stands_in(cx, 1), "{rule:?}");
    }
}

/// kde-breeze's times under another platform's `tooltip.dismissal`, the
/// shorter delay counted from the closing as both others count it.
fn closed_by(rule: TooltipDismissal) -> ResolvedTheme {
    let mut r = kde();
    r.tooltip.dismissal = Some(rule);
    r.timings.tooltip_reshow_from = Some(native_theme::TooltipReshowFrom::Closed);
    r
}

fn press_a(cx: &mut VisualTestContext, button: gpui::MouseButton) {
    let at = bounds(cx, "a").center();
    cx.simulate_mouse_down(at, button, Modifiers::default());
    cx.simulate_mouse_up(at, button, Modifiers::default());
}

/// A step of the wheel over `a`, where nothing scrolls.
fn turn(cx: &mut VisualTestContext) {
    let position = bounds(cx, "a").center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-10.))),
        ..Default::default()
    });
}

/// The pointer `by` from the middle of `a`, which is 120 wide.
fn point_on_a(cx: &mut VisualTestContext, by: f32) {
    let at = bounds(cx, "a").center() + point(px(by), px(0.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
}

type Act = fn(&mut VisualTestContext);

/// GN-92.19, GN-92.20: under `GtkTooltip` a press of either button, a key and
/// the wheel close it; at rest none comes, and after the pointer's next move on
/// the same control its own comes back, soon within the time that counts from
/// the closing and after the whole delay beyond it; the neighbour's comes soon
/// too. Without the rule the control had to be left, and each ended that time.
#[gpui::test]
fn gtk_s_tooltip_comes_back_at_the_next_move(cx: &mut TestAppContext) {
    let acts: [(&str, Act); 6] = [
        ("the left button", |cx| press_a(cx, gpui::MouseButton::Left)),
        ("the right button", |cx| {
            press_a(cx, gpui::MouseButton::Right);
        }),
        ("a letter", |cx| activate_key(cx, "x")),
        ("Escape", |cx| activate_key(cx, "escape")),
        ("Shift alone", shift),
        ("the wheel", turn),
    ];
    for (what, act) in acts {
        for (rest, back) in [(500, 20), (2500, 700)] {
            let mut app = cx.new_app();
            let (mut cx, _) = hosted(&mut app, &closed_by(TooltipDismissal::GtkTooltip));
            let cx = &mut cx;
            rested(cx, "a");
            // Longer than the 2000 ms would have run from its showing.
            assert!(stands_in(cx, 3000));
            act(cx);
            redraw(cx);
            assert!(!stands_in(cx, 0), "{what}");
            assert!(!stands_in(cx, rest), "{what}: at rest");
            point_on_a(cx, 8.);
            assert!(!stands_in(cx, back - 1), "{what}, {rest}: on the same");
            assert!(stands_in(cx, 1), "{what}, {rest}: on the same");

            act(cx);
            redraw(cx);
            assert!(!stands_in(cx, 0), "{what}: once more");
            point_at(cx, "b");
            assert!(!stands_in(cx, 19), "{what}: the neighbour's");
            assert!(stands_in(cx, 1), "{what}: the neighbour's");
        }
    }
}

/// GN-92.19: a modifier closes GTK's tooltip at its press, as any key, and its
/// release closes nothing. gpui tells a modifier as a key at the release alone.
#[gpui::test]
fn gtk_s_tooltip_goes_at_a_modifier_s_press(cx: &mut TestAppContext) {
    let (mut cx, page) = hosted(cx, &closed_by(TooltipDismissal::GtkTooltip));
    let cx = &mut cx;
    let focus = page.read_with(cx, |page, _| page.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    redraw(cx);
    rested(cx, "a");
    cx.simulate_modifiers_change(Modifiers::shift());
    redraw(cx);
    assert!(!stands_in(cx, 0), "at the press");
    point_on_a(cx, 8.);
    assert!(stands_in(cx, 20));
    cx.simulate_modifiers_change(Modifiers::default());
    redraw(cx);
    assert!(stands_in(cx, 0), "the release closes nothing");
}

/// GN-92.21: under `GtkTooltip` the window's loss of the focus leaves the
/// tooltip, and the neighbour's comes soon in the window without it.
#[gpui::test]
fn gtk_s_tooltip_stays_as_the_window_loses_the_focus(cx: &mut TestAppContext) {
    let (mut cx, _) = hosted(cx, &closed_by(TooltipDismissal::GtkTooltip));
    let cx = &mut cx;
    rested(cx, "a");
    cx.deactivate_window();
    // gpui asks the platform for the pointer as a window's being active
    // changes, and the test platform has it at the origin.
    point_at(cx, "a");
    assert!(stands_in(cx, 1000));
    point_at(cx, "b");
    assert!(!stands_in(cx, 19));
    assert!(stands_in(cx, 1));
}

/// W-125, W-126: under `WinUiToolTip` the left button's press and Ctrl alone
/// close it, and none comes before the pointer has left the control; the
/// neighbour's comes soon. The right button, any other key and the wheel
/// where nothing scrolls leave it.
#[gpui::test]
fn winui_s_tooltip_goes_with_a_press_and_ctrl(cx: &mut TestAppContext) {
    let leaving: [(&str, Act); 5] = [
        ("the right button", |cx| {
            press_a(cx, gpui::MouseButton::Right);
        }),
        ("a letter", |cx| activate_key(cx, "x")),
        ("Escape", |cx| activate_key(cx, "escape")),
        ("Shift alone", shift),
        ("the wheel", turn),
    ];
    for (what, act) in leaving {
        let mut app = cx.new_app();
        let (mut cx, _) = hosted(&mut app, &closed_by(TooltipDismissal::WinUiToolTip));
        let cx = &mut cx;
        rested(cx, "a");
        act(cx);
        redraw(cx);
        assert!(stands_in(cx, 1000), "{what}");
    }
    let closing: [(&str, Act); 2] = [
        ("the left button", |cx| press_a(cx, gpui::MouseButton::Left)),
        ("Ctrl alone", |cx| {
            cx.simulate_modifiers_change(Modifiers::control());
            cx.simulate_modifiers_change(Modifiers::default());
        }),
    ];
    for (what, act) in closing {
        let mut app = cx.new_app();
        let (mut cx, _) = hosted(&mut app, &closed_by(TooltipDismissal::WinUiToolTip));
        let cx = &mut cx;
        rested(cx, "a");
        assert!(stands_in(cx, 3000));
        act(cx);
        redraw(cx);
        assert!(!stands_in(cx, 0), "{what}");
        point_at(cx, "b");
        assert!(!stands_in(cx, 19), "{what}: the neighbour's");
        assert!(stands_in(cx, 1), "{what}: the neighbour's");
        point_at(cx, "a");
        assert!(stands_in(cx, 20), "{what}: back on it");
        act(cx);
        point_on_a(cx, 8.);
        assert!(!stands_in(cx, 5000), "{what}: not left");
        point_away(cx);
        point_at(cx, "a");
        assert!(!stands_in(cx, 699), "{what}: come back");
        assert!(stands_in(cx, 1), "{what}: come back");
    }
}

/// W-125: WinUI's tooltip goes as its control loses the focus, to another
/// control or with the window's, and stays where the control has none.
#[gpui::test]
fn winui_s_tooltip_goes_with_its_control_s_focus(cx: &mut TestAppContext) {
    for focused in [true, false] {
        for window_too in [true, false] {
            let what = format!("focused {focused}, the window {window_too}");
            let mut app = cx.new_app();
            let handles = app.update(|cx| [(); 3].map(|()| cx.focus_handle()));
            let [a, b, c] = handles.clone();
            let build: Build = Box::new(move |window, cx| {
                let one = control("a", 120., 30.).track_focus(&a);
                let two = control("b", 120., 30.).track_focus(&b);
                div()
                    .flex()
                    .pt(px(60.))
                    .gap(px(40.))
                    .child(hosted_tooltip(one, "Saves", window, cx))
                    .child(hosted_tooltip(two, "Opens", window, cx))
                    .child(control("c", 120., 30.).track_focus(&c))
                    .into_any_element()
            });
            let rule = closed_by(TooltipDismissal::WinUiToolTip);
            let mut cx = hosted_in(&mut app, &rule, build);
            let cx = &mut cx;
            let [a, b, c] = handles;
            let first = if focused { a } else { b };
            cx.update(|window, cx| first.focus(window, cx));
            redraw(cx);
            rested(cx, "a");
            if window_too {
                cx.deactivate_window();
                point_at(cx, "a");
            } else {
                cx.update(|window, cx| c.focus(window, cx));
            }
            redraw(cx);
            assert_eq!(stands_in(cx, 100), !focused, "{what}");
            point_on_a(cx, 8.);
            assert_eq!(stands_in(cx, 1000), !focused, "{what}: after a move");
            point_at(cx, "b");
            assert!(!stands_in(cx, 19), "{what}: the neighbour's");
            assert!(stands_in(cx, 1), "{what}: the neighbour's");
        }
    }
}

/// A button with a tooltip in a row with one: the innermost under the
/// pointer shows its own, coming at once onto the button and going back to
/// the row alike.
#[gpui::test]
fn the_innermost_control_shows_its_tooltip(cx: &mut TestAppContext) {
    let build: Build = Box::new(|window, cx| {
        let button = hosted_tooltip(control("button", 60., 30.), "Button", window, cx);
        let row = control("row", 400., 30.).child(button);
        div()
            .pt(px(60.))
            .child(hosted_tooltip(row, "The row's longer text", window, cx))
            .into_any_element()
    });
    let mut cx = hosted_in(cx, &kde(), build);
    let cx = &mut cx;
    let wide = |cx: &mut VisualTestContext| bounds(cx, "native-tooltip-text").size.width;
    let on_row = bounds(cx, "row").center();
    rested(cx, "button");
    let buttons = wide(cx);
    cx.simulate_mouse_move(on_row, None, Modifiers::default());
    assert!(stands_in(cx, 20), "back on the row");
    let rows = wide(cx);
    assert!(rows > buttons, "{rows:?} and {buttons:?}");
    point_at(cx, "button");
    assert!(stands_in(cx, 20));
    assert_eq!(wide(cx), buttons);
    point_away(cx);
    assert!(stands_in(cx, 299), "left both: it lingers");
    assert_eq!(wide(cx), buttons);
    assert!(!stands_in(cx, 1));

    cx.simulate_mouse_move(on_row, None, Modifiers::default());
    assert!(stands_in(cx, 20));
    assert_eq!(wide(cx), rows, "the row first");
}

/// W-126: after a press under `WinUiToolTip` the row round the button gets its
/// own tooltip at the pointer's next move on the button, soon as after any
/// closing, and after Ctrl alone none comes. Without `Tips::forget` the button
/// stays the innermost and the row's never comes.
#[gpui::test]
fn winui_s_row_takes_over_from_its_pressed_button(cx: &mut TestAppContext) {
    for pressed in [true, false] {
        let build: Build = Box::new(|window, cx| {
            let button = hosted_tooltip(control("button", 60., 30.), "Button", window, cx);
            let row = control("row", 400., 30.).child(button);
            div()
                .pt(px(60.))
                .child(hosted_tooltip(row, "The row's longer text", window, cx))
                .into_any_element()
        });
        let mut app = cx.new_app();
        let rule = closed_by(TooltipDismissal::WinUiToolTip);
        let mut cx = hosted_in(&mut app, &rule, build);
        let cx = &mut cx;
        let at = bounds(cx, "button").center();
        rested(cx, "button");
        let buttons = bounds(cx, "native-tooltip-text").size.width;
        if pressed {
            cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
        } else {
            cx.simulate_modifiers_change(Modifiers::control());
            cx.simulate_modifiers_change(Modifiers::default());
        }
        redraw(cx);
        assert!(!stands_in(cx, 1000), "pressed {pressed}: at rest");
        cx.simulate_mouse_move(at + point(px(8.), px(0.)), None, Modifiers::default());
        assert!(!stands_in(cx, 19), "pressed {pressed}");
        assert_eq!(stands_in(cx, 1), pressed, "the row's");
        if pressed {
            assert!(bounds(cx, "native-tooltip-text").size.width > buttons);
        } else {
            assert!(!stands_in(cx, 5000), "Ctrl keeps the button");
        }
    }
}

/// W-125: WinUI's tooltip goes as the wheel moves its control, where only the
/// area is drawn again. On GPUI Fast the `Root` is not, and from the second
/// step in a row on the content is moved without being drawn: without
/// `Tips::wheeled`'s look at the next frame it stands on.
#[gpui::test]
fn winui_s_tooltip_goes_as_the_wheel_moves_its_control(cx: &mut TestAppContext) {
    for steps in [1, 3] {
        let handle = gpui::ScrollHandle::new();
        let tracked = handle.clone();
        let build: Build = Box::new(move |window, cx| {
            let tall = hosted_tooltip(control("a", 120., 400.), "Saves", window, cx);
            let rows = div().h(px(800.)).child(tall);
            div()
                .size(px(200.))
                .child(crate::widgets::scroll_area("area", &tracked, rows))
                .into_any_element()
        });
        let mut app = cx.new_app();
        let rule = closed_by(TooltipDismissal::WinUiToolTip);
        let mut cx = hosted_in(&mut app, &rule, build);
        let cx = &mut cx;
        let position = point(px(40.), px(100.));
        let step = |cx: &mut VisualTestContext| {
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(-10.))),
                ..Default::default()
            });
            cx.run_until_parked();
        };
        for _ in 1..steps {
            step(cx);
        }
        cx.simulate_mouse_move(position, None, Modifiers::default());
        assert!(stands_in(cx, 700), "{steps}");
        let before = handle.offset().y;
        step(cx);
        assert!(handle.offset().y < before, "{steps}: the area scrolled");
        assert!(!shown(cx, "native-tooltip"), "{steps}");
    }
}

/// A modifier let go in another window is not told here: GTK's tooltip goes at
/// its next press all the same. Without the reset in `Tips::turned` the
/// modifier counts as held still and the tooltip stays.
#[gpui::test]
fn a_modifier_let_go_in_another_window_is_pressed_anew(cx: &mut TestAppContext) {
    let (mut cx, page) = hosted(cx, &closed_by(TooltipDismissal::GtkTooltip));
    let cx = &mut cx;
    let focus = page.read_with(cx, |page, _| page.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    redraw(cx);
    cx.simulate_modifiers_change(Modifiers::shift());
    cx.deactivate_window();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    rested(cx, "a");
    cx.simulate_modifiers_change(Modifiers::shift());
    redraw(cx);
    assert!(!stands_in(cx, 0), "at the press");
}

/// Where the theme states no `tooltip.dismissal` a change of focus takes the
/// tooltip away and leaves the shorter delay, which `QToolTip` alone ends.
#[gpui::test]
fn the_focus_leaves_the_short_delay_where_nothing_is_stated(cx: &mut TestAppContext) {
    let mut r = kde();
    r.tooltip.dismissal = None;
    let (mut cx, page) = hosted(cx, &r);
    let cx = &mut cx;
    rested(cx, "a");
    let focus = page.read_with(cx, |page, _| page.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    redraw(cx);
    assert!(!stands_in(cx, 0), "gone");
    point_at(cx, "b");
    assert!(!stands_in(cx, 19));
    assert!(stands_in(cx, 1), "the neighbour's comes soon");
}

/// What a screen reader hears: the tooltip as one, and its text as the
/// control's description unless the control is given another.
#[gpui::test]
fn a_tooltip_is_told(cx: &mut TestAppContext) {
    let build: Build = Box::new(|window, cx| {
        let named = |id, name: &'static str| {
            let control = control(id, 120., 30.).role(gpui::Role::Button);
            hosted_tooltip(control.aria_label(name), "Saves the file", window, cx)
        };
        div()
            .pt(px(60.))
            .child(named("a", "Save"))
            .child(named("b", "Keep").aria_description("Own"))
            .child(crate::widgets::Button::new("icon").tooltip("Print"))
            .into_any_element()
    });
    let mut cx = hosted_in(cx, &kde(), build);
    let cx = &mut cx;
    rested(cx, "a");
    let tree = a11y_tree(cx);
    let described = |name: &str| {
        tree.iter()
            .find(|aria| aria["label"] == name)
            .map(|aria| aria["description"].as_str().map(str::to_owned))
    };
    assert_eq!(described("Save"), Some(Some("Saves the file".into())));
    assert_eq!(described("Keep"), Some(Some("Own".into())));
    assert_eq!(described("Print"), Some(None), "its name already");
    let tips: Vec<_> = tree.iter().filter(|a| a["role"] == "Tooltip").collect();
    assert_eq!(tips.len(), 1, "{tree:?}");
    assert_eq!(tips[0]["label"], "Saves the file");
}

/// A tooltip gpui cannot draw as stated is gpui-component's, which goes at
/// once: none of it stands whole through the exit.
#[gpui::test]
fn components_panel_goes_at_once(cx: &mut TestAppContext) {
    let mut r = kde();
    r.tooltip.panel.corners.radius = native_theme::CornerRadius::Uniform(f32::INFINITY);
    let (mut cx, _) = hosted(cx, &r);
    let cx = &mut cx;
    let none = fills(cx).len();
    point_at(cx, "a");
    assert!(!stands_in(cx, 700), "not ours");
    assert!(fills(cx).len() > none, "theirs");
    point_away(cx);
    assert!(!stands_in(cx, 300));
    assert_eq!(fills(cx).len(), none);
}

/// In a dialog and in a sheet, at the window's edges and right to left a
/// tooltip stands in the window, by its control, and over the panel.
#[gpui::test]
fn a_tooltip_stands_in_the_window_everywhere(cx: &mut TestAppContext) {
    let view = Bounds::new(point(px(0.), px(0.)), size(px(1000.), px(600.)));
    let text = "A tooltip that says somewhat more than fits beside its control";
    for rtl in [false, true] {
        let mut app = cx.new_app();
        let build: Build = Box::new(move |window, cx| {
            let corner = |id, right: bool, bottom: bool| {
                let at = hosted_tooltip(control(id, 20., 20.), text, window, cx).absolute();
                let at = if right {
                    at.left(px(970.))
                } else {
                    at.left_0()
                };
                if bottom { at.top(px(570.)) } else { at.top_0() }
            };
            div()
                .size_full()
                .child(corner("top-left", false, false))
                .child(corner("top-right", true, false))
                .child(corner("bottom-left", false, true))
                .child(corner("bottom-right", true, true))
                .into_any_element()
        });
        let mut cx = hosted_in(&mut app, &kde(), build);
        let cx = &mut cx;
        if rtl {
            cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
            redraw(cx);
        }
        for corner in ["top-left", "top-right", "bottom-left", "bottom-right"] {
            point_away(cx);
            wait(cx, 3000);
            rested(cx, corner);
            let tip = bounds(cx, "native-tooltip");
            assert!(tip.is_contained_within(&view), "{corner}: {tip:?}");
        }
        for panel in ["native-dialog-0", "native-sheet"] {
            point_away(cx);
            cx.update(|window, cx| {
                let shown = if panel == "native-sheet" {
                    let side = gpui_base::Placement::Right;
                    crate::widgets::open_sheet(side, window, cx, |sheet, window, cx| {
                        let control = control("in-sheet", 120., 30.);
                        sheet.child(hosted_tooltip(control, "In it", window, cx))
                    })
                } else {
                    crate::widgets::open_dialog(window, cx, |dialog, window, cx| {
                        let control = control("in-dialog", 120., 30.);
                        dialog.child(hosted_tooltip(control, "In it", window, cx))
                    })
                };
                assert_eq!(shown, crate::widgets::Shown::Ours);
            });
            wait(cx, 1000);
            redraw(cx);
            let inside = if panel == "native-sheet" {
                "in-sheet"
            } else {
                "in-dialog"
            };
            rested(cx, inside);
            let (tip, at) = (bounds(cx, "native-tooltip"), bounds(cx, inside));
            assert!(tip.is_contained_within(&view), "{inside}: {tip:?}");
            assert!(tip.left() < at.right() && tip.right() > at.left());
            wait(cx, 200);
            redraw(cx);
            assert!(near(share(cx, "native-tooltip", &kde()), 1.), "{inside}");
            activate_key(cx, "escape");
            wait(cx, 1000);
            redraw(cx);
        }
    }
}
