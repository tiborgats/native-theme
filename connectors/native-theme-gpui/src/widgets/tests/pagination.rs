//! The page buttons (0.8.3 spec, the gpui part, G12, 2990): the theme's flat
//! buttons, what each asks for, and the menu of a gap.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use native_theme::{ButtonQuery, ButtonVariant};

use super::overlay::{fill_on, press, settle, shown};
use super::*;
use crate::widgets::Pagination;

/// The pages asked for.
type Asked = Rc<RefCell<Vec<usize>>>;

/// A window with page 5 of 20.
fn window(
    cx: &mut TestAppContext,
    theme: Option<(Preset, ThemeContext)>,
) -> (&mut VisualTestContext, Asked) {
    let asked = Asked::default();
    let seen = asked.clone();
    let cx = window_with(
        cx,
        theme,
        Box::new(move |_, _| {
            let seen = seen.clone();
            div()
                .w(px(700.))
                .child(
                    Pagination::new("pages")
                        .current_page(5)
                        .total_pages(20)
                        .visible_pages(7)
                        .on_change(move |page, _, _| seen.borrow_mut().push(page)),
                )
                .into_any_element()
        }),
    );
    (cx, asked)
}

fn fill_of(part: &native_theme::PartStyle) -> Option<gpui::Hsla> {
    crate::fill_color(part).filter(|c| c.a > 0.0)
}

/// The visible fill painted over the frame of the kde-breeze page whose box
/// is `b`, inside the flat button's margin.
fn seen_on(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<gpui::Hsla> {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let flat = r.button.body(ButtonQuery::from(ButtonVariant::Flat));
    fill_on(cx, super::button::inside_margin(b, &flat)).filter(|c| c.a > 0.0)
}

/// A page is a flat button: filled as one under the pointer, the current
/// one as a checked one, and no larger for it.
#[gpui::test]
fn each_page_answers_the_pointer_as_a_flat_button_and_keeps_its_size(cx: &mut TestAppContext) {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let body = |s: WidgetState| {
            r.button
                .body(ButtonQuery::from(ButtonVariant::Flat).state(s))
        };
        let (cx, _) = window(cx, Some((Preset::KdeBreeze, ctx)));
        let rest = bounds(cx, "pages-4");
        assert_eq!(seen_on(cx, rest), fill_of(&body(WidgetState::NONE)));
        let current = bounds(cx, "pages-5");
        let checked = fill_of(&body(WidgetState::CHECKED));
        assert!(checked.is_some(), "kde-breeze fills a checked flat button");
        assert_eq!(seen_on(cx, current), checked, "the current page is checked");

        cx.simulate_mouse_move(rest.center(), None, Modifiers::default());
        settle(cx);
        assert_eq!(bounds(cx, "pages-4"), rest, "hovered it is as large");
        assert_eq!(bounds(cx, "pages-5"), current);
        assert_eq!(seen_on(cx, rest), fill_of(&body(WidgetState::HOVER)));
    }
}

/// A page, the previous and the next page are asked for; the current one
/// never is.
#[gpui::test]
fn a_press_asks_for_the_page(cx: &mut TestAppContext) {
    let (cx, asked) = window(cx, Some((Preset::KdeBreeze, ThemeContext::light())));
    for name in ["pages-4", "pages-5", "pages-previous", "pages-next"] {
        let at = bounds(cx, name).center();
        cx.simulate_click(at, Modifiers::default());
    }
    assert_eq!(*asked.borrow(), [4, 4, 6]);
}

/// Without a theme the buttons are gpui-component's, named alike.
#[gpui::test]
fn without_a_theme_the_buttons_keep_their_names(cx: &mut TestAppContext) {
    let (cx, _) = window(cx, None);
    let tree = a11y_tree(cx);
    let named = |name: &str| {
        tree.iter()
            .any(|aria| aria.get("label").and_then(|l| l.as_str()) == Some(name))
    };
    for name in ["Pagination", "Previous", "Next", "More pages", "4"] {
        assert!(named(name), "{name}: {tree:?}");
    }
}

/// The next page's icon stands after its label with a theme and without one.
#[gpui::test]
fn the_next_pages_icon_stands_last(cx: &mut TestAppContext) {
    for theme in [None, Some((Preset::KdeBreeze, ThemeContext::light()))] {
        let (cx, _) = window(cx, theme);
        let button = bounds(cx, "pages-next");
        let icon = bounds(cx, "pages-next-icon");
        assert!(button.contains(&icon.center()));
        assert!(
            button.right() - icon.right() < icon.left() - button.left(),
            "{icon:?} in {button:?}"
        );
    }
}

/// The keyboard reaches the buttons in order, and Enter presses the one
/// that has the focus.
#[gpui::test]
fn tab_goes_through_the_buttons_in_order(cx: &mut TestAppContext) {
    let (cx, asked) = window(cx, Some((Preset::KdeBreeze, ThemeContext::light())));
    focus_next(cx);
    press(cx, "enter");
    focus_next(cx);
    press(cx, "enter");
    assert_eq!(*asked.borrow(), [4, 1], "the previous page, then page 1");
}

/// The menu of a gap lists the pages in it, and a choice asks for one;
/// Escape asks for none.
#[gpui::test]
fn a_gap_lists_its_pages(cx: &mut TestAppContext) {
    let (cx, asked) = window(cx, Some((Preset::KdeBreeze, ThemeContext::light())));
    let more = bounds(cx, "pages-after").center();
    assert!(!shown(cx, "native-menu-panel-0"));
    cx.simulate_click(more, Modifiers::default());
    settle(cx);
    assert!(shown(cx, "native-menu-panel-0"), "the menu opens");
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert!(!shown(cx, "native-menu-panel-0"), "a choice closes it");
    // Page 5 of 20 with seven buttons shows 3 to 7; 8 is the first hidden
    // after it.
    assert_eq!(*asked.borrow(), [9]);

    cx.simulate_click(more, Modifiers::default());
    settle(cx);
    press(cx, "escape");
    assert!(!shown(cx, "native-menu-panel-0"));
    assert_eq!(asked.borrow().len(), 1);
}

/// The menu of a gap of more pages than it has room for is 240 high, as
/// gpui-component's, inside its frame, and scrolls to the row a key reaches.
#[gpui::test]
fn a_gap_of_many_pages_scrolls(cx: &mut TestAppContext) {
    let (cx, _, asked) = changing(cx, (1, 90));
    let more = bounds(cx, "pages-after").center();
    cx.simulate_click(more, Modifiers::default());
    settle(cx);
    let menu = bounds(cx, "native-menu-panel-0");
    let height = f32::from(menu.size.height);
    assert!((240.0..260.0).contains(&height), "{menu:?}");
    press(cx, "end");
    press(cx, "enter");
    assert_eq!(*asked.borrow(), [89], "the last one hidden");
}

/// A second press on a gap's button closes its menu, a third opens it
/// again.
#[gpui::test]
fn a_second_press_on_a_gap_closes_its_menu(cx: &mut TestAppContext) {
    let (cx, asked) = window(cx, Some((Preset::KdeBreeze, ThemeContext::light())));
    let more = bounds(cx, "pages-after").center();
    for open in [true, false, true, false] {
        cx.simulate_click(more, Modifiers::default());
        settle(cx);
        assert_eq!(shown(cx, "native-menu-panel-0"), open);
    }
    assert!(asked.borrow().is_empty());
}

/// A window with the page `page` holds, of as many as `total` holds.
fn changing(
    cx: &mut TestAppContext,
    (page, total): (usize, usize),
) -> (&mut VisualTestContext, Rc<Cell<(usize, usize)>>, Asked) {
    let (at, asked) = (Rc::new(Cell::new((page, total))), Asked::default());
    let (now, seen) = (at.clone(), asked.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let (seen, (page, total)) = (seen.clone(), now.get());
            Pagination::new("pages")
                .current_page(page)
                .total_pages(total)
                .visible_pages(7)
                .on_change(move |page, _, _| seen.borrow_mut().push(page))
                .into_any_element()
        }),
    );
    (cx, at, asked)
}

/// Draws the window of [`changing`] anew at `state`, its fades ended.
fn turn_to(cx: &mut VisualTestContext, at: &Cell<(usize, usize)>, state: (usize, usize)) {
    at.set(state);
    cx.update(|window, _| window.refresh());
    settle(cx);
}

/// An open gap's rows ask for the pages they name, though the current page
/// changed under the menu.
#[gpui::test]
fn an_open_gaps_rows_ask_for_the_pages_they_name(cx: &mut TestAppContext) {
    let (cx, at, asked) = changing(cx, (5, 20));
    let more = bounds(cx, "pages-after").center();
    cx.simulate_click(more, Modifiers::default());
    settle(cx);
    turn_to(cx, &at, (9, 20));
    assert!(shown(cx, "pages-9"), "the pages are drawn anew");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*asked.borrow(), [8], "the first row reads 8");
}

/// Disabled while the menu of a gap is open, the pagination closes it, and
/// enabled again it does not open it.
#[gpui::test]
fn disabled_it_closes_an_open_gaps_menu(cx: &mut TestAppContext) {
    let (off, asked) = (Rc::new(Cell::new(false)), Asked::default());
    let (now, seen) = (off.clone(), asked.clone());
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let seen = seen.clone();
            Pagination::new("pages")
                .current_page(5)
                .total_pages(20)
                .visible_pages(7)
                .disabled(now.get())
                .on_change(move |page, _, _| seen.borrow_mut().push(page))
                .into_any_element()
        }),
    );
    let more = bounds(cx, "pages-after").center();
    cx.simulate_click(more, Modifiers::default());
    settle(cx);
    assert!(
        shown(cx, "native-menu-panel-0"),
        "precondition: the menu opens"
    );
    for disabled in [true, false] {
        off.set(disabled);
        cx.update(|window, _| window.refresh());
        settle(cx);
        assert!(
            !shown(cx, "native-menu-panel-0"),
            "disabled {disabled}: the menu is open"
        );
    }
    press(cx, "enter");
    assert!(asked.borrow().is_empty(), "no page is asked for");
}

/// No pages are one page, and a page past either end is the one at that
/// end.
#[gpui::test]
fn the_current_page_is_held_within_the_pages(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let checked = fill_of(
        &r.button
            .body(ButtonQuery::from(ButtonVariant::Flat).state(WidgetState::CHECKED)),
    );
    let (cx, at, asked) = changing(cx, (0, 0));
    for (state, current, none) in [
        ((0, 0), None, "pages-next"),
        ((7, 0), None, "pages-previous"),
        ((0, 3), Some("pages-1"), "pages-previous"),
        ((9, 3), Some("pages-3"), "pages-next"),
    ] {
        turn_to(cx, &at, state);
        if let Some(current) = current {
            let one = bounds(cx, current);
            assert_eq!(seen_on(cx, one), checked, "{state:?}: {current}");
        } else {
            assert!(!shown(cx, "pages-1"), "one page has no button of its own");
        }
        let turn = bounds(cx, none).center();
        cx.simulate_click(turn, Modifiers::default());
        assert!(asked.borrow().is_empty(), "{state:?}: {none} goes nowhere");
    }
    assert!(shown(cx, "pages-2"));
}

/// At the first page there is no page before it.
#[gpui::test]
fn the_button_to_no_page_is_disabled(cx: &mut TestAppContext) {
    let asked = Asked::default();
    let seen = asked.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            let seen = seen.clone();
            Pagination::new("pages")
                .compact()
                .total_pages(3)
                .on_change(move |page, _, _| seen.borrow_mut().push(page))
                .into_any_element()
        }),
    );
    for name in ["pages-previous", "pages-next"] {
        let at = bounds(cx, name).center();
        cx.simulate_click(at, Modifiers::default());
    }
    assert_eq!(*asked.borrow(), [2]);
    assert!(!shown(cx, "pages-1"), "compact, it shows no page");
}
