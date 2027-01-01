//! G12's tests for the dialog, the sheet and the toast (0.8.3 spec, the
//! gpui part, G12, Tests): what opens in a window without a host, the
//! dialog's place, size, motion, focus and ways to close it, its parts'
//! colours, and the icons by name.

use std::time::Duration;

use gpui::{FocusHandle, Hsla, MouseButton, Size, StatefulInteractiveElement as _, size};
use gpui_component::WindowExt as _;
use native_theme::{ResolvedTheme, StatusKind};

use super::*;

mod fade;
mod rows;
mod shares;

/// The page under the overlays: a focusable square that counts its clicks,
/// in a container that takes the focus from the application alone.
struct Page {
    focus: FocusHandle,
    around: FocusHandle,
    clicks: Rc<Cell<usize>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().size_full().track_focus(&self.around).child(
            gpui_base::Button::new("under")
                .track_focus(&self.focus)
                .debug_selector(|| "under".into())
                .size(px(80.))
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
        )
    }
}

/// A window with a `Root`, its page focused.
pub(super) struct Opened {
    focus: FocusHandle,
    around: FocusHandle,
    clicks: Rc<Cell<usize>>,
}

/// Opens [`Page`] in a `Root` of `area`; `gpui_component::init` has run.
fn root_window(cx: &mut TestAppContext, area: Size<Pixels>) -> (VisualTestContext, Opened) {
    let clicks = Rc::new(Cell::new(0));
    let (focus, around) = cx.update(|cx| (cx.focus_handle(), cx.focus_handle()));
    let page = Page {
        focus: focus.clone(),
        around: around.clone(),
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
    let opened = Opened {
        focus,
        around,
        clicks,
    };
    (cx, opened)
}

/// A 1000 by 800 window under `r`, opened after `apply`.
pub(super) fn themed(cx: &mut TestAppContext, r: &ResolvedTheme) -> (VisualTestContext, Opened) {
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

/// kde-breeze's look with Qt Widgets' dialog rules (`dialog.interaction`
/// `QDialog`) and an accepting button as its default one, which no preset
/// states since kde-breeze states Kirigami's.
fn qt_dialog() -> ResolvedTheme {
    use native_theme::{DialogButtonRole, DialogDefaultButton};
    let mut r = kde();
    r.dialog.interaction = Some(native_theme::DialogInteraction::QDialog);
    r.dialog.default_button = Some(DialogDefaultButton::Role(DialogButtonRole::Accept));
    r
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
pub(super) fn sample(dialog: Dialog, height: f32) -> Dialog {
    dialog
        .title("Title")
        .child(body(height))
        .buttons(DialogButton::new("OK"), DialogButton::new("Cancel"))
}

pub(super) fn open(cx: &mut VisualTestContext, f: impl Fn(Dialog) -> Dialog + 'static) {
    let shown = cx.update(|window, cx| open_dialog(window, cx, move |dialog, _, _| f(dialog)));
    assert_ne!(shown, Shown::Nowhere);
    cx.run_until_parked();
    redraw(cx);
}

/// Opens a sheet titled "Sheet" at `placement`.
fn open_sheet_of(
    cx: &mut VisualTestContext,
    placement: gpui_base::Placement,
    f: impl Fn(Sheet) -> Sheet + 'static,
) -> Shown {
    let shown = cx.update(|window, cx| {
        open_sheet(placement, window, cx, move |sheet, _, _| {
            f(sheet.title("Sheet"))
        })
    });
    settle(cx);
    shown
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
/// GPUI in paint order; a part's fill that ends under its line on the part's
/// box ([`part_quads`]).
pub(super) fn fills(cx: &mut VisualTestContext) -> Vec<(Bounds<Pixels>, Hsla)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        part_quads(window)
            .into_iter()
            .filter_map(|q| Some((logical(q.bounds, scale), q.background.as_solid()?)))
            .collect()
    })
}

/// The fills painted as paths, as those of parts with continuous corners are
/// (macOS 26's and 27's), in logical pixels, each where it ends under its
/// part's line.
fn curved_fills(cx: &mut VisualTestContext) -> Vec<(Bounds<Pixels>, Hsla)> {
    crate::widgets::frame::take_paths();
    repaint(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    crate::widgets::frame::take_paths()
        .into_iter()
        .filter(|(_, width, _)| width.is_none())
        .map(|(b, _, colour)| (logical(b, scale), colour))
        .collect()
}

/// The last solid colour painted exactly over `b`, within half a device
/// pixel, or as a path inside a line of 1 on it.
pub(super) fn fill_on(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<Hsla> {
    let over = |all: Vec<(Bounds<Pixels>, Hsla)>, inside: f32| {
        let gap =
            |out: Pixels, own: Pixels| (-0.25..=inside + 0.25).contains(&f32::from(own - out));
        all.into_iter()
            .rfind(|(q, _)| {
                gap(b.left(), q.left())
                    && gap(b.top(), q.top())
                    && gap(q.right(), b.right())
                    && gap(q.bottom(), b.bottom())
            })
            .map(|(_, colour)| colour)
    };
    over(fills(cx), 0.).or_else(|| over(curved_fills(cx), 1.))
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

/// Outside every panel, near the window's top left corner on the page's
/// square, and below the strip of the application's own title bar, which
/// macOS and Windows always have ([`STRIP`]).
const OUTSIDE: gpui::Point<Pixels> = point(px(20.), px(60.));

/// How high the strip is that a window's overlays leave to the
/// application's own title bar in a window that tells nothing of it.
const STRIP: Pixels = if cfg!(any(target_os = "macos", target_os = "windows")) {
    gpui_component::TITLE_BAR_HEIGHT
} else {
    Pixels::ZERO
};

/// Clicks outside every panel.
fn click_outside(cx: &mut VisualTestContext) {
    cx.simulate_click(OUTSIDE, Modifiers::default());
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
    // Enter goes first to the control the dialog focused on opening, the
    // first of its Tab order, which presses it (GPUI Kit 1.1.0:
    // gpui-component `dialog/mod.rs`, `CONTENT_CONTEXT`): not the accepting
    // button, so the dialog closes unaccepted.
    press(cx, "enter");
    assert_eq!(accepted.get(), 0, "Enter pressed the accepting button");
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));

    open(cx, |dialog| sample(dialog, 40.));
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.update(close_dialog);
    settle(cx);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));

    let said = Rc::new(RefCell::new(Vec::new()));
    for (button, closes) in [
        ("native-dialog-accept", false),
        ("native-dialog-reject", true),
    ] {
        let heard = said.clone();
        open(cx, move |dialog| {
            let say = |word: &'static str, closes: bool| {
                let heard = heard.clone();
                move |_: &mut Window, _: &mut App| {
                    heard.borrow_mut().push(word);
                    closes
                }
            };
            dialog.title("Title").child(body(40.)).buttons(
                DialogButton::new("OK").on_click(say("ok", false)),
                DialogButton::new("Cancel").on_click(say("cancel", true)),
            )
        });
        settle(cx);
        let at = bounds(cx, button).center();
        cx.simulate_click(at, Modifiers::default());
        settle(cx);
        let open = cx.update(|window, cx| window.has_active_dialog(cx));
        assert_eq!(open, !closes, "{button}");
        cx.update(|window, cx| window.close_all_dialogs(cx));
        settle(cx);
    }
    assert_eq!(*said.borrow(), ["ok", "cancel"], "its buttons by pointer");

    let opened = open_sheet_of(cx, gpui_base::Placement::Bottom, |s| s.child(body(40.)));
    assert_eq!(opened, Shown::Component);
    assert!(shown(cx, "sheet-close"), "component's sheet opens");
    cx.update(close_sheet);
    settle(cx);
    assert!(!cx.update(|window, cx| window.has_active_sheet(cx)));

    let toast = cx.update(|window, cx| show_toast(Toast::new("Saved"), window, cx));
    assert_eq!(toast, Shown::Component);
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
/// nearer its edge than `dialog.window_margin`; under material-3, which states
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

    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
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
    let (mut cx, _) = themed(cx, &qt_dialog());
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
    press(&mut cx, "tab");
    press(&mut cx, "enter");
    assert_eq!(*log.borrow(), ["ok", "cancel", "closed"]);
    assert!(!shown(&mut cx, "native-dialog-0"));
}

/// What has the focus: the dialog itself, its close button, its accepting
/// button, another push button, or another control.
fn place(cx: &mut VisualTestContext) -> &'static str {
    use crate::widgets::keys;
    cx.update(|window, cx| {
        if window.focused(cx) == gpui_base::active_focus_trap(window, cx) {
            "dialog"
        } else if keys::within(keys::CLOSE, window) {
            "close"
        } else if keys::within(keys::ACCEPT, window) {
            "accept"
        } else if keys::on_button(window) {
            "button"
        } else {
            "control"
        }
    })
}

/// K234: a dialog's focus starts on its first control, on its accepting
/// button where that control is a push button, and stays on the dialog where
/// it has none but the close button; a control the application focuses as it
/// opens keeps it.
#[gpui::test]
fn the_focus_starts_on_the_first_control_or_the_accepting_button(cx: &mut TestAppContext) {
    type Build = fn(Dialog) -> Dialog;
    let (mut cx, page) = themed(cx, &qt_dialog());
    let cases: [(Build, &str); 6] = [
        (|dialog| sample(dialog, 40.), "accept"),
        (
            |dialog| sample(dialog, 40.).child(Button::new("b").label("B")),
            "accept",
        ),
        (
            |dialog| {
                sample(dialog, 40.)
                    .child(Checkbox::new("c").label("C"))
                    .child(Button::new("b").label("B"))
            },
            "control",
        ),
        (
            |dialog| dialog.title("Title").child(Button::new("b").label("B")),
            "button",
        ),
        (|dialog| dialog.title("Title").child(body(40.)), "dialog"),
        (|dialog| dialog.child(body(40.)), "dialog"),
    ];
    for (at, (build, want)) in cases.into_iter().enumerate() {
        open(&mut cx, build);
        settle(&mut cx);
        assert_eq!(place(&mut cx), want, "case {at}");
        press(&mut cx, "escape");
        assert!(!shown(&mut cx, "native-dialog-0"), "case {at}");
        assert!(cx.update(|window, _| page.focus.is_focused(window)));
    }

    let (focus, there) = focused_square(&mut cx);
    let held = focus.clone();
    cx.update(|window, cx| {
        let shown = open_dialog(window, cx, move |dialog, _, _| {
            sample(dialog, 40.).children(square(&held, &there))
        });
        assert_eq!(shown, Shown::Ours);
        focus.focus(window, cx);
    });
    settle(&mut cx);
    assert!(cx.update(|window, _| focus.is_focused(window)));
}

/// K234: Enter presses a push button and follows a link in the dialog's
/// body, and on a check box, a text field and a drop-down accepts; Tab goes
/// through the body, the dialog's buttons and its close button, and round; an
/// open list keeps it.
#[gpui::test]
fn enter_presses_what_has_the_focus_in_a_dialogs_body(cx: &mut TestAppContext) {
    use crate::widgets::{DropDown, DropDownState, Link, MenuItem, TextField};
    use gpui_component::input::{Input, InputState};
    use gpui_component::searchable_list::SearchableVec;

    let (mut cx, _) = themed(cx, &qt_dialog());
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let (text, list) = cx.update(|window, cx| {
        let rows = SearchableVec::new(vec!["Adwaita", "Breeze"]);
        (
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| DropDownState::new(rows, Vec::new(), window, cx)),
        )
    });
    let (said, rows) = (log.clone(), list.clone());
    open(cx, move |dialog| {
        let say = |word: &'static str, closes: bool| {
            let log = said.clone();
            move |_: &mut Window, _: &mut App| {
                log.borrow_mut().push(word);
                closes
            }
        };
        let (button, link) = (say("button", false), say("link", false));
        dialog
            .title("Title")
            .child(Checkbox::new("c").label("C"))
            .child(TextField::input(&text, Input::new(&text)))
            .child(DropDown::new(&rows).id("dd"))
            .child(Button::new("b").label("B").on_click(move |_, window, cx| {
                button(window, cx);
            }))
            .child(Link::new("l").child("L").on_click(move |_, window, cx| {
                link(window, cx);
            }))
            .child(
                Button::new("m")
                    .label("M")
                    .menu(|rows| rows.item(MenuItem::new("First"))),
            )
            .buttons(
                DialogButton::new("OK").on_click(say("ok", false)),
                DialogButton::new("Cancel").on_click(say("cancel", false)),
            )
    });
    settle(cx);
    let said = |cx: &mut VisualTestContext, at: &str, word: &str| {
        press(cx, "enter");
        let words = std::mem::take(&mut *log.borrow_mut());
        assert_eq!(words, [word], "{at}");
    };
    said(cx, "the check box", "ok");
    press(cx, "tab");
    said(cx, "the text field", "ok");
    press(cx, "tab");
    said(cx, "the drop-down", "ok");
    press(cx, "space");
    let inside = cx.update(|window, cx| window.focused(cx));
    for key in ["tab", "shift-tab"] {
        press(cx, key);
        assert!(shown(cx, "native-drop-row-0-1"), "{key} leaves it open");
        assert!(cx.update(|window, cx| window.focused(cx)) == inside);
    }
    press(cx, "escape");
    assert!(!shown(cx, "native-drop-row-0-1"));
    press(cx, "tab");
    assert_eq!(place(cx), "button");
    said(cx, "the button", "button");
    press(cx, "tab");
    said(cx, "the link", "link");
    press(cx, "tab");
    press(cx, "enter");
    assert!(shown(cx, "native-menu-panel-0"), "the button's menu");
    press(cx, "escape");
    assert!(!shown(cx, "native-menu-panel-0"));
    assert!(shown(cx, "native-dialog-0"), "Escape closes the menu alone");
    assert!(log.borrow().is_empty());
    press(cx, "tab");
    assert_eq!(place(cx), "accept");
    said(cx, "the accepting button", "ok");
    press(cx, "tab");
    said(cx, "the rejecting button", "cancel");
    press(cx, "tab");
    assert_eq!(place(cx), "close");
    said(cx, "the close button", "cancel");
    press(cx, "tab");
    assert_eq!(place(cx), "control", "round to the check box");
    press(cx, "shift-tab");
    assert_eq!(place(cx), "close");
}

/// The gpui audit's row 3, the link's key gated: where the theme leaves
/// `button.interaction` unstated, Enter on a focused link in a dialog is
/// the dialog's `Confirm`, which accepts it (gpui-base `dialog.rs`), and
/// does not follow the link.
#[gpui::test]
fn without_qabstractbutton_enter_on_a_link_accepts_the_dialog(cx: &mut TestAppContext) {
    use crate::widgets::Link;
    let mut r = qt_dialog();
    r.button.interaction = None;
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let said = log.clone();
    open(cx, move |dialog| {
        let say = |word: &'static str| {
            let log = said.clone();
            move |_: &mut Window, _: &mut App| {
                log.borrow_mut().push(word);
                false
            }
        };
        let link = say("link");
        dialog
            .title("Title")
            .child(Link::new("l").child("L").on_click(move |_, window, cx| {
                link(window, cx);
            }))
            .buttons(
                DialogButton::new("OK").on_click(say("ok")),
                DialogButton::new("Cancel").on_click(say("cancel")),
            )
    });
    settle(cx);
    press(cx, "enter");
    assert_eq!(*log.borrow(), ["ok"]);
}

/// kde-more.md K989: in kde-breeze's
/// Kirigami dialog a focused link is a Tab stop, Enter and Space open it,
/// and the dialog neither accepts nor closes; Enter on the dialog's own
/// buttons presses none of them (K377). The dialog's datum gates it, so
/// it holds where the theme leaves `button.interaction` unstated too.
#[gpui::test]
fn in_kirigamis_dialog_enter_and_space_open_a_focused_link(base: &mut TestAppContext) {
    let mut unstated = kde();
    unstated.button.interaction = None;
    for r in [kde(), unstated] {
        let mut app = base.clone();
        kirigami_link(&mut app, &r);
    }
}

/// [`in_kirigamis_dialog_enter_and_space_open_a_focused_link`] under `r`.
fn kirigami_link(cx: &mut TestAppContext, r: &ResolvedTheme) {
    use crate::widgets::Link;
    assert_eq!(
        r.dialog.interaction,
        Some(native_theme::DialogInteraction::KirigamiDialog),
        "precondition"
    );
    let (mut cx, _) = themed(cx, r);
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let said = log.clone();
    open(cx, move |dialog| {
        let say = |word: &'static str| {
            let log = said.clone();
            move |_: &mut Window, _: &mut App| {
                log.borrow_mut().push(word);
                false
            }
        };
        let link = say("link");
        dialog
            .title("Title")
            .child(Link::new("l").child("L").on_click(move |_, window, cx| {
                link(window, cx);
            }))
            .buttons(
                DialogButton::new("OK").on_click(say("ok")),
                DialogButton::new("Cancel").on_click(say("cancel")),
            )
    });
    settle(cx);
    // Tab to the link, Enter at each stop: only the link takes it.
    let mut stops = 0;
    while log.borrow().is_empty() && stops < 8 {
        press(cx, "tab");
        press(cx, "enter");
        stops += 1;
    }
    assert_eq!(
        *log.borrow(),
        ["link"],
        "Enter opens the focused link alone"
    );
    press(cx, "space");
    assert_eq!(*log.borrow(), ["link", "link"], "Space opens it too");
    assert!(shown(cx, "native-dialog-0"), "the dialog stays open");
}

/// The rejecting button.
fn cancel() -> DialogButton {
    DialogButton::new("Cancel")
}

/// Keypad Enter as gpui names it on Linux, the name of its key symbol less
/// `kp_` (`gpui_platform_linux` and `gpui-fast-linux`, `linux/platform.rs`,
/// `keystroke_from_xkb`): Return's name, so every binding of Return is
/// keypad Enter's too, as KDE treats the two alike (K584 to K586). The
/// tests' keypad runs repeat Return's keystroke, `"enter"`, which never
/// passes through `keystroke_from_xkb`: they pin nothing of gpui's naming
/// of keypad Enter, which is read from its source, and stand for keypad
/// Enter only while gpui names it so.
const KEYPAD_ENTER: &str = "enter";

/// Enter and keypad Enter in a text area in a dialog are the text's: they
/// break the line and accept nothing (K584).
#[gpui::test]
fn enter_in_a_dialogs_text_area_breaks_the_line(base: &mut TestAppContext) {
    use crate::widgets::TextField;
    use gpui_component::input::{Textarea, TextareaState};

    for key in ["enter", KEYPAD_ENTER] {
        let mut app = base.clone();
        let (mut cx, _) = themed(&mut app, &qt_dialog());
        let cx = &mut cx;
        let text = cx.update(|window, cx| cx.new(|cx| TextareaState::new(window, cx)));
        let field = text.clone();
        open(cx, move |dialog| {
            dialog
                .child(TextField::area(&field, Textarea::new(&field)))
                .buttons(DialogButton::new("OK"), cancel())
        });
        settle(cx);
        for lines in ["\n", "\n\n"] {
            press(cx, key);
            assert!(shown(cx, "native-dialog-0"), "{key}");
            assert_eq!(cx.update(|_, cx| text.read(cx).value()), lines, "{key}");
        }
    }
}

/// Probe Q16 (K584 to K586): in a dialog, Control with Enter or with
/// keypad Enter (K585) in a text area or a text field accepts the dialog
/// through its accepting button and leaves the text as it was; Shift with
/// Enter breaks a text area's line and leaves a text field's dialog open,
/// accepting nothing.
#[gpui::test]
fn control_enter_accepts_a_dialog_from_its_text(cx: &mut TestAppContext) {
    use crate::widgets::TextField;
    use gpui_component::input::{Input, InputState, Textarea, TextareaState};

    let keypad = format!("ctrl-{KEYPAD_ENTER}");
    for (area, key, text, accepted) in [
        (true, "ctrl-enter", "hello", true),
        (true, keypad.as_str(), "hello", true),
        (true, "shift-enter", "hello\n", false),
        (false, "ctrl-enter", "hello", true),
        (false, keypad.as_str(), "hello", true),
        (false, "shift-enter", "hello", false),
    ] {
        let mut app = cx.clone();
        let (mut cx, _) = themed(&mut app, &qt_dialog());
        let cx = &mut cx;
        let log: Rc<RefCell<Vec<&str>>> = Rc::default();
        let said = log.clone();
        let ok = move || {
            let said = said.clone();
            DialogButton::new("OK").on_click(move |_, _| {
                said.borrow_mut().push("ok");
                true
            })
        };
        let held: Rc<dyn Fn(&App) -> gpui::SharedString> = if area {
            let state = cx.update(|window, cx| {
                cx.new(|cx| TextareaState::new(window, cx).default_value("hello"))
            });
            let field = state.clone();
            open(cx, move |dialog| {
                dialog
                    .child(TextField::area(&field, Textarea::new(&field)))
                    .buttons(ok(), cancel())
            });
            Rc::new(move |cx| state.read(cx).value())
        } else {
            let state = cx.update(|window, cx| {
                cx.new(|cx| InputState::new(window, cx).default_value("hello"))
            });
            let field = state.clone();
            open(cx, move |dialog| {
                dialog
                    .child(TextField::input(&field, Input::new(&field)))
                    .buttons(ok(), cancel())
            });
            Rc::new(move |cx| state.read(cx).value())
        };
        settle(cx);
        press(cx, "ctrl-end");
        press(cx, key);
        let words = std::mem::take(&mut *log.borrow_mut());
        let what = format!("area {area}, {key}");
        assert_eq!(words.is_empty(), !accepted, "{what}: {words:?}");
        assert_eq!(shown(cx, "native-dialog-0"), !accepted, "{what}");
        assert_eq!(cx.update(|_, cx| held(cx)), text, "{what}");
    }
}

/// K583: in a dialog, an editor's open completion list, gpui-component's
/// completion menu, takes the first Escape, which closes the list only and
/// keeps the text; the second Escape closes the dialog. K583's Down case
/// (its line edit's completer writes the current row, "alpha", into the
/// field) is not this list's: gpui-component's completion menu and
/// `Input::list` write a row only when it is confirmed (limits, 'gpui, Down
/// in a suggestion list').
#[gpui::test]
fn escape_closes_a_dialogs_completion_list_first(cx: &mut TestAppContext) {
    use crate::widgets::CodeEditor;
    use gpui_component::input::{Editor, EditorState};

    let (mut cx, _) = themed(cx, &kde());
    let cx = &mut cx;
    let state =
        cx.update(|window, cx| cx.new(|cx| EditorState::new(window, cx).default_value("al")));
    let editor = state.clone();
    open(cx, move |dialog| {
        dialog
            .child(CodeEditor::new(&editor, Editor::new(&editor)).height(px(200.)))
            .buttons(DialogButton::new("OK"), cancel())
    });
    settle(cx);
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    press(cx, "ctrl-end");
    let items = ["alpha", "alpine", "alps"].map(|label| lsp_types::CompletionItem {
        label: label.into(),
        ..Default::default()
    });
    cx.update(|_, cx| {
        state.update(cx, |state, cx| {
            state.present_completion_items(0, "al", items.to_vec(), cx)
        })
    });
    settle(cx);
    let listed =
        |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).completion_menu_state().open);
    assert!(listed(cx), "the list is open");
    press(cx, "escape");
    assert!(!listed(cx), "the first Escape closes the list");
    assert!(
        shown(cx, "native-dialog-0"),
        "the first Escape leaves the dialog open"
    );
    assert_eq!(cx.update(|_, cx| state.read(cx).value()), "al");
    press(cx, "escape");
    assert!(
        !shown(cx, "native-dialog-0"),
        "the second Escape closes the dialog"
    );
}

/// A text field (K264's `QLineEdit`, "hello world") or a text area (its
/// `QPlainTextEdit` and `QTextEdit`, a second line too), with K264's
/// selection, characters 2 to 7, or its cursor at 3 and nothing selected:
/// the element, its focus and what it holds.
struct Edit {
    element: Rc<dyn Fn() -> AnyElement>,
    focus: FocusHandle,
    held: Rc<dyn Fn(&App) -> Held>,
    selection: std::ops::Range<usize>,
}

/// An [`Edit`]'s text and selection.
type Held = (gpui::SharedString, std::ops::Range<usize>);

/// K264's two cases: characters 2 to 7 selected, and the cursor at 3.
const SELECTIONS: [std::ops::Range<usize>; 2] = [2..7, 3..3];

impl Edit {
    fn new(
        area: bool,
        selection: std::ops::Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        use crate::widgets::TextField;
        use gpui_component::input::{Input, InputState, Textarea, TextareaState};
        let selected = selection.clone();
        if area {
            let state = cx
                .new(|cx| TextareaState::new(window, cx).default_value("hello world\nsecond line"));
            state.update(cx, |state, cx| state.set_selected_range(selected, cx));
            let (drawn, read) = (state.clone(), state.clone());
            Self {
                selection,
                focus: gpui::Focusable::focus_handle(state.read(cx), cx),
                element: Rc::new(move || {
                    TextField::area(&drawn, Textarea::new(&drawn)).into_any_element()
                }),
                held: Rc::new(move |cx| {
                    let state = read.read(cx);
                    (state.value(), state.selected_range())
                }),
            }
        } else {
            let state = cx.new(|cx| InputState::new(window, cx).default_value("hello world"));
            state.update(cx, |state, cx| state.set_selected_range(selected, cx));
            let (drawn, read) = (state.clone(), state.clone());
            Self {
                selection,
                focus: gpui::Focusable::focus_handle(state.read(cx), cx),
                element: Rc::new(move || {
                    TextField::input(&drawn, Input::new(&drawn)).into_any_element()
                }),
                held: Rc::new(move |cx| {
                    let state = read.read(cx);
                    (state.value(), state.selected_range())
                }),
            }
        }
    }

    /// What it holds now against what it was made with.
    #[track_caller]
    fn kept(&self, cx: &mut VisualTestContext, area: bool, what: &str) {
        let text = if area {
            "hello world\nsecond line"
        } else {
            "hello world"
        };
        let held = cx.update(|_, cx| (self.held)(cx));
        assert_eq!(
            (held.0.as_ref(), held.1),
            (text, self.selection.clone()),
            "area {area}, {:?}: {what}",
            self.selection
        );
    }
}

/// K264: Escape in a focused text field or text area alone in a window is
/// not the field's: the key goes on to the window, and the field keeps the
/// focus, its text and its selection, or its cursor where nothing is
/// selected, after one press and after a second.
#[gpui::test]
fn escape_in_a_text_field_goes_on_and_leaves_it_as_it_is(base: &mut TestAppContext) {
    let cases = [false, true].map(|area| SELECTIONS.map(|selection| (area, selection)));
    for (area, selection) in cases.into_iter().flatten() {
        let mut app = base.clone();
        let made: Rc<RefCell<Option<Edit>>> = Rc::default();
        let escapes = Rc::new(Cell::new(0));
        let (slot, escaped) = (made.clone(), escapes.clone());
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |window, cx| {
                let element = {
                    let mut slot = slot.borrow_mut();
                    let edit =
                        slot.get_or_insert_with(|| Edit::new(area, selection.clone(), window, cx));
                    (edit.element)()
                };
                let escaped = escaped.clone();
                div()
                    .on_key_down(move |event: &gpui::KeyDownEvent, _, _| {
                        if event.keystroke.key == "escape" {
                            escaped.set(escaped.get() + 1);
                        }
                    })
                    .child(div().w(px(300.)).child(element))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let focus = made.borrow().as_ref().map(|edit| edit.focus.clone());
        let focus = focus.expect("the field was drawn");
        cx.update(|window, cx| focus.focus(window, cx));
        redraw(cx);
        for presses in 1..=2 {
            activate_key(cx, "escape");
            redraw(cx);
            assert_eq!(
                escapes.get(),
                presses,
                "area {area}: the window has the Escape"
            );
            assert!(
                cx.update(|window, _| focus.is_focused(window)),
                "area {area}: the field keeps the focus after {presses} presses"
            );
            if let Some(edit) = made.borrow().as_ref() {
                edit.kept(cx, area, &format!("after {presses} presses"));
            }
        }
    }
}

/// K264: in a dialog, the first Escape in a focused text field or text area
/// closes the dialog, the field's text and selection, or its cursor, as
/// they were.
#[gpui::test]
fn escape_in_a_dialogs_text_field_closes_the_dialog_at_once(base: &mut TestAppContext) {
    let cases = [false, true].map(|area| SELECTIONS.map(|selection| (area, selection)));
    for (area, selection) in cases.into_iter().flatten() {
        let mut app = base.clone();
        let (mut cx, _) = themed(&mut app, &kde());
        let cx = &mut cx;
        let edit = cx.update(|window, cx| Edit::new(area, selection, window, cx));
        let element = edit.element.clone();
        open(cx, move |dialog| {
            dialog
                .title("Title")
                .child(element())
                .buttons(DialogButton::new("OK"), cancel())
        });
        settle(cx);
        let focus = edit.focus.clone();
        cx.update(|window, cx| focus.focus(window, cx));
        settle(cx);
        assert!(
            cx.update(|window, _| focus.is_focused(window)),
            "area {area}: the field has the focus"
        );
        edit.kept(cx, area, "before Escape");
        press(cx, "escape");
        assert!(
            !shown(cx, "native-dialog-0"),
            "area {area}: the first Escape leaves the dialog open"
        );
        edit.kept(cx, area, "after Escape");
    }
}

/// K270: in a dialog the first Escape in a focused number field closes the
/// dialog, after a change by typing, by Up or by the wheel, and the field
/// keeps the number and the text the change left.
#[gpui::test]
fn escape_in_a_dialogs_number_field_closes_it_and_keeps_the_number(base: &mut TestAppContext) {
    use super::number_field::{Change, NOTCH};
    use gpui::{EntityInputHandler as _, Focusable as _};

    for change in Change::ALL {
        let mut app = base.clone();
        let (mut cx, _) = themed(&mut app, &kde());
        let cx = &mut cx;
        let state = cx
            .update(|window, cx| cx.new(|cx| NumberFieldState::new(5.0, 0.0..=100.0, window, cx)));
        let field = state.clone();
        open(cx, move |dialog| {
            dialog
                .title("Title")
                .child(
                    div()
                        .debug_selector(|| "number-field".into())
                        .h(px(32.))
                        .child(TextField::number_field(&field)),
                )
                .buttons(DialogButton::new("OK"), cancel())
        });
        settle(cx);
        let input = cx.update(|_, cx| state.read(cx).input().clone());
        cx.update(|window, cx| state.read(cx).focus_handle(cx).focus(window, cx));
        settle(cx);
        match change {
            Change::Typed => {
                cx.update(|_, cx| {
                    let length = input.read(cx).value().len();
                    input.update(cx, |input, cx| input.set_selected_range(0..length, cx));
                });
                for c in ["4", "2"] {
                    cx.update(|window, cx| {
                        input.update(cx, |input, cx| {
                            input.replace_text_in_range(None, c, window, cx);
                        });
                    });
                    cx.run_until_parked();
                }
            }
            Change::Up => cx.simulate_keystrokes("up"),
            Change::Wheel => {
                let at = centre(bounds(cx, "number-field"));
                cx.simulate_event(gpui::ScrollEvent {
                    position: at,
                    delta: NOTCH,
                    modifiers: Modifiers::default(),
                    touch_phase: gpui::TouchPhase::Moved,
                    source: gpui::ScrollSource::Pointer,
                });
            }
        }
        settle(cx);
        let (text, value, _) = change.left();
        let held = |cx: &mut VisualTestContext| {
            cx.update(|_, cx| (input.read(cx).value().to_string(), state.read(cx).value()))
        };
        let want = (text, Some(value));
        assert_eq!(held(cx), want, "{change:?}: the change");
        press(cx, "escape");
        assert!(
            !shown(cx, "native-dialog-0"),
            "{change:?}: the first Escape leaves the dialog open"
        );
        assert_eq!(held(cx), want, "{change:?}: after Escape");
    }
}

/// A colour field in a dialog: Enter on its custom row asks for a colour and
/// does not accept the dialog, whether the application opens something of
/// its own elsewhere or another dialog over it, which the same press does
/// not accept either and which gives the field the focus back. Enter on any
/// other row accepts, as it reaches what lies round the field (K185).
#[gpui::test]
fn enter_on_a_colour_fields_custom_row_does_not_accept_its_dialog(cx: &mut TestAppContext) {
    use crate::widgets::{ColorChoice, ColorField, DropDownState};

    let (mut cx, _) = themed(cx, &qt_dialog());
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let picker: Rc<Cell<bool>> = Rc::default();
    let state = cx.update(|window, cx| {
        let choices = vec![
            ColorChoice::custom("Custom"),
            ColorChoice::new("Red", gpui::red()),
            ColorChoice::new("Blue", gpui::blue()),
        ];
        cx.new(|cx| DropDownState::colors(choices, Some(gpui::red()), window, cx))
    });
    let (said, field, opens) = (log.clone(), state.clone(), picker.clone());
    open(cx, move |dialog| {
        let (ok, asked, opens) = (said.clone(), said.clone(), opens.clone());
        let field = ColorField::new(&field).on_custom(move |window, cx| {
            asked.borrow_mut().push("asked");
            if opens.get() {
                let picked = asked.clone();
                let shown = open_dialog(window, cx, move |dialog, _, _| {
                    let picked = picked.clone();
                    let pick = DialogButton::new("Pick").on_click(move |_, _| {
                        picked.borrow_mut().push("picked");
                        true
                    });
                    dialog.title("Colours").buttons(pick, cancel())
                });
                assert_eq!(shown, Shown::Ours);
            }
        });
        let ok = DialogButton::new("OK").on_click(move |_, _| {
            ok.borrow_mut().push("ok");
            true
        });
        dialog.title("Title").child(field).buttons(ok, cancel())
    });
    settle(cx);
    let ask = |cx: &mut VisualTestContext| {
        for key in ["space", "home", "enter"] {
            press(cx, key);
        }
        assert_eq!(std::mem::take(&mut *log.borrow_mut()), ["asked"]);
        assert!(shown(cx, "native-dialog-0"));
        assert!(!cx.update(|_, cx| state.read(cx).is_open()));
    };
    ask(cx);
    picker.set(true);
    ask(cx);
    assert!(shown(cx, "native-dialog-1"));
    press(cx, "enter");
    assert_eq!(std::mem::take(&mut *log.borrow_mut()), ["picked"]);
    assert!(!shown(cx, "native-dialog-1") && shown(cx, "native-dialog-0"));
    for key in ["space", "end", "enter"] {
        press(cx, key);
    }
    assert_eq!(std::mem::take(&mut *log.borrow_mut()), ["ok"]);
    assert!(!shown(cx, "native-dialog-0"));
    let chosen = cx.update(|_, cx| state.read(cx).color());
    assert_eq!(chosen, Some(gpui::blue()));
}

/// A button of ours in gpui-component's dialog takes Enter from the
/// dialog's own under a theme that states `button.interaction` (K234);
/// without a theme it is gpui-component's button, which takes it too in
/// GPUI Kit 1.1.0 (gpui-component `dialog/mod.rs`, `CONTENT_CONTEXT`).
#[gpui::test]
fn enter_presses_a_button_of_ours_in_components_dialog(cx: &mut TestAppContext) {
    for themed in [false, true] {
        if themed {
            install(cx, &kde());
        } else {
            cx.update(gpui_component::init);
        }
        let (mut cx, _) = root_window(cx, size(px(1000.), px(800.)));
        let (pressed, accepted) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let (focus, _) = focused_square(&mut cx);
        let (count, count_ok, held) = (pressed.clone(), accepted.clone(), focus.clone());
        cx.update(|window, cx| {
            window.open_dialog(cx, move |dialog, _, _| {
                let (count, count_ok) = (count.clone(), count_ok.clone());
                dialog
                    .title("Component's")
                    .on_ok(move |_, _, _| {
                        count_ok.set(count_ok.get() + 1);
                        false
                    })
                    .child(
                        Button::new("b")
                            .label("B")
                            .on_click(move |_, _, _| count.set(count.get() + 1)),
                    )
                    .child(div().track_focus(&held))
            });
        });
        settle(&mut cx);
        cx.update(|window, cx| focus.focus(window, cx));
        press(&mut cx, "enter");
        assert_eq!(accepted.get(), 1, "themed: {themed}");
        let mut tabs = 0;
        while place(&mut cx) != "button" && tabs < 4 {
            press(&mut cx, "tab");
            tabs += 1;
        }
        press(&mut cx, "enter");
        assert_eq!((pressed.get(), accepted.get()), (1, 1), "themed: {themed}");
    }
}

/// A dialog without an accepting button stays open on Enter, no action
/// bound to the key taking it. gpui-base's dialog keeps an Enter that no
/// control takes (GPUI Kit 1.1.0: gpui-base `dialog.rs`,
/// `confirm_unclaimed_enter`), so the key no longer reaches what lies round
/// the dialog.
#[gpui::test]
fn enter_leaves_a_dialog_with_nothing_to_accept_open(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &qt_dialog());
    open(&mut cx, |dialog| dialog.title("Title").child(body(40.)));
    settle(&mut cx);
    let actions = Rc::new(RefCell::new(Vec::new()));
    let named = actions.clone();
    let _watch = cx.update(|_, cx| {
        cx.observe_keystrokes(move |event, _, _| {
            if event.keystroke.key == "enter" {
                named
                    .borrow_mut()
                    .push(event.action.as_ref().map(|a| a.name()));
            }
        })
    });
    press(&mut cx, "enter");
    assert!(shown(&mut cx, "native-dialog-0"));
    assert!(
        actions.borrow().iter().all(Option::is_none),
        "an action took Enter: {:?}",
        actions.borrow()
    );
}

/// Where what closes a dialog gives the focus to the page's container,
/// which holds the button that opened it, that keeps it.
#[gpui::test]
fn the_focus_on_close_gives_is_kept(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    let around = page.around.clone();
    open(&mut cx, move |dialog| {
        let around = around.clone();
        sample(dialog, 40.).on_close(move |window, cx| around.focus(window, cx))
    });
    settle(&mut cx);
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.around.is_focused(window)));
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

/// Where `dialog.area_line_placement` is `FooterOverMore` (adwaita,
/// gnome-rows.md GN-92.11), the line stands on the last row above the
/// buttons' while the body has more below, at its top and in its middle, and
/// is gone at its end; never under the title. kde-breeze's two lines stand
/// at the end too.
#[gpui::test]
fn the_line_above_the_buttons_goes_at_the_bodys_end(cx: &mut TestAppContext) {
    use native_theme::DialogAreaLinePlacement::FooterOverMore;
    let mut r = kde();
    r.dialog.area_line_placement = Some(FooterOverMore);
    for (r, over_more) in [(r, true), (kde(), false)] {
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, |dialog| sample(dialog, 2000.));
        settle(&mut cx);
        settle(&mut cx);
        let position = bounds(&mut cx, "native-dialog-body").center();
        for (by, more) in [(0., true), (-300., true), (-5000., false), (100., true)] {
            cx.simulate_event(gpui::ScrollEvent {
                position,
                delta: gpui::ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            });
            settle(&mut cx);
            settle(&mut cx);
            assert_eq!(
                shown(&mut cx, "native-dialog-header-line"),
                !over_more,
                "under the title after {by}"
            );
            assert_eq!(
                shown(&mut cx, "native-dialog-footer-line"),
                !over_more || more,
                "above the buttons after {by}"
            );
            if over_more && more {
                let footer = bounds(&mut cx, "native-dialog-footer");
                let line = bounds(&mut cx, "native-dialog-footer-line");
                assert_eq!(line.bottom(), footer.top());
                assert_eq!(line.size.height, px(1.));
            }
        }
    }
}

/// GNOME's line over an alert's buttons has a shade on it, 4 high, from
/// nothing down to the line's colour (gnome-rows.md GN-92.11); it goes with
/// the line, and a theme that states none has the line alone.
#[gpui::test]
fn the_line_above_the_buttons_has_its_shade(cx: &mut TestAppContext) {
    const SHADE: &str = "native-dialog-footer-shade";
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let high = r.dialog.area_line_shade.expect("adwaita states it");
    let Some(native_theme::Stroke::Uniform { color, .. }) = r.dialog.area_line else {
        panic!("a stated line");
    };
    let colour = crate::hsla(color);
    let mut bare = r.clone();
    bare.dialog.area_line_shade = None;
    for (r, height, shade) in [(&r, 2000., true), (&r, 40., false), (&bare, 2000., false)] {
        let (mut cx, _) = themed(cx, r);
        open(&mut cx, move |dialog| sample(dialog, height));
        settle(&mut cx);
        settle(&mut cx);
        assert_eq!(shown(&mut cx, SHADE), shade, "{height}");
        if !shade {
            continue;
        }
        let line = bounds(&mut cx, "native-dialog-footer-line");
        let over = bounds(&mut cx, SHADE);
        assert_eq!(over.bottom(), line.top());
        assert_eq!(over.size, size(line.size.width, px(high)));
        let fade = gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(colour.opacity(0.), 0.),
            gpui::linear_color_stop(colour, 1.),
        );
        let drawn = cx.update(|window, _| {
            let quads = scene_read::scene_quads(window);
            quads.iter().filter(|q| q.background == fade).count()
        });
        assert_eq!(drawn, 1);
    }
}

/// Under windows-11 the line stands above the command area alone, in a
/// dialog whose body scrolls and in one whose body does not
/// (windows-rows.md W-16, W-39), in a row of its own over the area's fill,
/// 24 above the buttons. Drawn while the body scrolls alone, the second had
/// none.
#[gpui::test]
fn windows_line_stands_over_the_command_area_always(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let Some(native_theme::Stroke::Uniform { color, .. }) = r.dialog.area_line else {
        panic!("a stated line");
    };
    let pad = r.dialog.footer_padding.expect("a stated padding").top;
    for height in [40., 2000.] {
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, move |dialog| sample(dialog, height));
        settle(&mut cx);
        settle(&mut cx);
        assert!(!shown(&mut cx, "native-dialog-header-line"), "{height}");
        let line = bounds(&mut cx, "native-dialog-footer-line");
        let footer = bounds(&mut cx, "native-dialog-footer");
        let body = bounds(&mut cx, "native-dialog-body");
        assert_eq!(line.top(), footer.top(), "{height}");
        assert_eq!(line.top(), body.bottom(), "{height}");
        assert_eq!(line.size.height, px(1.), "{height}");
        assert_eq!(line.size.width, footer.size.width, "{height}");
        assert_eq!(fill_on(&mut cx, line), Some(crate::hsla(color)));
        let button = bounds(&mut cx, "native-dialog-accept");
        let gap = f32::from(button.top() - line.bottom());
        assert!(near(gap, pad), "{height}: {gap}, not {pad}");
    }
}

/// A dialog grows to `dialog.panel`'s greatest height and no further, its
/// body scrolling between its title and its buttons, and to what the window
/// leaves it where the theme states more (backlog 3248). Without the limit
/// the first is as high as the window, as gpui-component's dialog is.
#[gpui::test]
fn a_dialog_is_at_most_as_high_as_stated(cx: &mut TestAppContext) {
    for (most, height) in [(300., 300.), (2000., 784.)] {
        let mut r = kde();
        r.dialog.panel.max_size[1] = Some(most);
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, |dialog| sample(dialog, 2000.));
        settle(&mut cx);
        settle(&mut cx);
        let panel = bounds(&mut cx, "native-dialog-0");
        assert_eq!(panel.size.height, px(height), "at most {most}");
        let footer = bounds(&mut cx, "native-dialog-footer");
        assert!(footer.bottom() <= panel.bottom(), "the buttons inside");
        assert_eq!(
            bounds(&mut cx, "native-dialog-body").bottom(),
            footer.top(),
            "the body down to the buttons"
        );
    }
}

/// The buttons' row lies on `dialog.button_row`'s fill from the panel's line
/// to its line and down to its foot, rounded there as the panel inside its
/// line, in a panel higher than its content too. Without it the panel's fill
/// shows behind the buttons.
#[gpui::test]
fn a_dialogs_buttons_lie_on_their_rows_fill(cx: &mut TestAppContext) {
    use native_theme::{Color, DialogPatch, Paint, PartPatch, ThemePatch, WidgetPatchMap};
    let ink = Color::rgb(1.0, 0.0, 1.0);
    let row = PartPatch::new().fill(Paint::Solid(ink));
    for least in [None, Some(400.)] {
        for stated in [false, true] {
            let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
            if stated {
                let dialog = DialogPatch::new().button_row(row.clone());
                let rules = WidgetPatchMap::new().dialog(dialog);
                r.apply_patch(&ThemePatch::new().widget_rules(rules));
                r.dialog.panel.min_size[1] = least;
            }
            let (mut cx, _) = themed(cx, &r);
            open(&mut cx, |dialog| sample(dialog, 50.));
            settle(&mut cx);
            settle(&mut cx);
            repaint(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let found: Vec<gpui::Quad> = cx.update(|window, _| {
                let fill = crate::hsla(ink);
                let inked = |quad: &gpui::Quad| quad.background.as_solid() == Some(fill);
                scene_quads(window).into_iter().filter(inked).collect()
            });
            if !stated {
                assert!(found.is_empty(), "no fill stated: {found:?}");
                continue;
            }
            assert_eq!(found.len(), 1, "one row: {found:?}");
            let line = crate::stroke_width_of(&r.dialog.panel).unwrap_or_default();
            let radius = crate::radius_of(&r.dialog.panel).unwrap_or_default();
            let scale = cx.update(|window, _| window.scale_factor());
            for quad in found {
                let near = |device: f32, b: f32| (device / scale - b).abs() <= 1.0;
                let (b, p) = (quad.bounds, panel);
                assert!(
                    near(b.left().0, f32::from(p.left()) + line)
                        && near(b.right().0, f32::from(p.right()) - line)
                        && near(b.bottom().0, f32::from(p.bottom()) - line),
                    "{b:?} at the foot of {p:?}"
                );
                let corners = quad.corner_radii;
                assert_eq!((corners.top_left.0, corners.top_right.0), (0.0, 0.0));
                let inside = (radius - line).max(0.0);
                assert!(
                    near(corners.bottom_left.0, inside) && near(corners.bottom_right.0, inside),
                    "{corners:?} inside a corner of {radius}"
                );
            }
        }
    }
}

/// A body higher than its room scrolls under bars that lie over it too.
#[gpui::test]
fn a_long_body_scrolls_under_adwaita(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &adwaita());
    open(&mut cx, |dialog| sample(dialog, 2000.));
    settle(&mut cx);
    let before = bounds(&mut cx, "body");
    let position = bounds(&mut cx, "native-dialog-0").center();
    cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-100.))),
        ..Default::default()
    });
    settle(&mut cx);
    let by = before.top() - bounds(&mut cx, "body").top();
    assert!(by > px(50.), "the wheel scrolled {by:?}");
}

/// Buttons without room beside one another stand in two rows, whole, at the
/// trailing edge and the theme's gap apart, and each can be pressed, where
/// the theme states no rule of its own for them; with room they stand side
/// by side.
#[gpui::test]
fn the_dialogs_buttons_wrap_where_they_have_no_room(cx: &mut TestAppContext) {
    use gpui_base::LayoutDirection;
    let ctx = ThemeContext::light().with_text_scale(2.0);
    let mut r = preset_resolved(Preset::KdeBreeze, &ctx);
    r.dialog.button_row_stacks = None;
    r.dialog.button_row_shares = None;
    let gap = px(r.dialog.button_gap);
    install(cx, &r);
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        cx.update(|cx| direction.set_global(cx));
        let pressed: Rc<RefCell<Vec<&str>>> = Rc::default();
        for (width, rows) in [(1000., 1), (420., 2)] {
            let (mut cx, _) = root_window(cx, size(px(width), px(700.)));
            let told = pressed.clone();
            let opens = move |cx: &mut VisualTestContext| {
                let (kept, left) = (told.clone(), told.clone());
                open(cx, move |dialog| {
                    let (kept, left) = (kept.clone(), left.clone());
                    dialog.title("Title").child("Body").buttons(
                        DialogButton::new("Keep the changes").on_click(move |_, _| {
                            kept.borrow_mut().push("accept");
                            true
                        }),
                        DialogButton::new("Leave them").on_click(move |_, _| {
                            left.borrow_mut().push("reject");
                            true
                        }),
                    )
                });
                settle(cx);
            };
            opens(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let footer = bounds(&mut cx, "native-dialog-footer");
            let names = ["native-dialog-accept", "native-dialog-reject"];
            let [accept, reject] = names.map(|name| bounds(&mut cx, name));
            for b in [accept, reject] {
                assert!(
                    b.left() >= panel.left()
                        && b.right() <= panel.right()
                        && b.top() >= footer.top()
                        && b.bottom() <= footer.bottom(),
                    "{width}: {b:?} is cut by {footer:?} in {panel:?}"
                );
            }
            let (first, second) = if accept.top() <= reject.top() {
                (accept, reject)
            } else {
                (reject, accept)
            };
            if rows == 1 {
                assert_eq!(first.top(), second.top(), "one row");
            } else {
                assert_eq!(second.top() - first.bottom(), gap, "two rows");
                if direction.is_rtl() {
                    assert_eq!(first.left(), second.left());
                } else {
                    assert_eq!(first.right(), second.right());
                }
            }
            cx.simulate_click(accept.center(), Modifiers::default());
            settle(&mut cx);
            opens(&mut cx);
            cx.simulate_click(reject.center(), Modifiers::default());
            settle(&mut cx);
            assert_eq!(*pressed.borrow(), ["accept", "reject"], "{width}");
            pressed.borrow_mut().clear();
        }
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

/// The body keeps its own padding over the buttons' row, as far from the
/// buttons as each platform has it: kde-breeze's 0 and the row's 8
/// (kde-more.md K136), adwaita's 9 and 12 (gnome-rows.md GN-92.18), macOS'
/// 0 and 16 (macos-rows.md F2D-2.3), windows-11's 24 on either side of its
/// line (windows-rows.md W-39). Without the body's own, adwaita's were 12
/// and windows-11's 25.
#[gpui::test]
fn the_body_keeps_its_own_padding_over_the_buttons(cx: &mut TestAppContext) {
    for (preset, between) in [
        (Preset::KdeBreeze, 8.0),
        (Preset::Adwaita, 21.0),
        (Preset::MacosTahoe, 16.0),
        (Preset::Windows11, 49.0),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let (mut cx, _) = themed(cx, &r);
        open(&mut cx, |dialog| sample(dialog, 40.));
        settle(&mut cx);
        let body = bounds(&mut cx, "body");
        let button = bounds(&mut cx, "native-dialog-accept");
        assert!(
            near(f32::from(button.top() - body.bottom()), between),
            "{preset:?}: {body:?} to {button:?}, not {between}"
        );
    }
}

/// A dialog with neither title's row nor buttons ends at its body as far in
/// as those rows end it: windows-11's 24 above and below, adwaita's 32 and
/// 24, kde-breeze's 8 and 8, inside the panel's line. With the body's own
/// sides there, windows-11's text stood at the upper edge and kde-breeze's
/// at the lower one.
#[gpui::test]
fn a_body_alone_ends_the_dialog_as_its_rows_would(cx: &mut TestAppContext) {
    for (preset, above, below) in [
        (Preset::KdeBreeze, 8.0, 8.0),
        (Preset::Adwaita, 32.0, 24.0),
        (Preset::Windows11, 24.0, 24.0),
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let [top, _, bottom, _] =
            crate::widgets::button::bands_inside(&r.dialog.panel, "dialog.panel")
                .map(Option::unwrap_or_default);
        let (mut cx, _) = themed(cx, &r);
        // higher than every preset's least dialog
        open(&mut cx, |dialog| dialog.child(body(300.)).closable(false));
        settle(&mut cx);
        let panel = bounds(&mut cx, "native-dialog-0");
        let body = bounds(&mut cx, "body");
        let (over, under) = (body.top() - panel.top(), panel.bottom() - body.bottom());
        assert!(
            near(f32::from(over), above + top) && near(f32::from(under), below + bottom),
            "{preset:?}: {over:?} over and {under:?} under the body"
        );
    }
}

/// kde-breeze's header and footer count their paddings from the panel's
/// outer edge, its line inside them (K255): the close button's 34 x 34 box
/// 8 below the outer top and 8 in from the outer right, the header 51 high
/// with it (8, 34, 9) and 42 without (8, the title's 25, 9), the title 8 in from the
/// outer left; the buttons' boxes 8 above the outer bottom and 8 in from
/// the outer right. Right to left the close button and the buttons stand 8
/// in from the outer left. The body keeps its padding from the line's inner
/// edge. The buttons' boxes are 34 high and `button_gap` apart, each frame
/// 1 inside its box (K261, K262).
#[gpui::test]
fn kdes_header_and_footer_count_from_the_panels_outer_edge(cx: &mut TestAppContext) {
    for rtl in [false, true] {
        let r = kde();
        let direction = if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        assert_eq!(r.dialog.header_footer_from_outer_edge, Some(true));
        let [top, _, _, left] = crate::padding_of(&r.dialog.panel);
        let (top, left) = (top.unwrap_or(16.0), left.unwrap_or(16.0));
        let [_, _, _, line] = crate::widgets::button::bands_inside(&r.dialog.panel, "dialog.panel");
        let line = line.unwrap_or_default();
        assert_eq!(line, 1.0, "the panel's line");
        for closable in [true, false] {
            let (mut cx, _) = themed(cx, &r);
            open(&mut cx, move |dialog| {
                sample(dialog, 40.).closable(closable)
            });
            settle(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let title = bounds(&mut cx, "native-dialog-title");
            let body = bounds(&mut cx, "body");
            let what = format!("rtl {rtl}, closable {closable}");
            let header = if closable {
                let close = bounds(&mut cx, "native-dialog-close");
                assert_eq!(close.size, size(px(34.), px(34.)), "{what}");
                assert_eq!(close.top() - panel.top(), px(8.), "{what}");
                let inset = if rtl {
                    close.left() - panel.left()
                } else {
                    panel.right() - close.right()
                };
                assert_eq!(inset, px(8.), "{what}");
                51.0
            } else {
                assert_eq!(title.top() - panel.top(), px(8.), "{what}");
                assert_eq!(title.size.height, px(25.), "{what}");
                42.0
            };
            let title_inset = if rtl {
                panel.right() - title.right()
            } else {
                title.left() - panel.left()
            };
            assert_eq!(title_inset, px(8.), "{what}");
            assert!(
                near(f32::from(body.top() - panel.top()), header + top),
                "{what}: the body at {body:?} in {panel:?}, the header {header}"
            );
            let side = if rtl {
                panel.right() - body.right()
            } else {
                body.left() - panel.left()
            };
            assert!(near(f32::from(side), line + left), "{what}: {side:?}");
            let accept = bounds(&mut cx, "native-dialog-accept");
            let reject = bounds(&mut cx, "native-dialog-reject");
            assert_eq!(panel.bottom() - accept.bottom(), px(8.), "{what}");
            let inset = if rtl {
                accept.left().min(reject.left()) - panel.left()
            } else {
                panel.right() - accept.right().max(reject.right())
            };
            assert_eq!(inset, px(8.), "{what}");
            // The boxes are the push button's (K261, K262): 34 high at 10
            // pt, `button_gap` apart, each button's frame 1 inside its box.
            assert_eq!(accept.size.height, px(34.), "{what}");
            let between = if accept.left() < reject.left() {
                reject.left() - accept.right()
            } else {
                accept.left() - reject.right()
            };
            assert_eq!(between, px(r.dialog.button_gap), "{what}");
            let body = r.button.body(native_theme::ButtonQuery::default());
            let m = body.margin;
            assert_eq!([m.top, m.right, m.bottom, m.left], [1.0; 4], "{what}");
            for b in [accept, reject] {
                let frame = super::button::inside_margin(b, &body);
                let edged = cx.update(|window, _| {
                    let frame = frame.scale(window.scale_factor());
                    super::scene_read::scene_quads(window)
                        .into_iter()
                        .any(|q| q.bounds == frame && q.border_widths.top.0 > 0.)
                });
                assert!(edged, "{what}: no frame drawn 1 inside the box {b:?}");
            }
        }
    }
}

/// `Math.round(spare / 2)`: a whole logical pixel, the half rounded up.
fn half_up(spare: f32) -> f32 {
    (spare / 2.0 + 0.5).floor()
}

/// K412 and K269 (3), through `layout.overlay_dialog_placement`
/// `RoundedHalfUp`'s rule (core round 44): K255's dialog, 192 x 119 with its
/// close button and 192 x 110 without, in windows asked 800 x 600, 801 x 601
/// and 799 x 599, which the platform makes `r(s × asked)` device pixels and
/// gpui holds as that over `s`: at 0.75 it stands at x 304, 305, 304 and y
/// 241, 241, 240 (with the button), 245, 246, 245 (without), its fill from
/// device column 229, 230 and row 182, 185, 186, 181 (`ceil(s × (x + 1))`);
/// at 0.5 the windows asked 801 and 799 are 802 and 800 (K412: 48 of 48 by
/// the rule), so x 304, 305, 304, y 241, 242, 241 and 245, 246, 245.
#[test]
fn the_overlay_place_is_k412s() {
    use crate::widgets::frame::snapped_stroke;
    use crate::widgets::overlay::centred::{overlay_place, overlay_start};
    let held = |asked: f32, scale: f32| (scale * asked + 0.5).floor() / scale;
    for (scale, sizes) in [
        (
            0.75_f32,
            [
                (800.0, 192.0, 304.0),
                (801.0, 192.0, 305.0),
                (799.0, 192.0, 304.0),
                (600.0, 119.0, 241.0),
                (601.0, 119.0, 241.0),
                (599.0, 119.0, 240.0),
                (600.0, 110.0, 245.0),
                (601.0, 110.0, 246.0),
                (599.0, 110.0, 245.0),
            ],
        ),
        (
            0.5,
            [
                (800.0, 192.0, 304.0),
                (801.0, 192.0, 305.0),
                (799.0, 192.0, 304.0),
                (600.0, 119.0, 241.0),
                (601.0, 119.0, 242.0),
                (599.0, 119.0, 241.0),
                (600.0, 110.0, 245.0),
                (601.0, 110.0, 246.0),
                (599.0, 110.0, 245.0),
            ],
        ),
    ] {
        for (asked, own, want) in sizes {
            let at = overlay_place(held(asked, scale), own, scale);
            assert_eq!(at, want, "{scale}: {own} in a window asked {asked}");
        }
    }
    // gpui's box starts where its line of whole device pixels ends at
    // Kirigami's fill.
    let fill = |scale: f32, asked: f32, own: f32| {
        let x = overlay_place(held(asked, scale), own, scale);
        overlay_start(x, 1.0, scale) + snapped_stroke(1.0, scale) * scale
    };
    let column = |scale| [800.0, 801.0, 799.0].map(|asked| fill(scale, asked, 192.0));
    let rows = |scale| {
        [(600.0, 119.0), (601.0, 119.0), (599.0, 119.0)]
            .into_iter()
            .chain([(600.0, 110.0), (601.0, 110.0), (599.0, 110.0)])
            .map(|(asked, own)| fill(scale, asked, own))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        column(0.75),
        [229.0, 230.0, 229.0],
        "K269 (3): the fill's first column at 0.75"
    );
    assert_eq!(
        rows(0.75),
        [182.0, 182.0, 181.0, 185.0, 186.0, 185.0],
        "K269 (3): the fill's first row at 0.75"
    );
    assert_eq!(
        column(0.5),
        [153.0; 3],
        "K269 (3): the fill's column at 0.5"
    );
    assert_eq!(
        rows(0.5),
        [121.0, 122.0, 121.0, 123.0, 124.0, 123.0],
        "K269 (3): the fill's rows at 0.5, 121 to 124"
    );
}

/// K269 (3), K412: a centred panel stands at `Math.round((overlay − size)
/// / 2)` on each axis, a whole logical pixel with the half rounded up, the
/// overlay the window's size as the window holds it, at scales 1 and 2, in
/// windows whose spare room is odd on each axis and even; at 0.75 and 0.5,
/// where gpui starts it on a whole device pixel, where its fill begins at
/// `ceil(s × (x + 1))` behind its line of whole device pixels.
#[gpui::test]
fn a_centred_panel_stands_on_a_whole_pixel_the_half_rounded_up(cx: &mut TestAppContext) {
    use crate::widgets::overlay::centred::{overlay_place, overlay_start};
    let r = kde();
    let [top, _, _, left] = crate::widgets::button::bands_inside(&r.dialog.panel, "dialog.panel")
        .map(Option::unwrap_or_default);
    let line = [left, top];
    assert_eq!(line, [1.0, 1.0], "K412's line of 1");
    assert_eq!(
        r.dialog.placement,
        Some(native_theme::DialogPlacement::Centered)
    );
    assert_eq!(
        r.layout.overlay_dialog_placement,
        Some(native_theme::OverlayDialogPlacement::RoundedHalfUp)
    );
    install(cx, &r);
    let mut odd = [false; 2];
    for scale in [1.0, 2.0, 0.75, 0.5] {
        for area in [size(px(1000.), px(800.)), size(px(1001.), px(801.))] {
            let (mut window, _) = root_window(cx, area);
            window.simulate_scale_factor_change(scale);
            open(&mut window, |dialog| sample(dialog, 40.));
            settle(&mut window);
            let panel = bounds(&mut window, "native-dialog-0");
            let view = viewport(&mut window);
            let axes = [
                (
                    view.size.width,
                    panel.size.width,
                    panel.left() - view.left(),
                ),
                (
                    view.size.height,
                    panel.size.height,
                    panel.top() - view.top(),
                ),
            ];
            let mut fills = [0.0_f32; 2];
            for (axis, (room, own, at)) in axes.into_iter().enumerate() {
                let spare = f32::from(room) - f32::from(own);
                if spare.rem_euclid(2.0) == 1.0 {
                    odd[axis] = true;
                }
                let x = overlay_place(f32::from(room), f32::from(own), scale);
                if scale >= 1.0 {
                    assert_eq!(x, half_up(spare), "a whole room at {scale}");
                }
                let start = overlay_start(x, line[axis], scale);
                if scale >= 1.0 {
                    assert_eq!(start, x * scale, "a whole place at {scale}");
                }
                assert!(
                    (f32::from(at) * scale - start).abs() < 1e-3,
                    "at {scale} in {area:?}, axis {axis}: {panel:?} not from device {start}"
                );
                fills[axis] = (scale * (x + line[axis])).ceil();
            }
            // The panel's line and fill as painted: the fill from K412's
            // `ceil(s × (x + 1))`.
            let origin = [panel.left(), panel.top()].map(|v| (f32::from(v) * scale).round());
            let painted = window.update(|window, _| {
                super::scene_read::scene_quads(window)
                    .into_iter()
                    .find_map(|q| {
                        let at = [q.bounds.origin.x.0, q.bounds.origin.y.0];
                        let lined = q.border_widths.left.0 > 0.0 && q.border_widths.top.0 > 0.0;
                        (lined && at.map(f32::round) == origin).then(|| {
                            [
                                at[0] + q.border_widths.left.0,
                                at[1] + q.border_widths.top.0,
                            ]
                        })
                    })
            });
            assert_eq!(
                painted,
                Some(fills),
                "K412 at {scale} in {area:?}: the fill's first device column and row"
            );
        }
    }
    assert_eq!(odd, [true, true], "an odd spare on each axis");
}

/// K269 (4): beside the close button the title, 25 high in the close
/// button's row of 34, stands with the odd pixel above it, at y 13 from the
/// panel's outer top (8, then 5), at scales 1 and 2; K255's 8 without the
/// close button.
#[gpui::test]
fn the_title_beside_the_close_button_has_the_odd_pixel_above(cx: &mut TestAppContext) {
    for scale in [1.0, 2.0] {
        for closable in [true, false] {
            let (mut cx, _) = themed(cx, &kde());
            cx.simulate_scale_factor_change(scale);
            open(&mut cx, move |dialog| {
                sample(dialog, 40.).closable(closable)
            });
            settle(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let title = bounds(&mut cx, "native-dialog-title");
            assert_eq!(title.size.height, px(25.), "at {scale}");
            let top = if closable {
                let close = bounds(&mut cx, "native-dialog-close");
                assert_eq!(close.size.height, px(34.), "at {scale}");
                assert_eq!(close.top() - panel.top(), px(8.), "at {scale}");
                13.0
            } else {
                8.0
            };
            assert_eq!(
                title.top() - panel.top(),
                px(top),
                "at {scale}, closable {closable}"
            );
        }
    }
}

/// The rule of K269 (4) is Kirigami's: where the theme states no
/// `dialog.title_placement` the title beside the close button takes half
/// the spare room as gpui lays it, 4.5 below the button's top at scale 2,
/// not the whole 5.
#[gpui::test]
fn without_the_stated_placement_the_title_takes_half_the_spare_room(cx: &mut TestAppContext) {
    let mut r = kde();
    assert_eq!(
        r.dialog.title_placement,
        Some(native_theme::DialogTitlePlacement::RoundedHalfUp),
        "precondition"
    );
    r.dialog.title_placement = None;
    let (mut cx, _) = themed(cx, &r);
    cx.simulate_scale_factor_change(2.0);
    open(&mut cx, |dialog| sample(dialog, 40.).closable(true));
    settle(&mut cx);
    let close = bounds(&mut cx, "native-dialog-close");
    let title = bounds(&mut cx, "native-dialog-title");
    assert_eq!(
        (close.size.height, title.size.height),
        (px(34.), px(25.)),
        "precondition"
    );
    assert_eq!(title.top() - close.top(), px(4.5));
}

/// K334 (4): the title beside the close button stands at y 8 +
/// ceil((34 - h) / 2) from the panel's outer top, h the title's height, at
/// the heights K334 measured from 7 to 14 pt (18, 21, 22, 28, 29, 33, 35:
/// y 16, 15, 14, 11, 11, 9, 8), at scales 1 and 2: the odd spare pixel
/// above it, and a title taller than the button at the button's top.
#[gpui::test]
fn the_title_beside_the_close_button_stands_at_k334s_place(cx: &mut TestAppContext) {
    for scale in [1.0, 2.0] {
        for (h, y) in [
            (18.0_f32, 16.0),
            (21.0, 15.0),
            (22.0, 14.0),
            (28.0, 11.0),
            (29.0, 11.0),
            (33.0, 9.0),
            (35.0, 8.0),
        ] {
            let mut r = kde();
            r.dialog.title.line_height = h;
            let (mut cx, _) = themed(cx, &r);
            cx.simulate_scale_factor_change(scale);
            open(&mut cx, |dialog| sample(dialog, 40.).closable(true));
            settle(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let title = bounds(&mut cx, "native-dialog-title");
            assert_eq!(title.size.height, px(h), "at {scale}");
            assert_eq!(
                title.top() - panel.top(),
                px(y),
                "at {scale}, the title {h} high"
            );
        }
    }
}

/// K754 (probe Q33): a title of a fractional height h beside the close
/// button stands at y 8 + floor((34 - h) / 2 + 0.5) from the panel's outer
/// top, the same as 8 + ceil((34 - ceil(h)) / 2), at scales 1, 1.25 and
/// 1.5 alike: y 13, 13, 12, 12, 12, 12, 12, 11, 10 for h 24.2, 24.6, 25.01,
/// 25.4, 25.5, 25.9, 26.5, 27.3, 30.7, not 8 + ceil((34 - h) / 2), which
/// is a pixel lower at 25.01 to 25.9 and at 27.3; and K753's whole
/// heights 18, 21, 22, 24, 25, 26, 28, 29, 33 at y 16, 15, 14, 13, 13, 12,
/// 11, 11, 9. At 1.25 and 1.5 gpui lays the close button's box on fewer
/// device pixels than its 34 logical ones (32.8 and 32.67); the title is
/// centred in the box's stated 34 all the same, y − 8 below the box's top,
/// where in the box gpui laid it stood a logical pixel high at most of the
/// heights. K753 reads every place whole in logical pixels, which at 1.25
/// and 1.5 may fall between device rows; gpui draws on whole ones, so the
/// title stands on a device row at most half a row from K754's place.
#[gpui::test]
fn a_title_of_a_fractional_height_stands_at_k754s_place(cx: &mut TestAppContext) {
    let mut off = Vec::new();
    for scale in [1.0_f32, 1.25, 1.5] {
        for (h, y) in [
            (18.0_f32, 16.0_f32),
            (21.0, 15.0),
            (22.0, 14.0),
            (24.0, 13.0),
            (25.0, 13.0),
            (26.0, 12.0),
            (28.0, 11.0),
            (29.0, 11.0),
            (33.0, 9.0),
            (24.2, 13.0),
            (24.6, 13.0),
            (25.01, 12.0),
            (25.4, 12.0),
            (25.5, 12.0),
            (25.9, 12.0),
            (26.5, 12.0),
            (27.3, 11.0),
            (30.7, 10.0),
        ] {
            let mut r = kde();
            r.dialog.title.line_height = h;
            let (mut cx, _) = themed(cx, &r);
            cx.simulate_scale_factor_change(scale);
            open(&mut cx, |dialog| sample(dialog, 40.).closable(true));
            settle(&mut cx);
            let panel = bounds(&mut cx, "native-dialog-0");
            let close = bounds(&mut cx, "native-dialog-close");
            let title = bounds(&mut cx, "native-dialog-title");
            let in_box = f32::from(title.top() - close.top());
            // 8 below the panel's top is a whole number of device rows at
            // each scale (10 at 1.25, 12 at 1.5); gpui lays the box 34 high
            // at 1 alone.
            let at_one = (f32::from(close.top() - panel.top()) - 8.0).abs() < 1e-3
                && (scale != 1.0 || close.size.height == px(34.));
            if (in_box - (y - 8.0)).abs() > 0.5 / scale + 1e-3 || !at_one {
                off.push(format!(
                    "at {scale}, h {h}: the title {in_box} below the button's top, \
                     K754's {}; the button {:?} below the panel's top, {:?} high",
                    y - 8.0,
                    close.top() - panel.top(),
                    close.size.height,
                ));
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// K753 (probe Q33): the close button's top stands 8 below the panel's
/// outer top at scales 1, 1.25 and 1.5, every place whole; at 1.5 gpui laid
/// the panel's line and the title row's padding on 1 and 10 device rows
/// apiece, 7.33 in all.
#[gpui::test]
fn the_close_button_stands_8_below_the_panels_top_at_every_scale(cx: &mut TestAppContext) {
    let mut off = Vec::new();
    for scale in [1.0_f32, 1.25, 1.5] {
        let r = kde();
        let (mut cx, _) = themed(cx, &r);
        cx.simulate_scale_factor_change(scale);
        open(&mut cx, |dialog| sample(dialog, 40.).closable(true));
        settle(&mut cx);
        let panel = bounds(&mut cx, "native-dialog-0");
        let close = bounds(&mut cx, "native-dialog-close");
        let below = f32::from(close.top() - panel.top());
        if (below - 8.0).abs() > 1e-3 {
            off.push(format!(
                "at {scale}: the button {below} below the panel's top"
            ));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// The review of round 27, M2: a theme that states `dialog.title_placement`
/// but no title line height centres the title on the line gpui lays, not
/// on the field's unstated 0.
#[gpui::test]
fn a_title_of_no_stated_line_is_centred_on_its_laid_line(cx: &mut TestAppContext) {
    let mut r = kde();
    r.dialog.title.stated = r
        .dialog
        .title
        .stated
        .difference(native_theme::TextStated::LINE_HEIGHT);
    r.dialog.title.line_height = 0.0;
    let (mut cx, _) = themed(cx, &r);
    open(&mut cx, |dialog| sample(dialog, 40.).closable(true));
    settle(&mut cx);
    let close = bounds(&mut cx, "native-dialog-close");
    let title = bounds(&mut cx, "native-dialog-title");
    let room = f32::from(close.size.height);
    let line = f32::from(title.size.height);
    assert!(line > 0.0, "the title is laid on a line");
    assert_eq!(
        title.top() - close.top(),
        px(((room - line) / 2.0 + 0.5).floor()),
        "the title of line {line} in the button's room {room}"
    );
}

/// OK before Cancel under KDE, its row at the panel's right (K136); the
/// accepting button last where the theme puts it right. Under adwaita the
/// two share the row evenly, as far from the panel's one side as from its
/// other (gnome-rows.md GN-56).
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
        let before = f32::from(one.left() - panel.left());
        let after = f32::from(panel.right() - other.right());
        if first {
            assert!(after < before, "at the panel's right");
        } else {
            assert!(near(before, after), "{before} before, {after} after");
            let widths = [one, other].map(|b| f32::from(b.size.width));
            assert!(near(widths[0], widths[1]), "{widths:?}");
        }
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

/// A dialog whose theme states an entrance and no shadow (adwaita's,
/// windows-11's and material-3's panels, a fade of 200 ms patched in and a
/// stated shadow taken out) casts its shadow outside the panel while it
/// fades: half way in, it is quads round the panel. As gpui's shadow, which
/// lies under the whole box, it darkened the panel, and no quad lay there.
#[gpui::test]
fn a_fading_dialogs_shadow_lies_outside_it(cx: &mut TestAppContext) {
    for preset in [Preset::Adwaita, Preset::Windows11, Preset::Material3] {
        let mut r = preset_resolved(preset, &ThemeContext::light());
        let stated = r.dialog.panel.stated;
        r.dialog.panel.stated = stated.difference(native_theme::PartStated::SHADOWS);
        r.dialog.entrance = Some(native_theme::DialogEntranceStyle::Fade);
        r.dialog.entrance_scale = None;
        r.dialog.entrance_transition = Some(native_theme::Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: native_theme::Timing::Linear,
        });
        let (mut window, _) = themed(cx, &r);
        open(&mut window, |dialog| sample(dialog, 40.));
        later(&mut window, 100);
        let panel = bounds(&mut window, "native-dialog-0");
        let filled = fills(&mut window);
        assert!(
            filled
                .iter()
                .any(|(b, c)| (b.size.width - panel.size.width).abs() <= px(1.)
                    && (b.size.height - panel.size.height).abs() <= px(1.)
                    && c.a > 0.0
                    && c.a < 1.0),
            "precondition: {preset:?}'s panel {panel:?} is on its way: {filled:?}"
        );
        let (below, _) = super::cast::cut_shadow(&mut window, panel);
        assert!(below.is_some(), "{preset:?}: no quad below the panel");
    }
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

/// The gpui audit, rows 3 to 6: the dialog's Qt rules are kde-breeze's
/// alone (`dialog.interaction` `QDialog`, `button.interaction`; K234, K585,
/// K189). Under adwaita without either, gpui-component's: the focus
/// starts on the first Tab stop, a push button of the body too; Enter on a
/// focused button of the dialog's is the dialog's `Confirm` and accepts it;
/// Control with Enter in a text field accepts nothing; a press outside
/// closes it at the press.
#[gpui::test]
fn under_adwaita_the_dialog_is_gpui_components(cx: &mut TestAppContext) {
    use crate::widgets::TextField;
    use gpui_component::input::{Input, InputState};

    let mut r = adwaita();
    r.dialog.interaction = None;
    r.button.interaction = None;
    let (mut cx, page) = themed(cx, &r);
    let cx = &mut cx;
    open(cx, |dialog| {
        sample(dialog, 40.).child(Button::new("b").label("B"))
    });
    settle(cx);
    assert_eq!(
        place(cx),
        "button",
        "the body's button, first in the Tab order"
    );
    press(cx, "escape");
    assert!(cx.update(|window, _| page.focus.is_focused(window)));

    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let said = log.clone();
    open(cx, move |dialog| {
        let (ok, no) = (said.clone(), said.clone());
        dialog.buttons(
            DialogButton::new("OK").on_click(move |_, _| {
                ok.borrow_mut().push("ok");
                true
            }),
            DialogButton::new("Cancel").on_click(move |_, _| {
                no.borrow_mut().push("cancel");
                true
            }),
        )
    });
    settle(cx);
    if place(cx) == "accept" {
        press(cx, "tab");
    }
    assert_eq!(place(cx), "button", "the rejecting button has the focus");
    press(cx, "enter");
    assert_eq!(*log.borrow(), ["ok"], "Enter is the dialog's Confirm");
    assert!(!shown(cx, "native-dialog-0"));

    log.borrow_mut().clear();
    let state = cx.update(|window, cx| cx.new(|cx| InputState::new(window, cx)));
    let said = log.clone();
    open(cx, move |dialog| {
        let ok = said.clone();
        dialog
            .child(TextField::input(&state, Input::new(&state)))
            .buttons(
                DialogButton::new("OK").on_click(move |_, _| {
                    ok.borrow_mut().push("ok");
                    true
                }),
                cancel(),
            )
    });
    settle(cx);
    press(cx, "ctrl-enter");
    assert!(
        log.borrow().is_empty(),
        "Control with Enter accepts nothing"
    );
    assert!(shown(cx, "native-dialog-0"));
    press(cx, "escape");

    open(cx, |dialog| sample(dialog, 40.));
    settle(cx);
    cx.simulate_mouse_down(OUTSIDE, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert!(!shown(cx, "native-dialog-0"), "closed at the press");
    cx.simulate_mouse_up(OUTSIDE, MouseButton::Left, Modifiers::default());
}

/// kde-breeze states `dialog.interaction` `KirigamiDialog` (K377, K234):
/// the focus starts on the dialog itself; Enter presses no button, with the
/// focus on the dialog or on the accepting button; Tab goes through the
/// footer's buttons, the title's close button, then the body, and round
/// again; Space presses a focused button; the focus goes back where it was
/// at close; the same dialog opened again, closed by its accepting button,
/// starts on that button (K939); and
/// Escape rejects it.
#[gpui::test]
fn under_kde_the_dialog_keeps_kirigamis_rules(cx: &mut TestAppContext) {
    let r = kde();
    assert_eq!(
        r.dialog.interaction,
        Some(native_theme::DialogInteraction::KirigamiDialog),
        "precondition"
    );
    let (mut cx, page) = themed(cx, &r);
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let said = log.clone();
    let build = move |dialog: Dialog| {
        let (ok, no) = (said.clone(), said.clone());
        dialog
            .title("Title")
            .child(Checkbox::new("c").label("C"))
            .buttons(
                DialogButton::new("OK").on_click(move |_, _| {
                    ok.borrow_mut().push("ok");
                    true
                }),
                DialogButton::new("Cancel").on_click(move |_, _| {
                    no.borrow_mut().push("cancel");
                    true
                }),
            )
    };
    let again = build.clone();
    open(cx, build);
    settle(cx);
    assert_eq!(place(cx), "dialog", "the focus starts on the dialog");
    press(cx, "enter");
    assert!(
        log.borrow().is_empty(),
        "Enter on the dialog presses nothing"
    );
    assert!(shown(cx, "native-dialog-0"));

    let mut order = Vec::new();
    for _ in 0..5 {
        press(cx, "tab");
        order.push(place(cx));
    }
    let (first, second) = (order[0], order[1]);
    let mut footer = [first, second];
    footer.sort_unstable();
    assert_eq!(footer, ["accept", "button"], "the footer first: {order:?}");
    assert_eq!(&order[2..], ["close", "control", first], "{order:?}");

    while place(cx) != "accept" {
        press(cx, "tab");
    }
    press(cx, "enter");
    assert!(log.borrow().is_empty(), "Enter on a button presses nothing");
    assert!(shown(cx, "native-dialog-0"));
    press(cx, "space");
    assert_eq!(*log.borrow(), ["ok"], "Space presses it");
    assert!(!shown(cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)), "back");

    log.borrow_mut().clear();
    open(cx, again);
    settle(cx);
    assert_eq!(place(cx), "accept", "opened again, on the accepting button");
    press(cx, "escape");
    assert_eq!(*log.borrow(), ["cancel"], "Escape rejects it");
    assert!(!shown(cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)), "back");
}

/// K939, kde-breeze (`KirigamiDialog`): the same dialog opened again gives
/// the focus back where it was as the dialog closed: the content's control,
/// the title's close button, the accepting button where it was on the other
/// footer button, and the dialog itself where that had it.
#[gpui::test]
fn under_kde_a_dialog_opened_again_has_the_focus_where_it_closed(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    let build = two_buttons(&log);
    let shut = |cx: &mut VisualTestContext| {
        cx.update(close_dialog);
        settle(cx);
    };
    open(cx, build.clone());
    settle(cx);
    while place(cx) != "control" {
        press(cx, "tab");
    }
    shut(cx);
    open(cx, build.clone());
    settle(cx);
    assert_eq!(place(cx), "control", "back on the content's control");
    while place(cx) != "close" {
        press(cx, "tab");
    }
    shut(cx);
    open(cx, build.clone());
    settle(cx);
    assert_eq!(place(cx), "close", "back on the close button");
    while place(cx) != "button" {
        press(cx, "tab");
    }
    shut(cx);
    open(cx, build.clone());
    settle(cx);
    assert_eq!(
        place(cx),
        "accept",
        "a footer button gives the accepting one"
    );
    cx.update(|window, cx| {
        if let Some(dialog) = gpui_base::active_focus_trap(window, cx) {
            dialog.focus(window, cx);
        }
    });
    assert_eq!(place(cx), "dialog", "precondition");
    shut(cx);
    open(cx, build);
    settle(cx);
    assert_eq!(place(cx), "dialog", "back on the dialog itself");
    assert!(log.borrow().is_empty(), "no button pressed");
}

/// A dialog titled "Title" with a check box, OK and Cancel, its buttons'
/// clicks told in `log`.
fn two_buttons(
    log: &Rc<RefCell<Vec<&'static str>>>,
) -> impl Fn(Dialog) -> Dialog + Clone + 'static {
    let said = log.clone();
    move |dialog: Dialog| {
        let (ok, no) = (said.clone(), said.clone());
        dialog
            .title("Title")
            .child(Checkbox::new("c").label("C"))
            .buttons(
                DialogButton::new("OK").on_click(move |_, _| {
                    ok.borrow_mut().push("ok");
                    true
                }),
                DialogButton::new("Cancel").on_click(move |_, _| {
                    no.borrow_mut().push("cancel");
                    true
                }),
            )
    }
}

/// K1012, kde-breeze (`KirigamiDialog`): Return and keypad Enter
/// ([`KEYPAD_ENTER`]), alone, with Shift or with Alt, on OK, Cancel, the
/// title's close button or a button in the body, press none of them and
/// leave the dialog open; Space presses each: the body's button clicks,
/// Cancel rejects and the close button closes the dialog. K1011: the
/// connector's dialog has OK and Cancel alone, which reopens on OK after a
/// footer button had the focus (K939's test); an untouched dialog closed
/// by Escape reopens on itself.
#[gpui::test]
fn under_kde_a_dialogs_buttons_take_space_and_no_return(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let said = log.clone();
    let build = move |dialog: Dialog| {
        let (ok, no, body) = (said.clone(), said.clone(), said.clone());
        dialog
            .title("Title")
            .child(
                Button::new("body")
                    .label("Body")
                    .on_click(move |_, _, _| body.borrow_mut().push("body")),
            )
            .buttons(
                DialogButton::new("OK").on_click(move |_, _| {
                    ok.borrow_mut().push("ok");
                    true
                }),
                DialogButton::new("Cancel").on_click(move |_, _| {
                    no.borrow_mut().push("cancel");
                    true
                }),
            )
    };
    open(cx, build.clone());
    settle(cx);
    let mut seen = Vec::new();
    for _ in 0..4 {
        press(cx, "tab");
        let at = place(cx);
        seen.push(at);
        for key in ["enter", "shift-enter", "alt-enter"] {
            press(cx, key);
            assert!(log.borrow().is_empty(), "{key} on {at}: {:?}", log.borrow());
            assert!(shown(cx, "native-dialog-0"), "{key} on {at} closed it");
        }
    }
    assert!(
        seen.contains(&"accept") && seen.contains(&"close"),
        "every button reached: {seen:?}"
    );

    while place(cx) != "close" {
        press(cx, "tab");
    }
    press(cx, "tab");
    assert_eq!(
        place(cx),
        "button",
        "the body's button after the close button"
    );
    press(cx, "space");
    assert_eq!(*log.borrow(), ["body"], "Space presses the body's button");
    assert!(shown(cx, "native-dialog-0"), "and the dialog stays");
    press(cx, "tab");
    if place(cx) == "accept" {
        press(cx, "tab");
    }
    assert_eq!(place(cx), "button", "Cancel");
    press(cx, "space");
    assert_eq!(*log.borrow(), ["body", "cancel"], "Space presses Cancel");
    assert!(!shown(cx, "native-dialog-0"), "which rejects the dialog");

    open(cx, build.clone());
    settle(cx);
    while place(cx) != "close" {
        press(cx, "tab");
    }
    press(cx, "space");
    assert!(
        !shown(cx, "native-dialog-0"),
        "Space presses the close button"
    );

    open(cx, build.clone());
    settle(cx);
    cx.update(|window, cx| {
        if let Some(dialog) = gpui_base::active_focus_trap(window, cx) {
            dialog.focus(window, cx);
        }
    });
    press(cx, "escape");
    assert!(!shown(cx, "native-dialog-0"), "Escape closed it");
    open(cx, build);
    settle(cx);
    assert_eq!(place(cx), "dialog", "untouched, it opens again on itself");
}

/// K958, K956 (core round 67), Kirigami's rules (kde-breeze): Left and
/// Right among the footer's buttons go to the button on that side,
/// stopping at the row's end, Up and Down do nothing there, and no arrow
/// does anything on the title's close button; Space holds a button and acts
/// at its release.
#[gpui::test]
fn kirigamis_arrows_stop_at_the_footers_ends(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    open(cx, two_buttons(&log));
    settle(cx);
    press(cx, "tab");
    let first = place(cx);
    press(cx, "tab");
    let second = place(cx);
    press(cx, "shift-tab");
    for (key, want) in [
        ("left", first),
        ("right", second),
        ("right", second),
        ("up", second),
        ("down", second),
        ("left", first),
        ("left", first),
    ] {
        press(cx, key);
        assert_eq!(place(cx), want, "{key}");
    }
    while place(cx) != "close" {
        press(cx, "tab");
    }
    for key in ["left", "right", "up", "down"] {
        press(cx, key);
        assert_eq!(place(cx), "close", "{key} on the close button");
    }
    while place(cx) != "accept" {
        press(cx, "tab");
    }
    super::button::key_down(cx, "space", false);
    cx.run_until_parked();
    assert!(log.borrow().is_empty(), "Space's press presses nothing yet");
    super::button::key_up(cx, "space");
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(*log.borrow(), ["ok"], "Space's release accepts");
    settle(cx);
    assert!(!shown(cx, "native-dialog-0"), "and closes it");
}

/// K958 from right to left (review 29 minor 3): the footer's row is
/// mirrored, so Left goes on to the next button, on its left on the screen,
/// and Right back to the one before, each stopping at the row's end.
#[gpui::test]
fn right_to_left_kirigamis_arrows_follow_the_screen(cx: &mut TestAppContext) {
    let mut app = cx.new_app();
    app.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let (mut cx, _) = themed(&mut app, &kde());
    let cx = &mut cx;
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    open(cx, two_buttons(&log));
    settle(cx);
    press(cx, "tab");
    let first = place(cx);
    press(cx, "tab");
    let second = place(cx);
    press(cx, "shift-tab");
    for (key, want) in [
        ("left", second),
        ("left", second),
        ("right", first),
        ("right", first),
    ] {
        press(cx, key);
        assert_eq!(place(cx), want, "{key}");
    }
}

/// K959 (core round 67), `QDialog`'s rules: on a push button Right and Down
/// go to the next Tab stop and Left and Up to the one before, round within
/// the dialog; from right to left Left and Right swap. Under adwaita, which
/// states no `dialog.interaction`, the arrows move nothing, as in
/// gpui-component's dialog.
#[gpui::test]
fn qdialogs_arrows_walk_the_tab_order(cx: &mut TestAppContext) {
    let log: Rc<RefCell<Vec<&str>>> = Rc::default();
    for rtl in [false, true] {
        let mut app = cx.new_app();
        if rtl {
            app.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        }
        let (mut cx, _) = themed(&mut app, &qt_dialog());
        let cx = &mut cx;
        open(cx, two_buttons(&log));
        settle(cx);
        while place(cx) != "accept" {
            press(cx, "tab");
        }
        press(cx, "tab");
        let next = place(cx);
        press(cx, "shift-tab");
        press(cx, "shift-tab");
        let before = place(cx);
        press(cx, "tab");
        let (on, back) = if rtl {
            ("left", "right")
        } else {
            ("right", "left")
        };
        for (key, want) in [
            (on, next),
            (back, "accept"),
            ("down", next),
            ("up", "accept"),
            (back, before),
        ] {
            press(cx, key);
            assert_eq!(place(cx), want, "rtl {rtl}: {key}");
        }
    }
    let (mut cx, _) = themed(
        cx,
        &preset_resolved(Preset::Adwaita, &ThemeContext::light()),
    );
    let cx = &mut cx;
    open(cx, two_buttons(&log));
    settle(cx);
    while place(cx) != "accept" {
        press(cx, "tab");
    }
    for key in ["left", "right", "up", "down"] {
        press(cx, key);
        assert_eq!(place(cx), "accept", "adwaita: {key}");
    }
}

/// K189's `CloseOnReleaseOutside`: the press outside keeps it open, its
/// release closes it; a press on the panel released outside does not, nor
/// does one that is not closable.
#[gpui::test]
fn a_release_outside_closes_it(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    let (out, none) = (OUTSIDE, Modifiers::default());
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

/// K942: under kde-breeze (`KirigamiDialog`) a right or a middle press and
/// release outside close the dialog, as the left; under `QDialog` and with
/// no dialog rule stated (adwaita), gpui-base's backdrop's, the left press
/// alone closes it.
#[gpui::test]
fn any_button_outside_closes_kirigamis_dialog_the_left_alone_elsewhere(cx: &mut TestAppContext) {
    let none = Modifiers::default();
    for (r, any) in [(kde(), true), (qt_dialog(), false), (adwaita(), false)] {
        let (mut cx, _) = themed(cx, &r);
        for button in [MouseButton::Right, MouseButton::Middle] {
            open(&mut cx, |dialog| sample(dialog, 40.));
            settle(&mut cx);
            cx.simulate_mouse_down(OUTSIDE, button, none);
            cx.simulate_mouse_up(OUTSIDE, button, none);
            settle(&mut cx);
            assert_eq!(
                shown(&mut cx, "native-dialog-0"),
                !any,
                "{:?}, {button:?}",
                r.dialog.interaction
            );
            if !any {
                cx.simulate_click(OUTSIDE, none);
                settle(&mut cx);
                assert!(!shown(&mut cx, "native-dialog-0"), "the left closes it");
            }
        }
    }
}

/// Review 30 minor 1 (K942): under kde-breeze a back press outside does not
/// prime the close, so a later left press on the panel released outside
/// still leaves the dialog open.
#[gpui::test]
fn a_back_press_outside_primes_no_close(cx: &mut TestAppContext) {
    let none = Modifiers::default();
    let (mut cx, _) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    let back = MouseButton::Navigate(gpui::NavigationDirection::Back);
    cx.simulate_mouse_down(OUTSIDE, back, none);
    cx.simulate_mouse_up(OUTSIDE, back, none);
    settle(&mut cx);
    assert!(shown(&mut cx, "native-dialog-0"), "the back button");
    let within = centre(bounds(&mut cx, "body"));
    cx.simulate_mouse_down(within, MouseButton::Left, none);
    cx.simulate_mouse_up(OUTSIDE, MouseButton::Left, none);
    settle(&mut cx);
    assert!(
        shown(&mut cx, "native-dialog-0"),
        "the press was on the panel"
    );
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

    /// The gpui audit, rows 7 and 8, and the datums decision §12: the
    /// files `window-close-symbolic`, `window-close` and `dialog-close` are
    /// freedesktop names, taken only where `icons.set` is the freedesktop
    /// set. Under Material's set, with the icon theme holding all three,
    /// the dialog's close button swaps nothing and a message's close button
    /// takes no `dialog-close`: each is the role's icon or gpui-component's.
    #[gpui::test]
    fn under_another_set_the_close_icons_are_the_roles(cx: &mut TestAppContext) {
        use crate::widgets::Message;
        const NAME: &str =
            "widgets::tests::overlay::by_name::under_another_set_the_close_icons_are_the_roles";
        if !in_child() {
            let ran = run(NAME, Child::kde("all"), |icons| {
                let all = [
                    ("window-close-symbolic", BOX),
                    ("window-close", BOX),
                    ("dialog-close", BOX),
                ];
                write_scalable_theme(icons, "all", &all)
            });
            assert!(ran.is_ok(), "{ran:?}");
            return;
        }
        use native_theme::icons::IconSet;
        for set in [IconSet::Freedesktop, IconSet::Material] {
            let mut r = naming("all");
            r.icons.set = set;
            let named = set == IconSet::Freedesktop;
            let (mut window, _) = themed(cx, &r);
            open(&mut window, |dialog| sample(dialog, 40.));
            settle(&mut window);
            assert!(shown(&mut window, "native-dialog-close"), "{set:?}");
            // The role's icon is drawn as `native-icon-window-close` too.
            let swap = "native-icon-window-close-symbolic";
            assert_eq!(shown(&mut window, swap), named, "{set:?}: {swap}");
            let message = window_with_preset_resolved(
                cx,
                &r,
                Box::new(|_, _| {
                    Message::new("m", StatusKind::Information, "Text")
                        .on_close(|_, _, _| {})
                        .into_any_element()
                }),
            );
            redraw(message);
            assert_eq!(
                shown(message, "native-icon-dialog-close"),
                named,
                "{set:?}: the message's close"
            );
        }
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

/// The lines of a tooltip, a dialog's title and a toast's title and text
/// are their style's `line_gap` apart, as a label's are: each line more is
/// the line and the gap higher.
#[gpui::test]
fn overlay_texts_lines_are_a_gap_apart(cx: &mut TestAppContext) {
    use super::rounding::baselines::breeze_spaced;
    use crate::widgets::Tooltip;
    let mut steps = Vec::new();
    for units in [0, 250, -100] {
        let r = breeze_spaced(9.0, units);
        let styles = [
            &r.tooltip.text,
            &r.dialog.title,
            &r.popover.text,
            &r.popover.text,
        ];
        let gap = styles.map(|style| style.line_gap.unwrap_or(f32::NAN));
        assert!(
            gap.iter()
                .all(|gap| *gap * units as f32 >= 0.0 && (units == 0) == (*gap == 0.0)),
            "{units}: {gap:?}"
        );
        let mut tip = |text: &'static str| {
            let build: Build =
                Box::new(move |_, cx| cx.new(|_| Tooltip::new(text)).into_any_element());
            let cx = window_with_preset_resolved(cx, &r, build);
            bounds(cx, "native-tooltip-text").size.height
        };
        let tips = [tip("a"), tip("a\nb")];
        let mut title = |text: &'static str| {
            let (mut window, _) = themed(cx, &r);
            open(&mut window, move |dialog| {
                dialog.title(text).child(body(40.))
            });
            bounds(&mut window, "native-dialog-title").size.height
        };
        let titles = [title("a"), title("a\nb")];
        let (mut window, _) = themed(cx, &r);
        for text in ["a", "a\nb"] {
            let shown =
                window.update(|window, cx| show_toast(Toast::new(text).body(text), window, cx));
            assert_eq!(shown, Shown::Ours);
        }
        settle(&mut window);
        let toasts = ["native-toast-1", "native-toast-2"].map(|t| bounds(&mut window, t));
        let texts = ["native-toast-1-body", "native-toast-2-body"].map(|t| bounds(&mut window, t));
        steps.push((
            gap,
            [
                tips,
                titles,
                toasts.map(|b| b.size.height),
                texts.map(|b| b.size.height),
            ]
            .map(|[one, two]| f32::from(two - one)),
        ));
    }
    let [(_, flush), spaced @ ..] = &steps[..] else {
        return;
    };
    for (gap, step) in spaced {
        let parts = ["tooltip", "dialog title", "toast title", "toast text"];
        for (part, ((step, flush), gap)) in parts.into_iter().zip(step.iter().zip(flush).zip(gap)) {
            assert_eq!(step - flush, *gap, "{part}: {step} against {flush}");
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
    let h = view.size.height - STRIP;
    for (placement, extent, want) in [
        (Placement::Right, None, (px(650.), STRIP, px(350.), h)),
        (Placement::Left, Some(200.), (px(0.), STRIP, px(200.), h)),
        (Placement::Bottom, None, (px(0.), px(450.), w, px(350.))),
        (Placement::Top, Some(100.), (px(0.), STRIP, w, px(100.))),
        (Placement::Right, Some(5000.), (px(0.), STRIP, w, h)),
        (Placement::Bottom, Some(5000.), (px(0.), STRIP, w, h)),
    ] {
        let opened = open_sheet_of(&mut cx, placement, move |sheet| {
            let sheet = sheet.child(body(40.));
            match extent {
                Some(extent) => sheet.size(px(extent)),
                None => sheet,
            }
        });
        assert_eq!(opened, Shown::Ours);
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

/// A sheet's corners on the window's edge are square, the others the card's
/// round ones, under a theme with round cards.
#[gpui::test]
fn a_sheet_is_square_at_the_windows_edge(base: &mut TestAppContext) {
    use gpui_base::Placement;
    for (theme, r) in [("adwaita", adwaita()), ("kde-breeze", kde())] {
        let fill = crate::fill(&r.card.container(WidgetState::NONE), "fill").ok();
        for (placement, square) in [
            (Placement::Top, [true, true, false, false]),
            (Placement::Right, [false, true, true, false]),
            (Placement::Bottom, [false, false, true, true]),
            (Placement::Left, [true, false, false, true]),
        ] {
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            let (mut cx, _page) = themed(&mut app, &r);
            assert_eq!(open_sheet_of(&mut cx, placement, |s| s), Shown::Ours);
            let sheet = bounds(&mut cx, "native-sheet");
            let grounds: Vec<[f32; 4]> = cx.update(|window, _| {
                let scale = window.scale_factor();
                part_quads(window)
                    .into_iter()
                    .filter(|q| fill.is_some() && q.background.as_solid() == fill)
                    .filter(|q| {
                        let b = logical(q.bounds, scale);
                        (b.size.width - sheet.size.width).abs() <= px(4.)
                            && (b.size.height - sheet.size.height).abs() <= px(4.)
                    })
                    .map(|q| {
                        let c = q.corner_radii;
                        [c.top_left, c.top_right, c.bottom_right, c.bottom_left].map(|r| r.0)
                    })
                    .collect()
            });
            assert!(!grounds.is_empty(), "{theme}, {placement:?}: no ground");
            for radii in grounds {
                assert_eq!(
                    radii.map(|radius| radius == 0.0),
                    square,
                    "{theme}, {placement:?}: {radii:?}"
                );
            }
        }
    }
}

/// A sheet lies over the window's content, and no colour of it shows through:
/// its fill is macOS' card, a few hundredths of ink, over the window's
/// background, opaque; drawn as the card alone it would be seen through.
#[gpui::test]
fn a_sheet_hides_the_window_s_content_under_it(base: &mut TestAppContext) {
    for preset in [
        Preset::MacosMonterey,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let what = format!("{preset:?}, {:?}", ctx.scheme);
            let r = preset_resolved(preset, &ctx);
            let card = crate::fill(&r.card.container(WidgetState::NONE), "fill").ok();
            let window = r.colors.window.background.map(crate::hsla);
            assert!(card.is_some_and(|card| card.a < 1.0), "{what}: {card:?}");
            assert!(window.is_some_and(|fill| fill.a >= 1.0), "{what}");
            let want = window
                .zip(card)
                .map(|(window, card)| crate::colors::over(window, card));
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            let (mut cx, _page) = themed(&mut app, &r);
            let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| {
                sheet.child(body(40.))
            });
            assert_eq!(opened, Shown::Ours, "{what}");
            let sheet = bounds(&mut cx, "native-sheet");
            let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(4.);
            let quads = fills(&mut cx);
            let grounds: Vec<Hsla> = quads
                .into_iter()
                .chain(curved_fills(&mut cx))
                .filter(|(b, _)| {
                    near(b.size.width, sheet.size.width)
                        && near(b.size.height, sheet.size.height)
                        && sheet.contains(&b.center())
                })
                .map(|(_, colour)| colour)
                .collect();
            let bytes = crate::colors::hsla_to_hex;
            assert!(
                grounds
                    .iter()
                    .any(|ground| ground.a >= 1.0 && Some(bytes(*ground)) == want.map(bytes)),
                "{what}: {grounds:?}, not {want:?}"
            );
        }
    }
}

/// Without a `Root` nothing is shown, and each says so; closing does
/// nothing.
#[gpui::test]
fn without_a_root_each_overlay_says_it_is_not_shown(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| div().size_full().into_any_element()),
    );
    let said = cx.update(|window, cx| {
        [
            open_dialog(window, cx, |dialog, _, _| sample(dialog, 40.)),
            open_sheet(gpui_base::Placement::Right, window, cx, |sheet, _, _| sheet),
            show_toast(Toast::new("Saved"), window, cx),
        ]
    });
    assert_eq!(said, [Shown::Nowhere; 3]);
    cx.update(close_dialog);
    cx.update(close_sheet);
}

/// Draws the window anew, its views too.
fn refresh(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    settle(cx);
}

/// A square that holds `focus` while `there`.
fn square(focus: &FocusHandle, there: &Rc<Cell<bool>>) -> Option<AnyElement> {
    there.get().then(|| {
        div()
            .track_focus(&focus.clone().tab_stop(true))
            .size(px(20.))
            .into_any_element()
    })
}

/// A square of a dialog's or a sheet's body, focused.
fn focused_square(cx: &mut VisualTestContext) -> (FocusHandle, Rc<Cell<bool>>) {
    let focus = cx.update(|_, cx| cx.focus_handle());
    (focus, Rc::new(Cell::new(true)))
}

/// A dialog opened while another leaves gives the focus to what had it
/// before the first.
#[gpui::test]
fn a_dialog_opened_while_one_leaves_gives_the_focus_back(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    cx.update(close_dialog);
    later(&mut cx, 50);
    open(&mut cx, |dialog| sample(dialog, 80.));
    settle(&mut cx);
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)));

    // One opened by what closes a sheet too, which is gone at once.
    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| {
        sheet.on_close(|window, cx| {
            let shown = open_dialog(window, cx, |dialog, _, _| sample(dialog, 40.));
            assert_eq!(shown, Shown::Ours);
        })
    });
    assert_eq!(opened, Shown::Ours);
    press(&mut cx, "escape");
    assert!(shown(&mut cx, "native-dialog-0"));
    press(&mut cx, "escape");
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
}

/// Where the focused control of a dialog or a sheet is drawn no more, the
/// focus stays in it: Escape still closes it.
#[gpui::test]
fn the_focus_stays_as_the_focused_control_goes(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    for (selector, sheet) in [("native-dialog-0", false), ("native-sheet", true)] {
        let (focus, there) = focused_square(&mut cx);
        let (held, drawn) = (focus.clone(), there.clone());
        if sheet {
            let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, move |sheet| {
                sheet.children(square(&held, &drawn))
            });
            assert_eq!(opened, Shown::Ours);
        } else {
            open(&mut cx, move |dialog| {
                dialog.title("Title").children(square(&held, &drawn))
            });
            settle(&mut cx);
        }
        cx.update(|window, cx| focus.focus(window, cx));
        refresh(&mut cx);
        there.set(false);
        refresh(&mut cx);
        assert!(shown(&mut cx, selector));
        let kept = cx.update(|window, cx| {
            let focused = window.focused(cx);
            focused.is_some_and(|f| f != focus && f.is_rendered(window))
        });
        assert!(kept, "{selector} has the focus");
        press(&mut cx, "escape");
        assert!(!shown(&mut cx, selector), "Escape closes {selector}");
        assert!(cx.update(|window, _| page.focus.is_focused(window)));
    }
}

/// A dialog whose opener is gone gives the focus to the overlay under it.
#[gpui::test]
fn a_gone_opener_leaves_the_focus_to_the_overlay_under(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    let (focus, there) = focused_square(&mut cx);
    let (held, drawn) = (focus.clone(), there.clone());
    open(&mut cx, move |dialog| {
        dialog.title("Title").children(square(&held, &drawn))
    });
    settle(&mut cx);
    cx.update(|window, cx| focus.focus(window, cx));
    refresh(&mut cx);
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    there.set(false);
    refresh(&mut cx);
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-1"));
    assert!(shown(&mut cx, "native-dialog-0"));
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-0"), "it had the focus");
    assert!(cx.update(|window, _| page.focus.is_focused(window)));

    // The opener's whole sheet gone while the dialog is open.
    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
    assert_eq!(opened, Shown::Ours);
    open(&mut cx, |dialog| sample(dialog, 40.));
    cx.update(close_sheet);
    settle(&mut cx);
    assert!(shown(&mut cx, "native-dialog-0"), "the dialog stays");
    press(&mut cx, "escape");
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
}

/// A sheet that a dialog's button opens as it closes the dialog gives the
/// focus back to what had it before the dialog, also where it takes the
/// place of another sheet.
#[gpui::test]
fn a_sheet_opened_from_a_dialogs_button_gives_the_focus_back(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    for over_another in [false, true] {
        if over_another {
            let opened = open_sheet_of(&mut cx, gpui_base::Placement::Left, |sheet| sheet);
            assert_eq!(opened, Shown::Ours);
        }
        open(&mut cx, |dialog| {
            let accept = DialogButton::new("OK").on_click(|window, cx| {
                let right = gpui_base::Placement::Right;
                let shown = open_sheet(right, window, cx, |sheet, _, _| sheet.title("Next"));
                assert_eq!(shown, Shown::Ours);
                true
            });
            dialog
                .title("Title")
                .buttons(accept, DialogButton::new("Cancel"))
        });
        settle(&mut cx);
        click(&mut cx, "native-dialog-accept");
        assert!(!shown(&mut cx, "native-dialog-0"));
        assert!(shown(&mut cx, "native-sheet"));
        press(&mut cx, "escape");
        assert!(!shown(&mut cx, "native-sheet"), "it has the keyboard");
        assert!(
            cx.update(|window, _| page.focus.is_focused(window)),
            "over another: {over_another}"
        );
    }
}

/// A toast keeps its icon and its text at least as far from its edges as
/// gpui-component's notification, 0.875 rem above and below and 1 rem at the
/// sides, in every preset, light and dark, whose popover panel states less,
/// in both directions. A theme with a message box of its own (kde-breeze)
/// keeps what its panel states.
#[gpui::test]
fn a_toast_is_padded_as_components_where_the_panel_states_less(base: &mut TestAppContext) {
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for rtl in [false, true] {
                let r = preset_resolved(preset, &ctx);
                let mut app = TestAppContext::build(base.dispatcher.clone(), None);
                app.update(|cx| {
                    if rtl {
                        gpui_base::LayoutDirection::Rtl.set_global(cx);
                    }
                });
                let (mut cx, _) = themed(&mut app, &r);
                let toast = Toast::new("One").body("Text");
                let shown = cx.update(|window, cx| show_toast(toast, window, cx));
                assert_eq!(shown, Shown::Ours, "{preset:?}");
                settle(&mut cx);
                let card = bounds(&mut cx, "native-toast");
                let icon = bounds(&mut cx, "native-toast-1-icon");
                let title = bounds(&mut cx, "native-toast-1");
                let body = bounds(&mut cx, "native-toast-1-body");
                let (first, last) = if rtl { (body, icon) } else { (icon, body) };
                let got = [
                    title.top() - card.top(),
                    card.right() - last.right(),
                    card.bottom() - body.bottom(),
                    first.left() - card.left(),
                ];
                let stated = crate::padding_of(&r.popover.panel);
                let bands = crate::widgets::button::bands_inside(&r.popover.panel, "panel");
                let message = r.message.container(native_theme::StatusKind::Information);
                let own_box = !message.stated.is_empty();
                // `py_3p5` and `px_4`, in the window's rem.
                let rem = cx.update(|window, _| f32::from(window.rem_size()));
                let own = [0.875, 1.0, 0.875, 1.0].map(|side| side * rem);
                for ((got, stated), (own, band)) in
                    got.into_iter().zip(stated).zip(own.into_iter().zip(bands))
                {
                    let side = match stated {
                        Some(stated) if own_box => stated,
                        Some(stated) => stated.max(own),
                        None => own,
                    };
                    let want = side + band.unwrap_or_default();
                    if (f32::from(got) - want).abs() > 0.6 {
                        let at = ctx.scheme;
                        faults.push(format!("{preset:?} {at:?}, rtl {rtl}: {got} for {want}"));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Over a dialog that is `closable` or not, shows two toasts and clicks
/// between them, which gives the keyboard to them.
fn click_between_toasts(cx: &mut VisualTestContext, closable: bool) {
    open(cx, move |dialog| sample(dialog, 40.).closable(closable));
    settle(cx);
    toast(cx, "One");
    toast(cx, "Two");
    let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx));
    let held = focused(cx);
    assert!(held.is_some(), "the dialog has it");
    let newest = bounds(cx, "native-toast-3").center();
    point_at(cx, newest);
    settle(cx);
    // The newest at the top, the one before it a card and a space below.
    let card = bounds(cx, "native-toast");
    let apart = bounds(cx, "native-toast-2").center().y - newest.y;
    assert!(card.contains(&newest) && apart > card.size.height);
    let between = card.top() + (apart + card.size.height) / 2.0;
    cx.simulate_click(point(newest.x, between), Modifiers::default());
    assert_ne!(focused(cx), held, "the click takes it");
}

/// Toasts that have the keyboard while a dialog is open leave it to the
/// dialog as the last of them goes.
#[gpui::test]
fn a_closed_toast_leaves_the_keyboard_to_the_dialog(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &qt_dialog());
    click_between_toasts(&mut cx, false);
    close_toast(&mut cx, "native-toast-2");
    close_toast(&mut cx, "native-toast-3");
    assert!(!shown(&mut cx, "native-toast"));
    assert!(shown(&mut cx, "native-dialog-0"));
    press(&mut cx, "enter");
    assert!(!shown(&mut cx, "native-dialog-0"), "Enter reaches it");
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
}

/// Where the click between the toasts closes the dialog, the page has the
/// keyboard once that is gone.
#[gpui::test]
fn a_dialog_closed_beside_toasts_gives_the_focus_back(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    click_between_toasts(&mut cx, true);
    settle(&mut cx);
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
}

/// A dialog of ours opened from a button in gpui-component's gives the focus
/// back to that button, though component's takes it on itself meanwhile.
#[gpui::test]
fn the_focus_goes_back_into_components_dialog(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let (focus, there) = focused_square(&mut cx);
    let (held, drawn) = (focus.clone(), there);
    cx.update(|window, cx| {
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.title("Component's").children(square(&held, &drawn))
        });
    });
    settle(&mut cx);
    cx.update(|window, cx| focus.focus(window, cx));
    refresh(&mut cx);
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    press(&mut cx, "escape");
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(shown(&mut cx, "dialog-0"), "component's stays");
    assert!(cx.update(|window, _| focus.is_focused(window)));
}

/// In a window that draws its own title bar a press there closes neither a
/// dialog nor a sheet, which lies beside the bar.
#[gpui::test]
fn the_applications_title_bar_closes_nothing(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    let handle = cx.update(|window, _| window.window_handle());
    let tiling = gpui::Tiling::default();
    cx.simulate_window_decorations_change(handle, gpui::Decorations::Client { tiling });
    refresh(&mut cx);
    let edge = cx.update(|window, _| gpui_component::window_paddings(window));
    let bar = gpui_component::TITLE_BAR_HEIGHT;
    let at = |y: f32| point(edge.left + px(60.), edge.top + bar + px(y));
    let none = Modifiers::default();

    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    cx.simulate_click(at(-5.), none);
    settle(&mut cx);
    assert!(shown(&mut cx, "native-dialog-0"), "the title bar's");
    cx.simulate_click(at(5.), none);
    settle(&mut cx);
    assert!(!shown(&mut cx, "native-dialog-0"), "outside");

    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
    assert_eq!(opened, Shown::Ours);
    assert_eq!(bounds(&mut cx, "native-sheet").top(), edge.top + bar);
    cx.simulate_click(at(-5.), none);
    settle(&mut cx);
    assert!(shown(&mut cx, "native-sheet"), "the title bar's");
    cx.simulate_click(at(5.), none);
    settle(&mut cx);
    assert!(!shown(&mut cx, "native-sheet"), "outside");
    assert_eq!(page.clicks.get(), 0);
}

/// The pointer on a dialog's, a sheet's and a toast's close button closes
/// it, and a press outside the sheet closes that.
#[gpui::test]
fn the_pointer_closes_each_by_its_button(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    click(&mut cx, "native-dialog-close");
    assert!(!shown(&mut cx, "native-dialog-0"));
    for by_button in [true, false] {
        let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
        assert_eq!(opened, Shown::Ours);
        if by_button {
            click(&mut cx, "native-sheet-close");
        } else {
            click_outside(&mut cx);
            settle(&mut cx);
        }
        assert!(
            !shown(&mut cx, "native-sheet"),
            "by its button: {by_button}"
        );
        assert!(cx.update(|window, _| page.focus.is_focused(window)));
    }
    assert_eq!(page.clicks.get(), 0, "the page was covered");
    toast(&mut cx, "Saved");
    close_toast(&mut cx, "native-toast-4");
    assert!(!shown(&mut cx, "native-toast"));
}

/// The pointer pressed and released on `selector`, every motion over.
fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

/// Shows a toast of ours reading `title`.
fn toast(cx: &mut VisualTestContext, title: &'static str) {
    let shown = cx.update(|window, cx| {
        let toast = Toast::new(title)
            .body("The file was written.")
            .kind(StatusKind::Success);
        show_toast(toast, window, cx)
    });
    assert_eq!(shown, Shown::Ours);
    settle(cx);
}

/// Moves the pointer to `at` and draws what it changed.
fn point_at(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    later(cx, 10);
    later(cx, 10);
}

/// Closes the toast titled at `selector` by its button, which the pointer
/// on it shows.
fn close_toast(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    point_at(cx, at);
    settle(cx);
    let at = bounds(cx, selector).center();
    point_at(cx, at);
    click(cx, "native-toast-close");
}

/// Several toasts stay while the pointer is on one, one closed while
/// another comes in goes alone, and the rest go by themselves once the
/// pointer has left them; the pointer on the last one, gone, holds no toast
/// shown later.
#[gpui::test]
fn toasts_wait_under_the_pointer_and_go_one_by_one(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    const TOASTS: [&str; 3] = ["native-toast-1", "native-toast-2", "native-toast-3"];
    for title in ["One", "Two", "Three"] {
        toast(&mut cx, title);
    }
    let front = bounds(&mut cx, "native-toast-3").center();
    point_at(&mut cx, front);
    for _ in 0..16 {
        later(&mut cx, 500);
    }
    for toast in TOASTS {
        assert!(shown(&mut cx, toast), "{toast} waits");
    }
    let four = cx.update(|window, cx| show_toast(Toast::new("Four"), window, cx));
    assert_eq!(four, Shown::Ours);
    later(&mut cx, 50);
    close_toast(&mut cx, "native-toast-2");
    for (toast, stays) in [
        ("native-toast-1", true),
        ("native-toast-2", false),
        ("native-toast-3", true),
        ("native-toast-4", true),
    ] {
        assert_eq!(shown(&mut cx, toast), stays, "{toast}");
    }
    let away = point(px(20.), px(700.));
    point_at(&mut cx, away);
    for _ in 0..16 {
        later(&mut cx, 500);
    }
    assert!(!shown(&mut cx, "native-toast"), "all are gone");

    toast(&mut cx, "Five");
    close_toast(&mut cx, "native-toast-5");
    assert!(!shown(&mut cx, "native-toast"));
    point_at(&mut cx, away);
    toast(&mut cx, "Six");
    for _ in 0..16 {
        later(&mut cx, 500);
    }
    assert!(!shown(&mut cx, "native-toast"), "nothing holds it");
}

/// Right to left the toasts are at the left, the sheet opened at the
/// trailing edge too, and a dialog's close button and buttons mirrored.
#[gpui::test]
fn right_to_left_the_overlays_are_mirrored(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    refresh(&mut cx);
    toast(&mut cx, "Saved");
    let margin = cx.update(|_, cx| {
        use gpui_component::ActiveTheme as _;
        cx.theme().notification.margins.left
    });
    let card = bounds(&mut cx, "native-toast");
    assert!((card.left() - margin).abs() < px(0.5), "{card:?}");

    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
    assert_eq!(opened, Shown::Ours);
    assert_eq!(bounds(&mut cx, "native-sheet").left(), px(0.));
    press(&mut cx, "escape");

    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    const BUTTONS: [&str; 3] = [
        "native-dialog-close",
        "native-dialog-accept",
        "native-dialog-reject",
    ];
    let mirrored = BUTTONS.map(|button| {
        let panel = bounds(&mut cx, "native-dialog-0");
        bounds(&mut cx, button).left() - panel.left()
    });
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    refresh(&mut cx);
    for (button, left) in BUTTONS.into_iter().zip(mirrored) {
        let panel = bounds(&mut cx, "native-dialog-0");
        let right = panel.right() - bounds(&mut cx, button).right();
        assert!((left - right).abs() < px(0.5), "{button}: {left}, {right}");
    }
}

/// Where the theme states no room for a toolbar's button, a dialog's and a
/// sheet's close button are gpui-component's own, 1.5 rem square, and a
/// toast's is, 1.25 rem, in every preset; the push button's padding made
/// one 72 px wide under Material.
#[gpui::test]
fn a_close_button_of_no_stated_room_is_gpui_components(base: &mut TestAppContext) {
    for (preset, r) in super::second_homes::roomless() {
        let mut app = TestAppContext::build(base.dispatcher.clone(), None);
        let (mut cx, _) = themed(&mut app, &r);
        open(&mut cx, |dialog| sample(dialog, 40.));
        settle(&mut cx);
        let side = cx.update(|window, _| window.rem_size()) * 1.5;
        let close = bounds(&mut cx, "native-dialog-close");
        assert_eq!(close.size, size(side, side), "{preset:?}: a dialog's");
        cx.simulate_click(close.center(), Modifiers::default());
        settle(&mut cx);
        assert!(!shown(&mut cx, "native-dialog-0"), "{preset:?}: it closes");
        let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
        assert_eq!(opened, Shown::Ours, "{preset:?}");
        let close = bounds(&mut cx, "native-sheet-close");
        assert_eq!(close.size, size(side, side), "{preset:?}: a sheet's");

        let mut app = TestAppContext::build(base.dispatcher.clone(), None);
        let (mut cx, _) = themed(&mut app, &r);
        toast(&mut cx, "Saved");
        let at = bounds(&mut cx, "native-toast").center();
        point_at(&mut cx, at);
        settle(&mut cx);
        let side = cx.update(|window, _| window.rem_size()) * 1.25;
        let close = bounds(&mut cx, "native-toast-close").size;
        // On whole pixels: Monterey's rem of 13 gives 16.25.
        for given in [close.width, close.height] {
            assert!((given - side).abs() < px(0.5), "{preset:?}: {close:?}");
        }
    }
}

/// A sheet's title starts where the text under it does, `card.container`'s
/// padding inside the panel, under every preset that states one, both
/// directions; elsewhere each has gpui-component's own.
#[gpui::test]
fn a_sheets_title_starts_where_its_body_does(base: &mut TestAppContext) {
    let mut told = 0;
    for &preset in Preset::ALL {
        for rtl in [false, true] {
            let r = preset_resolved(preset, &ThemeContext::light());
            let card = r.card.container(native_theme::WidgetState::NONE);
            let [_, right, _, left] = crate::padding_of(&card);
            if (if rtl { right } else { left }).is_none() {
                continue;
            }
            told += 1;
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            let (mut cx, _) = themed(&mut app, &r);
            if rtl {
                cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
                refresh(&mut cx);
            }
            let line = || div().debug_selector(|| "line".into()).child("Text");
            let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, move |sheet| {
                sheet.child(line())
            });
            assert_eq!(opened, Shown::Ours, "{preset:?}");
            let title = bounds(&mut cx, "native-sheet-title");
            let line = bounds(&mut cx, "line");
            let off = if rtl {
                title.right() - line.right()
            } else {
                title.left() - line.left()
            };
            assert!(
                off.abs() <= px(0.5),
                "{preset:?}, right to left {rtl}: {title:?} over {line:?}"
            );
        }
    }
    assert!(told > 0, "precondition: a theme states the card's padding");
}

/// The two-button form draws and enters the default button
/// `dialog.default_button` names: none (kde-breeze, K377), the button of its
/// role, or, where unstated, the accepting one.
#[gpui::test]
fn two_buttons_have_the_default_the_theme_names(base: &mut TestAppContext) {
    use native_theme::{ButtonQuery, DialogButtonRole, DialogDefaultButton, WidgetState};
    let fill = |r: &ResolvedTheme, state| {
        crate::fill_of(&r.button.body(ButtonQuery::new(state)), "button.body")
            .ok()
            .flatten()
    };
    for (named, accept, reject) in [
        (Some(DialogDefaultButton::None), false, false),
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Accept)),
            true,
            false,
        ),
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Reject)),
            false,
            true,
        ),
        (None, true, false),
    ] {
        let mut r = qt_dialog();
        r.dialog.default_button = named;
        let (plain, apart) = (fill(&r, WidgetState::NONE), fill(&r, WidgetState::DEFAULT));
        assert_ne!(plain, apart, "precondition: a default button's own fill");
        let mut app = TestAppContext::build(base.dispatcher.clone(), None);
        let (mut cx, _) = themed(&mut app, &r);
        let log: Rc<RefCell<Vec<&str>>> = Rc::default();
        open(&mut cx, two_buttons(&log));
        settle(&mut cx);
        for (name, default) in [
            ("native-dialog-accept", accept),
            ("native-dialog-reject", reject),
        ] {
            let button = bounds(&mut cx, name);
            let painted: Vec<Hsla> = super::button::quads_within(&mut cx, button)
                .into_iter()
                .filter_map(|q| q.background.as_solid())
                .collect();
            let shows = |fill: Option<Hsla>| {
                fill.is_some_and(|fill| painted.iter().any(|c| super::button::same(*c, fill)))
            };
            assert_eq!(shows(apart), default, "{named:?}, {name}: {painted:?}");
        }
        press(&mut cx, "enter");
        let want: &[&str] = match (accept, reject) {
            (true, _) => &["ok"],
            (_, true) => &["cancel"],
            _ => &[],
        };
        assert_eq!(*log.borrow(), want, "{named:?}: Enter");
    }
}

/// With motion reduced a dialog is there whole in its first frame, and
/// gone at once.
#[gpui::test]
fn with_motion_reduced_a_dialog_comes_and_goes_at_once(cx: &mut TestAppContext) {
    let (mut cx, page) = themed(cx, &kde());
    cx.update(|_, cx| cx.set_reduce_motion(true));
    open(&mut cx, |dialog| sample(dialog, 40.));
    let first = bounds(&mut cx, "native-dialog-0");
    let view = viewport(&mut cx);
    let scrim = fill_on(&mut cx, view);
    settle(&mut cx);
    assert_eq!(bounds(&mut cx, "native-dialog-0"), first);
    assert_eq!(fill_on(&mut cx, view), scrim);
    cx.update(close_dialog);
    cx.run_until_parked();
    redraw(&mut cx);
    redraw(&mut cx);
    assert!(!shown(&mut cx, "native-dialog-0"));
    assert!(cx.update(|window, _| page.focus.is_focused(window)));
}

/// A change to the dark theme while a dialog, a sheet and a toast are open
/// draws each in its colours, open still.
#[gpui::test]
fn a_dark_theme_repaints_what_is_open(app: &mut TestAppContext) {
    let (mut cx, _) = themed(app, &kde());
    toast(&mut cx, "Saved");
    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
    assert_eq!(opened, Shown::Ours);
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    let dark = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    install(app, &dark);
    refresh(&mut cx);
    for (selector, part) in [
        ("native-dialog-0", &dark.dialog.panel),
        ("native-sheet", &dark.card.container(WidgetState::NONE)),
        ("native-toast", &dark.popover.panel),
    ] {
        let of = bounds(&mut cx, selector);
        let fill = crate::fill(part, "fill").ok();
        assert!(fill.is_some(), "{selector}");
        assert!(
            fills(&mut cx)
                .iter()
                .any(|(b, c)| Some(*c) == fill && of.contains(&b.center())),
            "{selector} in the dark fill"
        );
    }
}

/// A screen reader is told the dialog, the sheet and the toast by role, the
/// first two by their titles, and their buttons by name.
#[gpui::test]
fn the_overlays_have_their_roles_and_names(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &kde());
    let has = |cx: &mut VisualTestContext, role: &str, label: Option<&str>| {
        let tree = a11y_tree(cx);
        let found = tree.iter().any(|node| {
            let of = |key: &str| node.get(key).and_then(|v| v.as_str());
            of("role") == Some(role) && (label.is_none() || of("label") == label)
        });
        assert!(found, "{role} {label:?}: {tree:?}");
    };
    open(&mut cx, |dialog| sample(dialog, 40.));
    settle(&mut cx);
    has(&mut cx, "Dialog", Some("Title"));
    for button in ["OK", "Cancel", "Close"] {
        has(&mut cx, "Button", Some(button));
    }
    press(&mut cx, "escape");
    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| sheet);
    assert_eq!(opened, Shown::Ours);
    has(&mut cx, "Dialog", Some("Sheet"));
    press(&mut cx, "escape");
    toast(&mut cx, "Saved");
    has(&mut cx, "Alert", None);

    // In the application's language.
    open(&mut cx, |dialog| {
        sample(dialog, 40.).close_label("Schließen")
    });
    settle(&mut cx);
    has(&mut cx, "Button", Some("Schließen"));
    press(&mut cx, "escape");
    let opened = open_sheet_of(&mut cx, gpui_base::Placement::Right, |sheet| {
        sheet.close_label("Zuklappen")
    });
    assert_eq!(opened, Shown::Ours);
    has(&mut cx, "Button", Some("Zuklappen"));
    press(&mut cx, "escape");
    let shown = cx.update(|window, cx| {
        let toast = Toast::new("Gespeichert").close_label("Ausblenden");
        show_toast(toast, window, cx)
    });
    assert_eq!(shown, Shown::Ours);
    settle(&mut cx);
    has(&mut cx, "Button", Some("Ausblenden"));
}

/// `Theme::notification` asking for the system's notification centre:
/// gpui-component posts it there, and ours is shown where the window is
/// asked for too.
#[gpui::test]
fn a_toast_goes_where_the_theme_delivers_it(cx: &mut TestAppContext) {
    use gpui_component::notification::NotificationDelivery;
    let (mut cx, _) = themed(cx, &kde());
    for (delivery, want) in [
        (NotificationDelivery::System, Shown::Component),
        (NotificationDelivery::InAppAndSystem, Shown::Ours),
    ] {
        let said = cx.update(|window, cx| {
            gpui_component::Theme::global_mut(cx).notification.delivery = delivery;
            show_toast(Toast::new("Saved"), window, cx)
        });
        assert_eq!(said, want);
        settle(&mut cx);
        assert_eq!(shown(&mut cx, "native-toast"), want == Shown::Ours);
        let component = cx.update(|window, cx| window.notifications(cx).len());
        assert_eq!(component, 0, "{delivery:?}: none in the window");
    }
}

/// A toast is drawn in the popover's panel at component's place, and is
/// gone after its five seconds.
#[gpui::test]
fn a_toast_is_the_popovers_panel_and_goes_by_itself(cx: &mut TestAppContext) {
    let r = kde();
    let (mut cx, _) = themed(cx, &r);
    toast(&mut cx, "Saved");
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

/// The application's buttons by roles, Cancel, Apply, OK and Help in its
/// order, each told by its own press.
fn role_row(dialog: Dialog, pressed: &Rc<RefCell<Vec<&'static str>>>) -> Dialog {
    use native_theme::DialogButtonRole as Role;
    let button = |label: &'static str| {
        let pressed = pressed.clone();
        DialogButton::new(label).on_click(move |_, _| {
            pressed.borrow_mut().push(label);
            true
        })
    };
    dialog.title("Title").child(body(40.)).role_buttons([
        (Role::Reject, button("Cancel")),
        (Role::Apply, button("Apply")),
        (Role::Accept, button("OK")),
        (Role::Help, button("Help")),
    ])
}

/// K939 of a row by roles, kde-breeze (`KirigamiDialog`, no default
/// button): the dialog closed by any of its footer's buttons starts on its
/// accepting one when it opens again, and Space presses that.
#[gpui::test]
fn a_role_row_opened_again_starts_on_its_accepting_button(base: &mut TestAppContext) {
    for closed_by in ["native-dialog-button-0", "native-dialog-button-1"] {
        let mut app = TestAppContext::build(base.dispatcher.clone(), None);
        let (mut cx, _) = themed(&mut app, &kde());
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let told = pressed.clone();
        let build = move |dialog: Dialog| role_row(dialog, &told);
        open(&mut cx, build.clone());
        settle(&mut cx);
        assert_eq!(place(&mut cx), "dialog", "the first time");
        click(&mut cx, closed_by);
        settle(&mut cx);
        assert!(!shown(&mut cx, "native-dialog-0"), "{closed_by} closes it");
        pressed.borrow_mut().clear();
        open(&mut cx, build);
        settle(&mut cx);
        assert_eq!(place(&mut cx), "accept", "closed by {closed_by}");
        press(&mut cx, "space");
        assert_eq!(*pressed.borrow(), ["OK"], "closed by {closed_by}");
    }
}

/// Under `QDialog`'s rules a dialog of buttons alone opens with the focus on
/// the button `dialog.default_button` names, in both forms, and on the
/// accepting one where it names none.
#[gpui::test]
fn the_opening_focus_is_the_default_buttons(base: &mut TestAppContext) {
    use native_theme::{DialogButtonRole, DialogDefaultButton};
    for (named, want) in [
        (
            DialogDefaultButton::Role(DialogButtonRole::Accept),
            ["ok", "OK"],
        ),
        (
            DialogDefaultButton::Role(DialogButtonRole::Reject),
            ["cancel", "Cancel"],
        ),
        (DialogDefaultButton::None, ["ok", "OK"]),
    ] {
        let mut r = qt_dialog();
        r.dialog.default_button = Some(named);
        for (by_roles, want) in [false, true].into_iter().zip(want) {
            let mut app = TestAppContext::build(base.dispatcher.clone(), None);
            let (mut cx, _) = themed(&mut app, &r);
            let pressed: Rc<RefCell<Vec<&'static str>>> = Rc::default();
            let told = pressed.clone();
            open(&mut cx, move |dialog| {
                if by_roles {
                    return role_row(dialog, &told);
                }
                let say = |word: &'static str| {
                    let told = told.clone();
                    move |_: &mut Window, _: &mut App| {
                        told.borrow_mut().push(word);
                        true
                    }
                };
                dialog.title("Title").buttons(
                    DialogButton::new("OK").on_click(say("ok")),
                    DialogButton::new("Cancel").on_click(say("cancel")),
                )
            });
            settle(&mut cx);
            press(&mut cx, "space");
            assert_eq!(*pressed.borrow(), [want], "{named:?}, by roles {by_roles}");
        }
    }
}

/// kde-breeze's row by roles (kde-more.md K66, K375, K376): Help, OK, Apply
/// and Cancel from the leading end, in one block at the trailing end, the
/// footer's padding 8 from the panel's outer edge, boxes 84 x 34 `button_gap`
/// 6 apart, the i-th from the trailing end at W - p - 84 - 90 i; right to
/// left the mirror, the same widths. No button is the default (K377): none
/// drawn apart. Each press tells its own button.
#[gpui::test]
fn kdes_role_row_stands_as_measured(cx: &mut TestAppContext) {
    let r = kde();
    assert_eq!(r.dialog.button_gap, 6.0);
    assert_eq!(
        r.dialog.default_button,
        Some(native_theme::DialogDefaultButton::None)
    );
    use native_theme::DialogButtonRole as Role;
    let placed = crate::widgets::overlay::RoleRow::of(
        &r.dialog,
        &[Role::Reject, Role::Apply, Role::Accept, Role::Help],
    );
    assert_eq!(placed.order, [3, 2, 1, 0], "Help, OK, Apply, Cancel");
    assert_eq!(placed.default, None, "no default button (K377)");
    // The application's index of each, from the trailing end.
    let trailing_first = [0_usize, 1, 2, 3];
    let selectors = [
        "native-dialog-button-0",
        "native-dialog-button-1",
        "native-dialog-button-2",
        "native-dialog-button-3",
    ];
    for rtl in [false, true] {
        let direction = if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let (mut cx, _) = themed(cx, &r);
        let told = pressed.clone();
        open(&mut cx, move |dialog| role_row(dialog, &told));
        settle(&mut cx);
        let panel = bounds(&mut cx, "native-dialog-0");
        for (i, at) in trailing_first.into_iter().enumerate() {
            let b = bounds(&mut cx, selectors[at]);
            let what = format!("rtl {rtl}, button {at}");
            assert_eq!(b.size, size(px(84.), px(34.)), "{what}");
            assert_eq!(panel.bottom() - b.bottom(), px(8.), "{what}");
            let step = px(8. + 90. * i as f32);
            if rtl {
                assert_eq!(b.left() - panel.left(), step, "{what}");
            } else {
                assert_eq!(panel.right() - b.right(), step, "{what}");
            }
        }
        let apply = bounds(&mut cx, selectors[1]);
        cx.simulate_click(apply.center(), gpui::Modifiers::default());
        settle(&mut cx);
        assert_eq!(*pressed.borrow(), ["Apply"], "rtl {rtl}");
    }
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// Where the theme places no role row (adwaita states no `button_roles`,
/// and its `button_order` places only accepting and rejecting buttons), the
/// buttons stand in the application's order; where it states no default
/// button, the first accepting button in the row's order is the default,
/// pressed by Enter under Qt's dialog rules, and Escape presses the first
/// rejecting one.
#[gpui::test]
fn an_unplaced_role_row_keeps_the_applications_order(cx: &mut TestAppContext) {
    let r = adwaita();
    assert_eq!(r.dialog.button_roles, None);
    assert_eq!(r.dialog.default_button, None);
    let pressed = Rc::new(RefCell::new(Vec::new()));
    let (mut cx, _) = themed(cx, &r);
    let told = pressed.clone();
    open(&mut cx, move |dialog| role_row(dialog, &told));
    settle(&mut cx);
    // In reading order, a row wrapped where the panel is too narrow.
    let places = [
        "native-dialog-button-0",
        "native-dialog-button-1",
        "native-dialog-button-2",
        "native-dialog-button-3",
    ]
    .map(|name| {
        let b = bounds(&mut cx, name);
        (b.top(), b.left())
    });
    assert!(
        places.windows(2).all(|pair| pair[0] < pair[1]),
        "not in the application's order: {places:?}"
    );
    use native_theme::DialogButtonRole as Role;
    let row = crate::widgets::overlay::RoleRow::of(
        &r.dialog,
        &[Role::Reject, Role::Apply, Role::Accept, Role::Help],
    );
    assert_eq!(
        (row.order, row.align, row.default, row.reject),
        (vec![0, 1, 2, 3], r.dialog.button_align, Some(2), Some(0))
    );
    cx.simulate_keystrokes("escape");
    settle(&mut cx);
    assert_eq!(*pressed.borrow(), ["Cancel"]);
}

/// A control of a dialog's body, its changes written into the cell.
type Toggle = fn(Rc<Cell<bool>>) -> AnyElement;

/// K177, K234 under GPUI Kit 1.1.0: gpui-base's check box, radio and switch
/// now keep an unmodified Enter's press from a host's own fallback
/// (gpui-base `actions.rs`, `claim_enter`), and under Qt's dialog rules
/// Enter on each of them in a dialog of ours still accepts the dialog,
/// toggling nothing: the dialog's `enter` binding is matched before any
/// key-down listener runs (gpui 0.3.0 `window.rs`, `dispatch_key_event`).
#[gpui::test]
fn enter_on_a_check_box_radio_or_switch_still_accepts_a_dialog(cx: &mut TestAppContext) {
    let (mut cx, _) = themed(cx, &qt_dialog());
    let cx = &mut cx;
    let builds: [(Toggle, &str); 3] = [
        (
            |on| {
                Checkbox::new("c")
                    .label("C")
                    .on_change(move |next, _, _| on.set(*next))
                    .into_any_element()
            },
            "check box",
        ),
        (
            |on| {
                Radio::new("r")
                    .label("R")
                    .on_change(move |next, _, _| on.set(*next))
                    .into_any_element()
            },
            "radio",
        ),
        (
            |on| {
                Switch::new("s")
                    .label("S")
                    .on_change(move |next, _, _| on.set(*next))
                    .into_any_element()
            },
            "switch",
        ),
    ];
    for (build, what) in builds {
        let log: Rc<RefCell<Vec<&str>>> = Rc::default();
        let toggled = Rc::new(Cell::new(false));
        let (said, on) = (log.clone(), toggled.clone());
        open(cx, move |dialog| {
            let say = |word: &'static str| {
                let log = said.clone();
                move |_: &mut Window, _: &mut App| {
                    log.borrow_mut().push(word);
                    true
                }
            };
            dialog.title("Title").child(build(on.clone())).buttons(
                DialogButton::new("OK").on_click(say("ok")),
                DialogButton::new("Cancel").on_click(say("cancel")),
            )
        });
        settle(cx);
        assert_eq!(place(cx), "control", "{what}: the focus starts on it");
        press(cx, "enter");
        assert_eq!(*log.borrow(), ["ok"], "{what}: Enter accepts the dialog");
        assert!(!toggled.get(), "{what}: Enter toggled it");
        assert!(
            !shown(cx, "native-dialog-0"),
            "{what}: the accepted dialog closed"
        );
    }
}
