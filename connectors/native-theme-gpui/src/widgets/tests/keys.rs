//! The keys of the closed and the open controls inside what binds them too:
//! a list's and a table's arrows, a dialog's Escape and Enter, `Root`'s Tab.
//! gpui runs a binding before any key listener, so each control claims its
//! keys in a context of its own (`widgets::keys`).

use std::cell::RefCell;

use gpui_base::actions::{
    Cancel, Confirm, SelectDown, SelectFirst, SelectLast, SelectNextColumn, SelectPageDown,
    SelectPageUp, SelectPrevColumn, SelectUp,
};
use gpui_component::IndexPath;
use gpui_component::WindowExt as _;
use gpui_component::searchable_list::SearchableVec;
use jiff::civil::{Date, date};
use native_theme::ResolvedTheme;

use super::overlay::{press, settle, shown};
use super::*;
use crate::widgets::{
    DateField, DateFieldState, DialogButton, DropDown, DropDownState, EditableDropDown, Pagination,
    Shown, open_dialog, open_sheet,
};

const CHOSEN: Date = date(2020, 12, 16);

type List = Entity<DropDownState<SearchableVec<&'static str>>>;

/// The controls under test and what else took a key.
#[derive(Clone)]
struct Controls {
    list: List,
    text: Entity<gpui_component::input::InputState>,
    date: Entity<DateFieldState>,
    page: Rc<Cell<usize>>,
    /// The outer actions that ran.
    outer: Rc<RefCell<Vec<&'static str>>>,
}

impl Controls {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let rows = SearchableVec::new(vec!["Adwaita", "Breeze", "Cinnamon", "Dracula"]);
        Self {
            list: cx.new(|cx| {
                let chosen = [IndexPath::default().row(1)].into_iter().collect();
                DropDownState::new(rows, chosen, window, cx)
            }),
            text: cx.new(|cx| gpui_component::input::InputState::new(window, cx)),
            date: cx.new(|cx| DateFieldState::new(window, cx).with_date(CHOSEN)),
            page: Rc::new(Cell::new(10)),
            outer: Rc::default(),
        }
    }

    fn drawn(&self, which: Which) -> AnyElement {
        let page = self.page.clone();
        match which {
            Which::List => DropDown::new(&self.list).id("dd").into_any_element(),
            Which::Multiple => DropDown::new(&self.list)
                .id("dd")
                .multiple(true)
                .into_any_element(),
            Which::Editable => EditableDropDown::new(&self.list, &self.text)
                .id("dd")
                .into_any_element(),
            Which::Date => DateField::new(&self.date).id("date").into_any_element(),
            Which::Pages => Pagination::new("pages")
                .current_page(self.page.get())
                .total_pages(20)
                .on_change(move |to, _, _| page.set(to))
                .into_any_element(),
        }
    }

    fn list_open(&self, cx: &mut VisualTestContext) -> bool {
        cx.update(|_, cx| self.list.read(cx).is_open())
    }

    fn value(&self, cx: &mut VisualTestContext) -> Option<&'static str> {
        cx.update(|_, cx| self.list.read(cx).selected_value().copied())
    }

    fn date(&self, cx: &mut VisualTestContext) -> Option<Date> {
        cx.update(|_, cx| self.date.read(cx).date())
    }

    /// The date the open calendar is at.
    fn at(&self, cx: &mut VisualTestContext) -> Option<Date> {
        cx.update(|_, cx| Some(self.date.read(cx).shown()))
    }

    /// No outer action has run since the last call.
    #[track_caller]
    fn kept(&self, key: &str) {
        let ran = std::mem::take(&mut *self.outer.borrow_mut());
        assert!(ran.is_empty(), "{key} ran {ran:?} outside");
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    List,
    Multiple,
    Editable,
    Date,
    Pages,
}

/// The control where gpui-component's `List` and `DataTable` bind their
/// keys, with a tab stop before and after it.
struct Page {
    controls: Controls,
    which: Option<Which>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        macro_rules! outer {
            ($el:expr, $($action:ident),*) => {{
                let el = $el;
                $(
                    let log = self.controls.outer.clone();
                    let el = el.on_action(move |_: &$action, _, _| {
                        log.borrow_mut().push(stringify!($action));
                    });
                )*
                el
            }};
        }
        outer!(
            div()
                .key_context("List DataTable")
                .size_full()
                .pt(px(330.))
                .child(gpui_base::Button::new("before").child("before"))
                .children(self.which.map(|which| self.controls.drawn(which)))
                .child(gpui_base::Button::new("after").child("after")),
            Cancel,
            Confirm,
            SelectUp,
            SelectDown,
            SelectFirst,
            SelectLast,
            SelectPrevColumn,
            SelectNextColumn,
            SelectPageUp,
            SelectPageDown
        )
    }
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

/// kde-breeze with Qt Widgets' dialog rules (`dialog.interaction`
/// `QDialog`, where Enter reaches the dialog's default button) and an
/// accepting button as that one, which no preset states since kde-breeze
/// states Kirigami's.
fn qt_dialog() -> ResolvedTheme {
    use native_theme::{DialogButtonRole, DialogDefaultButton};
    let mut r = kde();
    r.dialog.interaction = Some(native_theme::DialogInteraction::QDialog);
    r.dialog.default_button = Some(DialogDefaultButton::Role(DialogButtonRole::Accept));
    r
}

/// A 1000 by 800 window under a `Root`, `which` in its page, under
/// [`qt_dialog`].
fn rooted(cx: &mut TestAppContext, which: Option<Which>) -> (VisualTestContext, Controls) {
    rooted_under(cx, which, &qt_dialog())
}

/// [`rooted`] under `r`.
fn rooted_under(
    cx: &mut TestAppContext,
    which: Option<Which>,
    r: &ResolvedTheme,
) -> (VisualTestContext, Controls) {
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let kept: Rc<RefCell<Option<Controls>>> = Rc::default();
    let keep = kept.clone();
    let handle = cx.add_window(|window, cx| {
        let controls = Controls::new(window, cx);
        *keep.borrow_mut() = Some(controls.clone());
        let page = cx.new(|_| Page { controls, which });
        gpui_component::Root::new(page, window, cx)
    });
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    cx.simulate_resize(gpui::size(px(1000.), px(800.)));
    redraw(&mut cx);
    let controls = kept.borrow().clone().expect("the window was made");
    (cx, controls)
}

fn focus_list(cx: &mut VisualTestContext, controls: &Controls) {
    cx.update(|window, cx| {
        let focus = gpui::Focusable::focus_handle(controls.list.read(cx), cx);
        focus.focus(window, cx);
    });
    settle(cx);
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

/// The focused element, to be compared.
fn focused(cx: &mut VisualTestContext) -> Option<gpui::FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

#[gpui::test]
fn a_closed_drop_down_in_a_list_hears_its_keys(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::List));
    let cx = &mut cx;
    focus_list(cx, &controls);
    for (key, want) in [
        ("down", "Cinnamon"),
        ("up", "Breeze"),
        ("end", "Dracula"),
        ("home", "Adwaita"),
        ("pagedown", "Breeze"),
        ("pageup", "Adwaita"),
    ] {
        press(cx, key);
        controls.kept(key);
        assert_eq!(controls.value(cx), Some(want), "{key}");
    }
    for key in ["space", "alt-down", "f4"] {
        press(cx, key);
        assert!(controls.list_open(cx), "{key} opens");
        press(cx, "escape");
        controls.kept("escape");
        assert!(!controls.list_open(cx), "Escape closes");
    }
}

/// The keys that open GNOME's, macOS's and Windows' (gnome-rows.md GN-83.6,
/// macos-rows.md F2I-5.1, windows.md E56) do so inside a list too.
#[gpui::test]
fn a_closed_drop_down_in_a_list_opens_by_its_toolkits_keys(base: &mut TestAppContext) {
    use native_theme::ComboBoxInteraction::{GtkDropDown, NsPopUpButton, WinUiComboBox};
    for (toolkit, keys) in [
        (GtkDropDown, ["space", "enter"]),
        (NsPopUpButton, ["space", "down"]),
        (WinUiComboBox, ["space", "enter"]),
    ] {
        for key in keys {
            let mut base = base.clone();
            let mut r = kde();
            r.combo_box.interaction = Some(toolkit);
            let (mut cx, controls) = rooted_under(&mut base, Some(Which::List), &r);
            let cx = &mut cx;
            focus_list(cx, &controls);
            press(cx, key);
            controls.kept(key);
            assert!(controls.list_open(cx), "{toolkit:?}: {key}");
        }
    }
}

/// Windows': the Escape that closed the list, held on, goes no further until
/// its release, nor does that (windows.md E120), so that what the drop-down
/// stands in does not close too; the next Escape is the outside's.
#[gpui::test]
fn windowss_held_escape_closes_the_list_alone(base: &mut TestAppContext) {
    for which in [Which::List, Which::Editable] {
        let mut base = base.clone();
        let mut r = kde();
        r.combo_box.interaction = Some(native_theme::ComboBoxInteraction::WinUiComboBox);
        let (mut cx, controls) = rooted_under(&mut base, Some(which), &r);
        let cx = &mut cx;
        focus_list(cx, &controls);
        press(cx, "f4");
        assert!(controls.list_open(cx), "{which:?}");
        for at in ["pressed", "held", "held on"] {
            cx.simulate_keystrokes("escape");
            settle(cx);
            controls.kept(at);
            assert!(!controls.list_open(cx), "{which:?}: {at}");
        }
        let keystroke = gpui::Keystroke::parse("escape").expect("a key");
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        settle(cx);
        controls.kept("released");
        if which == Which::List {
            press(cx, "escape");
            assert_eq!(*controls.outer.borrow(), ["Cancel"], "the next one");
        }
    }
}

/// The Escape that closed Windows' list, whose release goes elsewhere since
/// the focus or the window left, holds the next one back no more
/// (windows.md E120).
#[gpui::test]
fn windowss_held_escape_ends_as_the_focus_leaves(base: &mut TestAppContext) {
    for leaves in ["the focus", "the window"] {
        let mut base = base.clone();
        let mut r = kde();
        r.combo_box.interaction = Some(native_theme::ComboBoxInteraction::WinUiComboBox);
        let (mut cx, controls) = rooted_under(&mut base, Some(Which::List), &r);
        let cx = &mut cx;
        activate(cx);
        focus_list(cx, &controls);
        press(cx, "f4");
        cx.simulate_keystrokes("escape");
        settle(cx);
        controls.kept("escape");
        assert!(!controls.list_open(cx), "{leaves}: closed");
        if leaves == "the window" {
            cx.deactivate_window();
            settle(cx);
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
        } else {
            cx.update(|window, cx| window.focus_next(cx));
            settle(cx);
        }
        focus_list(cx, &controls);
        press(cx, "escape");
        assert_eq!(*controls.outer.borrow(), ["Cancel"], "{leaves}");
    }
}

/// E104: Tab from Windows' open editable list closes it, takes the row moved
/// to, which the text stands for, and goes on.
#[gpui::test]
fn windowss_tab_takes_the_editable_lists_row(base: &mut TestAppContext) {
    let mut r = kde();
    r.combo_box.interaction = Some(native_theme::ComboBoxInteraction::WinUiComboBox);
    let (mut cx, controls) = rooted_under(base, Some(Which::Editable), &r);
    let cx = &mut cx;
    // An inactive window tells no focus that goes.
    activate(cx);
    focus_list(cx, &controls);
    let inside = focused(cx);
    for key in ["down", "down", "tab"] {
        press(cx, key);
    }
    assert!(!controls.list_open(cx), "closed");
    assert_eq!(controls.value(cx), Some("Cinnamon"), "the row moved to");
    assert!(focused(cx) != inside, "the focus went on");
}

/// The keys a closed multiple choice does nothing with stay the list's.
#[gpui::test]
fn a_closed_multiple_choice_leaves_the_arrows(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::Multiple));
    let cx = &mut cx;
    focus_list(cx, &controls);
    press(cx, "down");
    press(cx, "home");
    assert_eq!(*controls.outer.borrow(), ["SelectDown", "SelectFirst"]);
    press(cx, "space");
    assert!(controls.list_open(cx), "Space opens");
}

/// The open list in a list under `Root`: the arrows, Home and End move its
/// current row, the keys it has no use for go nowhere, Tab leaves the focus
/// in it.
#[gpui::test]
fn an_open_drop_down_keeps_every_key(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::List));
    let cx = &mut cx;
    focus_list(cx, &controls);
    press(cx, "space");
    let inside = focused(cx);
    for key in [
        "end",
        "up",
        "left",
        "right",
        "pageup",
        "pagedown",
        "tab",
        "shift-tab",
    ] {
        press(cx, key);
        controls.kept(key);
        assert!(controls.list_open(cx), "{key} leaves it open");
        assert!(focused(cx) == inside, "{key} leaves the focus in it");
    }
    press(cx, "enter");
    assert!(!controls.list_open(cx));
    assert_eq!(controls.value(cx), Some("Cinnamon"), "End, then Up");
    controls.outer.borrow_mut().clear();
    press(cx, "space");
    press(cx, "home");
    controls.kept("home");
    press(cx, "enter");
    assert_eq!(controls.value(cx), Some("Adwaita"));
}

#[gpui::test]
fn an_editable_drop_down_in_a_list_hears_its_keys(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::Editable));
    let cx = &mut cx;
    cx.update(|window, cx| {
        let focus = gpui::Focusable::focus_handle(controls.text.read(cx), cx);
        focus.focus(window, cx);
    });
    settle(cx);
    for (key, want) in [
        ("down", "Cinnamon"),
        ("up", "Breeze"),
        ("pagedown", "Cinnamon"),
        ("pageup", "Breeze"),
    ] {
        press(cx, key);
        controls.kept(key);
        assert_eq!(controls.value(cx), Some(want), "{key}");
    }
    for key in ["alt-down", "f4"] {
        press(cx, key);
        assert!(controls.list_open(cx), "{key} opens");
        press(cx, "escape");
        controls.kept("escape");
        assert!(!controls.list_open(cx), "Escape closes");
    }
}

#[gpui::test]
fn a_date_field_in_a_list_hears_its_keys(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::Date));
    let cx = &mut cx;
    click(cx, "date");
    press(cx, "escape");
    controls.kept("escape");
    for (key, want) in [
        ("up", date(2020, 12, 17)),
        ("down", CHOSEN),
        ("pageup", date(2021, 1, 16)),
        ("pagedown", CHOSEN),
    ] {
        press(cx, key);
        controls.kept(key);
        assert_eq!(controls.date(cx), Some(want), "{key}");
    }
    press(cx, "space");
    for (key, want) in [
        ("down", date(2020, 12, 23)),
        ("up", CHOSEN),
        ("left", date(2020, 12, 15)),
        ("right", CHOSEN),
        ("home", CHOSEN),
        ("end", CHOSEN),
        ("pageup", CHOSEN),
        ("pagedown", CHOSEN),
    ] {
        press(cx, key);
        controls.kept(key);
        assert_eq!(controls.at(cx), Some(want), "{key}");
    }
    press(cx, "down");
    press(cx, "enter");
    controls.kept("enter");
    assert_eq!(controls.date(cx), Some(date(2020, 12, 23)));
    assert!(!shown(cx, "date-calendar"));
}

/// K947 (core round 67), under kde-breeze's `calendar.interaction`
/// `KDatePicker`: in the open month's menu Up and Down go round between
/// December and January, Home and Page Up go to January, End and Page Down
/// to December, Tab one row down; letters, digits, Left, Right and Space do
/// nothing; Return chooses the active month, the day kept, and closes it;
/// after Escape the date is unchanged; after every close the focus is on
/// the day table.
#[gpui::test]
fn the_month_menus_keys_are_kdatepickers(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::Date));
    let cx = &mut cx;
    click(cx, "date");
    let grid = focused(cx);
    click(cx, "native-month");
    // Each from December, the shown month (CHOSEN, 2020-12-16).
    for (key, want) in [
        ("down", date(2020, 1, 16)),
        ("up", date(2020, 11, 16)),
        ("home", date(2020, 1, 16)),
        ("end", date(2020, 12, 16)),
        ("pageup", date(2020, 1, 16)),
        ("pagedown", date(2020, 12, 16)),
        ("tab", date(2020, 1, 16)),
    ] {
        press(cx, key);
        for idle in ["a", "1", "left", "right", "space"] {
            press(cx, idle);
            assert!(shown(cx, "native-menu-panel-0"), "{key}, {idle}: open");
        }
        press(cx, "enter");
        assert!(!shown(cx, "native-menu-panel-0"), "{key}: Enter closes");
        assert_eq!(controls.at(cx), Some(want), "{key}");
        assert!(focused(cx) == grid, "{key}: the focus on the day table");
        if want != date(2020, 12, 16) {
            click(cx, "native-month");
            press(cx, "end");
            press(cx, "enter");
        }
        click(cx, "native-month");
    }
    press(cx, "escape");
    assert!(!shown(cx, "native-menu-panel-0"));
    assert_eq!(controls.at(cx), Some(date(2020, 12, 16)), "Escape");
    assert!(
        focused(cx) == grid,
        "after Escape the focus on the day table"
    );
}

/// The calendar's month menu, a menu inside a popup: its keys are its own,
/// and Escape closes it alone.
#[gpui::test]
fn the_month_menu_keeps_every_key(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, Some(Which::Date));
    let cx = &mut cx;
    click(cx, "date");
    click(cx, "native-month");
    let inside = focused(cx);
    for key in [
        "down",
        "up",
        "left",
        "right",
        "home",
        "end",
        "pageup",
        "pagedown",
        "tab",
        "shift-tab",
    ] {
        press(cx, key);
        controls.kept(key);
        assert!(shown(cx, "native-menu-panel-0"), "{key} leaves it open");
        assert!(focused(cx) == inside, "{key} leaves the focus in it");
    }
    press(cx, "escape");
    controls.kept("escape");
    assert!(!shown(cx, "native-menu-panel-0"));
    assert!(shown(cx, "date-calendar"), "the calendar stays");
    click(cx, "native-month");
    press(cx, "up");
    press(cx, "enter");
    controls.kept("enter");
    assert_eq!(controls.at(cx), Some(date(2020, 11, 16)));
}

/// Enter on a list's row whose `on_change` opens a dialog, ours or
/// gpui-component's, is the list's alone: the dialog's default button does
/// not take it.
#[gpui::test]
fn the_enter_that_opens_a_dialog_does_not_accept_it(cx: &mut TestAppContext) {
    for ours in [true, false] {
        let applied = cx.update(|cx| {
            gpui_component::init(cx);
            crate::apply(&qt_dialog(), cx)
        });
        assert_eq!(applied, Ok(()), "the theme maps");
        let accepted = Rc::new(Cell::new(0));
        let count = accepted.clone();
        let handle = cx.add_window(|window, cx| {
            let build: Build = Box::new(move |window, cx| {
                let list = window.use_keyed_state("list", cx, |window, cx| {
                    let rows = SearchableVec::new(vec!["Adwaita", "Breeze"]);
                    let chosen = [IndexPath::default()].into_iter().collect();
                    DropDownState::new(rows, chosen, window, cx)
                });
                let count = count.clone();
                let opens = move |_: &[&'static str], window: &mut Window, cx: &mut App| {
                    let count = count.clone();
                    if ours {
                        let shown = open_dialog(window, cx, move |dialog, _, _| {
                            let count = count.clone();
                            let ok = DialogButton::new("OK").on_click(move |_, _| {
                                count.set(count.get() + 1);
                                true
                            });
                            dialog.title("Title").buttons(ok, DialogButton::new("No"))
                        });
                        assert_eq!(shown, Shown::Ours);
                    } else {
                        window.open_dialog(cx, move |dialog, _, _| {
                            let count = count.clone();
                            dialog.title("Title").on_ok(move |_, _, _| {
                                count.set(count.get() + 1);
                                true
                            })
                        });
                    }
                };
                DropDown::new(&list)
                    .id("dd")
                    .on_change(opens)
                    .into_any_element()
            });
            let page = cx.new(|_| Harness { build });
            gpui_component::Root::new(page, window, cx)
        });
        let cx = &mut VisualTestContext::from_window(handle.into(), cx);
        cx.simulate_resize(gpui::size(px(1000.), px(800.)));
        redraw(cx);
        click(cx, "dd");
        press(cx, "down");
        press(cx, "enter");
        let takes = cx.update(|window, _| {
            window
                .context_stack()
                .iter()
                .any(|context| context.contains("Dialog"))
        });
        assert!(takes, "the dialog has the focus (ours: {ours})");
        assert_eq!(accepted.get(), 0, "ours: {ours}");
        press(cx, "enter");
        // The next Enter is the dialog's: ours accepts; gpui-component's
        // gives it to the control it focused on opening, which closes it
        // (GPUI Kit 1.1.0: gpui-component `dialog/mod.rs`,
        // `CONTENT_CONTEXT`).
        assert_eq!(accepted.get(), usize::from(ours), "ours: {ours}");
        if !ours {
            assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
        }
    }
}

/// In a dialog of ours and in gpui-component's, under `Root`: Escape on an
/// open list, menu or calendar closes that alone, Enter takes its row, and
/// Tab stays in it.
fn check_dialog(cx: &mut TestAppContext, ours: bool) {
    let (mut cx, controls) = rooted(cx, None);
    let cx = &mut cx;
    let (open, accepted) = (Rc::new(Cell::new(Which::List)), Rc::new(Cell::new(0)));
    let (which, count, inner) = (open.clone(), accepted.clone(), controls.clone());
    cx.update(|window, cx| {
        if ours {
            let shown = open_dialog(window, cx, move |dialog, _, _| {
                let count = count.clone();
                let ok = DialogButton::new("OK").on_click(move |_, _| {
                    count.set(count.get() + 1);
                    false
                });
                dialog
                    .title("Title")
                    .child(div().pt(px(330.)).child(inner.drawn(which.get())))
                    .buttons(ok, DialogButton::new("Cancel"))
            });
            assert_eq!(shown, Shown::Ours);
        } else {
            window.open_dialog(cx, move |dialog, _, _| {
                let count = count.clone();
                dialog
                    .title("Title")
                    .child(div().pt(px(330.)).child(inner.drawn(which.get())))
                    .on_ok(move |_, _, _| {
                        count.set(count.get() + 1);
                        false
                    })
            });
        }
    });
    settle(cx);

    click(cx, "dd");
    assert!(controls.list_open(cx));
    let inside = focused(cx);
    for key in ["down", "tab", "shift-tab"] {
        press(cx, key);
        assert!(controls.list_open(cx), "{key} leaves it open");
        assert!(focused(cx) == inside, "{key} leaves the focus in it");
    }
    press(cx, "escape");
    assert!(!controls.list_open(cx), "Escape closes the list");
    assert!(shown(cx, "dd"), "and not the dialog");
    assert_eq!(controls.value(cx), Some("Breeze"));
    press(cx, "down");
    assert_eq!(controls.value(cx), Some("Cinnamon"));
    press(cx, "space");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(controls.value(cx), Some("Dracula"), "Enter takes the row");
    assert_eq!(accepted.get(), 1, "and reaches the dialog (K185)");

    open.set(Which::Date);
    cx.update(|window, _| window.refresh());
    settle(cx);
    click(cx, "date");
    click(cx, "native-month");
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(controls.at(cx), Some(date(2020, 11, 16)));
    assert!(shown(cx, "date-calendar"));
    press(cx, "escape");
    assert!(!shown(cx, "date-calendar"), "Escape closes the calendar");
    assert!(shown(cx, "date"), "and not the dialog");
    press(cx, "space");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(controls.date(cx), Some(date(2020, 12, 23)));
    assert!(!shown(cx, "date-calendar"), "Enter takes the day");
    assert_eq!(accepted.get(), 1, "and is the calendar's alone");

    open.set(Which::Pages);
    cx.update(|window, _| window.refresh());
    settle(cx);
    // The gap after them may lie beyond component's narrower dialog.
    click(cx, "pages-before");
    assert!(shown(cx, "native-menu-panel-0"), "the gap's menu opens");
    press(cx, "down");
    press(cx, "enter");
    assert_ne!(controls.page.get(), 10, "a page of the gap's is chosen");
    assert_eq!(accepted.get(), 1);
}

/// A press outside a sheet with an open list in it closes the list alone,
/// as in a dialog; the next one closes the sheet, and so does Escape after
/// a press of the other button.
#[gpui::test]
fn a_press_outside_a_sheet_closes_its_open_list_alone(cx: &mut TestAppContext) {
    let (mut cx, controls) = rooted(cx, None);
    let cx = &mut cx;
    let out = gpui::point(px(100.), px(700.));
    let none = Modifiers::default();
    for by_key in [false, true] {
        let inner = controls.clone();
        let opened = cx.update(|window, cx| {
            open_sheet(
                gpui_base::Placement::Right,
                window,
                cx,
                move |sheet, _, _| sheet.child(inner.drawn(Which::List)),
            )
        });
        assert_eq!(opened, Shown::Ours);
        settle(cx);
        click(cx, "dd");
        assert!(controls.list_open(cx));
        if by_key {
            cx.simulate_mouse_down(out, gpui::MouseButton::Right, none);
            cx.simulate_mouse_up(out, gpui::MouseButton::Right, none);
        } else {
            cx.simulate_click(out, none);
        }
        settle(cx);
        assert!(!controls.list_open(cx), "the list is closed");
        assert!(shown(cx, "native-sheet"), "and not the sheet");
        if by_key {
            press(cx, "escape");
        } else {
            cx.simulate_click(out, none);
            settle(cx);
        }
        assert!(!shown(cx, "native-sheet"), "then the sheet");
    }
}

#[gpui::test]
fn in_our_dialog_the_open_panel_has_the_keys(cx: &mut TestAppContext) {
    check_dialog(cx, true);
}

#[gpui::test]
fn in_components_dialog_the_open_panel_has_the_keys(cx: &mut TestAppContext) {
    check_dialog(cx, false);
}
