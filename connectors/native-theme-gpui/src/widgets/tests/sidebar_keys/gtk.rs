//! What GNOME's side bar (`AdwSidebar`, gnome-rows.md GN-89.13, GN-89.14)
//! does with the controls round it and with the presses.

use gpui::FocusHandle;

use super::*;

/// The controls before and after the side bar.
type Beside = [FocusHandle; 2];

/// A side bar as [`side_window`]'s between two controls, the side bar
/// focused, under `toolkit`'s rules.
fn between(
    cx: &mut TestAppContext,
    first: Option<usize>,
    toolkit: SidebarInteraction,
) -> (&mut VisualTestContext, Choice, Beside) {
    between_of(cx, first, toolkit, |_, item| item)
}

/// [`between`], each item, given its number, as `dress` makes it.
fn between_of(
    cx: &mut TestAppContext,
    first: Option<usize>,
    toolkit: SidebarInteraction,
    dress: impl Fn(usize, SidebarItem) -> SidebarItem + 'static,
) -> (&mut VisualTestContext, Choice, Beside) {
    let choice = Choice {
        at: Rc::new(Cell::new(first)),
        told: Rc::default(),
    };
    let held = choice.clone();
    let beside: Beside = cx.update(|cx| [0, 1].map(|_| cx.focus_handle().tab_stop(true)));
    let [before, after] = beside.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| r.sidebar.interaction = Some(toolkit),
        Box::new(move |_, _| {
            let side = LABELS
                .iter()
                .enumerate()
                .fold(Sidebar::new("side"), |side, (ix, label)| {
                    let held = held.clone();
                    let item = SidebarItem::new(*label)
                        .selected(held.at.get() == Some(ix))
                        .on_click(move |_, _, _| {
                            held.at.set(Some(ix));
                            held.told.set(held.told.get() + 1);
                        });
                    side.item(dress(ix, item))
                });
            div()
                .w(px(300.))
                .h(px(400.))
                .flex()
                .child(div().w(px(10.)).track_focus(&before))
                .child(side)
                .child(div().w(px(10.)).track_focus(&after))
                .into_any_element()
        }),
    );
    cx.update(|window, cx| {
        window.activate_window();
        beside[0].focus(window, cx);
    });
    cx.run_until_parked();
    redraw(cx);
    focus_next(cx);
    redraw(cx);
    (cx, choice, beside)
}

/// Which of the controls beside the side bar has the focus.
fn beside_focused(cx: &mut VisualTestContext, beside: &Beside) -> Option<usize> {
    cx.update(|window, _| beside.iter().position(|handle| handle.is_focused(window)))
}

/// GN-89.13: a moving key past an end gives the focus to the control there,
/// the choice staying. Without it the focus would stay, as in GNOME's lists
/// and in macOS's side bar.
#[gpui::test]
fn gnomes_side_bar_hands_the_focus_on(base: &mut TestAppContext) {
    for (toolkit, from, key, to) in [
        (GTK, 11, "down", Some(1)),
        (GTK, 11, "pagedown", Some(1)),
        (GTK, 0, "up", Some(0)),
        (GTK, 0, "pageup", Some(0)),
        (GTK, 11, "end", None),
        (GTK, 0, "home", None),
        (GTK, 10, "down", None),
        (GTK, 11, "secondary-down", None),
        (APPKIT, 11, "down", None),
    ] {
        let mut base = base.clone();
        let (cx, choice, beside) = between(&mut base, Some(from), toolkit);
        press(cx, key);
        let what = format!("{toolkit:?}: {key} from {from}");
        assert_eq!(beside_focused(cx, &beside), to, "{what}");
        let told = usize::from(from == 10);
        assert_eq!(choice.told.get(), told, "{what}: the choice");
    }
}

/// The items 0, 3, 4 and 11 of 12 disabled: every toolkit's keys pass over
/// them, GNOME's past the last enabled one give the focus on, and a letter
/// finds none; a click on one tells no handler, and under GNOME's moves no
/// focus (GN-89.13).
#[gpui::test]
fn a_disabled_item_is_passed_over(base: &mut TestAppContext) {
    const OFF: [usize; 4] = [0, 3, 4, 11];
    fn window(
        base: &mut TestAppContext,
        first: usize,
        toolkit: SidebarInteraction,
    ) -> (&mut VisualTestContext, Choice, Beside) {
        between_of(base, Some(first), toolkit, |ix, item| {
            item.disabled(OFF.contains(&ix))
        })
    }
    for (toolkit, from, keys, chosen, to) in [
        (GTK, 2, "down", 5, None),
        (GTK, 5, "up", 2, None),
        (GTK, 5, "home", 1, None),
        (GTK, 5, "end", 10, None),
        (GTK, 10, "down", 10, Some(1)),
        (GTK, 1, "up", 1, Some(0)),
        (APPKIT, 2, "down", 5, None),
        (APPKIT, 2, "c", 2, None),
        (WINUI, 5, "up enter", 2, None),
        (WINUI, 5, "home enter", 1, None),
        (WINUI, 5, "end enter", 10, None),
        (SidebarInteraction::KPageView, 2, "down", 5, None),
        (SidebarInteraction::KPageView, 10, "down", 10, None),
    ] {
        let mut app = base.new_app();
        let (cx, choice, beside) = window(&mut app, from, toolkit);
        press(cx, keys);
        let what = format!("{toolkit:?}: {keys} from {from}");
        assert_eq!(choice.at.get(), Some(chosen), "{what}");
        assert_eq!(beside_focused(cx, &beside), to, "{what}");
    }
    for (toolkit, focused) in [(GTK, Some(0)), (SidebarInteraction::KPageView, None)] {
        let mut app = base.new_app();
        let (cx, choice, beside) = window(&mut app, 2, toolkit);
        cx.update(|window, cx| beside[0].focus(window, cx));
        redraw(cx);
        let on = centre(bounds(cx, ITEMS[3]));
        cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        redraw(cx);
        assert_eq!(choice.told.get(), 0, "{toolkit:?}");
        assert_eq!(beside_focused(cx, &beside), focused, "{toolkit:?}");
    }
}

/// GN-89.14: the secondary button opens the pressed item's menu at the
/// press, choosing nothing; the Menu key and Shift+F10 the chosen item's,
/// also where Control moved the focus to another, which has it again once
/// Escape closed the menu. Elsewhere Shift+F10 opens the current item's and
/// the Menu key nothing; an item without a menu and a disabled one open
/// none.
#[gpui::test]
fn an_items_menu(base: &mut TestAppContext) {
    const ROW: &str = "native-menu-row-0-0";
    fn window<'a>(
        base: &'a mut TestAppContext,
        toolkit: SidebarInteraction,
        off: Option<usize>,
        opened: &Rc<Cell<Option<usize>>>,
    ) -> (&'a mut VisualTestContext, Choice, Beside) {
        let opened = opened.clone();
        between_of(base, Some(2), toolkit, move |ix, item| {
            let opened = opened.clone();
            let item = item.disabled(off == Some(ix));
            if ix == 7 {
                return item;
            }
            item.context_menu(move |menu| {
                opened.set(Some(ix));
                menu.item(MenuItem::new("Open"))
            })
        })
    }
    let opened = Rc::new(Cell::new(None));
    let secondary = |cx: &mut VisualTestContext, ix: usize| {
        let on = centre(bounds(cx, ITEMS[ix]));
        cx.simulate_mouse_down(on, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
        redraw(cx);
    };
    for key in ["menu", "shift-f10"] {
        let mut app = base.new_app();
        let (cx, choice, _) = window(&mut app, GTK, None, &opened);
        press(cx, "secondary-down secondary-down");
        press(cx, key);
        assert_eq!(opened.take(), Some(2), "{key}: the chosen item's");
        assert!(cx.debug_bounds(ROW).is_some(), "{key}: shown");
        press(cx, "escape");
        assert!(cx.debug_bounds(ROW).is_none(), "{key}: closed");
        press(cx, "down");
        assert_eq!(choice.at.get(), Some(5), "{key}: the focus was on 4");
    }
    for (key, item) in [("shift-f10", Some(4)), ("menu", None)] {
        let mut app = base.new_app();
        let (cx, _, _) = window(&mut app, WINUI, None, &opened);
        press(cx, "down down");
        press(cx, key);
        assert_eq!(opened.take(), item, "under WinUI's, {key}");
    }
    let mut app = base.new_app();
    let (cx, choice, _) = window(&mut app, GTK, Some(5), &opened);
    secondary(cx, 5);
    secondary(cx, 7);
    assert_eq!(opened.take(), None, "disabled, and without one");
    secondary(cx, 4);
    assert_eq!(opened.take(), Some(4), "the pressed item's");
    assert!(cx.debug_bounds(ROW).is_some(), "at the press");
    assert_eq!((choice.at.get(), choice.told.get()), (Some(2), 0));
}

/// GN-89.13: the focus coming back goes to the chosen item, not to the one
/// Control left it on.
#[gpui::test]
fn gnomes_side_bar_takes_the_focus_at_its_choice(base: &mut TestAppContext) {
    let (cx, choice, beside) = between(base, Some(2), GTK);
    press(cx, "secondary-down secondary-down");
    cx.update(|window, cx| beside[0].focus(window, cx));
    redraw(cx);
    focus_next(cx);
    redraw(cx);
    press(cx, "down");
    assert_eq!(choice.at.get(), Some(3));
}

/// GN-89.9, GN-89.14: a click chooses and takes the focus at the release; a
/// press let go on another item, or dragged off and back, does neither, and
/// the other buttons do nothing. Without these rules the press would take
/// the focus, whichever button's.
#[gpui::test]
fn gnomes_side_bars_presses(base: &mut TestAppContext) {
    let (cx, choice, beside) = between(base, Some(2), GTK);
    let state = |cx: &mut VisualTestContext| {
        redraw(cx);
        (choice.at.get(), beside_focused(cx, &beside))
    };
    let (on, off) = (centre(bounds(cx, ITEMS[4])), centre(bounds(cx, ITEMS[6])));
    cx.update(|window, cx| beside[0].focus(window, cx));
    for button in [MouseButton::Right, MouseButton::Middle] {
        cx.simulate_mouse_down(on, button, Modifiers::none());
        cx.simulate_mouse_up(on, button, Modifiers::none());
        assert_eq!(state(cx), (Some(2), Some(0)), "{button:?}");
    }
    for back in [false, true] {
        cx.simulate_mouse_move(on, None, Modifiers::none());
        cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        assert_eq!(state(cx), (Some(2), Some(0)), "held");
        cx.simulate_mouse_move(off, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let to = if back { on } else { off };
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        assert_eq!(state(cx), (Some(2), Some(0)), "dragged, back: {back}");
    }
    cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    assert_eq!(state(cx), (Some(4), None), "a click");
}
