//! The keys and presses of a `Sidebar` under GNOME's, macOS's and Windows'
//! `sidebar.interaction`, from gnome-rows.md, macos-rows.md and windows.md
//! (its rows E). KDE's and a silent theme's are in `status`.

use gpui::{Modifiers, MouseButton};
use native_theme::{ResolvedTheme, SidebarInteraction};

use super::*;

mod at_press;
mod gtk;
mod item_ring;

gpui::actions!(native_sidebar_keys_test, [Bound]);

/// The items' labels, by which letters choose them.
const LABELS: [&str; 12] = [
    "alpha", "bravo", "beta", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
    "juliet", "kilo",
];

const ITEMS: [&str; 12] = [
    "native-sidebar-item-0",
    "native-sidebar-item-1",
    "native-sidebar-item-2",
    "native-sidebar-item-3",
    "native-sidebar-item-4",
    "native-sidebar-item-5",
    "native-sidebar-item-6",
    "native-sidebar-item-7",
    "native-sidebar-item-8",
    "native-sidebar-item-9",
    "native-sidebar-item-10",
    "native-sidebar-item-11",
];

/// The item chosen, and how often a handler was told.
#[derive(Clone)]
struct Choice {
    at: Rc<Cell<Option<usize>>>,
    told: Rc<Cell<usize>>,
}

/// A side bar of [`LABELS`], `first` chosen, 200 high, under kde-breeze
/// light with `edit` made to it, active and focused.
fn side_window(
    cx: &mut TestAppContext,
    first: usize,
    edit: impl FnOnce(&mut ResolvedTheme),
) -> (&mut VisualTestContext, Choice) {
    let choice = Choice {
        at: Rc::new(Cell::new(Some(first))),
        told: Rc::default(),
    };
    let held = choice.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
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
                    side.item(item)
                });
            div()
                .w(px(300.))
                .h(px(200.))
                .flex()
                .child(side)
                .into_any_element()
        }),
    );
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    focus_next(cx);
    redraw(cx);
    (cx, choice)
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
    redraw(cx);
}

const GTK: SidebarInteraction = SidebarInteraction::GtkListBox;
const APPKIT: SidebarInteraction = SidebarInteraction::NsOutlineView;
const WINUI: SidebarInteraction = SidebarInteraction::WinUiNavigationView;

/// A key's case: whose side bar, the item chosen first, the keys, the item
/// chosen after them, how often a handler was told, and the fact row.
type Case = (
    SidebarInteraction,
    usize,
    &'static str,
    usize,
    usize,
    &'static str,
);

/// Every key a row measured. Under the silent theme's keys no moving key
/// tells a handler, so each case of GNOME's or macOS's move would tell none;
/// under either of theirs Windows' would tell one.
const KEYS: &[Case] = &[
    (GTK, 2, "down", 3, 1, "GN-83.19"),
    (GTK, 2, "up", 1, 1, "GN-83.19"),
    (GTK, 2, "shift-down", 3, 1, "GN-83.19"),
    (GTK, 2, "end", 11, 1, "GN-83.19"),
    (GTK, 2, "home", 0, 1, "GN-83.19"),
    (GTK, 2, "secondary-down", 2, 0, "GN-83.19: the focus alone"),
    (GTK, 2, "secondary-end", 2, 0, "GN-89.13: the focus alone"),
    (GTK, 2, "secondary-end space", 11, 1, "GN-89.13"),
    (GTK, 2, "secondary-home enter", 0, 1, "GN-89.13"),
    (GTK, 2, "secondary-down secondary-space", 3, 1, "GN-89.13"),
    (GTK, 2, "secondary-up enter", 1, 1, "GN-89.13"),
    (GTK, 2, "space", 2, 0, "GN-83.19: nothing more"),
    (GTK, 2, "secondary-down shift-space", 2, 0, "GN-89.13"),
    (GTK, 2, "left", 2, 0, "GN-89.13"),
    (GTK, 2, "secondary-a", 2, 0, "GN-89.13"),
    (GTK, 2, "b", 2, 0, "GN-89.13"),
    (GTK, 11, "down", 11, 0, "GN-89.13: the choice stays"),
    (GTK, 0, "pageup", 0, 0, "GN-89.13: the choice stays"),
    (APPKIT, 2, "down", 3, 1, "F2I-3.1"),
    (APPKIT, 2, "up", 1, 1, "F2I-3.1"),
    (APPKIT, 2, "end", 2, 0, "F2I-3.2"),
    (APPKIT, 2, "b", 1, 1, "F2I-3.3"),
    (APPKIT, 0, "b e", 2, 2, "F2I-3.3"),
    (APPKIT, 0, "z", 0, 0, "no item begins with it"),
    (APPKIT, 2, "pagedown", 2, 0, "not measured"),
    (WINUI, 2, "down", 2, 0, "E45: the focus alone"),
    (WINUI, 2, "down enter", 3, 1, "E45, E46"),
    (WINUI, 2, "up space", 1, 1, "E45, E46"),
    (WINUI, 2, "home enter", 0, 1, "E45"),
    (WINUI, 2, "end enter", 11, 1, "E45"),
    (WINUI, 11, "down enter", 11, 1, "E45: no wrap"),
    (WINUI, 2, "pagedown enter", 2, 1, "E47"),
    (WINUI, 2, "b enter", 2, 1, "E47"),
    (
        WINUI,
        2,
        "down secondary-space",
        2,
        0,
        "not GNOME's Ctrl+Space",
    ),
    (APPKIT, 2, "secondary-space", 2, 0, "not GNOME's Ctrl+Space"),
];

#[gpui::test]
fn a_sidebars_keys_are_its_toolkits(base: &mut TestAppContext) {
    for &(toolkit, from, keys, chosen, told, row) in KEYS {
        let mut base = base.clone();
        let (cx, choice) = side_window(&mut base, from, |r| {
            r.sidebar.interaction = Some(toolkit);
        });
        press(cx, keys);
        assert_eq!(
            (choice.at.get(), choice.told.get()),
            (Some(chosen), told),
            "{toolkit:?}: {keys} from item {from} ({row})"
        );
    }
}

/// GN-83.19: Page Down chooses a page further, the whole items in view less
/// one as a list's (GN-29), and Page Up back. Under a silent theme's keys
/// neither does anything.
#[gpui::test]
fn gnomes_page_keys_choose(base: &mut TestAppContext) {
    let (cx, choice) = side_window(base, 0, |r| r.sidebar.interaction = Some(GTK));
    press(cx, "pagedown");
    let page = choice.at.get().expect("an item is chosen");
    assert!((1..LABELS.len() - 1).contains(&page), "a page of {page}");
    press(cx, "pageup");
    assert_eq!(choice.at.get(), Some(0));
}

/// F2I-3.2: End scrolls macOS's side bar to its last item, chosen or not.
#[gpui::test]
fn macoss_end_scrolls_the_sidebar_alone(base: &mut TestAppContext) {
    let (cx, choice) = side_window(base, 1, |r| r.sidebar.interaction = Some(APPKIT));
    let side = bounds(cx, "side");
    assert!(
        bounds(cx, ITEMS[11]).bottom() > side.bottom(),
        "precondition"
    );
    press(cx, "end");
    assert!(bounds(cx, ITEMS[11]).bottom() <= side.bottom());
    assert_eq!((choice.at.get(), choice.told.get()), (Some(1), 0));
}

/// F2I-3.3: a key that types no letter ends the word in macOS's side bar, one
/// bound to the application's action, which the side bar's key listener never
/// hears, too: "e" is then "echo", not "beta".
#[gpui::test]
fn macoss_word_ends_at_a_bound_key(base: &mut TestAppContext) {
    for key in ["pagedown", "secondary-j"] {
        let mut base = base.clone();
        base.update(|cx| {
            let bound = Box::new(Bound);
            let binding = gpui::KeyBinding::load("secondary-j", bound, None, false, None, cx);
            cx.bind_keys([binding.unwrap()]);
            cx.on_action(|_: &Bound, _| {});
        });
        let (cx, choice) = side_window(&mut base, 0, |r| {
            r.sidebar.interaction = Some(APPKIT);
        });
        press(cx, "b");
        press(cx, key);
        press(cx, "e");
        assert_eq!(choice.at.get(), Some(5), "{key}: echo");
    }
}

/// The item the view's lower edge cuts.
fn cut_item(cx: &mut VisualTestContext) -> usize {
    let side = bounds(cx, "side");
    (0..ITEMS.len())
        .find(|ix| {
            let item = bounds(cx, ITEMS[*ix]);
            item.top() + px(4.) < side.bottom() && item.bottom() > side.bottom()
        })
        .expect("an item shown in part")
}

/// Whether the item `ix` is whole in view.
fn whole(cx: &mut VisualTestContext, ix: usize) -> bool {
    redraw(cx);
    bounds(cx, ITEMS[ix]).bottom() <= bounds(cx, "side").bottom()
}

/// E49: the focus coming back to Windows' side bar goes to the chosen item,
/// not to the one the keys left. E48: a click takes the focus at its
/// release, and a release off the item does nothing.
#[gpui::test]
fn windowss_focus_goes_to_the_chosen_item(base: &mut TestAppContext) {
    let (cx, choice) = side_window(base, 2, |r| r.sidebar.interaction = Some(WINUI));
    press(cx, "down down");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    redraw(cx);
    let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx).is_some());
    assert!(!focused(cx), "precondition");
    focus_next(cx);
    redraw(cx);
    press(cx, "down enter");
    assert_eq!(choice.at.get(), Some(3), "from the chosen item");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    let (first, other) = (centre(bounds(cx, ITEMS[0])), centre(bounds(cx, ITEMS[1])));
    cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
    assert!(!focused(cx), "held");
    cx.simulate_mouse_up(other, MouseButton::Left, Modifiers::none());
    assert_eq!(choice.at.get(), Some(3), "released off it");
    cx.simulate_click(first, Modifiers::none());
    assert!(focused(cx), "released on it");
    assert_eq!(choice.at.get(), Some(0));
}

/// windows.md E108: with no item chosen Tab goes to the first item, Shift+Tab
/// to the last, and the one that had the focus before is not remembered;
/// neither chooses.
#[gpui::test]
fn windowss_focus_with_nothing_chosen(base: &mut TestAppContext) {
    let (cx, choice) = side_window(base, 2, |r| r.sidebar.interaction = Some(WINUI));
    for (shift, chosen) in [(false, 0), (true, ITEMS.len() - 1)] {
        choice.at.set(None);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        press(cx, "down");
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        cx.simulate_modifiers_change(if shift {
            Modifiers::shift()
        } else {
            Modifiers::none()
        });
        focus_next(cx);
        redraw(cx);
        cx.simulate_modifiers_change(Modifiers::none());
        assert_eq!(choice.at.get(), None, "Shift {shift}: nothing chosen");
        press(cx, "enter");
        assert_eq!(choice.at.get(), Some(chosen), "Shift {shift}");
    }
}

/// An item shown in part and clicked is chosen at the release, in macOS's
/// side bar at the press (MAC-57.22), and scrolled whole at once in GNOME's
/// (GN-83.22), in macOS's after the theme's wait, counted from the press
/// (MAC-48.1); under a silent theme not at all.
#[gpui::test]
fn a_part_shown_item_is_shown_whole_when_its_toolkit_does(base: &mut TestAppContext) {
    for toolkit in [Some(GTK), Some(APPKIT), None] {
        let mut base = base.clone();
        let (cx, choice) = side_window(&mut base, 0, |r| {
            r.sidebar.interaction = toolkit;
            r.timings.double_click_ms = Some(400);
            r.timings.row_reveal_extra_ms = Some(100);
        });
        let pass = |cx: &mut VisualTestContext, ms: u64| {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(ms));
            cx.run_until_parked();
        };
        let ix = cut_item(cx);
        let item = bounds(cx, ITEMS[ix]);
        let at = point(item.center().x, item.top() + px(2.));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        redraw(cx);
        let told = usize::from(toolkit == Some(APPKIT));
        assert_eq!(choice.told.get(), told, "{toolkit:?}: pressed");
        pass(cx, 100);
        assert!(!whole(cx, ix), "{toolkit:?}: held");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(choice.at.get(), Some(ix), "{toolkit:?}: released");
        assert_eq!(choice.told.get(), 1, "{toolkit:?}: told once");
        assert_eq!(whole(cx, ix), toolkit == Some(GTK), "{toolkit:?}: at once");
        pass(cx, 399);
        assert_eq!(whole(cx, ix), toolkit == Some(GTK), "{toolkit:?}: 499 ms");
        pass(cx, 1);
        assert_eq!(whole(cx, ix), toolkit.is_some(), "{toolkit:?}: 500 ms");
    }
}
