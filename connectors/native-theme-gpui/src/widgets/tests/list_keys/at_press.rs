//! When a press chooses its row: as the theme states it
//! (`list.selects_at_press`), before the toolkit's own moment.

use super::*;

const QT: ListInteraction = ListInteraction::QtItemView;

/// Whose list, the moment the theme states, and whether the press chooses.
const MOMENTS: &[(ListInteraction, Option<bool>, bool)] = &[
    (QT, None, true),
    (QT, Some(true), true),
    (QT, Some(false), false),
    (GTK, None, false),
    (GTK, Some(true), true),
    (GTK, Some(false), false),
    (APPKIT, None, true),
    (APPKIT, Some(true), true),
    (APPKIT, Some(false), false),
    (WINUI, None, false),
    (WINUI, Some(true), true),
    (WINUI, Some(false), false),
];

/// The held row is chosen at the press or not at all before the release over
/// it, which chooses it in both; let go on another row, a row that waited is
/// not chosen. Without the theme's word each row of a toolkit would end as
/// its `None` does.
#[gpui::test]
fn a_list_chooses_when_the_theme_says(base: &mut TestAppContext) {
    for &(toolkit, stated, at_press) in MOMENTS {
        let what = format!("{toolkit:?}, {stated:?}");
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list.interaction = Some(toolkit);
            r.list.selects_at_press = stated;
        });
        click(cx, 1, Modifiers::none(), true);
        click(cx, 3, Modifiers::none(), false);
        let held = if at_press { 3 } else { 1 };
        assert_eq!(rows_of(cx, &list).1, [held], "{what}: held");
        let [on, off] = [3, 5].map(|row: usize| centre(bounds(cx, NAMES[row])));
        cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        assert_eq!(rows_of(cx, &list).1, [3], "{what}: released");
        click(cx, 2, Modifiers::none(), false);
        cx.simulate_mouse_up(off, MouseButton::Left, Modifiers::none());
        let left = if at_press { 2 } else { 3 };
        assert_eq!(rows_of(cx, &list).1, [left], "{what}: let go elsewhere");
    }
}

/// The focus still comes at the press where the theme says so, though the
/// row waits for the release; without that the press would leave it beside
/// the list.
#[gpui::test]
fn a_waiting_press_gives_the_focus(base: &mut TestAppContext) {
    let (cx, list) = list_window(base, SelectionMode::Single, |r| {
        r.list.interaction = Some(APPKIT);
        r.list.selects_at_press = Some(false);
        r.list.takes_focus_at_press = Some(true);
    });
    cx.update(|window, cx| list.other.focus(window, cx));
    redraw(cx);
    click(cx, 2, Modifiers::none(), false);
    assert!(!cx.update(|window, _| list.other.is_focused(window)));
    assert_eq!(rows_of(cx, &list).1, [] as [usize; 0]);
}

/// MAC-57.22: macOS 27 draws the held row as at rest and chooses it at the
/// release, macOS 26 at the press.
#[gpui::test]
fn macos_27_chooses_at_the_release(base: &mut TestAppContext) {
    for (preset, held) in [(Preset::MacosTahoe, 3), (Preset::MacosGoldenGate, 1)] {
        let mut base = base.clone();
        let (cx, list) = list_window(&mut base, SelectionMode::Single, |r| {
            r.list = preset_resolved(preset, &ThemeContext::light()).list;
        });
        click(cx, 1, Modifiers::none(), true);
        click(cx, 3, Modifiers::none(), false);
        assert_eq!(rows_of(cx, &list).1, [held], "{preset:?}: held");
        let on = centre(bounds(cx, NAMES[3]));
        cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        assert_eq!(rows_of(cx, &list).1, [3], "{preset:?}: released");
    }
}

/// A tree's rows wait, or do not, as a list's.
#[gpui::test]
fn a_tree_chooses_when_the_theme_says(base: &mut TestAppContext) {
    for &(toolkit, stated, at_press) in MOMENTS {
        let what = format!("{toolkit:?}, {stated:?}");
        let mut base = base.clone();
        let (cx, (_, selection)) = outline_window_with(&mut base, |r| {
            r.list.interaction = Some(toolkit);
            r.list.selects_at_press = stated;
        });
        let rows = |cx: &mut VisualTestContext| {
            redraw(cx);
            cx.update(|_, cx| selection.read(cx).rows().rows())
        };
        assert_eq!(rows(cx), [0], "precondition: {what}");
        let at = centre(bounds(cx, "outline-row-1"));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        let held = usize::from(at_press);
        assert_eq!(rows(cx), [held], "{what}: held");
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        assert_eq!(rows(cx), [1], "{what}: released");
    }
}
