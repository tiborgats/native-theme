//! The focus ring a theme states for `list.row`, round the current row of a
//! list and of a tree.

use native_theme::{ListRule, PartPatch, ThemePatch};

use super::*;
use crate::widgets::tests::part_rings::{
    WIDE, is_round, own_ring, reach, ring_out, rings, switch_window, wheel, with_global_ring,
};

/// `toolkit`'s lists, each row ringed `offset` out, the view stating none,
/// the theme's own ring in the same colour.
fn ringed(offset: f32, toolkit: ListInteraction) -> impl FnOnce(&mut ResolvedTheme) {
    move |r| {
        r.list.interaction = Some(toolkit);
        with_global_ring(r);
        let rule = ListRule::new()
            .row(PartPatch::new().focus(Some(ring_out(offset, None))))
            .container(PartPatch::new().focus(None));
        r.apply_patch(&ThemePatch::new().list(rule));
    }
}

/// The ring lies round the row a key made current, as high as the row less
/// its offset inside it on each side, and goes on with the keys; after a
/// press there is none, nor once the focus is elsewhere. Without the row's
/// own ring read the list, whose view states none, shows its focus nowhere.
#[gpui::test]
fn a_lists_current_row_has_its_ring(base: &mut TestAppContext) {
    let mut wide = Vec::new();
    for (offset, toolkit) in [(-3.0, WINUI), (-1.0, WINUI), (-2.0, GTK)] {
        let mut app = base.clone();
        let (cx, list) = list_window(&mut app, SelectionMode::Single, ringed(offset, toolkit));
        let high = f32::from(bounds(cx, NAMES[1]).top() - bounds(cx, NAMES[0]).top());
        click(cx, 2, Modifiers::none(), true);
        assert_eq!(rows_of(cx, &list).0, Some(2), "precondition");
        assert_eq!(rings(cx).len(), 0, "after a press");
        for row in [3, 4] {
            press(cx, "down");
            assert_eq!(rows_of(cx, &list).0, Some(row), "precondition");
            let drawn = rings(cx);
            assert_eq!(drawn.len(), 1, "row {row}: {drawn:?}");
            let text = bounds(cx, NAMES[row]);
            let ring = drawn[0];
            assert!(ring.contains(&centre(text)), "{ring:?} round {text:?}");
            let want = high + 2.0 * (offset + WIDE);
            assert!(
                (f32::from(ring.size.height) - want).abs() < 0.6,
                "{ring:?}, {want} high"
            );
            wide.push(f32::from(ring.size.width));
        }
        click(cx, 1, Modifiers::none(), true);
        assert_eq!(rings(cx).len(), 0, "after a press again");
        press(cx, "down");
        assert_eq!(rings(cx).len(), 1, "after a key again");
        cx.update(|window, cx| list.other.focus(window, cx));
        redraw(cx);
        assert_eq!(rings(cx).len(), 0, "the focus elsewhere");
    }
    // Two pixels further out at each side.
    assert!((wide[2] - wide[0] - 4.0).abs() < 0.6, "{wide:?}");
}

/// Windows' own list and GNOME's, nothing of their themes changed: the ring
/// stands round the row a key made current, as high as the row and the
/// offset the preset states for `list.row` make it, not as the theme's own
/// ring would be. GNOME's states it from the 0.8.4 core's `list.row` on.
#[gpui::test]
fn the_presets_own_ring_goes_round_the_row(base: &mut TestAppContext) {
    for preset in [Preset::Windows11, Preset::Adwaita] {
        let mut app = base.clone();
        let r = preset_resolved(preset, &ThemeContext::light());
        let ring = own_ring(&r.list.row(WidgetState::FOCUSED));
        let (cx, list) = list_window(&mut app, SelectionMode::Single, move |theme| *theme = r);
        click(cx, 0, Modifiers::none(), true);
        press(cx, "down");
        assert_eq!(rows_of(cx, &list).0, Some(1), "{preset:?}: precondition");
        // The ring's own transition over.
        for _ in 0..2 {
            fades::pass(cx, 300);
        }
        let high = bounds(cx, NAMES[1]).top() - bounds(cx, NAMES[0]).top();
        let (drawn, view) = (bounds(cx, FOCUS_RING_SELECTOR), bounds(cx, VIEW));
        let text = bounds(cx, NAMES[1]);
        assert!(
            drawn.contains(&centre(text)),
            "{preset:?}: {drawn:?} round {text:?}"
        );
        let [out, _] = reach(&ring);
        let want = f32::from(high) + 2.0 * out;
        assert!(
            (f32::from(drawn.size.height) - want).abs() < 0.6,
            "{preset:?}: {drawn:?}, {want} high"
        );
        assert!(
            drawn.left() >= view.left() && drawn.right() <= view.right(),
            "{preset:?}: {drawn:?} in {view:?}"
        );
    }
}

/// A press on the ringed row itself takes its ring, of the left button and
/// of the right one, which under GNOME's rules does nothing else; the row
/// stays current. With the answer kept until the row is current no more the
/// ring would stay.
#[gpui::test]
fn a_press_on_the_ringed_row_takes_its_ring(base: &mut TestAppContext) {
    for toolkit in [WINUI, GTK] {
        let mut app = base.clone();
        let (cx, list) = list_window(&mut app, SelectionMode::Single, ringed(-3.0, toolkit));
        click(cx, 1, Modifiers::none(), true);
        for (button, row) in [(MouseButton::Left, 2), (MouseButton::Right, 3)] {
            press(cx, "down");
            assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key");
            let at = centre(bounds(cx, NAMES[row]));
            cx.simulate_mouse_down(at, button, Modifiers::none());
            cx.simulate_mouse_up(at, button, Modifiers::none());
            cx.run_until_parked();
            redraw(cx);
            assert_eq!(rings(cx).len(), 0, "{toolkit:?}, {button:?}");
            assert_eq!(rows_of(cx, &list).0, Some(row), "{toolkit:?}, {button:?}");
        }
    }
}

/// The ring is the view's: its row scrolled out by the wheel, the pointer
/// moved meanwhile, and back in has it again, and the window left and made
/// active again shows none until a key. With the answer kept with the row
/// the first would find none and the second one.
#[gpui::test]
fn a_rows_ring_is_kept_with_its_list(base: &mut TestAppContext) {
    for toolkit in [WINUI, GTK] {
        let mut app = base.clone();
        let (cx, _) = list_window(&mut app, SelectionMode::Single, ringed(-3.0, toolkit));
        click(cx, 0, Modifiers::none(), true);
        press(cx, "down");
        let drawn = rings(cx);
        assert_eq!(drawn.len(), 1, "{toolkit:?}: after a key");
        let at = centre(bounds(cx, VIEW));
        wheel(cx, at, 400.0);
        assert!(
            cx.debug_bounds(NAMES[1]).is_none(),
            "{toolkit:?}: precondition"
        );
        wheel(cx, at, -400.0);
        assert_eq!(rings(cx), drawn, "{toolkit:?}: scrolled back");
        switch_window(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: the window again");
        press(cx, "down");
        assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key again");
    }
}

/// A row an application draws itself, telling it current and its view's
/// focus alone, loses its ring at a press on it and with the window too.
/// Kept until the row is current no more, the ring would stay after both.
#[gpui::test]
fn a_row_of_its_own_loses_its_ring_too(base: &mut TestAppContext) {
    let held: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_resolved(
        base,
        Preset::KdeBreeze,
        ThemeContext::light(),
        ringed(-3.0, WINUI),
        Box::new(move |window, cx| {
            let focus = window
                .use_keyed_state("own-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            *kept.borrow_mut() = Some(focus.clone());
            let focused = focus.is_focused(window) && window.is_window_active();
            div()
                .track_focus(&focus)
                .debug_selector(|| "own-row".into())
                .child(
                    ListRow::new("own")
                        .current(true)
                        .view_focused(focused)
                        .child("Own"),
                )
                .into_any_element()
        }),
    );
    let focus = held.borrow().clone().expect("the row was drawn");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    for what in ["a press", "the window"] {
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        a_key_that_moves_no_focus(cx);
        cx.update(|window, cx| focus.focus(window, cx));
        redraw(cx);
        assert_eq!(rings(cx).len(), 1, "before {what}");
        if what == "a press" {
            let at = centre(bounds(cx, "own-row"));
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            cx.run_until_parked();
            redraw(cx);
        } else {
            switch_window(cx);
        }
        assert!(cx.update(|window, _| focus.is_focused(window)), "{what}");
        assert_eq!(rings(cx).len(), 0, "after {what}");
    }
}

/// A theme that says nothing of `list.row`'s focus, as kde-breeze, has none
/// round it, its own ring neither, which a row reading the theme's ring for
/// its own would draw.
#[gpui::test]
fn a_row_without_a_ring_of_its_own_draws_none(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(WINUI);
        with_global_ring(r);
    });
    click(cx, 2, Modifiers::none(), true);
    press(cx, "down");
    assert_eq!(rows_of(cx, &list).0, Some(3), "precondition");
    assert_eq!(rings(cx).len(), 0);
}

/// A tree's current row has the same ring, round the row its text lies in;
/// without it, as in the list, none.
#[gpui::test]
fn a_trees_current_row_has_its_ring(base: &mut TestAppContext) {
    let (cx, _) = outline_window_with(base, ringed(-3.0, WINUI));
    press(cx, "down");
    let drawn = rings(cx);
    assert_eq!(drawn.len(), 1, "{drawn:?}");
    let text = bounds(cx, "outline-row-1");
    assert!(drawn[0].contains(&centre(text)), "{drawn:?} round {text:?}");
    assert!(!is_round(drawn[0], text, [0.0; 2]), "the row, not its text");
}

/// A tree's ring goes at a press on its row and with the window, and comes
/// at the next key. With the answer kept with the row it would stay after
/// both.
#[gpui::test]
fn a_trees_ring_goes_as_a_lists(base: &mut TestAppContext) {
    for toolkit in [WINUI, GTK] {
        let mut app = base.clone();
        let (cx, _) = outline_window_with(&mut app, ringed(-3.0, toolkit));
        press(cx, "down");
        assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key");
        let at = centre(bounds(cx, "outline-row-1"));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        redraw(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: after a press on it");
        press(cx, "up");
        assert_eq!(rings(cx).len(), 1, "{toolkit:?}: after a key again");
        switch_window(cx);
        assert_eq!(rings(cx).len(), 0, "{toolkit:?}: the window again");
    }
}
