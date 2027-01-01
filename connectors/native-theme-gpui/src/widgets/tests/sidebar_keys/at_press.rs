//! When a press chooses its item: as the theme states it
//! (`sidebar.selects_at_press`), before the toolkit's own moment.

use super::*;

/// The held item is chosen at the press or not before the release over it,
/// told once; let go on another item, one that waited is not chosen.
/// Without the theme's word each would end as its `None` does.
#[gpui::test]
fn a_side_bar_chooses_when_the_theme_says(base: &mut TestAppContext) {
    let qt = SidebarInteraction::KPageView;
    for (toolkit, stated, at_press) in [
        (qt, None, false),
        (qt, Some(true), true),
        (qt, Some(false), false),
        (GTK, None, false),
        (GTK, Some(true), true),
        (GTK, Some(false), false),
        (APPKIT, None, true),
        (APPKIT, Some(true), true),
        (APPKIT, Some(false), false),
        (WINUI, None, false),
        (WINUI, Some(true), true),
        (WINUI, Some(false), false),
    ] {
        let mut base = base.clone();
        let (cx, choice) = side_window(&mut base, 0, |r| {
            r.sidebar.interaction = Some(toolkit);
            r.sidebar.selects_at_press = stated;
        });
        chooses(cx, &choice, at_press, &format!("{toolkit:?}, {stated:?}"));
    }
}

/// MAC-57.22: macOS 27 chooses at the release, macOS 26 at the press.
#[gpui::test]
fn macos_27s_side_bar_chooses_at_the_release(base: &mut TestAppContext) {
    for (preset, at_press) in [(Preset::MacosTahoe, true), (Preset::MacosGoldenGate, false)] {
        let mut base = base.clone();
        let (cx, choice) = side_window(&mut base, 0, |r| {
            r.sidebar = preset_resolved(preset, &ThemeContext::light()).sidebar;
        });
        chooses(cx, &choice, at_press, &format!("{preset:?}"));
    }
}

/// Item 2 pressed and let go over itself, then item 1 pressed and let go
/// over item 2, item 0 chosen before.
fn chooses(cx: &mut VisualTestContext, choice: &Choice, at_press: bool, what: &str) {
    let [other, on] = [1, 2].map(|ix: usize| centre(bounds(cx, ITEMS[ix])));
    let left = MouseButton::Left;
    let held = if at_press { 2 } else { 0 };
    cx.simulate_mouse_move(on, None, Modifiers::none());
    cx.simulate_mouse_down(on, left, Modifiers::none());
    redraw(cx);
    assert_eq!(choice.at.get(), Some(held), "{what}: held");
    cx.simulate_mouse_up(on, left, Modifiers::none());
    redraw(cx);
    assert_eq!(choice.at.get(), Some(2), "{what}: released");
    assert_eq!(choice.told.get(), 1, "{what}: told once");
    cx.simulate_mouse_move(other, None, Modifiers::none());
    cx.simulate_mouse_down(other, left, Modifiers::none());
    redraw(cx);
    cx.simulate_mouse_move(on, left, Modifiers::none());
    cx.simulate_mouse_up(on, left, Modifiers::none());
    redraw(cx);
    let want = if at_press { 1 } else { 2 };
    assert_eq!(choice.at.get(), Some(want), "{what}: let go elsewhere");
}
