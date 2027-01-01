//! The keys of a [`Menu`] under GNOME's and macOS's `menu.interaction`, from
//! gnome-rows.md and macos-rows.md, a submenu opened by the pointer, and a
//! press outside a context menu. `QMenu`'s keys and a silent theme's are in
//! `menu`.

use gpui::{FocusHandle, MouseButton};
use native_theme::{ContextMenuDismissal, MenuInteraction, ResolvedTheme};

use super::*;

/// The menu shown in the window, once built.
type Slot = Rc<RefCell<Option<Entity<Menu>>>>;

/// A menu open in a window, the element that had the focus before, and the
/// row run.
struct Opened {
    menu: Entity<Menu>,
    before: FocusHandle,
    ran: Rc<Cell<Option<usize>>>,
}

const ALPHA: usize = 0;
const GONE: usize = 1;
const BRAVO: usize = 2;
const MORE: usize = 3;
const LAST: usize = 4;

/// An open menu under kde-breeze light with `edit` made to it: an enabled
/// row, a disabled one, another, a submenu of one row and a last one.
fn menu_window(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Opened) {
    let slot: Slot = Rc::default();
    let before = cx.update(|cx| cx.focus_handle());
    let (held, focus) = (slot.clone(), before.clone());
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| {
            div()
                .size_full()
                .relative()
                .child(div().track_focus(&focus).size(px(10.)))
                .child(
                    div()
                        .absolute()
                        .top(px(40.))
                        .left(px(40.))
                        .w(px(240.))
                        .flex()
                        .children(held.borrow().clone()),
                )
                .into_any_element()
        }),
    );
    let ran = Rc::new(Cell::new(None));
    let item = |label: &'static str, ix: usize| {
        let ran = ran.clone();
        MenuItem::new(label).on_click(move |_, _| ran.set(Some(ix)))
    };
    let rows = [
        item("Alpha", ALPHA),
        item("Gone", GONE).disabled(true),
        item("Bravo", BRAVO),
        item("Last", LAST),
    ];
    let menu = cx.update(|window, cx| {
        before.focus(window, cx);
        Menu::build(window, cx, |b| {
            let [alpha, gone, bravo, last] = rows;
            b.item(alpha)
                .item(gone)
                .item(bravo)
                .submenu("More", |b| b.item(MenuItem::new("Inner")))
                .item(last)
        })
    });
    *slot.borrow_mut() = Some(menu.clone());
    renew(cx);
    later(cx, 1000);
    (cx, Opened { menu, before, ran })
}

/// Draws the window again with the harness rendered anew.
fn renew(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        if let Some(Some(root)) = window.root::<Harness>() {
            root.update(cx, |_, cx| cx.notify());
        }
    });
    redraw(cx);
}

/// `ms` later, drawn.
fn later(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.run_until_parked();
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    redraw(cx);
}

/// The highlighted row, and where a submenu is open the one highlighted in
/// it.
type Lit = (Option<usize>, Option<Option<usize>>);

fn lit(cx: &mut VisualTestContext, opened: &Opened) -> Lit {
    opened.menu.read_with(cx, |menu, cx| {
        let inner = menu.submenu().map(|menu| menu.read(cx).highlighted());
        (menu.highlighted(), inner)
    })
}

const GTK: MenuInteraction = MenuInteraction::GtkPopoverMenu;
const APPKIT: MenuInteraction = MenuInteraction::NsMenu;

/// A key's case: whose menu, the keys after it opened, what is highlighted
/// then, and the fact row.
type Case = (MenuInteraction, &'static [&'static str], Lit, &'static str);

/// Every key a row measured, and what the rows leave open as
/// gpui-component's menu does it. Under `QMenu`'s keys End would go to the
/// last row, Down go round and a submenu open with its first row
/// highlighted; a silent menu would take none.
const KEYS: &[Case] = &[
    (GTK, &[], (Some(ALPHA), None), "GN-27: the first, opened"),
    (
        GTK,
        &["down"],
        (Some(BRAVO), None),
        "GN-27, past the disabled row",
    ),
    (GTK, &["down", "up"], (Some(ALPHA), None), "GN-27"),
    (GTK, &["end"], (Some(ALPHA), None), "GN-27: does not move"),
    (GTK, &["down", "home"], (Some(BRAVO), None), "GN-27"),
    (GTK, &["up"], (Some(ALPHA), None), "not round"),
    (GTK, &["l"], (Some(ALPHA), None), "no letters measured"),
    (
        GTK,
        &["down", "down", "right"],
        (Some(MORE), Some(Some(0))),
        "GN-27",
    ),
    (
        GTK,
        &["down", "down", "right", "left"],
        (Some(MORE), None),
        "GN-27",
    ),
    (APPKIT, &[], (None, None), "F2I-11.1: none, opened"),
    (APPKIT, &["down"], (Some(ALPHA), None), "F2I-11.1"),
    (
        APPKIT,
        &["down", "down"],
        (Some(BRAVO), None),
        "MENUS-4.7: past the disabled row",
    ),
    (
        APPKIT,
        &["down", "down", "down", "down", "down"],
        (Some(LAST), None),
        "MENUS-4.7: stops at the last",
    ),
    (APPKIT, &["l"], (Some(LAST), None), "F2I-11.2"),
    (
        APPKIT,
        &["down", "g"],
        (Some(ALPHA), None),
        "a disabled row",
    ),
    (
        APPKIT,
        &["m", "right"],
        (Some(MORE), Some(None)),
        "F2I-11.3: its item stays current",
    ),
    (
        APPKIT,
        &["m", "right", "left"],
        (Some(MORE), None),
        "F2I-11.3",
    ),
];

#[gpui::test]
fn a_menus_keys_are_its_toolkits(base: &mut TestAppContext) {
    for &(toolkit, keys, want, row) in KEYS {
        let mut base = base.clone();
        let (cx, opened) = menu_window(&mut base, |r| r.menu.interaction = Some(toolkit));
        for key in keys {
            activate_key(cx, key);
            redraw(cx);
        }
        assert_eq!(lit(cx, &opened), want, "{toolkit:?}: {keys:?} ({row})");
        assert_eq!(opened.ran.get(), None, "{toolkit:?}: {keys:?} runs nothing");
    }
}

/// Escape closes GNOME's menu (GN-27) and macOS's (F2I-11.4), the focus back
/// where it was, and from a submenu both levels; Enter runs the highlighted
/// row and closes the menu, and with none highlighted does nothing, where
/// `QMenu`'s would highlight the first.
#[gpui::test]
fn escape_and_enter_close_the_menu(base: &mut TestAppContext) {
    for toolkit in [GTK, APPKIT] {
        // GNOME's opens with its first row highlighted.
        let into: &[&str] = if toolkit == GTK {
            &["down", "down", "right"]
        } else {
            &["down", "down", "down", "right"]
        };
        for keys in [&[][..], into] {
            let mut base = base.clone();
            let (cx, opened) = menu_window(&mut base, |r| r.menu.interaction = Some(toolkit));
            for key in keys {
                activate_key(cx, key);
                redraw(cx);
            }
            assert_eq!(lit(cx, &opened).1.is_some(), !keys.is_empty());
            activate_key(cx, "escape");
            later(cx, 1000);
            let what = format!("{toolkit:?}: {keys:?}");
            assert!(
                cx.debug_bounds("native-menu-panel-0").is_none(),
                "{what}: still open"
            );
            assert!(
                cx.update(|window, _| opened.before.is_focused(window)),
                "{what}: the focus"
            );
            assert_eq!(opened.ran.get(), None, "{what}");
        }
        let mut base = base.clone();
        let (cx, opened) = menu_window(&mut base, |r| r.menu.interaction = Some(toolkit));
        activate_key(cx, "enter");
        let first = (toolkit == GTK).then_some(ALPHA);
        assert_eq!(opened.ran.get(), first, "{toolkit:?}: Enter at once");
        if toolkit == APPKIT {
            assert_eq!(lit(cx, &opened).0, None, "no row is highlighted by it");
            activate_key(cx, "down");
            activate_key(cx, "enter");
            assert_eq!(opened.ran.get(), Some(ALPHA));
        }
    }
}

/// The pointer on a submenu's row only lights it in GNOME's menu where the
/// theme states no time to open after (GN-27, GN-84.7), and opens it after
/// the time it states; macOS's opens after its time (MENUS-6.1), at once
/// where none is stated, as gpui-component's.
#[gpui::test]
fn the_pointer_opens_a_submenu_as_the_toolkit_does(base: &mut TestAppContext) {
    for (toolkit, stated, before, after) in [
        (Some(GTK), None, false, false),
        (Some(GTK), Some(200), false, true),
        (Some(APPKIT), Some(200), false, true),
        (Some(APPKIT), None, true, true),
        (None, None, true, true),
    ] {
        let mut base = base.clone();
        let (cx, opened) = menu_window(&mut base, |r| {
            r.menu.interaction = toolkit;
            r.timings.menu_hover_open_ms = stated;
            r.timings.menu_hover_close_ms = None;
        });
        let is_open = |cx: &mut VisualTestContext| {
            opened
                .menu
                .read_with(cx, |menu, _| menu.submenu().is_some())
        };
        let more = centre(bounds(cx, "native-menu-row-0-3"));
        cx.simulate_mouse_move(more, None, Modifiers::default());
        later(cx, 199);
        let what = format!("{toolkit:?}, {stated:?}");
        assert_eq!(lit(cx, &opened).0, Some(MORE), "{what}: lit");
        assert_eq!(is_open(cx), before, "{what}: 199 ms");
        later(cx, 1);
        assert_eq!(is_open(cx), after, "{what}: 200 ms");
        let other = centre(bounds(cx, "native-menu-row-0-2"));
        cx.simulate_mouse_move(other, None, Modifiers::default());
        later(cx, 1);
        assert!(!is_open(cx), "{what}: another row");
    }
}

/// K7: under GNOME's and macOS's menus too a press outside an open context
/// menu closes it, and is used up only where the theme states it
/// (`layout.context_menu_dismissal`; GN-84.8, F2I-7.1). Were the field read
/// for `QMenu` alone, the page would hear the click.
#[gpui::test]
fn a_press_outside_a_context_menu_is_used_up_where_stated(base: &mut TestAppContext) {
    for toolkit in [Some(GTK), Some(APPKIT), None] {
        for stated in [Some(ContextMenuDismissal::OutsidePressConsumed), None] {
            let mut base = base.clone();
            let clicks = Rc::new(Cell::new(0));
            let counted = clicks.clone();
            let cx = window_with_resolved(
                &mut base,
                Preset::KdeBreeze,
                ThemeContext::light(),
                |r| {
                    r.menu.interaction = toolkit;
                    r.layout.context_menu_dismissal = stated;
                },
                Box::new(move |_, _| {
                    use gpui::StatefulInteractiveElement as _;
                    let clicks = counted.clone();
                    div()
                        .id("page")
                        .w(px(200.))
                        .h(px(400.))
                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                        .native_context_menu(|b| b.item(MenuItem::new("Cut")))
                        .into_any_element()
                }),
            );
            let at = point(px(10.), px(100.));
            cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
            redraw(cx);
            later(cx, 1000);
            let what = format!("{toolkit:?}, {stated:?}");
            assert!(
                cx.debug_bounds("native-menu-panel-0").is_some(),
                "{what}: not open"
            );
            cx.simulate_click(point(px(20.), px(20.)), Modifiers::default());
            later(cx, 1000);
            assert!(
                cx.debug_bounds("native-menu-panel-0").is_none(),
                "{what}: still open"
            );
            assert_eq!(clicks.get(), usize::from(stated.is_none()), "{what}");
        }
    }
}
