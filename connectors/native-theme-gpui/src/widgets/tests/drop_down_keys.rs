//! The keys and presses of a drop-down, plain and editable, under GNOME's,
//! macOS's and Windows' `combo_box.interaction`, from gnome-rows.md,
//! macos-rows.md and windows.md.

use gpui::MouseButton;
use native_theme::{ComboBoxInteraction, ResolvedTheme};

use super::*;

const GTK: ComboBoxInteraction = ComboBoxInteraction::GtkDropDown;
const APPKIT: ComboBoxInteraction = ComboBoxInteraction::NsPopUpButton;
const WINUI: ComboBoxInteraction = ComboBoxInteraction::WinUiComboBox;

fn gtk(r: &mut ResolvedTheme) {
    r.combo_box.interaction = Some(GTK);
    r.combo_box.list_enter_reaches_parent = None;
}

fn appkit(r: &mut ResolvedTheme) {
    r.combo_box.interaction = Some(APPKIT);
    r.combo_box.list_enter_reaches_parent = None;
}

fn winui(r: &mut ResolvedTheme) {
    r.combo_box.interaction = Some(WINUI);
    r.combo_box.list_enter_reaches_parent = None;
}

/// A drop-down of [`NAMES`] under `toolkit`, "Elementary" (4) chosen,
/// focused.
fn focused(
    cx: &mut TestAppContext,
    toolkit: ComboBoxInteraction,
) -> (&mut VisualTestContext, Opened) {
    let (cx, opened) = unfocused(cx, toolkit);
    focus_next(cx);
    settle(cx);
    (cx, opened)
}

/// [`focused`] without the focus.
fn unfocused(
    cx: &mut TestAppContext,
    toolkit: ComboBoxInteraction,
) -> (&mut VisualTestContext, Opened) {
    let setup = Setup {
        chosen: Some(4),
        edit: match toolkit {
            GTK => gtk,
            APPKIT => appkit,
            _ => winui,
        },
        ..Setup::kde()
    };
    let (cx, opened) = drop_window(cx, setup);
    settle(cx);
    (cx, opened)
}

/// The current row where the list is open, and the row chosen.
fn now(cx: &mut VisualTestContext, opened: &Opened) -> (Option<usize>, Option<usize>) {
    let state = opened.state();
    cx.update(|_, cx| {
        let state = state.read(cx);
        let current = state.current(cx).filter(|_| state.is_open());
        (
            current.map(|ix| ix.row),
            state.selected_index().map(|ix| ix.row),
        )
    })
}

/// A key's case: whose drop-down, the keys, the current row of the open list
/// (none where it is closed), the row chosen, and the fact row.
type Case = (
    ComboBoxInteraction,
    &'static [&'static str],
    Option<usize>,
    usize,
    &'static str,
);

/// Every key a row measured, and keys none did, which an open list keeps and
/// does nothing by. Under `QComboBox`'s rules the closed keys would choose
/// other rows, and Enter open nothing. Between two keys more than a second
/// passes, so a letter begins a new word of WinUI 3's.
const KEYS: &[Case] = &[
    (GTK, &["space"], Some(0), 4, "GN-83.6"),
    (GTK, &["enter"], Some(0), 4, "GN-83.6"),
    (GTK, &["down"], None, 4, "GN-28"),
    (GTK, &["up"], None, 4, "GN-28"),
    (GTK, &["home"], None, 4, "GN-28"),
    (GTK, &["end"], None, 4, "GN-28"),
    (GTK, &["pagedown"], None, 4, "GN-28"),
    (GTK, &["alt-down"], None, 4, "GN-83.6"),
    (GTK, &["f4"], None, 4, "GN-83.6"),
    (GTK, &["space", "enter"], None, 4, "GN-86.2"),
    (GTK, &["space", "escape"], None, 4, "GN-86.2"),
    (GTK, &["space", "down"], Some(0), 4, "GN-86.2"),
    (GTK, &["space", "right"], Some(0), 4, "GN-86.2"),
    (GTK, &["space", "down", "enter"], None, 0, "GN-86.2"),
    (GTK, &["space", "left", "enter"], None, 0, "GN-86.2"),
    (GTK, &["space", "space"], Some(0), 4, "GN-86.2"),
    (GTK, &["space", "space", "enter"], None, 0, "GN-86.2"),
    (GTK, &["space", "down", "down"], Some(1), 4, "GN-86.2"),
    (GTK, &["space", "home", "up"], Some(0), 4, "GN-86.2"),
    (GTK, &["space", "end", "down"], Some(10), 4, "GN-86.2"),
    (GTK, &["space", "end", "enter"], None, 10, "GN-86.2"),
    (GTK, &["space", "pagedown"], Some(9), 4, "GN-86.2"),
    (GTK, &["space", "pageup", "enter"], None, 4, "GN-86.2"),
    (GTK, &["space", "f", "enter"], None, 4, "GN-86.2"),
    (GTK, &["space", "tab"], Some(1), 4, "GN-86.2"),
    (GTK, &["space", "shift-tab"], Some(10), 4, "GN-86.2"),
    (GTK, &["space", "shift-tab", "tab"], Some(0), 4, "GN-86.2"),
    (
        GTK,
        &["space", "down", "down", "tab", "enter"],
        None,
        1,
        "GN-86.2: the marked row, not the focused one",
    ),
    (
        GTK,
        &["space", "down", "escape", "space", "enter"],
        None,
        0,
        "GN-86.2: the mark is not put back",
    ),
    (APPKIT, &["space"], Some(4), 4, "F2I-5.1, MENUS-5.1"),
    (APPKIT, &["down"], Some(4), 4, "F2I-5.1"),
    (APPKIT, &["alt-down"], Some(4), 4, "F2I-5.1"),
    (APPKIT, &["n"], None, 4, "F2I-5.1: letters do nothing"),
    (APPKIT, &["up"], None, 4, "not measured"),
    (APPKIT, &["f4"], None, 4, "not measured"),
    (APPKIT, &["down", "down"], Some(5), 4, "F2I-11.1"),
    (APPKIT, &["down", "end"], Some(4), 4, "not measured"),
    (APPKIT, &["down", "space"], Some(4), 4, "not measured"),
    (APPKIT, &["down", "n"], Some(8), 4, "F2I-11.2"),
    (APPKIT, &["down", "escape"], None, 4, "F2I-5"),
    (APPKIT, &["down", "n", "enter"], None, 8, "not measured"),
    (WINUI, &["enter"], Some(4), 4, "E56, E60"),
    (WINUI, &["space"], Some(4), 4, "E56"),
    (WINUI, &["f4"], Some(4), 4, "E56"),
    (WINUI, &["alt-down"], Some(4), 4, "E56"),
    (WINUI, &["alt-up"], Some(4), 4, "E56"),
    (WINUI, &["down"], None, 5, "E56"),
    (WINUI, &["up"], None, 3, "E56"),
    (WINUI, &["home"], None, 0, "E56"),
    (WINUI, &["home", "up"], None, 0, "E56: not round"),
    (WINUI, &["end"], None, 10, "E56"),
    (WINUI, &["pagedown"], None, 4, "E56: the parent's"),
    (WINUI, &["pageup"], None, 4, "E56: the parent's"),
    (WINUI, &["escape"], None, 4, "E56: the parent's"),
    (WINUI, &["n"], None, 8, "E57"),
    (WINUI, &["n", "b"], None, 1, "E57: round the end"),
    (WINUI, &["f4", "down"], Some(5), 4, "E59"),
    (WINUI, &["f4", "up"], Some(3), 4, "E59"),
    (WINUI, &["f4", "home"], Some(0), 4, "E59"),
    (WINUI, &["f4", "end", "down"], Some(10), 4, "E59"),
    (WINUI, &["f4", "pagedown"], Some(9), 4, "E59, E37"),
    (WINUI, &["f4", "pageup"], Some(0), 4, "E59, E37"),
    (WINUI, &["f4", "left"], Some(4), 4, "E59: swallowed"),
    (WINUI, &["f4", "down", "enter"], None, 5, "E59"),
    (WINUI, &["f4", "down", "space"], None, 5, "E59"),
    (WINUI, &["f4", "down", "escape"], None, 4, "E59"),
    (WINUI, &["f4", "down", "f4"], None, 4, "E103"),
    (WINUI, &["f4", "down", "alt-up"], None, 4, "E103"),
    (WINUI, &["f4", "down", "alt-down"], None, 4, "E103"),
    (WINUI, &["f4", "down", "tab"], None, 4, "E103"),
    (WINUI, &["f4", "down", "shift-f4"], Some(5), 4, "E103"),
    (WINUI, &["f4", "n"], Some(8), 8, "E105"),
    (
        WINUI,
        &["f4", "end", "f"],
        Some(5),
        5,
        "E105: from the chosen",
    ),
    (WINUI, &["f4", "n", "escape"], None, 4, "E105"),
    (WINUI, &["f4", "n", "f4"], None, 8, "E105"),
    (WINUI, &["f4", "n", "down", "enter"], None, 9, "E105"),
    (
        WINUI,
        &["f4", "down", "secondary-enter"],
        None,
        5,
        "E59: another row",
    ),
];

#[gpui::test]
fn a_drop_downs_keys_are_its_toolkits(base: &mut TestAppContext) {
    keys_hold(base);
}

/// No key of a drop-down has a side: they do the same from right to left.
#[gpui::test]
fn a_drop_downs_keys_have_no_side(base: &mut TestAppContext) {
    base.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    keys_hold(base);
}

/// Runs every case of [`KEYS`].
#[track_caller]
fn keys_hold(base: &mut TestAppContext) {
    for &(toolkit, keys, current, chosen, row) in KEYS {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, toolkit);
        for key in keys {
            press(cx, key);
        }
        assert_eq!(
            now(cx, &opened),
            (current, Some(chosen)),
            "{toolkit:?}: {keys:?} ({row})"
        );
    }
}

/// GN-86.3: GNOME's searched list opens with the focus in its search field,
/// where Escape and Return do nothing; Down goes to its first row, Shift+Tab
/// back; the row a search leaves is taken from there, unlit until then, and
/// not one the pointer was on before.
#[gpui::test]
fn gnomes_searched_list_begins_in_its_field(cx: &mut TestAppContext) {
    let setup = Setup {
        chosen: Some(4),
        searched: true,
        edit: gtk,
        ..Setup::kde()
    };
    let (cx, opened) = drop_window(cx, setup);
    settle(cx);
    focus_next(cx);
    settle(cx);
    let state = opened.state();
    let is_open = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).is_open());
    press(cx, "space");
    for key in ["escape", "enter", "up"] {
        press(cx, key);
        assert!(is_open(cx), "{key} in the field");
        assert_eq!(now(cx, &opened), (None, Some(4)), "{key} in the field");
    }
    press(cx, "down");
    assert_eq!(now(cx, &opened), (Some(0), Some(4)), "on the first row");
    press(cx, "shift-tab");
    assert_eq!(now(cx, &opened), (None, Some(4)), "back in the field");
    let under_pointer = |cx: &mut VisualTestContext, name: &'static str| {
        let row = centre(bounds(cx, name));
        cx.simulate_mouse_move(row, None, Modifiers::default());
        settle(cx);
    };
    under_pointer(cx, "native-drop-row-0-5");
    cx.simulate_input("mok");
    settle(cx);
    assert!(!lit(cx, "native-drop-row-0-0"), "the focus is in the field");
    press(cx, "enter");
    assert!(is_open(cx), "Return in the field");
    press(cx, "down");
    assert!(lit(cx, "native-drop-row-0-0"), "on the row left");
    press(cx, "enter");
    assert_eq!(now(cx, &opened), (None, Some(7)), "Moka");
    press(cx, "space");
    press(cx, "down");
    press(cx, "escape");
    assert_eq!(now(cx, &opened), (None, Some(7)), "Escape on a row");
    press(cx, "space");
    under_pointer(cx, "native-drop-row-0-2");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(now(cx, &opened), (None, Some(7)), "the marked row");
}

/// GN-86.1: Up and Down on GNOME's closed one give the focus to what stands
/// before and after it.
#[gpui::test]
fn gnomes_up_and_down_move_the_focus(base: &mut TestAppContext) {
    for (key, place) in [("up", "before"), ("down", "after")] {
        let mut base = base.clone();
        let handles: Rc<RefCell<Vec<gpui::FocusHandle>>> = Rc::default();
        let kept = handles.clone();
        let cx = window_with_resolved(
            &mut base,
            Preset::KdeBreeze,
            ThemeContext::light(),
            gtk,
            Box::new(move |window, cx| {
                let stop = |id: &'static str, window: &mut Window, cx: &mut App| {
                    let handle = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle());
                    handle.read(cx).clone().tab_stop(true)
                };
                let (before, after) = (stop("before", window, cx), stop("after", window, cx));
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    let item = Item {
                        title: "Adwaita".into(),
                        off: false,
                    };
                    DropDownState::new(SearchableVec::new(vec![item]), Vec::new(), window, cx)
                });
                let own = state.focus_handle(cx);
                *kept.borrow_mut() = vec![before.clone(), own, after.clone()];
                div()
                    .child(div().id("before").track_focus(&before))
                    .child(DropDown::new(&state).id("dd"))
                    .child(div().id("after").track_focus(&after))
                    .into_any_element()
            }),
        );
        settle(cx);
        let handle = |at: usize| handles.borrow().get(at).cloned().expect("drawn");
        cx.update(|window, cx| handle(1).focus(window, cx));
        settle(cx);
        press(cx, key);
        let want = handle(if key == "up" { 0 } else { 2 });
        let there = cx.update(|window, _| want.is_focused(window));
        assert!(there, "{key}: {place}");
    }
}

/// An open list owns the keyboard (GN-27, GN-84.8): a key it does nothing by
/// reaches nothing behind it. The window counts each Enter it hears.
#[gpui::test]
fn an_open_list_keeps_a_key_it_has_no_use_for(base: &mut TestAppContext) {
    for toolkit in [GTK, APPKIT, WINUI] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, toolkit);
        press(cx, "space");
        for key in ["alt-enter", "shift-enter"] {
            press(cx, key);
        }
        assert!(now(cx, &opened).0.is_some(), "{toolkit:?}: open");
        assert_eq!(opened.enters.get(), 0, "{toolkit:?}");
    }
}

/// A key pressed and released without the time [`press`] lets pass.
fn tap(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    cx.run_until_parked();
    redraw(cx);
}

/// E57: letters within a second of each other are one word, which "no" is,
/// so Nord (8) stays; a second later "o" is a word of its own, Oxygen (9).
/// Within a word Space opens nothing and Enter does nothing.
#[gpui::test]
fn windowss_letters_are_a_word_for_a_second(base: &mut TestAppContext) {
    for (wait, chosen) in [(999, 8), (1000, 9)] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, WINUI);
        tap(cx, "n");
        cx.executor().advance_clock(Duration::from_millis(wait));
        cx.run_until_parked();
        tap(cx, "o");
        assert_eq!(now(cx, &opened), (None, Some(chosen)), "{wait} ms");
        for key in ["enter", "space"] {
            tap(cx, key);
            assert_eq!(now(cx, &opened), (None, Some(chosen)), "{key} in a word");
        }
    }
}

/// E57, E149: a letter finds a row by its plain letter, the accents not
/// counted, closed and open; one that begins no row finds none, and a word
/// of more letters than the row has passes it over, "ss" the row "ß". KDE's
/// combo box tells accents apart.
#[gpui::test]
fn windowss_letters_find_an_accented_row(base: &mut TestAppContext) {
    type Case = (fn(&mut ResolvedTheme), bool, &'static str, usize);
    fn as_kdes(_: &mut ResolvedTheme) {}
    let cases: [Case; 6] = [
        (winui, false, "o", 1),
        (winui, true, "o", 1),
        (winui, false, "odon", 1),
        (winui, false, "ss", 3),
        (winui, false, "z", 0),
        (as_kdes, false, "o", 0),
    ];
    for (edit, open, keys, chosen) in cases {
        let mut base = base.clone();
        let setup = Setup {
            names: &["Adwaita", "Ódon", "ß", "Ssa"],
            edit,
            ..Setup::kde()
        };
        let (cx, opened) = drop_window(&mut base, setup);
        settle(cx);
        focus_next(cx);
        settle(cx);
        if open {
            press(cx, "f4");
        }
        for letter in keys.chars() {
            tap(cx, &letter.to_string());
        }
        assert_eq!(now(cx, &opened).1, Some(chosen), "{keys}, open: {open}");
    }
}

/// E106, E149: a letter typed with an accent into the editable one is
/// completed by the row that begins with the plain letter, in the row's own
/// letters; one that begins no row stays as it is, one after a space too,
/// which is left out of the rows alone.
#[gpui::test]
fn windowss_editable_completes_past_accents(base: &mut TestAppContext) {
    for (typed, shown) in [("ñ", "Nord"), ("ż", "ż"), (" n", " n")] {
        let mut base = base.clone();
        let (cx, edited) = windowss_editable(&mut base);
        let input = edited.input();
        cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(0..7, cx)));
        cx.simulate_input(typed);
        settle(cx);
        assert_eq!(text(cx, &edited).0, shown, "{typed}");
    }
}

/// E59, E124: Control with Enter or Space on the chosen row clears the
/// choice, the application told, and the list stays open on that row, which
/// Enter then chooses again.
#[gpui::test]
fn windowss_control_enter_clears_the_choice(base: &mut TestAppContext) {
    for key in ["secondary-enter", "secondary-space"] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, WINUI);
        press(cx, "f4");
        press(cx, key);
        assert_eq!(now(cx, &opened), (Some(4), None), "{key}");
        assert_eq!(*opened.log.borrow(), [Vec::<SharedString>::new()], "{key}");
        press(cx, "enter");
        assert_eq!(now(cx, &opened), (None, Some(4)), "{key}, Enter");
    }
}

/// The application hears a choice once: a row a letter chose on Windows' open
/// list (E105) is no news when Enter takes it, and the chosen row clicked is
/// none under GNOME's rules either.
#[gpui::test]
fn the_chosen_row_taken_again_is_not_told(base: &mut TestAppContext) {
    for toolkit in [WINUI, GTK] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, toolkit);
        let told = if toolkit == WINUI {
            press(cx, "f4");
            press(cx, "n");
            press(cx, "enter");
            assert_eq!(now(cx, &opened), (None, Some(8)));
            1
        } else {
            press(cx, "space");
            let row = centre(bounds(cx, "native-drop-row-0-4"));
            cx.simulate_click(row, Modifiers::default());
            settle(cx);
            assert_eq!(now(cx, &opened), (None, Some(4)));
            0
        };
        assert_eq!(opened.log.borrow().len(), told, "{toolkit:?}");
    }
}

/// E57, E61, E59: a disabled row is passed over by the letters, the wheel and
/// the keys. With Fluent (5) disabled "f" finds none.
#[gpui::test]
fn windowss_disabled_row_is_passed_over(base: &mut TestAppContext) {
    for (open, key, row) in [
        (false, "f", 4),
        (false, "down", 6),
        (true, "f", 4),
        (true, "down", 6),
        (false, "wheel", 6),
    ] {
        let mut base = base.clone();
        let setup = Setup {
            chosen: Some(4),
            off: Some(5),
            edit: winui,
            ..Setup::kde()
        };
        let (cx, opened) = drop_window(&mut base, setup);
        settle(cx);
        focus_next(cx);
        settle(cx);
        if open {
            press(cx, "f4");
        }
        if key == "wheel" {
            let position = centre(bounds(cx, "dd"));
            cx.simulate_event(gpui::ScrollEvent {
                position,
                delta: gpui::ScrollDelta::Lines(point(0., -3.)),
                modifiers: Modifiers::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            settle(cx);
        } else {
            press(cx, key);
        }
        let want = if open {
            (Some(row), Some(4))
        } else {
            (None, Some(row))
        };
        assert_eq!(now(cx, &opened), want, "{key}, open {open}");
    }
}

/// E61: the wheel chooses the next row down, the one before up, over the
/// closed box with the focus; over one without it nothing is chosen.
#[gpui::test]
fn windowss_wheel_chooses_while_the_box_has_the_focus(base: &mut TestAppContext) {
    for has_focus in [true, false] {
        let mut base = base.clone();
        let (cx, opened) = if has_focus {
            focused(&mut base, WINUI)
        } else {
            unfocused(&mut base, WINUI)
        };
        let at = centre(bounds(cx, "dd"));
        for (lines, chosen) in [(-3., 5), (3., 4)] {
            cx.simulate_event(gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Lines(point(0., lines)),
                modifiers: Modifiers::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            settle(cx);
            let chosen = if has_focus { chosen } else { 4 };
            assert_eq!(now(cx, &opened), (None, Some(chosen)), "{has_focus}");
        }
    }
}

/// E61, E122: in a page that scrolls, the wheel over the box, plain or
/// editable, chooses while it has the focus, and with its list open does
/// nothing, over the list neither past its end; the page scrolls under a box
/// without the focus alone.
#[gpui::test]
fn windowss_wheel_scrolls_nothing_outside(base: &mut TestAppContext) {
    use gpui::StatefulInteractiveElement as _;
    /// The place of the wheel, and whether the box has the focus and its list
    /// is open.
    const CASES: [(&str, bool, bool); 4] = [
        ("box", false, false),
        ("box", true, false),
        ("box", true, true),
        ("native-drop-row-0-2", true, true),
    ];
    for (editable, (over, has_focus, open)) in [false, true]
        .into_iter()
        .flat_map(|e| CASES.map(|c| (e, c)))
    {
        let mut base = base.clone();
        let page = gpui::ScrollHandle::new();
        let held: Rc<RefCell<Option<State>>> = Rc::default();
        let (tracked, kept) = (page.clone(), held.clone());
        let cx = window_with_resolved(
            &mut base,
            Preset::KdeBreeze,
            ThemeContext::light(),
            winui,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    let rows = NAMES.map(|title| Item {
                        title: title.into(),
                        off: false,
                    });
                    let chosen = vec![IndexPath::default().row(4)];
                    DropDownState::new(SearchableVec::new(rows.to_vec()), chosen, window, cx)
                });
                let input = window.use_keyed_state("input", cx, |window, cx| {
                    gpui_component::input::InputState::new(window, cx).default_value("Elementary")
                });
                *kept.borrow_mut() = Some(state.clone());
                let dd = if editable {
                    EditableDropDown::new(&state, &input)
                        .id("box")
                        .into_any_element()
                } else {
                    DropDown::new(&state).id("box").into_any_element()
                };
                div()
                    .id("page")
                    .w_full()
                    .h(px(300.))
                    .overflow_y_scroll()
                    .track_scroll(&tracked)
                    .child(div().h(px(5000.)).child(div().w(px(190.)).child(dd)))
                    .into_any_element()
            }),
        );
        settle(cx);
        let state = held.borrow().clone().expect("drawn");
        if has_focus {
            cx.update(|window, cx| state.focus_handle(cx).focus(window, cx));
            settle(cx);
        }
        if open {
            press(cx, "f4");
        }
        let at = centre(bounds(cx, over));
        for _ in 0..4 {
            cx.simulate_event(gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Lines(point(0., -3.)),
                modifiers: Modifiers::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            settle(cx);
        }
        let case = format!("editable {editable}, over {over}, open {open}");
        let chosen = cx.update(|_, cx| state.read(cx).selected_index().map(|ix| ix.row));
        let steps = if has_focus && !open { 4 } else { 0 };
        assert_eq!(chosen, Some(4 + steps), "{case}");
        let scrolled = page.offset().y < px(0.);
        assert_eq!(scrolled, !has_focus, "{case}: the page");
    }
}

/// E60: the pointer lights the row it is on and leaves the current one, which
/// Enter takes; the click takes its own.
#[gpui::test]
fn windowss_pointer_leaves_the_current_row(base: &mut TestAppContext) {
    for clicks in [false, true] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, WINUI);
        press(cx, "down");
        press(cx, "f4");
        let row = centre(bounds(cx, "native-drop-row-0-2"));
        cx.simulate_mouse_move(row, None, Modifiers::default());
        settle(cx);
        assert_eq!(now(cx, &opened), (Some(5), Some(5)), "under the pointer");
        if clicks {
            cx.simulate_click(row, Modifiers::default());
            settle(cx);
            assert_eq!(now(cx, &opened), (None, Some(2)), "clicked");
        } else {
            press(cx, "down");
            press(cx, "enter");
            assert_eq!(now(cx, &opened), (None, Some(6)), "by the keys");
        }
    }
}

/// The items replaced while the list is open: Windows' Escape brings back the
/// value chosen as it opened, wherever its row is now (E105), and GNOME's
/// Return takes the chosen row, not the place the pointer was on before
/// (GN-28).
#[gpui::test]
fn items_replaced_in_an_open_list_keep_their_values(base: &mut TestAppContext) {
    for toolkit in [WINUI, GTK] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, toolkit);
        press(cx, "space");
        if toolkit == WINUI {
            press(cx, "n");
            assert_eq!(now(cx, &opened), (Some(8), Some(8)), "Nord");
        } else {
            let row = centre(bounds(cx, "native-drop-row-0-2"));
            cx.simulate_mouse_move(row, None, Modifiers::default());
            settle(cx);
            cx.simulate_mouse_move(point(px(600.), px(600.)), None, Modifiers::default());
            settle(cx);
        }
        let state = opened.state();
        cx.update(|window, cx| {
            state.update(cx, |state, cx| {
                let rows = NAMES.iter().rev().map(|title| Item {
                    title: (*title).into(),
                    off: false,
                });
                state.set_items(SearchableVec::new(rows.collect::<Vec<_>>()), window, cx);
            });
        });
        settle(cx);
        press(cx, if toolkit == WINUI { "escape" } else { "enter" });
        let elementary = NAMES.len() - 1 - 4;
        assert_eq!(now(cx, &opened), (None, Some(elementary)), "{toolkit:?}");
    }
}

/// GN-83.6: GNOME's opens at the button's release, as Windows' (E60);
/// MENUS-5.1: macOS's at its press, and the release leaves it open. Were the
/// press not taken for macOS's, the list would open at the release as
/// GNOME's.
#[gpui::test]
fn the_button_opens_the_list_as_the_toolkit_does(base: &mut TestAppContext) {
    for toolkit in [GTK, APPKIT, WINUI] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, toolkit);
        let state = opened.state();
        let is_open = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).is_open());
        let at = centre(bounds(cx, "dd"));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        assert_eq!(is_open(cx), toolkit == APPKIT, "{toolkit:?}: pressed");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        assert!(is_open(cx), "{toolkit:?}: released");
        cx.simulate_click(at, Modifiers::default());
        settle(cx);
        assert!(!is_open(cx), "{toolkit:?}: a second click closes it");
    }
}

/// Whether the row `name` is drawn as the current one.
fn lit(cx: &mut VisualTestContext, name: &'static str) -> bool {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let fill = fill_of(&r.combo_box.item(WidgetState::SELECTED));
    let row = bounds(cx, name);
    framed(cx, row).is_some_and(|quad| quad.background.as_solid().is_some_and(|c| same(c, fill)))
}

/// GN-83.6, GN-28: GNOME's list opens with no row lit; the pointer lights
/// the one it is on, and once it has left the list none is lit and Enter
/// chooses the row it was on last.
#[gpui::test]
fn gnomes_enter_chooses_the_row_last_under_the_pointer(cx: &mut TestAppContext) {
    let (cx, opened) = focused(cx, GTK);
    press(cx, "space");
    assert!(!lit(cx, "native-drop-row-0-0"), "opened");
    let row = centre(bounds(cx, "native-drop-row-0-2"));
    cx.simulate_mouse_move(row, None, Modifiers::default());
    settle(cx);
    assert!(lit(cx, "native-drop-row-0-2"), "under the pointer");
    cx.simulate_mouse_move(point(px(600.), px(600.)), None, Modifiers::default());
    settle(cx);
    assert!(!lit(cx, "native-drop-row-0-2"), "the pointer left");
    press(cx, "enter");
    assert_eq!(now(cx, &opened), (None, Some(2)));
}

/// The Enter that chose a row of GNOME's list, still held, does not open it
/// again, and a key held since the closed one opens it once, at its release.
/// Without hearing the repeats apart gpui's click would begin at one and open
/// the list at the release.
#[gpui::test]
fn gnomes_held_enter_opens_the_list_no_more(base: &mut TestAppContext) {
    use super::super::button::{key_down, key_up};
    let mut first = base.clone();
    let (cx, opened) = focused(&mut first, GTK);
    press(cx, "space");
    press(cx, "down");
    assert_eq!(now(cx, &opened), (Some(0), Some(4)), "precondition");
    for is_held in [false, true, true] {
        key_down(cx, "enter", is_held);
        settle(cx);
        assert_eq!(now(cx, &opened), (None, Some(0)), "a repeat: {is_held}");
    }
    key_up(cx, "enter");
    settle(cx);
    assert_eq!(now(cx, &opened), (None, Some(0)), "its release");

    for key in ["enter", "space"] {
        let mut base = base.clone();
        let (cx, opened) = focused(&mut base, GTK);
        key_down(cx, key, false);
        key_down(cx, key, true);
        key_up(cx, key);
        settle(cx);
        assert_eq!(now(cx, &opened), (Some(0), Some(4)), "{key} held on it");
    }
}

/// WinUI 3's editable one with the focus in its text.
fn windowss_editable(cx: &mut TestAppContext) -> (&mut VisualTestContext, Edited) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    winui(&mut r);
    let (cx, edited) = edit_window_under(cx, &r);
    // An inactive window tells no focus that comes or goes.
    activate(cx);
    settle(cx);
    let input = edited.input();
    cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
    settle(cx);
    (cx, edited)
}

/// The text of `edited`, and whether it has the focus.
fn text(cx: &mut VisualTestContext, edited: &Edited) -> (String, bool) {
    let input = edited.input();
    cx.update(|window, cx| {
        let input = input.read(cx);
        let focused = input.focus_handle(cx).is_focused(window);
        (input.value().to_string(), focused)
    })
}

/// E58, E104: Up, Down and F4 open the list, whose moving keys write their
/// row into the text, which keeps the focus; F4 and Enter take the row, and
/// Escape brings the text and the row of the opening back.
#[gpui::test]
fn windowss_editable_keys(base: &mut TestAppContext) {
    let cases: [(&[&str], Option<usize>, usize, &str); 12] = [
        (&["down"], Some(0), 0, "Adwaita"),
        (&["up"], Some(0), 0, "Adwaita"),
        (&["alt-down"], Some(0), 0, "Adwaita"),
        (&["alt-up"], Some(0), 0, "Adwaita"),
        (&["f4"], Some(0), 0, "Adwaita"),
        (&["home"], None, 0, "Adwaita"),
        (&["down", "down"], Some(1), 0, "Breeze"),
        (&["down", "alt-down", "alt-down"], Some(2), 0, "Cinnamon"),
        (&["down", "pagedown"], Some(9), 0, "Oxygen"),
        (&["down", "down", "f4"], None, 1, "Breeze"),
        (&["down", "down", "enter"], None, 1, "Breeze"),
        (&["down", "down", "escape"], None, 0, "Adwaita"),
    ];
    for (keys, current, chosen, shown) in cases {
        let mut base = base.clone();
        let (cx, edited) = windowss_editable(&mut base);
        for key in keys {
            press(cx, key);
        }
        assert_eq!(now(cx, &edited.opened), (current, Some(chosen)), "{keys:?}");
        assert_eq!(text(cx, &edited), (shown.to_owned(), true), "{keys:?}");
        let told = usize::from(chosen != 0);
        assert_eq!(edited.opened.log.borrow().len(), told, "{keys:?}");
    }
}

/// E58: typing completes the text with the first row that begins so, the
/// added part selected; a text made shorter is not completed; Enter and the
/// focus leaving take the row of that title, and Escape brings the text back.
#[gpui::test]
fn windowss_editable_completes_the_text(base: &mut TestAppContext) {
    for end in ["enter", "leaves", "escape"] {
        let mut base = base.clone();
        let (cx, edited) = windowss_editable(&mut base);
        let input = edited.input();
        let selected =
            |cx: &mut VisualTestContext| cx.update(|_, cx| input.read(cx).selected_range());
        cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(0..7, cx)));
        cx.simulate_input("n");
        settle(cx);
        assert_eq!(text(cx, &edited).0, "Nord", "the row's own letters");
        assert_eq!(selected(cx), 1..4);
        cx.simulate_input("o");
        settle(cx);
        assert_eq!(text(cx, &edited).0, "Nord");
        assert_eq!(selected(cx), 2..4);
        assert!(edited.opened.log.borrow().is_empty(), "nothing taken yet");
        let (row, shown) = match end {
            "escape" => {
                press(cx, "backspace");
                assert_eq!(text(cx, &edited).0, "No", "made shorter");
                press(cx, "escape");
                (0, "Adwaita")
            }
            "leaves" => {
                cx.update(|window, cx| window.blur(cx));
                settle(cx);
                (8, "Nord")
            }
            key => {
                press(cx, key);
                (8, "Nord")
            }
        };
        assert_eq!(now(cx, &edited.opened), (None, Some(row)), "{end}");
        assert_eq!(text(cx, &edited), (shown.to_owned(), end != "leaves"));
    }
}

/// E123: it is the edit that tells typing from taking out, not the text
/// before it: a letter typed over the whole of a row's text is completed,
/// one typed inside the text too, and Backspace never is. E121: what the box
/// writes is all selected. E104: the row moved to is the one taken, where
/// another's title is the same but for its case.
#[gpui::test]
fn windowss_editable_tells_typing_from_taking_out(cx: &mut TestAppContext) {
    let (cx, edited) = windowss_editable(cx);
    let input = edited.input();
    let select = |cx: &mut VisualTestContext, range: std::ops::Range<usize>| {
        cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(range, cx)));
    };
    let selected = |cx: &mut VisualTestContext| cx.update(|_, cx| input.read(cx).selected_range());
    press(cx, "down");
    press(cx, "end");
    press(cx, "pagedown");
    assert_eq!(text(cx, &edited).0, "Oxygen");
    assert_eq!(selected(cx), 0..6, "written by a key");
    press(cx, "escape");
    assert_eq!(text(cx, &edited).0, "Adwaita");
    assert_eq!(selected(cx), 0..7, "brought back");

    cx.simulate_input("A");
    settle(cx);
    assert_eq!(text(cx, &edited).0, "Adwaita", "over the text it begins");
    assert_eq!(selected(cx), 1..7);

    press(cx, "end");
    press(cx, "backspace");
    assert_eq!(text(cx, &edited).0, "Adwait", "nothing put back");
    press(cx, "backspace");
    assert_eq!(text(cx, &edited).0, "Adwai");

    select(cx, 1..2);
    press(cx, "backspace");
    assert_eq!(text(cx, &edited).0, "Awai");
    cx.simulate_input("d");
    settle(cx);
    assert_eq!(text(cx, &edited).0, "Adwaita", "typed inside it");
    assert_eq!(selected(cx), 2..7, "all after the caret");

    select(cx, 0..7);
    press(cx, "backspace");
    press(cx, "enter");
    assert_eq!(text(cx, &edited).0, "Adwaita", "no text is not taken");
    assert!(edited.opened.log.borrow().is_empty(), "nothing chosen");

    let state = edited.opened.state();
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            let rows = ["Moka", "moka"].map(|title| Item {
                title: title.into(),
                off: false,
            });
            state.set_items(SearchableVec::new(rows.to_vec()), window, cx);
        });
    });
    settle(cx);
    for key in ["down", "down", "enter"] {
        press(cx, key);
    }
    assert_eq!(now(cx, &edited.opened), (None, Some(1)), "the row moved to");

    let told = edited.opened.log.borrow().len();
    for key in ["down", "up", "escape"] {
        press(cx, key);
    }
    cx.update(|window, cx| window.blur(cx));
    settle(cx);
    assert_eq!(now(cx, &edited.opened), (None, Some(1)), "let go by Escape");
    assert_eq!(edited.opened.log.borrow().len(), told, "nothing told");
}

/// E123 completes what is typed alone: undo takes back the completion, then
/// what was typed, redo and a paste put in what they hold and no more, and a
/// letter typed after them is completed again. Completed as typing is, "n"
/// would become Nord at every undo, and Adwaita never come back.
#[gpui::test]
fn windowss_editable_completes_no_undo_and_no_paste(cx: &mut TestAppContext) {
    let (cx, edited) = windowss_editable(cx);
    let input = edited.input();
    let select_all = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            input.update(cx, |input, cx| {
                let end = input.value().len();
                input.set_selected_range(0..end, cx);
            });
        });
    };
    let redo = if cfg!(target_os = "macos") {
        "cmd-shift-z"
    } else {
        "ctrl-y"
    };
    select_all(cx);
    cx.simulate_input("n");
    settle(cx);
    assert_eq!(text(cx, &edited).0, "Nord", "typed");
    for (key, shown) in [
        ("secondary-z", "n"),
        ("secondary-z", "Adwaita"),
        (redo, "n"),
        (redo, "Nord"),
    ] {
        press(cx, key);
        assert_eq!(text(cx, &edited).0, shown, "{key}");
    }
    select_all(cx);
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("No".to_string()));
    press(cx, "secondary-v");
    assert_eq!(text(cx, &edited).0, "No", "pasted");
    cx.simulate_input("r");
    settle(cx);
    assert_eq!(text(cx, &edited).0, "Nord", "typed after it");
    assert!(edited.opened.log.borrow().is_empty(), "nothing taken yet");
}

/// A text taken that is no row leaves none chosen, the application told by
/// the field's own Enter; the row chosen before, chosen again, is told. Still
/// chosen, it would be no news, and the application would keep the text.
#[gpui::test]
fn windowss_editable_tells_the_old_row_after_a_text(cx: &mut TestAppContext) {
    let (cx, edited) = windowss_editable(cx);
    let input = edited.input();
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(0..7, cx)));
    cx.simulate_input("zoo");
    settle(cx);
    press(cx, "enter");
    assert_eq!(text(cx, &edited).0, "zoo");
    assert_eq!(now(cx, &edited.opened), (None, None), "no row");
    assert!(edited.opened.log.borrow().is_empty(), "no row is told");
    press(cx, "f4");
    let row = centre(bounds(cx, "native-drop-row-0-0"));
    cx.simulate_click(row, Modifiers::default());
    settle(cx);
    assert_eq!(text(cx, &edited).0, "Adwaita");
    assert_eq!(now(cx, &edited.opened), (None, Some(0)), "chosen again");
    let told = [vec![SharedString::from("Adwaita")]];
    assert_eq!(*edited.opened.log.borrow(), told, "and told");
}

/// E60, W-127: the arrow opens the editable one's list at the release, and a
/// second click closes it at the release too, not at the press.
#[gpui::test]
fn windowss_editable_arrow_opens_at_the_release(cx: &mut TestAppContext) {
    let (cx, edited) = windowss_editable(cx);
    let at = centre(bounds(cx, "ec-arrow"));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened).0, None, "pressed");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened).0, Some(0), "released");
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened).0, Some(0), "pressed again");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened).0, None, "a second click closes it");
}

/// An editable one under `toolkit`, "Cinnamon" (2) chosen and its text, the
/// caret after its second letter, and the focus in the text where `focused`.
fn caret_at_two(
    cx: &mut TestAppContext,
    toolkit: fn(&mut ResolvedTheme),
    focused: bool,
) -> (&mut VisualTestContext, Edited) {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    toolkit(&mut r);
    let (cx, edited) = edit_window_under(cx, &r);
    activate(cx);
    settle(cx);
    let (state, input) = (edited.opened.state(), edited.input());
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.set_selected_value(&"Cinnamon".into(), window, cx);
        });
        input.update(cx, |input, cx| input.set_value("Cinnamon", window, cx));
        if focused {
            input.read(cx).focus_handle(cx).focus(window, cx);
        }
    });
    settle(cx);
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(2..2, cx)));
    settle(cx);
    (cx, edited)
}

/// What is selected of the text of `edited`.
fn selected(cx: &mut VisualTestContext, edited: &Edited) -> std::ops::Range<usize> {
    let input = edited.input();
    cx.update(|_, cx| input.read(cx).selected_range())
}

/// GN-92.22: the press on the arrow of GNOME's editable one takes the focus
/// to the arrow, from the text too, and opens nothing; the release opens the
/// list, its first row the current one, whichever is chosen, and the caret
/// stays. As the list closes, by Escape, a second click, a row clicked or one
/// taken by the keys, the text has the focus, all of it selected.
#[gpui::test]
fn gnomes_editable_arrow_takes_the_focus(base: &mut TestAppContext) {
    let cases: [(&[&str], usize, &str); 6] = [
        (&["escape"], 2, "Cinnamon"),
        (&["the arrow"], 2, "Cinnamon"),
        (&["a row"], 3, "Dracula"),
        (&["enter"], 0, "Adwaita"),
        (&["down", "enter"], 1, "Breeze"),
        (&["down", "down", "enter"], 2, "Cinnamon"),
    ];
    for (focused, (ends, chosen, shown)) in [false, true]
        .into_iter()
        .flat_map(|focused| cases.iter().map(move |case| (focused, *case)))
    {
        let case = format!("{ends:?}, the text focused before: {focused}");
        let mut base = base.clone();
        let (cx, edited) = caret_at_two(&mut base, gtk, focused);
        let at = centre(bounds(cx, "ec-arrow"));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        assert_eq!(now(cx, &edited.opened), (None, Some(2)), "{case}: pressed");
        let state = edited.opened.state();
        let on_arrow = cx.update(|window, cx| state.read(cx).arrow_focus.is_focused(window));
        assert!(on_arrow, "{case}: pressed");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        let open = (Some(0), Some(2));
        assert_eq!(now(cx, &edited.opened), open, "{case}: released");
        assert!(!text(cx, &edited).1, "{case}: the focus is the list's");
        assert_eq!(selected(cx, &edited), 2..2, "{case}: the caret");
        for end in ends {
            match *end {
                "the arrow" => cx.simulate_click(at, Modifiers::default()),
                "a row" => {
                    let row = centre(bounds(cx, "native-drop-row-0-3"));
                    cx.simulate_click(row, Modifiers::default());
                }
                key => press(cx, key),
            }
            settle(cx);
        }
        assert_eq!(now(cx, &edited.opened), (None, Some(chosen)), "{case}");
        assert_eq!(text(cx, &edited), (shown.to_owned(), true), "{case}");
        assert_eq!(selected(cx, &edited), 0..shown.len(), "{case}");
    }
}

/// W-127: the press on the arrow of WinUI 3's editable one moves neither the
/// focus nor the caret; the release opens the list with the focus in the
/// text, all of it selected, and a second click leaves both so.
#[gpui::test]
fn windowss_editable_arrow_selects_the_text(base: &mut TestAppContext) {
    for focused in [false, true] {
        let mut base = base.clone();
        let (cx, edited) = caret_at_two(&mut base, winui, focused);
        let at = centre(bounds(cx, "ec-arrow"));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        let (shown, has_focus) = text(cx, &edited);
        assert_eq!(
            (shown.as_str(), has_focus),
            ("Cinnamon", focused),
            "pressed"
        );
        assert_eq!(selected(cx, &edited), 2..2, "{focused}: pressed");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        for open in [Some(2), None] {
            assert_eq!(now(cx, &edited.opened).0, open, "{focused}");
            assert!(text(cx, &edited).1, "{focused}, the row {open:?}");
            assert_eq!(selected(cx, &edited), 0..8, "{focused}, the row {open:?}");
            cx.update(|_, cx| {
                edited
                    .input()
                    .update(cx, |input, cx| input.set_selected_range(2..2, cx));
            });
            if open.is_some() {
                cx.simulate_click(at, Modifiers::default());
                settle(cx);
            }
        }
    }
}

/// Gives the arrow of GNOME's editable one the focus by a press let go off
/// it, which opens nothing (GN-92.23).
fn on_the_arrow(cx: &mut VisualTestContext, edited: &Edited) {
    let arrow = bounds(cx, "ec-arrow");
    let off = arrow.center() + gpui::point(px(0.), px(200.));
    cx.simulate_mouse_move(arrow.center(), None, Modifiers::default());
    cx.simulate_mouse_down(arrow.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(off, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(off, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened).0, None, "let go off the arrow");
    assert!(arrow_has_focus(cx, edited), "the focus stays on the arrow");
}

fn arrow_has_focus(cx: &mut VisualTestContext, edited: &Edited) -> bool {
    let state = edited.opened.state();
    cx.update(|window, cx| state.read(cx).arrow_focus.is_focused(window))
}

/// GN-92.23, GN-92.26: on GNOME's closed editable one Alt+Down opens the
/// list from the text and from the arrow, Space and Return from the arrow
/// alone, Down and Up take the next word and the one before, nothing of it
/// selected, the caret at its start and the focus where it was, and F4 does
/// nothing. Every key but the text's own did nothing before.
#[gpui::test]
fn gnomes_editable_keys(base: &mut TestAppContext) {
    for arrow in [false, true] {
        for (key, opens) in [
            ("alt-down", true),
            ("space", arrow),
            ("enter", arrow),
            ("f4", false),
        ] {
            let mut base = base.clone();
            let (cx, edited) = caret_at_two(&mut base, gtk, true);
            if arrow {
                on_the_arrow(cx, &edited);
            }
            press(cx, key);
            let current = opens.then_some(0);
            let is = now(cx, &edited.opened).0;
            assert_eq!(is, current, "{key}, on the arrow: {arrow}");
        }
        for (key, chosen, word) in [("down", 3, "Dracula"), ("up", 1, "Breeze")] {
            let mut base = base.clone();
            let (cx, edited) = caret_at_two(&mut base, gtk, true);
            if arrow {
                on_the_arrow(cx, &edited);
            }
            press(cx, key);
            let case = format!("{key}, on the arrow: {arrow}");
            assert_eq!(now(cx, &edited.opened), (None, Some(chosen)), "{case}");
            assert_eq!(text(cx, &edited), (word.to_owned(), !arrow), "{case}");
            assert_eq!(arrow_has_focus(cx, &edited), arrow, "{case}");
            assert_eq!(selected(cx, &edited), 0..0, "{case}");
            let told = [vec![SharedString::from(word)]];
            assert_eq!(*edited.opened.log.borrow(), told, "{case}");
        }
    }
}

/// An editable one under GNOME's rules with the row `chosen` and its text, the
/// caret after the second letter, those of `off` disabled, and the focus in
/// its text or on its `arrow`.
fn word_at<'a>(
    cx: &'a mut TestAppContext,
    chosen: usize,
    off: &[usize],
    arrow: bool,
) -> (&'a mut VisualTestContext, Edited) {
    let (cx, edited) = caret_at_two(cx, gtk, true);
    let (state, input) = (edited.opened.state(), edited.input());
    let items: Vec<Item> = NAMES
        .iter()
        .enumerate()
        .map(|(ix, title)| Item {
            title: (*title).into(),
            off: off.contains(&ix),
        })
        .collect();
    let word = SharedString::from(NAMES[chosen]);
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.set_items(SearchableVec::new(items), window, cx);
            state.set_selected_value(&word, window, cx);
        });
        input.update(cx, |input, cx| {
            input.set_value(word, window, cx);
            input.set_selected_range(2..2, cx);
        });
    });
    settle(cx);
    if arrow {
        on_the_arrow(cx, &edited);
    }
    (cx, edited)
}

/// GN-92.31, GN-92.35: Down on GNOME's last enabled word and Up on the first
/// do nothing; Page Up takes the first enabled word and Page Down the last,
/// from the text and from the arrow, Home and End so on the arrow alone; Up
/// and Down pass disabled rows. A word taken has nothing selected and the
/// caret at its start, and the focus stays.
#[gpui::test]
fn gnomes_editable_keys_at_the_ends(base: &mut TestAppContext) {
    let off: &[usize] = &[0, 3, 10];
    let cases: [(usize, &[usize], &str, Option<usize>); 12] = [
        (10, &[], "down", None),
        (0, &[], "up", None),
        (9, off, "down", None),
        (1, off, "up", None),
        (2, off, "down", Some(4)),
        (4, off, "up", Some(2)),
        (3, off, "down", Some(4)),
        (4, &[], "pageup", Some(0)),
        (4, &[], "pagedown", Some(10)),
        (4, off, "pageup", Some(1)),
        (4, off, "pagedown", Some(9)),
        (0, &[], "pageup", None),
    ];
    let ends: [(usize, &[usize], &str, Option<usize>); 2] =
        [(4, &[], "home", Some(0)), (4, off, "end", Some(9))];
    for arrow in [false, true] {
        let ends = ends.iter().filter(|_| arrow);
        for (chosen, off, key, taken) in cases.iter().chain(ends) {
            let case = format!("{key} on {chosen}, off {off:?}, on the arrow: {arrow}");
            let mut base = base.clone();
            let (cx, edited) = word_at(&mut base, *chosen, off, arrow);
            press(cx, key);
            let row = taken.unwrap_or(*chosen);
            assert_eq!(now(cx, &edited.opened), (None, Some(row)), "{case}");
            assert_eq!(text(cx, &edited), (NAMES[row].into(), !arrow), "{case}");
            assert_eq!(arrow_has_focus(cx, &edited), arrow, "{case}");
            let caret = if taken.is_some() { 0..0 } else { 2..2 };
            assert_eq!(selected(cx, &edited), caret, "{case}");
            let told = taken.map(|row| vec![SharedString::from(NAMES[row])]);
            let log = edited.opened.log.borrow().clone();
            assert_eq!(log, Vec::from_iter(told), "{case}");
        }
    }
    for (key, caret) in [("home", 0..0), ("end", 10..10)] {
        let mut base = base.clone();
        let (cx, edited) = word_at(&mut base, 4, &[], false);
        press(cx, key);
        assert_eq!(now(cx, &edited.opened), (None, Some(4)), "{key}");
        assert_eq!(selected(cx, &edited), caret, "{key} in the text");
    }
}

/// GN-92.32: a text typed in GNOME's editable one, or taken out, is no row's,
/// a row's title too: Down takes the first word, then the second, Up the last
/// and the last but one. A text the application set is the row's of that
/// title.
#[gpui::test]
fn gnomes_editable_looks_up_no_typed_text(base: &mut TestAppContext) {
    for arrow in [false, true] {
        for typed in ["Xyz", "Elem", "Elementary", ""] {
            for (key, taken) in [("down", [0, 1]), ("up", [10, 9])] {
                let case = format!("{key} on {typed:?}, on the arrow: {arrow}");
                let mut base = base.clone();
                let (cx, edited) = word_at(&mut base, 4, &[], false);
                let input = edited.input();
                cx.update(|_, cx| {
                    input.update(cx, |input, cx| input.set_selected_range(0..10, cx));
                });
                match typed {
                    "" => press(cx, "backspace"),
                    typed => cx.simulate_input(typed),
                }
                settle(cx);
                assert_eq!(text(cx, &edited).0, typed, "{case}");
                assert_eq!(now(cx, &edited.opened).1, None, "{case}: typed");
                if arrow {
                    on_the_arrow(cx, &edited);
                }
                for row in taken {
                    press(cx, key);
                    assert_eq!(now(cx, &edited.opened), (None, Some(row)), "{case}");
                    assert_eq!(text(cx, &edited).0, NAMES[row], "{case}");
                    assert_eq!(selected(cx, &edited), 0..0, "{case}");
                }
                assert_eq!(arrow_has_focus(cx, &edited), arrow, "{case}");
            }
        }
    }
    let (cx, edited) = word_at(base, 4, &[], false);
    let input = edited.input();
    cx.update(|window, cx| {
        input.update(cx, |input, cx| input.set_value("Nord", window, cx));
    });
    press(cx, "down");
    assert_eq!(text(cx, &edited).0, "Oxygen", "the application's text");
}

/// GN-92.34: a press on GNOME's arrow drawn to where a row would stand and let
/// go there opens and takes nothing; drawn back onto the arrow it opens the
/// list at the release.
#[gpui::test]
fn a_press_drawn_from_gnomes_arrow_opens_at_its_release_alone(base: &mut TestAppContext) {
    for back in [false, true] {
        let mut base = base.clone();
        let (cx, edited) = word_at(&mut base, 2, &[], false);
        let arrow = centre(bounds(cx, "ec-arrow"));
        let row = arrow + gpui::point(px(-60.), px(90.));
        let held = Some(MouseButton::Left);
        cx.simulate_mouse_move(arrow, None, Modifiers::default());
        cx.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(row, held, Modifiers::default());
        settle(cx);
        assert_eq!(now(cx, &edited.opened), (None, Some(2)), "held");
        let at = if back { arrow } else { row };
        cx.simulate_mouse_move(at, held, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        let current = back.then_some(0);
        assert_eq!(now(cx, &edited.opened), (current, Some(2)), "back: {back}");
        assert_eq!(text(cx, &edited).0, "Cinnamon", "back: {back}");
        assert_eq!(arrow_has_focus(cx, &edited), !back, "back: {back}");
    }
}

/// GN-92.33: in GNOME's text Space is a letter, and the typed text then no
/// row's, and Enter changes nothing; neither opens the list.
#[gpui::test]
fn gnomes_editable_text_keeps_space_and_enter(cx: &mut TestAppContext) {
    let (cx, edited) = word_at(cx, 2, &[], false);
    press(cx, "enter");
    assert_eq!(now(cx, &edited.opened), (None, Some(2)), "Enter");
    assert_eq!(selected(cx, &edited), 2..2, "Enter");
    cx.simulate_keystrokes("space");
    settle(cx);
    assert_eq!(text(cx, &edited).0, "Ci nnamon");
    assert_eq!(now(cx, &edited.opened), (None, None), "Space");
}

/// GN-92.35: GNOME's editable one opens on its first enabled row, steps over
/// the disabled ones and stops at the last enabled one.
#[gpui::test]
fn gnomes_editable_list_steps_over_disabled_rows(cx: &mut TestAppContext) {
    let (cx, edited) = word_at(cx, 2, &[0, 2, 10], true);
    press(cx, "space");
    for (key, row) in [
        ("", 1),
        ("down", 3),
        ("up", 1),
        ("up", 1),
        ("end", 9),
        ("down", 9),
    ] {
        if !key.is_empty() {
            press(cx, key);
        }
        assert_eq!(now(cx, &edited.opened).0, Some(row), "{key:?}");
    }
}

/// GN-92.26: the arrow of GNOME's editable one is the Tab stop after its
/// text.
#[gpui::test]
fn gnomes_editable_arrow_is_a_tab_stop(cx: &mut TestAppContext) {
    let (cx, edited) = caret_at_two(cx, gtk, true);
    focus_next(cx);
    settle(cx);
    assert!(arrow_has_focus(cx, &edited));
}

/// GN-92.24, GN-92.25: a press beside GNOME's open editable one, on its
/// arrow or its text or elsewhere, closes the list at once, the focus in the
/// text and all of it selected, and its release neither moves the caret nor
/// opens the list again.
#[gpui::test]
fn gnomes_editable_list_closes_at_the_press(base: &mut TestAppContext) {
    for beside in ["the arrow", "the text", "nothing"] {
        let mut base = base.clone();
        let (cx, edited) = caret_at_two(&mut base, gtk, true);
        let (arrow, field) = (bounds(cx, "ec-arrow"), bounds(cx, "ec"));
        cx.simulate_click(arrow.center(), Modifiers::default());
        settle(cx);
        assert_eq!(now(cx, &edited.opened).0, Some(0), "precondition");
        let at = match beside {
            "the arrow" => arrow.center(),
            "the text" => gpui::point(field.left() + px(20.), field.center().y),
            _ => gpui::point(field.right() + px(20.), field.center().y),
        };
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        settle(cx);
        for step in ["pressed", "released"] {
            let case = format!("{beside}, {step}");
            assert_eq!(now(cx, &edited.opened), (None, Some(2)), "{case}");
            assert_eq!(text(cx, &edited), ("Cinnamon".into(), true), "{case}");
            assert_eq!(selected(cx, &edited), 0..8, "{case}");
            if step == "pressed" {
                cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
                settle(cx);
            }
        }
    }
}

/// Beside GNOME's open editable one the left button's press closes the list
/// and reaches nothing else, as GN-92.25 has it; another button's closes it
/// and goes on.
#[gpui::test]
fn another_buttons_press_beside_gnomes_editable_list_goes_on(base: &mut TestAppContext) {
    for (button, goes_on) in [
        (MouseButton::Left, false),
        (MouseButton::Right, true),
        (MouseButton::Middle, true),
    ] {
        let mut base = base.clone();
        let (cx, edited) = caret_at_two(&mut base, gtk, true);
        press(cx, "alt-down");
        assert_eq!(now(cx, &edited.opened).0, Some(0), "precondition");
        let field = bounds(cx, "ec");
        let position = gpui::point(field.right() + px(20.), field.center().y);
        cx.simulate_mouse_move(position, None, Modifiers::default());
        let result = cx.update(|window, cx| {
            let event = gpui::MouseDownEvent {
                button,
                position,
                click_count: 1,
                ..Default::default()
            };
            window.dispatch_event(gpui::PlatformInput::MouseDown(event), cx)
        });
        settle(cx);
        assert_eq!(result.propagate, goes_on, "{button:?}");
        assert_eq!(result.default_prevented, !goes_on, "{button:?}");
        assert_eq!(now(cx, &edited.opened), (None, Some(2)), "{button:?}");
        assert_eq!(text(cx, &edited), ("Cinnamon".into(), true), "{button:?}");
        assert_eq!(selected(cx, &edited), 0..8, "{button:?}");
    }
}

/// GN-83.6: in adwaita's plain list the pointer's row alone has the hover
/// fill, one the keys went to has none.
#[gpui::test]
fn gnomes_plain_list_fills_the_pointers_row_alone(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let hover = fill_of(&r.combo_box.item(WidgetState::HOVER | WidgetState::SELECTED));
    let setup = Setup {
        preset: Preset::Adwaita,
        ..Setup::kde()
    };
    let (cx, opened) = drop_window(cx, setup);
    settle(cx);
    focus_next(cx);
    settle(cx);
    let is_filled = |cx: &mut VisualTestContext, row: &'static str| {
        let row = bounds(cx, row);
        filled(cx, row)
            .is_some_and(|quad| quad.background.as_solid().is_some_and(|c| same(c, hover)))
    };
    press(cx, "space");
    press(cx, "down");
    press(cx, "down");
    assert_eq!(now(cx, &opened).0, Some(2), "precondition");
    for name in ["native-drop-row-0-0", "native-drop-row-0-2"] {
        assert!(!is_filled(cx, name), "{name}, by the keys");
    }
    let at = centre(bounds(cx, "native-drop-row-0-1"));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    settle(cx);
    assert!(is_filled(cx, "native-drop-row-0-1"), "under the pointer");
    press(cx, "down");
    for name in ["native-drop-row-0-1", "native-drop-row-0-2"] {
        assert!(!is_filled(cx, name), "{name}, by the keys again");
    }
}

/// GN-92.29: a row of GNOME's editable one is taken, and the list closes, at
/// the press.
#[gpui::test]
fn gnomes_editable_row_is_taken_at_the_press(cx: &mut TestAppContext) {
    let (cx, edited) = caret_at_two(cx, gtk, true);
    let at = centre(bounds(cx, "ec-arrow"));
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
    let row = centre(bounds(cx, "native-drop-row-0-3"));
    cx.simulate_mouse_move(row, None, Modifiers::default());
    cx.simulate_mouse_down(row, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened), (None, Some(3)));
    assert_eq!(text(cx, &edited), ("Dracula".into(), true));
    assert_eq!(selected(cx, &edited), 0..7);
    cx.simulate_mouse_up(row, MouseButton::Left, Modifiers::default());
    settle(cx);
    let told = [vec![SharedString::from("Dracula")]];
    assert_eq!(*edited.opened.log.borrow(), told, "told once");
}

/// GN-92.27: GNOME's editable one opens with its first row lit, though
/// another is chosen; once the text is not the chosen row's no row is
/// chosen, and nobody is told.
#[gpui::test]
fn gnomes_editable_first_row_is_lit(cx: &mut TestAppContext) {
    let (cx, edited) = caret_at_two(cx, gtk, true);
    press(cx, "alt-down");
    assert!(lit(cx, "native-drop-row-0-0"), "the first row");
    assert!(!lit(cx, "native-drop-row-0-2"), "the chosen one");
    press(cx, "escape");
    assert_eq!(now(cx, &edited.opened).1, Some(2), "precondition");
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(text(cx, &edited).0, "x", "all of it was selected");
    assert_eq!(now(cx, &edited.opened).1, None, "typed");
    assert!(edited.opened.log.borrow().is_empty(), "not told");
}

/// GN-92.28: under adwaita the ring stands round the text's part of an
/// editable one while the text has the focus, round the arrow's while the
/// arrow has it after a key, and round neither after a press on the arrow or
/// while the list is open.
#[gpui::test]
fn gnomes_editable_rings_the_part_with_the_focus(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (cx, edited) = edit_window_under(cx, &r);
    activate(cx);
    settle(cx);
    let ring = |cx: &mut VisualTestContext| {
        cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
            .map(|ring| [ring.left(), ring.right()].map(f32::from))
    };
    let field = bounds(cx, "ec");
    let [left, right] = [field.left(), field.right()].map(f32::from);
    let near = |ring: Option<[f32; 2]>, [from, to]: [f32; 2]| {
        ring.is_some_and(|[a, b]| (a - from).abs() < 0.6 && (b - to).abs() < 0.6)
    };
    on_the_arrow(cx, &edited);
    assert_eq!(ring(cx), None, "a press gives the arrow no ring");
    let input = edited.input();
    cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
    settle(cx);
    let seen = ring(cx);
    assert!(near(seen, [left, right - 36.]), "the text's: {seen:?}");
    cx.simulate_keystrokes("tab");
    focus_arrow_by_key(cx, &edited);
    let seen = ring(cx);
    assert!(near(seen, [right - 36., right]), "the arrow's: {seen:?}");
    press(cx, "alt-down");
    assert!(now(cx, &edited.opened).0.is_some(), "precondition");
    assert_eq!(ring(cx), None, "none while the list is open");
}

/// Gives the arrow the focus after a key press, where Tab has not.
fn focus_arrow_by_key(cx: &mut VisualTestContext, edited: &Edited) {
    let arrow = edited.opened.state();
    cx.update(|window, cx| {
        let arrow = arrow.read(cx).arrow_focus.clone();
        arrow.focus(window, cx);
    });
    settle(cx);
}

/// GN-92.28 read from right to left, where the arrow lies at the left: the
/// text's ring stands from its right edge to the field's, the arrow's from
/// the field's left edge to its own.
#[gpui::test]
fn gnomes_editable_rings_are_mirrored_from_right_to_left(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    let ctx = ThemeContext::light().with_direction(native_theme::Direction::Rtl);
    let r = preset_resolved(Preset::Adwaita, &ctx);
    let (cx, edited) = edit_window_under(cx, &r);
    cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    activate(cx);
    settle(cx);
    let field = bounds(cx, "ec");
    let [left, right] = [field.left(), field.right()].map(f32::from);
    let input = edited.input();
    cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
    settle(cx);
    let stands = |cx: &mut VisualTestContext, [from, to]: [f32; 2]| {
        let ring = cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR);
        ring.is_some_and(|ring| {
            let [a, b] = [ring.left(), ring.right()].map(f32::from);
            (a - from).abs() < 0.6 && (b - to).abs() < 0.6
        })
    };
    assert!(stands(cx, [left + 36., right]), "the text's");
    cx.simulate_keystrokes("tab");
    focus_arrow_by_key(cx, &edited);
    assert!(stands(cx, [left, left + 36.]), "the arrow's");
}

/// GN-92.28: a press on GNOME's arrow gives it its ring where a key was the
/// input before, however the pointer moved since, and none where a button was.
#[gpui::test]
fn a_press_after_a_key_rings_gnomes_arrow(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let (cx, edited) = edit_window_under(cx, &r);
    activate(cx);
    settle(cx);
    let input = edited.input();
    let rung = |cx: &mut VisualTestContext| {
        let arrow = bounds(cx, "ec-arrow");
        cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR)
            .is_some_and(|ring| (ring.left() - arrow.left()).abs() < px(0.6))
    };
    for (key, expected) in [(Some("end"), true), (None, false), (Some("left"), true)] {
        cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
        settle(cx);
        if let Some(key) = key {
            press(cx, key);
        }
        on_the_arrow(cx, &edited);
        assert_eq!(rung(cx), expected, "after the key {key:?}");
    }
}

/// In adwaita's high contrast the field's outline lies under the text's ring:
/// its frame paints the line before what it holds.
#[cfg(not(feature = "gpui-fast"))]
#[gpui::test]
fn gnomes_editable_ring_lies_over_the_outline(cx: &mut TestAppContext) {
    let ctx = ThemeContext::light().with_contrast(native_theme::Contrast::High);
    let r = preset_resolved(Preset::Adwaita, &ctx);
    let (cx, edited) = edit_window_under(cx, &r);
    activate(cx);
    let input = edited.input();
    cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
    settle(cx);
    let field = bounds(cx, "ec");
    let ring = cx.debug_bounds(crate::widgets::FOCUS_RING_SELECTOR);
    let ring = ring.expect("the text's ring");
    let place = |cx: &mut VisualTestContext, b: Bounds<Pixels>| {
        cx.update(|window, _| {
            let b = b.scale(window.scale_factor());
            let near = |x: gpui::ScaledPixels, y: gpui::ScaledPixels| (x.0 - y.0).abs() < 0.01;
            scene_quads(window).into_iter().rposition(|quad| {
                near(quad.bounds.left(), b.left())
                    && near(quad.bounds.right(), b.right())
                    && near(quad.bounds.top(), b.top())
                    && quad.border_widths.top.0 > 0.0
            })
        })
    };
    let (line, ring) = (place(cx, field), place(cx, ring));
    assert!(line.is_some() && line < ring, "{line:?}, {ring:?}");
}

/// The frame of an editable one, the box behind its arrow and the ring round
/// it have the corners a theme states for `combo_box.edit_field`, else
/// `combo_box.field`'s, the box at the field's end alone. Without them read
/// the frame's are `input.field`'s, the box is square and the ring follows
/// the frame's.
#[gpui::test]
fn an_editable_ones_corners_are_its_own(cx: &mut TestAppContext) {
    for of_the_plain in [false, true] {
        corners_of_an_editable_one(cx, of_the_plain);
    }
}

/// [`an_editable_ones_corners_are_its_own`], its corners stated for
/// `combo_box.edit_field` beside others for `combo_box.field`, or for
/// `combo_box.field` alone.
fn corners_of_an_editable_one(cx: &mut TestAppContext, of_the_plain: bool) {
    use native_theme::{
        Color, ComboBoxRule, Corners, FocusIndicator, FocusKind, FocusTrigger, Paint, PartPatch,
        Stroke, ThemePatch,
    };
    let behind = Color::new(0.8, 0.1, 0.1, 1.0);
    let ring = Color::new(0.1, 0.2, 0.9, 1.0);
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.combo_box.edit_focus = Some(FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, ring),
        Stroke::None,
        0.0,
        None,
        Some(FocusTrigger::Always),
    ));
    let round = |radius: f32| PartPatch::new().corners(Corners::uniform(radius));
    let fields = if of_the_plain {
        ComboBoxRule::new().field(round(11.0))
    } else {
        ComboBoxRule::new()
            .field(round(2.0))
            .edit_field(round(11.0))
    };
    r.apply_patch(
        &ThemePatch::new().combo_box(
            fields.edit_arrow_button(
                PartPatch::new()
                    .fill(Paint::Solid(behind))
                    .min_size([Some(24.0), None])
                    .max_size([Some(24.0), None]),
            ),
        ),
    );
    let field = r.input.field(WidgetState::NONE).corners;
    assert_ne!(field, Corners::uniform(11.0), "precondition");
    let (cx, edited) = edit_window_under(cx, &r);
    activate(cx);
    let input = edited.input();
    cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
    settle(cx);
    let radii = |cx: &mut VisualTestContext, pick: &dyn Fn(&gpui::Quad) -> bool| {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let quad = scene_quads(window).into_iter().rfind(|quad| pick(quad));
            let radii = quad.expect("the quad is drawn").corner_radii;
            [
                radii.top_left,
                radii.top_right,
                radii.bottom_right,
                radii.bottom_left,
            ]
            .map(|radius| radius.0 / scale)
        })
    };
    let place = bounds(cx, "ec");
    let scale = cx.update(|window, _| window.scale_factor());
    let place = place.scale(scale);
    let fill = fill_of(&r.input.field(WidgetState::FOCUSED));
    let frame = radii(cx, &|quad| {
        (quad.bounds.size.width.0 - place.size.width.0).abs() <= 2.0 * scale
            && quad.background.as_solid().is_some_and(|c| same(c, fill))
    });
    // Breeze's fill ends under its line.
    assert!(
        frame.iter().all(|radius| (radius - 11.0).abs() <= 1.0),
        "the frame: {frame:?}"
    );
    let arrow = radii(cx, &|quad| {
        let drawn = quad.background.as_solid();
        drawn.is_some_and(|c| same(c, crate::to_hsla(behind)))
    });
    assert_eq!(arrow, [0.0, 11.0, 11.0, 0.0], "the box behind the arrow");
    let round = radii(cx, &|quad| {
        quad.border_widths.top.0 > 0.0 && same(quad.border_color, crate::to_hsla(ring))
    });
    assert_eq!(round, [13.0; 4], "the ring, 2 out");
}

/// GN-94.1: the box behind an editable one's arrow has a line on the side of
/// the text alone where `combo_box.edit_arrow_button` states it there, as high
/// as the box and over its fill. A line taken for one round the box would lie
/// on its other sides too, or nowhere.
#[gpui::test]
fn an_editable_arrows_line_lies_on_the_texts_side(cx: &mut TestAppContext) {
    use native_theme::{
        Color, ComboBoxRule, Corners, Paint, PartPatch, Stroke, StrokeAlign, StrokeSide, ThemePatch,
    };
    let [behind, line] = [0.8, 0.2].map(|red| Color::new(red, 0.1, 0.1, 1.0));
    let left = StrokeSide {
        width: 1.0,
        paint: Paint::Solid(line),
    };
    let none = StrokeSide::default;
    let sides = Stroke::sides(none(), none(), none(), left, StrokeAlign::Inside);
    let part = PartPatch::new()
        .fill(Paint::Solid(behind))
        .stroke(sides)
        .corners(Corners::uniform(0.0))
        .min_size([Some(24.0), None])
        .max_size([Some(24.0), None]);
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(&ThemePatch::new().combo_box(ComboBoxRule::new().edit_arrow_button(part)));
    let (cx, _) = edit_window_under(cx, &r);
    settle(cx);
    let places = |cx: &mut VisualTestContext, colour| {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            scene_quads(window)
                .into_iter()
                .filter(|quad| {
                    let drawn = quad.background.as_solid();
                    drawn.is_some_and(|c| same(c, crate::to_hsla(colour)))
                })
                .map(|quad| {
                    let (at, size) = (quad.bounds.origin, quad.bounds.size);
                    [at.x.0, at.y.0, size.width.0, size.height.0].map(|side| side / scale)
                })
                .collect::<Vec<_>>()
        })
    };
    let fill = places(cx, behind);
    assert_eq!(fill.len(), 1, "one box: {fill:?}");
    for [x, y, width, height] in fill {
        assert_eq!(width, 24.0, "precondition");
        assert_eq!(places(cx, line), [[x, y, 1.0, height]]);
    }
}

/// GN-92.28: behind the arrow of adwaita's editable one there is nothing at
/// rest, its stated fill under the pointer, and the pressed one from the press
/// for as long as the list is open, wherever the pointer is.
#[gpui::test]
fn gnomes_editable_arrow_has_its_fills(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let fill = |state| fill_of(&r.combo_box.edit_arrow_button(state));
    let hover = fill(WidgetState::HOVER);
    let pressed = fill(WidgetState::HOVER | WidgetState::PRESSED);
    let open = fill(WidgetState::OPEN);
    assert!(
        !same(hover, pressed) && same(pressed, open),
        "precondition: {hover:?}, {pressed:?}, {open:?}"
    );
    let (cx, edited) = edit_window_under(cx, &r);
    activate(cx);
    settle(cx);
    let field = bounds(cx, "ec");
    let place = Bounds::from_corners(
        gpui::point(field.right() - px(36.), field.top()),
        field.bottom_right(),
    );
    let drawn = |cx: &mut VisualTestContext, colour| {
        filled(cx, place)
            .is_some_and(|quad| quad.background.as_solid().is_some_and(|c| same(c, colour)))
    };
    let arrow = centre(bounds(cx, "ec-arrow"));
    let away = gpui::point(field.right() + px(40.), field.center().y);
    cx.simulate_mouse_move(away, None, Modifiers::default());
    settle(cx);
    assert!(!drawn(cx, hover) && !drawn(cx, pressed), "at rest");
    cx.simulate_mouse_move(arrow, None, Modifiers::default());
    settle(cx);
    assert!(drawn(cx, hover), "under the pointer");
    cx.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert!(drawn(cx, pressed), "pressed");
    cx.simulate_mouse_up(arrow, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(now(cx, &edited.opened).0, Some(0), "precondition");
    assert!(drawn(cx, open), "open");
    cx.simulate_mouse_move(away, None, Modifiers::default());
    settle(cx);
    assert!(drawn(cx, open), "open, the pointer gone");
    press(cx, "escape");
    assert!(!drawn(cx, open), "closed");
}

/// The fills behind the arrow of adwaita's editable one change by the
/// transition the theme states for them (GN-73, 200 ms): halfway a part of
/// the next one, whole at its end, the press from the hovered fill on.
#[gpui::test]
fn gnomes_editable_arrow_fades(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let part = |state| r.combo_box.edit_arrow_button(state);
    let ms = part(WidgetState::HOVER).transition.map(|t| t.duration_ms);
    assert_eq!(ms, Some(200), "precondition");
    let hover = fill_of(&part(WidgetState::HOVER));
    let pressed = fill_of(&part(WidgetState::HOVER | WidgetState::PRESSED));
    let (cx, _edited) = edit_window_under(cx, &r);
    activate(cx);
    settle(cx);
    let field = bounds(cx, "ec");
    let place = Bounds::from_corners(
        gpui::point(field.right() - px(36.), field.top()),
        field.bottom_right(),
    );
    let alpha = |cx: &mut VisualTestContext| {
        filled(cx, place)
            .and_then(|quad| quad.background.as_solid())
            .map(|colour| colour.a)
    };
    let half = |cx: &mut VisualTestContext| {
        redraw(cx);
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(cx);
        alpha(cx)
    };
    let arrow = centre(bounds(cx, "ec-arrow"));
    let away = gpui::point(field.right() + px(40.), field.center().y);
    cx.simulate_mouse_move(away, None, Modifiers::default());
    settle(cx);

    cx.simulate_mouse_move(arrow, None, Modifiers::default());
    let halfway = half(cx).expect("drawn halfway");
    assert!(0.0 < halfway && halfway < hover.a, "{halfway}, {hover:?}");
    settle(cx);
    let whole = |found: Option<f32>, fill: Hsla| found.is_some_and(|a| (a - fill.a).abs() < 1e-3);
    assert!(whole(alpha(cx), hover), "hovered");

    cx.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::default());
    let halfway = half(cx).expect("drawn halfway");
    assert!(
        hover.a < halfway && halfway < pressed.a,
        "{hover:?}, {halfway}, {pressed:?}"
    );
    settle(cx);
    assert!(whole(alpha(cx), pressed), "pressed");
}

/// W-129: windows-11 draws nothing behind the arrow of its editable one at
/// rest, and under the pointer a box 30 wide, 4 from the field's top, end
/// and bottom, which a press fills otherwise; the pointer on the text brings
/// none.
#[gpui::test]
fn windowss_editable_arrow_has_its_box(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    let fill = |state| fill_of(&r.combo_box.edit_arrow_button(state));
    let hover = fill(WidgetState::HOVER);
    let pressed = fill(WidgetState::HOVER | WidgetState::PRESSED);
    let (cx, _edited) = edit_window_under(cx, &r);
    activate(cx);
    settle(cx);
    let field = bounds(cx, "ec");
    let place = Bounds::from_corners(
        gpui::point(field.right() - px(34.), field.top() + px(4.)),
        gpui::point(field.right() - px(4.), field.bottom() - px(4.)),
    );
    let drawn = |cx: &mut VisualTestContext, colour| {
        filled(cx, place)
            .is_some_and(|quad| quad.background.as_solid().is_some_and(|c| same(c, colour)))
    };
    let arrow = centre(bounds(cx, "ec-arrow"));
    let on_text = gpui::point(field.left() + px(20.), field.center().y);
    cx.simulate_mouse_move(on_text, None, Modifiers::default());
    settle(cx);
    assert!(!drawn(cx, hover), "the pointer on the text");
    cx.simulate_mouse_move(arrow, None, Modifiers::default());
    settle(cx);
    assert!(drawn(cx, hover), "the pointer on the arrow");
    cx.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert!(drawn(cx, pressed), "pressed");
}

/// F2I-5.2: Down alone opens macOS's editable one, Alt+Down and a letter do
/// not, and no key chooses a row; under a silent theme no key does anything
/// but the text's.
#[gpui::test]
fn the_editable_keys_are_the_toolkits(base: &mut TestAppContext) {
    for toolkit in [Some(APPKIT), None] {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        r.combo_box.interaction = toolkit;
        let mut base = base.clone();
        let (cx, edited) = edit_window_under(&mut base, &r);
        settle(cx);
        let input = edited.input();
        cx.update(|window, cx| input.read(cx).focus_handle(cx).focus(window, cx));
        settle(cx);
        for key in ["alt-down", "f4", "up", "pagedown"] {
            press(cx, key);
            assert_eq!(
                now(cx, &edited.opened),
                (None, Some(0)),
                "{toolkit:?}: {key}"
            );
        }
        press(cx, "down");
        let current = (toolkit == Some(APPKIT)).then_some(0);
        assert_eq!(
            now(cx, &edited.opened),
            (current, Some(0)),
            "{toolkit:?}: Down"
        );
        assert!(edited.opened.log.borrow().is_empty(), "{toolkit:?}");
    }
}
