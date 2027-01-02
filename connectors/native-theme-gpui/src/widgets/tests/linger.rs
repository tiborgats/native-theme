//! A menu and a drop-down's list that still stand after a click on one of
//! their rows (`timings.menu_linger_ms`), on the test clock moved by hand.

use std::cell::Cell;
use std::rc::Rc;

use gpui_component::IndexPath;
use gpui_component::searchable_list::SearchableVec;
use native_theme::{ResolvedTheme, Timing, Transition};

use super::overlay::{fill_on, later, shown};
use super::*;

/// kde-breeze light whose closed menus and lists stand 118 ms and then go
/// over 100.
fn theme() -> ResolvedTheme {
    let goes = Some(Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.timings.menu_linger_ms = Some(118);
    r.menu.exit_transition = goes;
    r.combo_box.list_exit_transition = goes;
    r
}

/// The opacity of the fill painted on `panel`.
fn opacity(cx: &mut VisualTestContext, panel: Bounds<Pixels>) -> Option<f32> {
    fill_on(cx, panel).map(|fill| fill.a)
}

/// MAC-60.32: a click runs the item at once, the menu is whole at 117 ms and
/// goes from 118 on; a second click in the wait runs nothing, and a key's
/// choice waits for nothing. Without the wait the menu is half gone at 50 ms.
#[gpui::test]
fn a_clicked_menu_stands_a_while(cx: &mut TestAppContext) {
    let r = theme();
    let ran = Rc::new(Cell::new(0));
    let count = ran.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let count = count.clone();
            Button::new("b")
                .label("B")
                .menu(move |rows| {
                    let count = count.clone();
                    let one = MenuItem::new("One").on_click(move |_, _| count.set(count.get() + 1));
                    rows.item(one).item(MenuItem::new("Two"))
                })
                .into_any_element()
        }),
    );
    focus_next(cx);
    let opened = |cx: &mut VisualTestContext| {
        activate_key(cx, "space");
        redraw(cx);
        later(cx, 1000);
        later(cx, 1);
        bounds(cx, "native-menu-panel-0")
    };
    let panel = opened(cx);
    let one = centre(bounds(cx, "native-menu-row-0-0"));
    cx.simulate_click(one, Modifiers::default());
    redraw(cx);
    assert_eq!(ran.get(), 1, "the item runs at the release");
    assert!(!shown(cx, "native-menu-panel-0"), "it is closed");
    later(cx, 117);
    assert_eq!(opacity(cx, panel), Some(1.0), "whole at 117 ms");
    cx.simulate_click(one, Modifiers::default());
    assert_eq!(ran.get(), 1, "a second click ran the item");
    later(cx, 2);
    later(cx, 50);
    let half = opacity(cx, panel);
    assert!(
        half.is_some_and(|a| a > 0.4 && a < 0.6),
        "half way out: {half:?}"
    );
    later(cx, 50);
    later(cx, 1);
    assert_eq!(opacity(cx, panel), None, "gone");

    let panel = opened(cx);
    activate_key(cx, "down");
    activate_key(cx, "enter");
    redraw(cx);
    later(cx, 50);
    let half = opacity(cx, panel);
    assert!(
        half.is_some_and(|a| a > 0.4 && a < 0.6),
        "a key's choice: {half:?}"
    );
}

/// A drop-down's list stands as long after a click on a row, its choice made
/// at once. Without the wait it is half gone at 50 ms.
#[gpui::test]
fn a_clicked_list_stands_a_while(cx: &mut TestAppContext) {
    let r = theme();
    let held = Rc::new(std::cell::RefCell::new(None));
    let keep = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                let rows = SearchableVec::new(vec!["One", "Two", "Three"]);
                DropDownState::new(rows, vec![IndexPath::default()], window, cx)
            });
            *keep.borrow_mut() = Some(state.clone());
            DropDown::new(&state).into_any_element()
        }),
    );
    focus_next(cx);
    activate_key(cx, "f4");
    redraw(cx);
    later(cx, 1000);
    later(cx, 1);
    let panel = bounds(cx, "native-drop-down-panel");
    let second = centre(bounds(cx, "native-drop-row-0-1"));
    cx.simulate_click(second, Modifiers::default());
    redraw(cx);
    let chosen = cx.update(|_, cx| {
        let state = held.borrow();
        state.as_ref().map(|state| state.read(cx).selected_values())
    });
    assert_eq!(chosen, Some(vec!["Two"]), "the choice is made at once");
    later(cx, 117);
    assert_eq!(opacity(cx, panel), Some(1.0), "whole at 117 ms");
    later(cx, 2);
    later(cx, 50);
    let half = opacity(cx, panel);
    assert!(
        half.is_some_and(|a| a > 0.4 && a < 0.6),
        "half way out: {half:?}"
    );
    later(cx, 50);
    later(cx, 1);
    assert!(!shown(cx, "native-drop-down-vanishing"), "gone");
}
