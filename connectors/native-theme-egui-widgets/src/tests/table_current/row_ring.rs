//! The focus ring of a table where the theme states it on the row (`list.row`), as GTK's and
//! WinUI's do, and where its container states none, as kde-breeze's.

use super::super::part_rings::{RING, drawn, ringed, unringed};
use super::*;

use native_theme_egui::native_theme::{ListRule, PartStated, ThemePatch};

/// The ring of `list.row` goes round the whole current row of a table, across every column and
/// past the last one to the view's side, not round the cell that holds the focus, and there is no
/// other; a key moves it with the current item, a press takes it away, on the row that has it too.
/// Were the row not told for the cell, the ring would go round the cell alone; were the press not
/// told where the focus stays, the ring would stay on the row pressed; and were a Tab that reaches
/// a title of the header not one into the view, the title would keep the focus and the ring.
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

/// The [`RING`]s in `out`, each one's inner edge and what it is cut to.
fn rings_cut(out: &egui::FullOutput) -> Vec<(egui::Rect, egui::Rect)> {
    out.shapes
        .iter()
        .flat_map(|drawn| {
            flat_shape(drawn.shape.clone())
                .into_iter()
                .filter_map(|shape| as_rect(&shape))
                .filter(|rect| rect.stroke == egui::Stroke::new(RING.0, RING.1))
                .map(|rect| (rect.rect, drawn.clip_rect))
        })
        .collect()
}

/// A row the view cuts has the ring of the whole row, its sides at the row's own edges, and only
/// what lies in the view is painted: the first row scrolled 7 points out at the top, and the sixth
/// at the bottom. Were the ring laid round the row's part in view, its side would run along the
/// view's edge, 7 points inside the row; were it not cut, it would lie over the header or under
/// the view.
#[test]
fn a_row_the_view_cuts_has_the_whole_row_s_ring() -> TestResult {
    let rule = ListRule::new()
        .states(S::FOCUSED)
        .row(ringed(-3.0))
        .container(unringed());
    let patch = "[widgets.list]\ninteraction = \"gtk_list_box\"\n";
    let theme = patched_theme(Preset::KdeBreeze, patch).with_patch(ThemePatch::new().list(rule));
    for (row, by) in [(0, 7.0), (5, -7.0)] {
        let mut window = Window::made_of(&theme, |ctx| ctx, 16, false);
        window.height.set(166.0);
        window.settle(idle());
        window.focus_button(0)?;
        window.key(egui::Key::Tab);
        for _ in 0..row {
            window.key(egui::Key::ArrowDown);
        }
        window.rest();
        window.wheel(by);
        let view = *window.view.borrow();
        let cell = window.cell(row, 0)?;
        let out = (view.top() - cell.top(), cell.bottom() - view.bottom());
        let cut = if row == 0 { out.0 } else { out.1 };
        assert!(
            cut > 5.0,
            "row {row}: {cell:?} is not cut by {view:?}: the test proves nothing"
        );
        let rings = rings_cut(&window.out);
        let [(ring, clip)] = rings.as_slice() else {
            return Err(format!("row {row}: one ring wanted, {rings:?}").into());
        };
        let round = ring.expand(3.0);
        assert!(
            (round.top() - cell.top()).abs() <= 1.5
                && (round.bottom() - cell.bottom()).abs() <= 1.5,
            "row {row}: {round:?} round {cell:?}"
        );
        let edge = if row == 0 {
            view.top() - clip.top()
        } else {
            clip.bottom() - view.bottom()
        };
        assert!(edge <= 0.5, "row {row}: cut to {clip:?}, the view {view:?}");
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
