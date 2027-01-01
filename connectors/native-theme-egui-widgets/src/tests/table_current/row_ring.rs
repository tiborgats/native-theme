//! The focus ring of a table where the theme states it on the row (`list.row`), as GTK's and
//! WinUI's do, and where its container states none, as kde-breeze's.

use super::super::part_rings::{drawn, ringed, unringed};
use super::*;

use native_theme_egui::native_theme::{ListRule, PartStated, ThemePatch};

/// The ring of `list.row` goes round the whole current row of a table, across every column and
/// past the last one to the view's side, not round the cell that holds the focus, and there is no
/// other; a key moves it with the current item, a press takes it away, on the row that has it too.
/// Were the row not told for the cell, the ring would go round the cell alone; were the press not
/// told where the focus stays, the ring would stay on the row pressed.
#[test]
fn a_table_s_current_row_has_its_ring() -> TestResult {
    for model in ["gtk_list_box", "win_ui_list_view"] {
        let patch = format!("[widgets.list]\ninteraction = {model:?}\n");
        let rule = ListRule::new()
            .states(S::FOCUSED)
            .row(ringed(-3.0))
            .container(unringed());
        let theme =
            patched_theme(Preset::KdeBreeze, &patch).with_patch(ThemePatch::new().list(rule));
        let r = theme.resolve(&ThemeContext::dark());
        let mut window = Window::made_of(&theme, |ctx| ctx, ROWS, false);
        assert_eq!(drawn(&window.out, &r)?, [], "{model}: no focus");
        window.focus_button(0)?;
        window.key(egui::Key::Tab);
        assert!(window.table_focused(), "{model}: Tab");
        for row in [0, 1] {
            let rings = drawn(&window.out, &r)?;
            let [ring] = rings.as_slice() else {
                return Err(format!("{model}, row {row}: one ring wanted, {rings:?}").into());
            };
            let first = window.cell(row, 0)?;
            let all = first.union(window.cell(row, COLUMNS - 1)?);
            let round = ring.expand(3.0);
            assert!(
                round.contains_rect(all.shrink(1.0)) && round.height() <= all.height() + 3.0,
                "{model}, row {row}: {round:?} round {all:?}"
            );
            window.key(egui::Key::ArrowDown);
        }
        // another cell of the row with the ring, the cell that holds the focus, another row
        for (row, column) in [(2, 1), (3, 0), (3, 1)] {
            let case = format!("{model}: the click on row {row}, cell {column}");
            assert_eq!(drawn(&window.out, &r)?.len(), 1, "{case}: the ring before");
            window.click_cell(row, column, false)?;
            assert!(window.table_focused(), "{case}");
            assert_eq!(drawn(&window.out, &r)?, [], "{case}");
            window.key(egui::Key::ArrowDown);
        }
    }
    Ok(())
}

/// kde-breeze states no ring of a table (`list.container`) and nothing of its row, and rings the
/// current cell by `list.item_focus` alone: the ring the theme states for all controls goes round
/// no cell beside it. Were the container not asked, a Tab would draw the two.
#[test]
fn a_table_whose_container_has_no_ring_has_none_beside_its_item() -> TestResult {
    let r = NtTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let part = r.list.container(S::FOCUS_VISIBLE);
    assert!(
        part.stated.contains(PartStated::FOCUS) && part.focus.is_none(),
        "the premise"
    );
    let mut window = Window::new();
    window.focus_button(0)?;
    window.key(egui::Key::Tab);
    assert_eq!(window.ringed()?, [(0, 0)], "the item's");
    assert_eq!(drawn(&window.out, &r)?, []);
    Ok(())
}
