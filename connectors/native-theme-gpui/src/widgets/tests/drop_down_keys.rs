//! The keys and presses of a drop-down, plain and editable, under GNOME's
//! and macOS's `combo_box.interaction`, from gnome-rows.md and
//! macos-rows.md.

use gpui::MouseButton;
use native_theme::{ComboBoxInteraction, ResolvedTheme};

use super::*;

const GTK: ComboBoxInteraction = ComboBoxInteraction::GtkDropDown;
const APPKIT: ComboBoxInteraction = ComboBoxInteraction::NsPopUpButton;

fn gtk(r: &mut ResolvedTheme) {
    r.combo_box.interaction = Some(GTK);
    r.combo_box.list_enter_reaches_parent = None;
}

fn appkit(r: &mut ResolvedTheme) {
    r.combo_box.interaction = Some(APPKIT);
    r.combo_box.list_enter_reaches_parent = None;
}

/// A drop-down of [`NAMES`] under `toolkit`, "Elementary" (4) chosen,
/// focused.
fn focused(
    cx: &mut TestAppContext,
    toolkit: ComboBoxInteraction,
) -> (&mut VisualTestContext, Opened) {
    let setup = Setup {
        chosen: Some(4),
        edit: if toolkit == GTK { gtk } else { appkit },
        ..Setup::kde()
    };
    let (cx, opened) = drop_window(cx, setup);
    settle(cx);
    focus_next(cx);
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

/// Every key a row measured, and the open list's that none did, as
/// gpui-component's. Under `QComboBox`'s rules the closed keys would choose
/// other rows, and Enter open nothing.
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
    (GTK, &["space", "down"], Some(1), 4, "not measured"),
    (GTK, &["space", "end", "down"], Some(10), 4, "not round"),
    (GTK, &["space", "f"], Some(0), 4, "no letters measured"),
    (GTK, &["space", "escape"], None, 4, "not measured"),
    (GTK, &["space", "down", "enter"], None, 1, "not measured"),
    (APPKIT, &["space"], Some(4), 4, "F2I-5.1, MENUS-5.1"),
    (APPKIT, &["down"], Some(4), 4, "F2I-5.1"),
    (APPKIT, &["alt-down"], Some(4), 4, "F2I-5.1"),
    (APPKIT, &["n"], None, 4, "F2I-5.1: letters do nothing"),
    (APPKIT, &["up"], None, 4, "not measured"),
    (APPKIT, &["f4"], None, 4, "not measured"),
    (APPKIT, &["down", "down"], Some(5), 4, "F2I-11.1"),
    (APPKIT, &["down", "end", "down"], Some(10), 4, "F2I-11.1"),
    (APPKIT, &["down", "n"], Some(8), 4, "F2I-11.2"),
    (APPKIT, &["down", "escape"], None, 4, "F2I-5"),
    (APPKIT, &["down", "n", "enter"], None, 8, "not measured"),
];

#[gpui::test]
fn a_drop_downs_keys_are_its_toolkits(base: &mut TestAppContext) {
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

/// GN-83.6: GNOME's opens at the button's release; MENUS-5.1: macOS's at its
/// press, and the release leaves it open. Were the press not taken for
/// macOS's, the list would open at the release as GNOME's.
#[gpui::test]
fn the_button_opens_the_list_as_the_toolkit_does(base: &mut TestAppContext) {
    for toolkit in [GTK, APPKIT] {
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

/// F2I-5.2: Down alone opens macOS's editable one, Alt+Down and a letter do
/// not, and no key chooses a row; under GNOME's rules, which know no such
/// control, and a silent theme no key does anything but the text's.
#[gpui::test]
fn the_editable_keys_are_the_toolkits(base: &mut TestAppContext) {
    for toolkit in [Some(APPKIT), Some(GTK), None] {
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
