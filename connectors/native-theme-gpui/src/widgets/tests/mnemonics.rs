//! Mnemonics slice 2 (design ruling on mnemonics, §4 "Slice 2"): the
//! labelled controls the connector draws, read with mnemonics, take Alt and
//! their letter wherever the focus is in their window, as KDE's Qt Widgets
//! do (kde-more.md K616 to K626, K644, K647 to K654), through core's
//! `fonts::mnemonic_in_window`.

use gpui::{App, FocusHandle};
use native_theme::{ResolvedTheme, ThemeContext};

use super::*;

/// What the controls of a stage did, by name.
type Log = Rc<RefCell<Vec<&'static str>>>;

/// The state the stage's controls show and change.
#[derive(Default)]
struct Shown {
    wrap: Cell<bool>,
    red: Cell<bool>,
    tab: Cell<usize>,
}

fn kde() -> ResolvedTheme {
    preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
}

/// A key pressed and the window drawn again.
fn key(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    redraw(cx);
}

/// A window under `r` drawing `controls` beside an element that holds the
/// focus.
fn stage<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    controls: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> (&'a mut VisualTestContext, FocusHandle) {
    let anchor = cx.update(|cx| cx.focus_handle());
    let focus = anchor.clone();
    let build: Build = Box::new(move |window, cx| {
        div()
            .child(controls(window, cx))
            .child(div().id("anchor").track_focus(&focus).size(px(10.)))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, r, build);
    let held = anchor.clone();
    cx.update(|window, cx| held.focus(window, cx));
    redraw(cx);
    (cx, anchor)
}

/// A push button `&Go`, a check box `&Wrap`, a radio button `&Red` and a
/// tab bar `&Alpha`, `&Beta`, each read with mnemonics, logging and
/// keeping what they do in `log` and `shown`.
fn controls(
    log: &Log,
    shown: &Rc<Shown>,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let (log, shown) = (log.clone(), shown.clone());
    move |_, _| {
        let (go, wrap, red, tab) = (log.clone(), shown.clone(), shown.clone(), shown.clone());
        div()
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(
                Checkbox::new("wrap")
                    .label("&Wrap")
                    .mnemonics()
                    .checked(shown.wrap.get())
                    .on_change(move |on, _, _| wrap.wrap.set(*on)),
            )
            .child(
                Radio::new("red")
                    .label("&Red")
                    .mnemonics()
                    .checked(shown.red.get())
                    .on_change(move |on, _, _| red.red.set(*on)),
            )
            .child(
                TabBar::new("tabs")
                    .mnemonics()
                    .child(Tab::new("&Alpha"))
                    .child(Tab::new("&Beta"))
                    .selected_index(shown.tab.get())
                    .on_click(move |ix, _, _| tab.tab.set(*ix)),
            )
            .into_any_element()
    }
}

/// K616, K617, K618, K624, K625: under kde-breeze, Alt and a push button's
/// letter clicks it, the focus staying where it was; a check box's toggles
/// it and gives it the focus, which Space then toggles again; a radio
/// button's checks it; a tab's that is not current makes it current, the
/// focus staying; the current tab's does nothing; the letter alone does
/// nothing.
#[gpui::test]
fn alt_and_a_controls_letter_acts_on_it(cx: &mut TestAppContext) {
    let (log, shown) = (Log::default(), Rc::new(Shown::default()));
    let (cx, anchor) = stage(cx, &kde(), controls(&log, &shown));
    let on_anchor = |cx: &mut VisualTestContext| {
        let anchor = anchor.clone();
        cx.update(|window, _| anchor.is_focused(window))
    };
    key(cx, "g");
    assert!(log.borrow().is_empty(), "K625: g alone clicked Go");
    key(cx, "alt-g");
    assert_eq!(*log.borrow(), vec!["Go"], "K616: Alt+G");
    assert!(on_anchor(cx), "K616: the click moved the focus");
    key(cx, "alt-b");
    assert_eq!(shown.tab.get(), 1, "K624: Alt+B");
    assert!(on_anchor(cx), "K624: the tab took the focus");
    key(cx, "alt-b");
    assert_eq!(shown.tab.get(), 1, "K624: Alt+B on the current tab");
    key(cx, "alt-w");
    assert!(shown.wrap.get(), "K617: Alt+W did not toggle Wrap");
    assert!(!on_anchor(cx), "K617: Wrap took no focus");
    key(cx, "space");
    assert!(!shown.wrap.get(), "K617: Space did not reach Wrap");
    key(cx, "alt-r");
    assert!(shown.red.get(), "K618: Alt+R did not check Red");
    assert_eq!(*log.borrow(), vec!["Go"], "a letter clicked Go again");
}

/// Ruling 2 and K595: under a theme that states no mnemonic mode
/// (`adwaita`) no letter acts, and the labels show without their marks.
#[gpui::test]
fn without_a_stated_mode_no_letter_acts(cx: &mut TestAppContext) {
    let adwaita = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (log, shown) = (Log::default(), Rc::new(Shown::default()));
    let (cx, _) = stage(cx, &adwaita, controls(&log, &shown));
    for k in ["alt-g", "alt-w", "alt-r", "alt-b"] {
        key(cx, k);
    }
    assert!(log.borrow().is_empty(), "Go clicked");
    assert!(
        !shown.wrap.get() && !shown.red.get() && shown.tab.get() == 0,
        "a control changed"
    );
}

/// K621, K644, K623: push buttons sharing a letter take the focus in turn,
/// in the order they were made, wrapping, none clicked; Space then presses
/// the one focused. A disabled one neither reacts nor counts: beside one,
/// the letter clicks the other.
#[gpui::test]
fn push_buttons_sharing_a_letter_take_the_focus_in_turn(base: &mut TestAppContext) {
    let log = Log::default();
    let shared = log.clone();
    let mut app = base.new_app();
    let (cx, _) = stage(&mut app, &kde(), move |_, _| {
        let (go, gold) = (shared.clone(), shared.clone());
        div()
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(
                Button::new("gold")
                    .label("&Gold")
                    .mnemonics()
                    .on_click(move |_, _, _| gold.borrow_mut().push("Gold")),
            )
            .into_any_element()
    });
    key(cx, "alt-g");
    key(cx, "alt-g");
    assert!(log.borrow().is_empty(), "K621: a press clicked");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["Gold"], "K621: the second press");
    key(cx, "alt-g");
    key(cx, "space");
    assert_eq!(*log.borrow(), vec!["Gold", "Go"], "K621: wrapping");

    let log = Log::default();
    let shared = log.clone();
    let mut app = base.new_app();
    let (cx, _) = stage(&mut app, &kde(), move |_, _| {
        let (go, gold) = (shared.clone(), shared.clone());
        div()
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .disabled(true)
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .child(
                Button::new("gold")
                    .label("&Gold")
                    .mnemonics()
                    .on_click(move |_, _, _| gold.borrow_mut().push("Gold")),
            )
            .into_any_element()
    });
    key(cx, "alt-g");
    assert_eq!(*log.borrow(), vec!["Gold"], "K623");
}

/// K622: a push button sharing its letter with a menu title takes the
/// first press (the focus alone), the title's menu opens at the second.
#[gpui::test]
fn a_button_and_a_title_sharing_a_letter_take_turns(cx: &mut TestAppContext) {
    let log = Log::default();
    let shared = log.clone();
    let held: Rc<RefCell<Option<Entity<MenuBar>>>> = Rc::default();
    let shown_bar = held.clone();
    let (cx, anchor) = stage(cx, &kde(), move |_, _| {
        let go = shared.clone();
        div()
            .children(shown_bar.borrow().clone())
            .child(
                Button::new("go")
                    .label("&Go")
                    .mnemonics()
                    .on_click(move |_, _, _| go.borrow_mut().push("Go")),
            )
            .into_any_element()
    });
    let bar = cx.update(|_, cx| {
        cx.new(|cx| {
            MenuBar::of(Vec::new(), cx)
                .menu("&Go", |b| b.item(MenuItem::new("&Back")))
                .mnemonics()
        })
    });
    *held.borrow_mut() = Some(bar.clone());
    redraw(cx);
    let open =
        |cx: &mut VisualTestContext| bar.read_with(cx, |b, _| b.open_menu().map(|(ix, _)| ix));
    key(cx, "alt-g");
    assert_eq!(open(cx), None, "K622: press 1 opened the menu");
    assert!(log.borrow().is_empty(), "K622: press 1 clicked Go");
    let focus = anchor.clone();
    cx.update(|window, _| assert!(!focus.is_focused(window), "K622: Go took no focus"));
    key(cx, "alt-g");
    assert_eq!(open(cx), Some(0), "K622: press 2");
}
