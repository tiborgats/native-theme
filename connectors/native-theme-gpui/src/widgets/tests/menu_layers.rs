//! A menu opened inside a dialog, a sheet or a popover (the review of the
//! menus, M1, M2 and S4): what is painted on top, and what a press on a row
//! and one outside the menu close; a menu opened near the window's edges.

use gpui::{MouseButton, Size, size};
use gpui_component::WindowExt as _;

use super::overlay::settle as settled;
use super::*;

/// What holds the button with the menu.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Host {
    Dialog,
    ComponentDialog,
    Sheet,
    Popover,
}

/// How often the menu's first row ran.
type Runs = Rc<Cell<usize>>;

/// The host's content: a box named `in-host` round a button with a menu.
fn content(runs: &Runs) -> AnyElement {
    let runs = runs.clone();
    div()
        .debug_selector(|| "in-host".into())
        .size(px(160.))
        .child(Button::new("opens").label("Opens").menu(move |b| {
            let runs = runs.clone();
            b.item(MenuItem::new("First").on_click(move |_, _| runs.set(runs.get() + 1)))
                .submenu("More", |b| b.item(MenuItem::new("Inner")))
        }))
        .into_any_element()
}

/// A page that shows a popover of the content, where it is asked to.
struct Page {
    popover: Option<Runs>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let popover = self.popover.clone().map(|runs| {
            gpui_component::popover::Popover::new("popover")
                .default_open(true)
                .trigger(gpui_component::button::Button::new("trigger").label("Trigger"))
                .content(move |_, _, _| content(&runs))
        });
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .children(popover)
    }
}

/// A 900 by 700 window under kde-breeze, its page showing the content in a
/// popover where `popover` is given.
fn kde_window(cx: &mut TestAppContext, popover: Option<Runs>) -> VisualTestContext {
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(
            &preset_resolved(Preset::KdeBreeze, &ThemeContext::light()),
            cx,
        )
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let handle = cx.add_window(|window, cx| {
        let page = cx.new(|_| Page { popover });
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    cx.simulate_resize(size(px(900.), px(700.)));
    cx
}

/// A 900 by 700 window under kde-breeze with `host` open.
fn open_in(cx: &mut TestAppContext, host: Host) -> (VisualTestContext, Runs) {
    let runs = Runs::default();
    let popover = (host == Host::Popover).then(|| runs.clone());
    let mut cx = kde_window(cx, popover);
    let shown = runs.clone();
    cx.update(|window, cx| match host {
        Host::Dialog => {
            let shown = open_dialog(window, cx, move |dialog, _, _| {
                dialog.title("Title").child(content(&shown))
            });
            assert_eq!(shown, Shown::Ours);
        }
        Host::ComponentDialog => {
            window.open_dialog(cx, move |dialog, _, _| {
                dialog.title("Title").child(content(&shown))
            });
        }
        Host::Sheet => {
            let shown = open_sheet(
                gpui_base::Placement::Right,
                window,
                cx,
                move |sheet, _, _| sheet.title("Title").child(content(&shown)),
            );
            assert_eq!(shown, Shown::Ours);
        }
        Host::Popover => {}
    });
    settled(&mut cx);
    assert!(is_open(&mut cx), "{host:?} did not open");
    (cx, runs)
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("in-host").is_some()
}

/// The box of the last quad drawn at `at` with a fill of its own, in logical
/// pixels: what is on top there.
fn on_top(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) -> Bounds<Pixels> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let here = at.scale(scale);
        let quads: Vec<_> = scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds.contains(&here) && !q.background.is_transparent())
            .collect();
        // GPUI Fast records its quads out of paint order.
        let top = quads
            .iter()
            .max_by_key(|q| q.order)
            .map(|top| top.bounds)
            .unwrap_or_default();
        Bounds {
            origin: point(px(top.origin.x.0 / scale), px(top.origin.y.0 / scale)),
            size: size(px(top.size.width.0 / scale), px(top.size.height.0 / scale)),
        }
    })
}

/// Whether `inner` lies in `outer`, to half a pixel.
fn lies_in(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    let near = px(0.5);
    inner.left() >= outer.left() - near
        && inner.top() >= outer.top() - near
        && inner.right() <= outer.right() + near
        && inner.bottom() <= outer.bottom() + near
}

fn press(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    settled(cx);
}

fn release(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settled(cx);
}

fn move_to(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, held: Option<MouseButton>) {
    cx.simulate_mouse_move(at, held, Modifiers::default());
    settled(cx);
}

/// The panel of the menu at `depth`.
fn panel(cx: &mut VisualTestContext, depth: usize) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(if depth == 0 {
        "native-menu-panel-0"
    } else {
        "native-menu-panel-1"
    })
}

/// The menu of a button in each host, and its submenu, are painted over the
/// host; a row pressed runs and leaves the host open; pressing the button,
/// going to a row and letting go there runs it; a press in the host beside
/// the menu closes the menu alone, and one outside both closes our dialog or
/// sheet only once the menu is closed. gpui-component's `Dialog` closes at a
/// press on its backdrop whatever is open over it (gpui-base `dialog.rs`,
/// the backdrop's `on_any_mouse_down`), and its `Popover` with the menu at a
/// press outside both (gpui-base `popover.rs`, the content's
/// `on_mouse_down_out`).
fn lies_over(base: &mut TestAppContext, host: Host) {
    let (mut cx, runs) = open_in(base, host);
    let cx = &mut cx;
    let button = bounds(cx, "opens");
    press(cx, button.center());
    release(cx, button.center());
    let menu = panel(cx, 0).unwrap_or_default();
    assert!(!menu.is_empty(), "{host:?}: the menu did not open");
    let first = bounds(cx, "native-menu-row-0-0").center();
    let more = bounds(cx, "native-menu-row-0-1").center();
    for at in [first, more] {
        let top = on_top(cx, at);
        assert!(
            lies_in(top, menu),
            "{host:?}: {top:?} is painted over the menu {menu:?}"
        );
    }
    move_to(cx, more, None);
    let inner = bounds(cx, "native-menu-row-1-0").center();
    let submenu = panel(cx, 1).unwrap_or_default();
    let top = on_top(cx, inner);
    assert!(
        lies_in(top, submenu),
        "{host:?}: {top:?} is painted over the submenu {submenu:?}"
    );

    move_to(cx, first, None);
    press(cx, first);
    release(cx, first);
    assert_eq!(runs.get(), 1, "{host:?}: a row pressed did not run");
    assert!(panel(cx, 0).is_none(), "{host:?}: the menu stays");
    assert!(is_open(cx), "{host:?}: a press on a row closed it");

    press(cx, button.center());
    move_to(cx, first, Some(MouseButton::Left));
    release(cx, first);
    assert_eq!(runs.get(), 2, "{host:?}: let go on a row, it did not run");
    assert!(is_open(cx), "{host:?}: letting go on a row closed it");

    press(cx, button.center());
    release(cx, button.center());
    assert!(
        panel(cx, 0).is_some(),
        "{host:?}: the menu did not open again"
    );
    let held = bounds(cx, "in-host");
    let beside = point(held.right() - px(4.), held.top() + px(4.));
    press(cx, beside);
    release(cx, beside);
    assert!(
        panel(cx, 0).is_none(),
        "{host:?}: a press beside the menu left it"
    );
    assert!(is_open(cx), "{host:?}: a press in it closed it");

    press(cx, button.center());
    release(cx, button.center());
    let outside = point(px(8.), px(690.));
    press(cx, outside);
    release(cx, outside);
    assert!(
        panel(cx, 0).is_none(),
        "{host:?}: a press outside left the menu"
    );
    if matches!(host, Host::Dialog | Host::Sheet) {
        assert!(
            is_open(cx),
            "{host:?}: the press outside the menu closed it"
        );
        press(cx, outside);
        release(cx, outside);
    }
    assert!(!is_open(cx), "{host:?}: a press outside left it open");
}

#[gpui::test]
fn a_menu_lies_over_our_dialog(cx: &mut TestAppContext) {
    lies_over(cx, Host::Dialog);
}

#[gpui::test]
fn a_menu_lies_over_gpui_components_dialog(cx: &mut TestAppContext) {
    lies_over(cx, Host::ComponentDialog);
}

#[gpui::test]
fn a_menu_lies_over_a_sheet(cx: &mut TestAppContext) {
    lies_over(cx, Host::Sheet);
}

#[gpui::test]
fn a_menu_lies_over_a_popover(cx: &mut TestAppContext) {
    lies_over(cx, Host::Popover);
}

/// A menu whose button stands at the window's lower edge opens over it, one
/// at the right edge ends 4 from the edge (`QMenu` keeps in the screen;
/// `VIEWPORT_MARGIN`).
#[gpui::test]
fn a_buttons_menu_keeps_in_the_window(cx: &mut TestAppContext) {
    let area: Size<Pixels> = size(px(500.), px(300.));
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            div()
                .w(area.width)
                .h(area.height)
                .relative()
                .child(div().absolute().bottom(px(2.)).right(px(2.)).child(
                    Button::new("opens").label("Opens").menu(|b| {
                        b.item(MenuItem::new("A row longer than its button"))
                            .item(MenuItem::new("Second"))
                    }),
                ))
                .into_any_element()
        }),
    );
    cx.simulate_resize(area);
    redraw(cx);
    let button = bounds(cx, "opens");
    press(cx, button.center());
    let Some(menu) = panel(cx, 0) else {
        panic!("the menu did not open");
    };
    assert!(
        menu.bottom() <= button.top(),
        "{menu:?} is not over {button:?}"
    );
    assert_eq!(menu.right(), area.width - px(4.));
}

/// Our dialog open in a [`kde_window`], `body` in it.
fn ours_with(
    base: &mut TestAppContext,
    body: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> VisualTestContext {
    let mut cx = kde_window(base, None);
    cx.update(|window, cx| {
        let shown = open_dialog(window, cx, move |dialog, window, cx| {
            dialog.title("Title").child(body(window, cx))
        });
        assert_eq!(shown, Shown::Ours);
    });
    settled(&mut cx);
    cx
}

/// Whether what is painted on top at the middle of `selector`'s box lies in
/// that box.
fn uppermost(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    let held = bounds(cx, selector);
    let top = on_top(cx, held.center());
    assert!(!top.is_empty(), "nothing is painted over {selector}");
    lies_in(top, held)
}

/// A drop-down's list opened in our dialog is painted over the dialog and
/// its scrim: gpui-base paints the dialog of layer `n` at
/// `(n + 1) × 1000 + 10` and a popup inside it at that layer's base and
/// `POPUP_PRIORITY` (`popup.rs`, `layer_priority`), so a list at
/// `POPUP_PRIORITY` alone lies under every dialog of ours.
#[gpui::test]
fn a_drop_down_list_lies_over_our_dialog(base: &mut TestAppContext) {
    use gpui_component::searchable_list::SearchableVec;
    let mut cx = ours_with(base, |window, cx| {
        let state = window.use_keyed_state("dd-state", cx, |window, cx| {
            DropDownState::new(
                SearchableVec::new(vec!["One", "Two", "Three"]),
                Vec::new(),
                window,
                cx,
            )
        });
        div()
            .w(px(150.))
            .child(DropDown::new(&state).id("dd").placeholder("Pick one"))
            .into_any_element()
    });
    let cx = &mut cx;
    let trigger = bounds(cx, "dd");
    cx.simulate_click(trigger.center(), Modifiers::default());
    settled(cx);
    assert!(
        uppermost(cx, "native-drop-down-panel"),
        "the list lies under the dialog"
    );
}

/// A date field's calendar opened in our dialog is painted over the dialog
/// and its scrim, as [`a_drop_down_list_lies_over_our_dialog`].
#[gpui::test]
fn a_date_fields_calendar_lies_over_our_dialog(base: &mut TestAppContext) {
    let mut cx = ours_with(base, |window, cx| {
        let state = window.use_keyed_state("df", cx, crate::widgets::DateFieldState::new);
        div()
            .w(px(200.))
            .child(crate::widgets::DateField::new(&state).id("date").w_full())
            .into_any_element()
    });
    let cx = &mut cx;
    let field = bounds(cx, "date");
    cx.simulate_click(field.center(), Modifiers::default());
    settled(cx);
    assert!(
        uppermost(cx, "date-calendar"),
        "the calendar lies under the dialog"
    );
}

/// A toast shown while gpui-component's dialog and ours are open is painted
/// over both and their scrims, at the priority of gpui-component's
/// notifications (`root.rs`, `TOP_PRIORITY`): a toast under
/// `POPUP_PRIORITY` lies under every dialog of gpui-base's stack.
#[gpui::test]
fn a_toast_lies_over_every_dialog(base: &mut TestAppContext) {
    let (mut cx, _) = open_in(base, Host::ComponentDialog);
    let cx = &mut cx;
    cx.update(|window, cx| {
        let shown = open_dialog(window, cx, |dialog, _, _| {
            dialog.title("Over").child(div().size(px(80.)))
        });
        assert_eq!(shown, Shown::Ours);
        let shown = show_toast(Toast::new("Saved"), window, cx);
        assert_eq!(shown, Shown::Ours);
    });
    settled(cx);
    assert!(
        uppermost(cx, "native-toast"),
        "the toast lies under a dialog"
    );
}
