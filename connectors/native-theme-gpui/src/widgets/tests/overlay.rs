//! G12's tests for the dialog, the sheet and the toast (0.8.3 spec, the
//! gpui part, G12, Tests): what opens in a window without a host, the
//! dialog's place, size, motion, focus and ways to close it, its parts'
//! colours, and the icons by name.

use std::time::Duration;

use gpui::{FocusHandle, Hsla, MouseButton, Size, StatefulInteractiveElement as _, size};
use gpui_component::WindowExt as _;
use native_theme::{ResolvedTheme, StatusKind};

use super::*;

/// The page under the overlays: a focusable square that counts its clicks.
struct Page {
    focus: FocusHandle,
    clicks: Rc<Cell<usize>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().size_full().child(
            gpui_base::Button::new("under")
                .track_focus(&self.focus)
                .debug_selector(|| "under".into())
                .size(px(40.))
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
        )
    }
}

/// A window with a `Root`, its page focused.
struct Opened {
    focus: FocusHandle,
    clicks: Rc<Cell<usize>>,
}

/// Opens [`Page`] in a `Root` of `area`; `gpui_component::init` has run.
fn root_window(cx: &mut TestAppContext, area: Size<Pixels>) -> (VisualTestContext, Opened) {
    let clicks = Rc::new(Cell::new(0));
    let focus = cx.update(|cx| cx.focus_handle());
    let page = Page {
        focus: focus.clone(),
        clicks: clicks.clone(),
    };
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|_| page);
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    cx.simulate_resize(area);
    cx.update(|window, cx| focus.focus(window, cx));
    redraw(&mut cx);
    (cx, Opened { focus, clicks })
}

/// A 1000 by 800 window under `r`, opened after `apply`.
fn themed(cx: &mut TestAppContext, r: &ResolvedTheme) -> (VisualTestContext, Opened) {
    install(cx, r);
    root_window(cx, size(px(1000.), px(800.)))
}

fn install(cx: &mut TestAppContext, r: &ResolvedTheme) {
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

fn adwaita() -> ResolvedTheme {
    preset_resolved(Preset::Adwaita, &ThemeContext::light())
}

/// A body 300 px wide and `height` high.
fn body(height: f32) -> AnyElement {
    div()
        .debug_selector(|| "body".into())
        .flex_none()
        .w(px(300.))
        .h(px(height))
        .into_any_element()
}

/// A dialog titled, with a body `height` high and two buttons.
fn sample(dialog: Dialog, height: f32) -> Dialog {
    dialog
        .title("Title")
        .child(body(height))
        .buttons(DialogButton::new("OK"), DialogButton::new("Cancel"))
}

fn open(cx: &mut VisualTestContext, f: impl Fn(Dialog) -> Dialog + 'static) {
    cx.update(|window, cx| open_dialog(window, cx, move |dialog, _, _| f(dialog)));
    cx.run_until_parked();
    redraw(cx);
}

/// `ms` later on the test's clock, one frame drawn.
pub(super) fn later(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    redraw(cx);
}

/// Every motion over and the last frames drawn.
pub(super) fn settle(cx: &mut VisualTestContext) {
    later(cx, 1000);
    later(cx, 1);
}

pub(super) fn press(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    settle(cx);
}

pub(super) fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn logical(b: Bounds<gpui::ScaledPixels>, scale: f32) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(b.origin.x.0 / scale), px(b.origin.y.0 / scale)),
        size: size(px(b.size.width.0 / scale), px(b.size.height.0 / scale)),
    }
}

/// The solid quads painted, in the window's logical pixels, on official
/// GPUI in paint order.
pub(super) fn fills(cx: &mut VisualTestContext) -> Vec<(Bounds<Pixels>, Hsla)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter_map(|q| Some((logical(q.bounds, scale), q.background.as_solid()?)))
            .collect()
    })
}

/// The last solid colour painted exactly over `b`, within half a device
/// pixel.
pub(super) fn fill_on(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<Hsla> {
    let near = |x: Pixels, y: Pixels| (x - y).abs() <= px(0.25);
    fills(cx)
        .into_iter()
        .rfind(|(q, _)| {
            near(q.origin.x, b.origin.x)
                && near(q.origin.y, b.origin.y)
                && near(q.size.width, b.size.width)
                && near(q.size.height, b.size.height)
        })
        .map(|(_, colour)| colour)
}

fn viewport(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.update(|window, _| Bounds {
        origin: point(px(0.), px(0.)),
        size: window.viewport_size(),
    })
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// Clicks outside every panel, in the window's top left corner, where the
/// page's square lies.
fn click_outside(cx: &mut VisualTestContext) {
    cx.simulate_click(point(px(20.), px(20.)), Modifiers::default());
}

/// Opens our three overlays in `cx` and closes the dialog and the sheet,
/// each of which must be gpui-component's.
fn upstream_three(cx: &mut VisualTestContext) {
    assert!(!cx.update(|window, cx| has_overlay_host(window, cx)));
    let accepted = Rc::new(Cell::new(0));
    let counted = accepted.clone();
    open(cx, move |dialog| {
        let counted = counted.clone();
        dialog.title("Title").child(body(40.)).buttons(
            DialogButton::new("OK").on_click(move |_, _| {
                counted.set(counted.get() + 1);
                true
            }),
            DialogButton::new("Cancel"),
        )
    });
    settle(cx);
    assert!(shown(cx, "dialog-0"), "component's dialog opens");
    assert!(shown(cx, "body"), "with our body");
    press(cx, "enter");
    assert_eq!(accepted.get(), 1, "Enter accepts it");
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));

    open(cx, |dialog| sample(dialog, 40.));
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.update(close_dialog);
    settle(cx);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));

    cx.update(|window, cx| {
        open_sheet(gpui_base::Placement::Bottom, window, cx, |sheet, _, _| {
            sheet.title("Sheet").child(body(40.))
        });
    });
    settle(cx);
    assert!(shown(cx, "sheet-close"), "component's sheet opens");
    cx.update(close_sheet);
    settle(cx);
    assert!(!cx.update(|window, cx| window.has_active_sheet(cx)));

    cx.update(|window, cx| show_toast(Toast::new("Saved"), window, cx));
    cx.run_until_parked();
    assert_eq!(
        cx.update(|window, cx| window.notifications(cx).len()),
        1,
        "component's notification is shown"
    );
}

/// A `Root` takes its plugins when it is made, so a window opened before
/// the first `apply` has no host: component's overlays open in it.
#[gpui::test]
fn a_window_opened_before_apply_shows_components_dialog_sheet_and_toast(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let (mut window, _) = root_window(cx, size(px(1000.), px(800.)));
    install(cx, &kde());
    upstream_three(&mut window);
}

/// Without `apply` there is neither a host nor a theme.
#[gpui::test]
fn without_a_theme_the_overlays_are_components(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let (mut cx, _) = root_window(cx, size(px(1000.), px(800.)));
    upstream_three(&mut cx);
}

/// A theme that states what cannot be drawn opens component's dialog, in a
/// window with a host too, and one installed while ours is open puts
/// component's in its place.
#[gpui::test]
fn a_theme_it_cannot_draw_opens_components_dialog(cx: &mut TestAppContext) {
    let (mut window, _) = themed(cx, &kde());
    open(&mut window, |dialog| sample(dialog, 40.));
    assert!(shown(&mut window, "native-dialog-0"));
    let mut unstated = kde();
    unstated.dialog.window_margin = Some(f32::NAN);
    install(cx, &unstated);
    settle(&mut window);
    assert!(!shown(&mut window, "native-dialog-0"));
    assert!(
        shown(&mut window, "dialog-0"),
        "component's takes its place"
    );
    window.update(close_dialog);
    settle(&mut window);
    open(&mut window, |dialog| sample(dialog, 40.));
    assert!(shown(&mut window, "dialog-0"), "component's opens");
}

/// Under kde-breeze the panel is as wide as its body with the panel's side
/// paddings and lines, in the middle of the window (K65, K189), and never
/// nearer its edge than `dialog.window_margin`; under adwaita, which states
/// neither, component's 448 px, at most the panel's greatest width, a tenth
/// of the window down.
#[gpui::test]
fn a_dialog_is_centred_and_sized_in_three_window_sizes(cx: &mut TestAppContext) {
    let r = kde();
    let sides = r.dialog.panel.padding.left
        + r.dialog.panel.padding.right
        + crate::widgets::button::bands_inside(&r.dialog.panel, "dialog.panel")
            .iter()
            .skip(1)
            .step_by(2)
            .flatten()
            .sum::<f32>();
    assert!(near(sides, 18.0), "8 and 1 on each side: {sides}");
    install(cx, &r);
    for (area, width) in [
        (size(px(1000.), px(800.)), 300.0 + sides),
        (size(px(640.), px(480.)), 300.0 + sides),
        (size(px(200.), px(480.)), 184.0),
    ] {
        let (mut window, _) = root_window(cx, area);
        open(&mut window, |dialog| {
            dialog.child(body(60.)).closable(false)
        });
        settle(&mut window);
        let panel = bounds(&mut window, "native-dialog-0");
        assert!(
            near(f32::from(panel.size.width), width),
            "{area:?}: {panel:?}"
        );
        let middle = centre(viewport(&mut window));
        assert!(near(f32::from(panel.center().x), f32::from(middle.x)));
        assert!(
            (panel.center().y - middle.y).abs() <= px(0.5),
            "{area:?}: {panel:?}"
        );
    }

    let r = adwaita();
    assert_eq!(
        (r.dialog.placement, r.dialog.width_from_content),
        (None, None)
    );
    install(cx, &r);
    let (mut window, _) = root_window(cx, size(px(1000.), px(800.)));
    open(&mut window, |dialog| dialog.child(body(60.)));
    settle(&mut window);
    let panel = bounds(&mut window, "native-dialog-0");
    let most = r.dialog.panel.max_size[0].expect("a stated greatest width");
    assert_eq!(panel.size.width, px(448.0_f32.min(most)), "{most}");
    assert_eq!(panel.origin.y, px(80.));
    assert!(near(f32::from(panel.center().x), 500.0));
}

/// The builder's width wins over the content's.
#[gpui::test]
fn the_builders_width_wins(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.).width(px(500.)));
    settle(&mut cx);
    assert_eq!(bounds(&mut cx, "native-dialog-0").size.width, px(500.));
}

/// The dialog takes the focus, Tab stays within it, and the focus goes back
/// to what had it once the dialog is gone.
#[gpui::test]
fn focus_enters_is_trapped_and_returns(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    for _ in 0..8 {
        press(&mut cx, "tab");
        let (focused, under) =
            cx.update(|window, cx| (window.focused(cx).is_some(), page.focus.is_focused(window)));
        assert!(focused && !under, "Tab stays in the dialog");
    }
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(
        cx.update(|window, _| page.focus.is_focused(window)),
        "the focus is back"
    );
}

/// Escape closes the upper of two, and the lower has the focus again.
#[gpui::test]
fn escape_closes_the_top_of_two_dialogs(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    open(&mut cx, |dialog| sample(dialog, 80.));
    settle(&mut cx);
    assert!(shown(&mut cx, "native-dialog-0") && shown(&mut cx, "native-dialog-1"));
    press(&mut cx, "escape");
    assert!(shown(&mut cx, "native-dialog-0") && !shown(&mut cx, "native-dialog-1"));
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
}

/// Enter accepts the dialog wherever the focus is in it but on another
/// button, which it presses; a button whose handler says no keeps it open.
#[gpui::test]
fn enter_accepts_unless_another_button_has_the_focus(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let opened = |cx: &mut VisualTestContext, closes: bool| {
        let log = log.clone();
        open(cx, move |dialog| {
            let say = |word: &'static str, closes: bool| {
                let log = log.clone();
                move |_: &mut Window, _: &mut App| {
                    log.borrow_mut().push(word);
                    closes
                }
            };
            let closed = log.clone();
            dialog
                .buttons(
                    DialogButton::new("OK").on_click(say("ok", closes)),
                    DialogButton::new("Cancel").on_click(say("cancel", true)),
                )
                .on_close(move |_, _| closed.borrow_mut().push("closed"))
        });
        settle(cx);
    };
    opened(&mut cx, true);
    press(&mut cx, "enter");
    assert_eq!(*log.borrow(), ["ok", "closed"]);
    assert!(!shown(&mut cx, "native-dialog-0"));

    log.borrow_mut().clear();
    opened(&mut cx, false);
    press(&mut cx, "enter");
    assert_eq!(*log.borrow(), ["ok"], "the handler keeps it open");
    assert!(shown(&mut cx, "native-dialog-0"));
    // OK, Cancel; a toolbar's button, the close button, takes no focus.
    for _ in 0..2 {
        press(&mut cx, "tab");
    }
    press(&mut cx, "enter");
    assert_eq!(*log.borrow(), ["ok", "cancel", "closed"]);
    assert!(!shown(&mut cx, "native-dialog-0"));
}

/// Ours stands over component's dialog, one opened after it too: the click
/// on both is ours.
#[gpui::test]
fn our_dialog_stands_over_components(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let clicks = Rc::new(Cell::new(0));
    let counted = clicks.clone();
    open(&mut cx, move |dialog| {
        let counted = counted.clone();
        dialog.child(
            div()
                .id("ours")
                .debug_selector(|| "ours".into())
                .size(px(300.))
                .on_click(move |_, _, _| counted.set(counted.get() + 1)),
        )
    });
    cx.update(|window, cx| {
        window.open_dialog(cx, |dialog, _, _| dialog.centered().child(body(300.)));
    });
    settle(&mut cx);
    let ours = bounds(&mut cx, "ours");
    assert!(bounds(&mut cx, "dialog-0").contains(&ours.center()));
    cx.simulate_click(ours.center(), Modifiers::default());
    assert_eq!(clicks.get(), 1);
}

/// The panel's fill over its box and its stated shadow under its lower
/// edge (K12).
#[gpui::test]
fn the_dialog_panels_shadow_is_read_back(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, |dialog| sample(dialog, 40.));
        settle(&mut cx);
        let panel = bounds(&mut cx, "native-dialog-0");
        let fill = crate::fill(&r.dialog.panel, "fill").expect("a stated fill");
        assert!(
            fills(&mut cx).iter().any(|(b, colour)| *colour == fill
                && panel.contains(&b.center())
                && b.size.width > px(300.)),
            "the panel's fill"
        );
        let below = fills(&mut cx)
            .into_iter()
            .filter(|(b, colour)| {
                let c = b.center();
                c.y > panel.bottom()
                    && c.y < panel.bottom() + px(8.)
                    && c.x > panel.left()
                    && c.x < panel.right()
                    && colour.l == 0.0
                    && colour.a > 0.0
                    && colour.a < 0.3
            })
            .count();
        assert!(below > 0, "the shadow under the panel");
    }
}

/// A body higher than its room scrolls between two lines of
/// `dialog.area_line`, the header's in its last pixel row and the footer's
/// in its first, as wide as the panel within its line (K136).
#[gpui::test]
fn a_long_body_scrolls_between_two_area_lines(cx: &mut TestAppContext) {
    let r = kde();
    let (mut cx, _) = themed(cx, &r);
    open(&mut cx, |dialog| sample(dialog, 2000.));
    settle(&mut cx);
    settle(&mut cx);
    let panel = bounds(&mut cx, "native-dialog-0");
    assert_eq!(
        (panel.top(), panel.bottom()),
        (px(8.), px(792.)),
        "as high as the window leaves it"
    );
    let footer = bounds(&mut cx, "native-dialog-footer");
    let (first, last) = (
        bounds(&mut cx, "native-dialog-header-line"),
        bounds(&mut cx, "native-dialog-footer-line"),
    );
    let body = bounds(&mut cx, "native-dialog-body");
    assert_eq!(first.bottom(), body.top());
    assert_eq!(last.top(), footer.top());
    assert_eq!(last.top(), body.bottom());
    let Some(native_theme::Stroke::Uniform { color, .. }) = r.dialog.area_line else {
        panic!("a stated line");
    };
    let line = Some(crate::hsla(color));
    for b in [first, last] {
        assert_eq!(b.size.height, px(1.));
        assert_eq!(b.size.width, panel.size.width - px(2.));
        assert_eq!(fill_on(&mut cx, b), line);
    }
}

#[gpui::test]
fn a_short_body_has_no_area_line(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    settle(&mut cx);
    assert!(!shown(&mut cx, "native-dialog-header-line"));
    assert!(!shown(&mut cx, "native-dialog-footer-line"));
}

/// kde-breeze's body ends where the buttons' row begins, whose padding is 8;
/// adwaita's one padding keeps component's distance, its top side, at least
/// 8.
#[gpui::test]
fn body_to_buttons_is_8_under_kde_and_unchanged_under_adwaita(cx: &mut TestAppContext) {
    let a = adwaita();
    let [top, ..] = crate::padding_of(&a.dialog.panel);
    let between = top.unwrap_or(16.0).max(8.0);
    for (r, between) in [(kde(), 8.0), (a, between)] {
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, |dialog| sample(dialog, 40.));
        settle(&mut cx);
        let body = bounds(&mut cx, "body");
        let button = bounds(&mut cx, "native-dialog-accept");
        assert!(
            near(f32::from(button.top() - body.bottom()), between),
            "{body:?} to {button:?}, not {between}"
        );
    }
}

/// OK before Cancel under KDE, its row at the panel's right (K136); the
/// accepting button last where the theme puts it right.
#[gpui::test]
fn the_buttons_stand_in_the_themes_order(cx: &mut TestAppContext) {
    for (r, first) in [(kde(), true), (adwaita(), false)] {
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, |dialog| sample(dialog, 40.));
        settle(&mut cx);
        let accept = bounds(&mut cx, "native-dialog-accept");
        let reject = bounds(&mut cx, "native-dialog-reject");
        assert_eq!(accept.left() < reject.left(), first);
        let (one, other) = if first {
            (accept, reject)
        } else {
            (reject, accept)
        };
        assert!(near(
            f32::from(other.left() - one.right()),
            r.dialog.button_gap
        ));
        let panel = bounds(&mut cx, "native-dialog-0");
        assert!(
            panel.right() - other.right() < one.left() - panel.left(),
            "at the panel's right"
        );
    }
}

/// K62's 200 ms QuadInOut: half way at 100 ms the panel has half its
/// opacity and 18 of its 36 px to rise, and the scrim half of its own
/// alpha, 0.3 (K63); with no duration all of it at once.
#[gpui::test]
fn the_entrance_at_half_time_and_at_zero_duration(cx: &mut TestAppContext) {
    let r = kde();
    let fill = crate::fill(&r.dialog.panel, "fill").expect("a stated fill");
    let (mut window, _) = themed(cx, &r);
    open(&mut window, |dialog| sample(dialog, 40.));
    later(&mut window, 100);
    let half = bounds(&mut window, "native-dialog-0");
    let scrim = viewport(&mut window);
    let scrim = fill_on(&mut window, scrim).expect("the scrim");
    assert!(near(scrim.a, 0.15), "{scrim:?}");
    assert!(
        fills(&mut window)
            .iter()
            .any(|(b, c)| half.contains(&b.center())
                && near(c.a, fill.a * 0.5)
                && near(c.l, fill.l)),
        "the panel at half its opacity"
    );
    later(&mut window, 100);
    later(&mut window, 1);
    let rest = bounds(&mut window, "native-dialog-0");
    assert!(near(f32::from(half.top() - rest.top()), 18.0));
    let view = viewport(&mut window);
    assert!(fill_on(&mut window, view).is_some_and(|c| near(c.a, 0.3)));

    let mut still = kde();
    if let Some(t) = &mut still.dialog.entrance_transition {
        t.duration_ms = 0;
    }
    let (mut window, _) = themed(cx, &still);
    open(&mut window, |dialog| sample(dialog, 40.));
    assert_eq!(bounds(&mut window, "native-dialog-0"), rest);
}

/// K62, K189: leaving is the entrance backwards; the page gets the pointer
/// and the focus back only once the dialog is gone.
#[gpui::test]
fn the_dialog_leaves_backwards_and_keeps_the_window_until_gone(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    let rest = bounds(&mut cx, "native-dialog-0");
    cx.update(close_dialog);
    cx.run_until_parked();
    redraw(&mut cx);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_none()),
        "it gives up the focus"
    );
    later(&mut cx, 100);
    let half = bounds(&mut cx, "native-dialog-0");
    assert!(near(f32::from(half.top() - rest.top()), 18.0));
    let view = viewport(&mut cx);
    assert!(fill_on(&mut cx, view).is_some_and(|c| near(c.a, 0.15)));
    click_outside(&mut cx);
    assert_eq!(page.clicks.get(), 0, "the page is still covered");
    later(&mut cx, 100);
    later(&mut cx, 1);
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
    click_outside(&mut cx);
    assert_eq!(page.clicks.get(), 1, "the page has the pointer again");
}

/// K189's `CloseOnReleaseOutside`: the press outside keeps it open, its
/// release closes it; a press on the panel released outside does not, nor
/// does one that is not closable.
#[gpui::test]
fn a_release_outside_closes_it(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    let (out, none) = (point(px(20.), px(20.)), Modifiers::default());
    let within = centre(bounds(&mut cx, "body"));
    cx.simulate_mouse_down(within, MouseButton::Left, none);
    cx.simulate_mouse_up(out, MouseButton::Left, none);
    settle(&mut cx);
    assert!(
        shown(&mut cx, "native-dialog-0"),
        "the press was on the panel"
    );
    cx.simulate_mouse_down(out, MouseButton::Left, none);
    settle(&mut cx);
    assert!(shown(&mut cx, "native-dialog-0"), "not on the press");
    cx.simulate_mouse_up(out, MouseButton::Left, none);
    settle(&mut cx);
    assert!(!shown(&mut cx, "native-dialog-0"));

    open(&mut cx, |dialog| sample(dialog, 40.).closable(false));
    settle(&mut cx);
    cx.simulate_click(out, none);
    press(&mut cx, "escape");
    assert!(shown(&mut cx, "native-dialog-0"), "it is not closable");
    assert!(!shown(&mut cx, "native-dialog-close"));
}

#[cfg(all(target_os = "linux", feature = "system-icons"))]
mod by_name {
    use crate::icon_fixture::{Child, in_child, run, write_scalable_theme};

    use super::*;

    const BOX: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#da4453" d="M0 0h16v16H0z"/></svg>"##;

    /// kde-breeze naming the icon theme `name`.
    fn naming(name: &str) -> ResolvedTheme {
        let mut r = kde();
        r.icons.theme = Some(name.to_owned().into());
        r
    }

    /// The opacity of the images painted over `b`, in paint order.
    #[cfg(feature = "gpui-fast")]
    fn images_on(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<f32> {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            scene_read::scene_images(window)
                .into_iter()
                .filter(|(at, _)| b.contains(&logical(*at, scale).center()))
                .map(|(_, opacity)| opacity)
                .collect()
        })
    }

    /// `window-close-symbolic` at rest, `window-close` under the pointer, in
    /// a box that stays (K136, K191); with neither, the theme's own close
    /// icon or gpui-component's.
    #[gpui::test]
    fn the_close_icon_swaps_on_hover_and_the_box_stays(cx: &mut TestAppContext) {
        const NAME: &str =
            "widgets::tests::overlay::by_name::the_close_icon_swaps_on_hover_and_the_box_stays";
        if !in_child() {
            let ran = run(NAME, Child::kde("both"), |icons| {
                let both = [("window-close-symbolic", BOX), ("window-close", BOX)];
                write_scalable_theme(icons, "both", &both)?;
                write_scalable_theme(icons, "neither", &[])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        let (mut window, _) = themed(cx, &naming("both"));
        open(&mut window, |dialog| sample(dialog, 40.));
        settle(&mut window);
        let button = bounds(&mut window, "native-dialog-close");
        let rest = bounds(&mut window, "native-icon-window-close-symbolic");
        let over = bounds(&mut window, "native-icon-window-close");
        assert_eq!(rest, over, "one lies over the other");
        assert!(button.contains(&rest.center()));
        #[cfg(feature = "gpui-fast")]
        assert_eq!(
            images_on(&mut window, rest)
                .into_iter()
                .filter(|o| *o > 0.0)
                .count(),
            1
        );
        #[cfg(feature = "gpui-fast")]
        let before = images_on(&mut window, rest);
        window.simulate_mouse_move(button.center(), None, Modifiers::default());
        settle(&mut window);
        assert_eq!(bounds(&mut window, "native-dialog-close"), button);
        #[cfg(feature = "gpui-fast")]
        assert_ne!(images_on(&mut window, rest), before, "the other shows");

        let (mut window, _) = themed(cx, &naming("neither"));
        open(&mut window, |dialog| sample(dialog, 40.));
        settle(&mut window);
        assert!(shown(&mut window, "native-dialog-close"));
        assert!(!shown(&mut window, "native-icon-window-close-symbolic"));
    }

    /// K67's icons of OK and Cancel where the theme has the files and its
    /// set is freedesktop's; else none.
    #[gpui::test]
    fn ok_and_cancel_icons_by_name_or_none(cx: &mut TestAppContext) {
        const NAME: &str = "widgets::tests::overlay::by_name::ok_and_cancel_icons_by_name_or_none";
        if !in_child() {
            let ran = run(NAME, Child::kde("named"), |icons| {
                let named = [("dialog-ok", BOX), ("dialog-cancel", BOX)];
                write_scalable_theme(icons, "named", &named)?;
                write_scalable_theme(icons, "bare", &[])
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        let mut unstated = naming("named");
        unstated.dialog.button_icons = None;
        let mut other = naming("named");
        other.icons.set = native_theme::icons::IconSet::Material;
        for (what, r, has) in [
            ("both files", naming("named"), true),
            ("no files", naming("bare"), false),
            ("no statement", unstated, false),
            ("another set", other, false),
        ] {
            let (mut window, _) = themed(cx, &r);
            open(&mut window, |dialog| sample(dialog, 40.));
            settle(&mut window);
            assert_eq!(shown(&mut window, "native-icon-dialog-ok"), has, "{what}");
            assert_eq!(
                shown(&mut window, "native-icon-dialog-cancel"),
                has,
                "{what}"
            );
        }
    }
}

/// The sheet lies along the whole edge in `card.container`, as far in as
/// component's, and Escape closes it.
#[gpui::test]
fn the_sheet_lies_along_its_edge_in_the_cards_frame(cx: &mut TestAppContext) {
    use gpui_base::Placement;
    let r = kde();
    let (mut cx, page) = themed(cx, &r);
    let view = viewport(&mut cx);
    let w = view.size.width;
    let h = view.size.height;
    for (placement, extent, want) in [
        (Placement::Right, None, (px(650.), px(0.), px(350.), h)),
        (Placement::Left, Some(200.), (px(0.), px(0.), px(200.), h)),
        (Placement::Bottom, None, (px(0.), px(450.), w, px(350.))),
        (Placement::Top, Some(100.), (px(0.), px(0.), w, px(100.))),
    ] {
        cx.update(|window, cx| {
            open_sheet(placement, window, cx, move |sheet, _, _| {
                let sheet = sheet.title("Sheet").child(body(40.));
                match extent {
                    Some(extent) => sheet.size(px(extent)),
                    None => sheet,
                }
            });
        });
        settle(&mut cx);
        let sheet = bounds(&mut cx, "native-sheet");
        let (x, y, width, height) = want;
        assert_eq!(sheet.origin, point(x, y), "{placement:?}");
        assert_eq!(sheet.size, size(width, height), "{placement:?}");
        let fill = crate::fill(&r.card.container(WidgetState::NONE), "fill").ok();
        assert!(
            fills(&mut cx)
                .iter()
                .any(|(b, c)| Some(*c) == fill && sheet.contains(&b.center())),
            "{placement:?}: the card's fill"
        );
        press(&mut cx, "escape");
        assert!(!shown(&mut cx, "native-sheet"), "{placement:?}");
        assert!(cx.update(|window, _| page.focus.is_focused(window)));
    }
}

/// A toast is drawn in the popover's panel at component's place, and is
/// gone after its five seconds.
#[gpui::test]
fn a_toast_is_the_popovers_panel_and_goes_by_itself(cx: &mut TestAppContext) {
    let r = kde();
    let (mut cx, _) = themed(cx, &r);
    cx.update(|window, cx| {
        let toast = Toast::new("Saved")
            .body("The file was written.")
            .kind(StatusKind::Success);
        show_toast(toast, window, cx);
    });
    settle(&mut cx);
    settle(&mut cx);
    let toast = bounds(&mut cx, "native-toast");
    let right = cx.update(|_, cx| {
        use gpui_component::ActiveTheme as _;
        cx.theme().notification.margins.right
    });
    assert!((px(1000.) - toast.right() - right).abs() < px(0.5));
    let fill = crate::fill(&r.popover.panel, "fill").ok();
    assert!(
        fills(&mut cx)
            .iter()
            .any(|(b, c)| Some(*c) == fill && toast.contains(&b.center())),
        "the popover's fill"
    );
    for _ in 0..12 {
        later(&mut cx, 500);
    }
    assert!(!shown(&mut cx, "native-toast"));
}
