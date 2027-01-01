//! What the Basic page tells the widgets crate's list and reads from it; the list's own keys,
//! presses, scrolling and looks are that crate's tests'.

use super::*;
use crate::pages::basic::LIST_VISIBLE;

/// Under kde-breeze, whose list keeps its selection itself, the row the page chooses is selected
/// and stays so, in place of the one a click chose, and a click's row is read back. Without the
/// page telling the list its row (`List::select`), the list would give back its own; without the
/// reading back, the click would change nothing.
#[test]
fn the_pages_row_is_told_the_list_and_the_lists_read_back() {
    let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
    harness.run_steps(SETTLE);
    let chosen = |harness: &Harness<'_, App>| harness.state().demo_state.basic_list;
    assert_eq!(chosen(&harness), Some(1), "item 2 at the start");
    let first = place_of(&harness, "basic.list.row_1");
    click_row(&mut harness, first);
    assert_eq!(chosen(&harness), Some(0), "the first row clicked");
    for told in [Some(4), None, Some(1)] {
        harness.state_mut().demo_state.basic_list = told;
        harness.run_steps(SETTLE);
        assert_eq!(chosen(&harness), told, "the page's row kept");
    }
    click_row(&mut harness, first);
    assert_eq!(chosen(&harness), Some(0), "clicked again");
}

/// The list's view is as high as its first three rows, at every text scale, also where the scale
/// changed on the open page, here in a window that shows the whole list, as a view that cuts it
/// lays fewer rows. With a height read once, the rows of the larger text would be cut.
#[test]
fn the_list_shows_three_whole_rows_at_every_text_scale() {
    for preset in ["kde-breeze", "adwaita", "material-3"] {
        for factor in [1.0, 1.75] {
            let mut harness = open_page_scaled(Page::Basic, preset, factor);
            harness.set_size(egui::vec2(crate::WINDOW_SIZE.x, 4.0 * crate::WINDOW_SIZE.y));
            harness.run_steps(SETTLE);
            let frame = place_of(&harness, "basic.list.frame");
            let first = place_of(&harness, "basic.list.row_1");
            let last = place_of(&harness, &format!("basic.list.row_{LIST_VISIBLE}"));
            let (above, below) = (first.top() - frame.top(), frame.bottom() - last.bottom());
            assert!(
                above >= 0.0 && (above - below).abs() < 0.5,
                "{preset} at {factor}: {above} above the rows, {below} below the third, in {frame:?}"
            );
        }
    }
}
