//! The Control keys of a tab bar and of its page under `tab.interaction`
//! `QTabBar` (kde-breeze; kde-more.md K936).

use std::cell::Cell;
use std::rc::Rc;

use super::*;

const NAMES: [&str; 3] = ["one", "two", "three"];

/// What [`keys_window`]'s application keeps: the selected tab, whether it
/// makes the tab asked for current, and a place for the focus in each page,
/// none in a page of `None`.
#[derive(Clone)]
struct Pages {
    selected: Rc<Cell<usize>>,
    follows: bool,
    stops: [Option<gpui::FocusHandle>; 3],
}

impl Pages {
    fn new(cx: &mut TestAppContext, selected: usize) -> Self {
        let stops = cx.update(|cx| [(); 3].map(|()| Some(cx.focus_handle().tab_stop(true))));
        Self {
            selected: Rc::new(Cell::new(selected)),
            follows: true,
            stops,
        }
    }

    /// Whether the page `ix`'s own place has the focus.
    fn focused(&self, ix: usize, cx: &mut VisualTestContext) -> bool {
        let stop = self.stops[ix].clone().expect("a page with a place");
        cx.update(|window, _| stop.is_focused(window))
    }
}

/// A window drawing a kde-breeze bar of [`NAMES`], over its page where
/// `over`, the page's place for the focus in a tab group of its own, as a
/// form in it would be.
fn keys_window<'a>(
    cx: &'a mut TestAppContext,
    pages: &Pages,
    over: bool,
) -> &'a mut VisualTestContext {
    let pages = pages.clone();
    window_with_next(
        cx,
        Preset::KdeBreeze,
        &ThemeContext::light(),
        Box::new(move |_, _| {
            let app = pages.clone();
            let selected = pages.selected.get();
            let bar = TabBar::new("t")
                .children(NAMES.map(Tab::new))
                .selected_index(selected)
                .on_click(move |ix, _, _| {
                    if app.follows {
                        app.selected.set(*ix);
                    }
                });
            let bar = if over {
                bar.over_pages(TabPages::Framed)
            } else {
                bar
            };
            let page = TabPage::of("page", &bar).child(
                div().id("form").tab_group().children(
                    pages.stops[selected]
                        .as_ref()
                        .map(|stop| div().size(px(10.0)).track_focus(stop)),
                ),
            );
            div().child(bar).child(page).into_any_element()
        }),
    )
}

/// `keys` pressed and the window drawn.
fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    repaint(cx);
}

/// K936: on the focused bar Left and Right with Control step as without it,
/// stopping at the ends, and the focus goes with them: the next plain arrow
/// steps from there. Ctrl+Tab and Ctrl+Shift+Tab step round the ends and keep
/// the focus on the bar. Without the rule gpui-base's `Tabs` takes no
/// Control key and nothing changes.
#[gpui::test]
fn control_steps_the_focused_bar(cx: &mut TestAppContext) {
    let pages = Pages::new(cx, 0);
    let cx = keys_window(cx, &pages, true);
    focus_next(cx);
    repaint(cx);
    for (keys, tab) in [
        ("ctrl-left", 0),
        ("ctrl-right", 1),
        ("right", 2),
        ("ctrl-right", 2),
        ("ctrl-left", 1),
        ("left", 0),
        ("ctrl-shift-tab", 2),
        ("right", 2),
        ("ctrl-tab", 0),
        ("ctrl-tab", 1),
        ("left", 0),
    ] {
        press(cx, keys);
        assert_eq!(pages.selected.get(), tab, "after {keys}");
    }
}

/// A bar alone, as a `QTabBar`, leaves Ctrl+Tab to what lies round it: K936
/// measured a `QTabWidget`.
#[gpui::test]
fn a_bar_alone_takes_no_control_tab(cx: &mut TestAppContext) {
    let pages = Pages::new(cx, 1);
    let cx = keys_window(cx, &pages, false);
    focus_next(cx);
    repaint(cx);
    press(cx, "ctrl-tab");
    assert_eq!(pages.selected.get(), 1);
}

/// K936: from the page Ctrl+Tab and Ctrl+Shift+Tab step round the ends and
/// the focus moves into the new page. Without the page's rule the key does
/// nothing; without the second half the focus would go with the old page.
#[gpui::test]
fn control_tab_in_the_page_goes_into_the_next_page(cx: &mut TestAppContext) {
    let pages = Pages::new(cx, 2);
    let cx = keys_window(cx, &pages, true);
    let stop = pages.stops[2].clone().expect("a page with a place");
    cx.update(|window, cx| window.focus(&stop, cx));
    repaint(cx);
    for (keys, tab) in [
        ("ctrl-tab", 0),
        ("ctrl-tab", 1),
        ("ctrl-shift-tab", 0),
        ("ctrl-shift-tab", 2),
    ] {
        press(cx, keys);
        assert_eq!(pages.selected.get(), tab, "after {keys}");
        assert!(pages.focused(tab, cx), "the focus in page {tab}");
    }
}

/// A page with no place for the focus holds it itself, so that the next
/// Ctrl+Tab still goes on.
#[gpui::test]
fn control_tab_goes_on_through_an_empty_page(cx: &mut TestAppContext) {
    let mut pages = Pages::new(cx, 0);
    pages.stops[1] = None;
    let cx = keys_window(cx, &pages, true);
    let stop = pages.stops[0].clone().expect("a page with a place");
    cx.update(|window, cx| window.focus(&stop, cx));
    repaint(cx);
    press(cx, "ctrl-tab");
    assert_eq!(pages.selected.get(), 1);
    press(cx, "ctrl-tab");
    assert_eq!(pages.selected.get(), 2);
    assert!(pages.focused(2, cx));
}

/// An application that keeps its tab keeps the focus where it was.
#[gpui::test]
fn a_tab_not_changed_keeps_the_focus(cx: &mut TestAppContext) {
    let mut pages = Pages::new(cx, 0);
    pages.follows = false;
    let cx = keys_window(cx, &pages, true);
    let stop = pages.stops[0].clone().expect("a page with a place");
    cx.update(|window, cx| window.focus(&stop, cx));
    repaint(cx);
    press(cx, "ctrl-tab");
    assert_eq!(pages.selected.get(), 0);
    assert!(pages.focused(0, cx));
}
