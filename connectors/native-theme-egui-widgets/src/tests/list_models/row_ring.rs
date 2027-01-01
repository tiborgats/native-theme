//! The focus ring of a list where the theme states it on the row (`list.row`), as GTK's and
//! WinUI's do, or on the whole list (`list.container`).

use super::super::focus_ring::{ring_of, rings};
use super::super::part_rings::{drawn, ringed, unringed};
use super::*;

use native_theme_egui::native_theme::{
    ListRule, PartPatch, PartStated, ThemePatch, WidgetState as S,
};

const WIN_UI: &str = "[widgets.list]\ninteraction = \"win_ui_list_view\"\n";

/// A list of `preset` under `model` whose `row` and `container` state these of a focus, a Tab
/// having given it the focus.
fn tabbed(
    (preset, model): (Preset, &str),
    row: PartPatch,
    container: PartPatch,
) -> Result<(Window, Resolved), Box<dyn std::error::Error>> {
    let rule = ListRule::new()
        .states(S::FOCUSED)
        .row(row)
        .container(container);
    let theme = patched_theme(preset, model).with_patch(ThemePatch::new().list(rule));
    let window = Window::of(&theme, Some(Selection::Row), 480.0);
    let r = light(&theme);
    assert_eq!(drawn(&window.drawn(idle()), &r)?, [], "{model}: no focus");
    // past the button before it
    tapped(&window, egui::Modifiers::NONE, egui::Key::Tab);
    tapped(&window, egui::Modifiers::NONE, egui::Key::Tab);
    assert!(window.in_list(), "{model}: Tab");
    Ok((window, r))
}

/// The row that holds the focus.
fn current(window: &Window) -> Option<usize> {
    let out = window.out.borrow();
    let held = out.rows.iter().find(|(_, response)| response.has_focus());
    held.map(|(row, _)| *row)
}

/// The one ring of `window` goes round the row `row`, 3 inside it.
fn assert_round(window: &Window, r: &Resolved, row: usize, case: &str) -> TestResult {
    let rings = drawn(&window.drawn(idle()), r)?;
    assert_out(window, &rings, -3.0, row, case)
}

/// `rings` is one ring, `offset` out of the row `row` of `window`.
fn assert_out(
    window: &Window,
    rings: &[egui::Rect],
    offset: f32,
    row: usize,
    case: &str,
) -> TestResult {
    let row = window.row(row)?;
    let [ring] = rings else {
        return Err(format!("{case}: one ring wanted, {rings:?}").into());
    };
    let round = ring.expand(-offset);
    assert!(
        round.contains_rect(row.shrink(1.0)) && round.height() <= row.height() + 3.0,
        "{case}: {round:?} round {row:?}"
    );
    Ok(())
}

/// The ring of `list.row` goes round the current row, the one Tab finds and the one a key moves
/// to, none after a press, on the row that has it too, and again at the next key; and no ring goes
/// round the list, whose container states none. Were the row not told for the cell that holds the
/// focus, the ring would go round the cell; were the press not told where the focus stays, the
/// ring would stay on the row pressed.
#[test]
fn a_list_s_current_row_has_its_ring() -> TestResult {
    let none = egui::Modifiers::NONE;
    for model in [GTK, WIN_UI] {
        let (window, r) = tabbed((Preset::Adwaita, model), ringed(-3.0), unringed())?;
        let first = current(&window).ok_or("no row holds the focus")?;
        assert_round(&window, &r, first, &format!("{model}: Tab"))?;
        tapped(&window, none, egui::Key::ArrowDown);
        let next = current(&window).ok_or("no row holds the focus")?;
        assert_ne!(next, first, "{model}: Down");
        assert_round(&window, &r, next, &format!("{model}: Down"))?;
        // the row with the ring, then another one
        for pressed in [next, 4] {
            window.click(pressed, none)?;
            let case = format!("{model}: the click on row {pressed}");
            assert!(window.in_list(), "{case}");
            assert_eq!(drawn(&window.drawn(idle()), &r)?, [], "{case}");
            tapped(&window, none, egui::Key::ArrowDown);
            assert_round(&window, &r, pressed + 1, &format!("{case}, then Down"))?;
        }
    }
    Ok(())
}

/// The list of `preset` as it is: the ring its `list.row` states, `offset` out of it, goes round the
/// row Tab finds, round the one Down moves to, and goes at a click on that row.
fn the_preset_s_ring(preset: Preset, offset: f32) -> TestResult {
    let none = egui::Modifiers::NONE;
    let theme = NtTheme::preset(preset);
    let ring = ring_of(&light(&theme).list.row(S::FOCUS_VISIBLE))?;
    assert_eq!(ring.2, offset, "{preset:?}");
    let window = Window::of(&theme, Some(Selection::Row), 480.0);
    let shown = || -> Vec<egui::Rect> {
        let rings = rings(&window.drawn(idle()), ring);
        rings.into_iter().map(|(rect, _)| rect).collect()
    };
    assert_eq!(shown(), [], "{preset:?}: no focus");
    // past the button before it
    tapped(&window, none, egui::Key::Tab);
    tapped(&window, none, egui::Key::Tab);
    assert!(window.in_list(), "{preset:?}: Tab");
    let first = current(&window).ok_or("no row holds the focus")?;
    assert_out(
        &window,
        &shown(),
        offset,
        first,
        &format!("{preset:?}: Tab"),
    )?;
    tapped(&window, none, egui::Key::ArrowDown);
    let next = current(&window).ok_or("no row holds the focus")?;
    assert_ne!(next, first, "{preset:?}: Down");
    assert_out(
        &window,
        &shown(),
        offset,
        next,
        &format!("{preset:?}: Down"),
    )?;
    window.click(next, none)?;
    assert_eq!(shown(), [], "{preset:?}: the click");
    Ok(())
}

/// windows-11 as it is: `ListViewItem`'s ring, 3 inside the row (platform-facts.md §2.1.5).
#[test]
fn windows_list_has_its_own_ring_round_the_row() -> TestResult {
    the_preset_s_ring(Preset::Windows11, -3.0)
}

/// adwaita as it is: GTK's ring of a row, its inner edge 2 inside it.
#[test]
fn adwaita_s_list_has_its_own_ring_round_the_row() -> TestResult {
    the_preset_s_ring(Preset::Adwaita, -2.0)
}

/// A list whose row states no ring has none at the row, and the container's round the whole list
/// where that states one; where the row says nothing, as kde-breeze's, and the container states
/// none, there is none either. Were the stated none not final, the theme's ring would go round the
/// row's cell.
#[test]
fn a_row_without_a_ring_has_none() -> TestResult {
    let silent = light(&NtTheme::preset(Preset::KdeBreeze));
    let silent = silent.list.row(S::FOCUS_VISIBLE);
    assert!(!silent.stated.contains(PartStated::FOCUS), "the premise");
    for model in [GTK, WIN_UI] {
        for (preset, row, container) in [
            (Preset::Adwaita, unringed(), PartPatch::new()),
            (Preset::KdeBreeze, PartPatch::new(), unringed()),
        ] {
            let (window, r) = tabbed((preset, model), row, container)?;
            assert_eq!(drawn(&window.drawn(idle()), &r)?, [], "{preset:?}, {model}");
        }
        let (window, r) = tabbed((Preset::Adwaita, model), unringed(), ringed(1.0))?;
        let rings = drawn(&window.drawn(idle()), &r)?;
        let [ring] = rings.as_slice() else {
            return Err(format!("{model}: one ring wanted, {rings:?}").into());
        };
        for row in [0, 11] {
            let row = window.row(row)?;
            assert!(ring.contains_rect(row), "{model}: {ring:?} round {row:?}");
        }
    }
    Ok(())
}
