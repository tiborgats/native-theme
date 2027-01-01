//! The pages' samples and the chrome's bars, each against what it is to show.

use super::*;

/// The pens of the outlines painted round `place`, the clear ones left out: each of a box as wide
/// as it, whose lower edge may lie below it (`demo::open_outline`).
fn pens_round(harness: &Harness<'_, App>, place: egui::Rect) -> Vec<egui::Stroke> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(s)
                if near(s.rect.left(), place.left())
                    && near(s.rect.right(), place.right())
                    && near(s.rect.top(), place.top())
                    && s.stroke.width > 0.0
                    && s.stroke.color != egui::Color32::TRANSPARENT =>
            {
                Some(s.stroke)
            }
            _ => None,
        })
        .collect()
}

/// The chosen tab keeps its outline under the pointer and pressed (`demo::lay_selected_lines`):
/// kde-breeze and windows-11 state the line for `SELECTED` and none for `HOVER` and `PRESSED`
/// alone, an unselected tab's, so the chosen page tab is lined in one pen at rest, hovered and
/// pressed. In the scope's hovered pen, `tab.tab(HOVER)`'s, it has none.
#[test]
fn the_chosen_tab_keeps_its_lines_under_the_pointer() {
    for preset in ["kde-breeze", "windows-11"] {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut harness = open_page_under(Page::Basic, theme, preset);
            harness.remove_cursor();
            harness.run_steps(SETTLE);
            let place = place_of(&harness, "chrome.page_tabs.basic");
            let rest = pens_round(&harness, place);
            assert_eq!(
                rest.len(),
                1,
                "{preset} {theme:?}: one outline at rest, {rest:?}"
            );
            harness.hover_at(place.center());
            harness.run_steps(SETTLE);
            assert_eq!(
                pens_round(&harness, place),
                rest,
                "{preset} {theme:?}: under the pointer"
            );
            harness.drag_at(place.center());
            harness.run_steps(SETTLE);
            assert_eq!(
                pens_round(&harness, place),
                rest,
                "{preset} {theme:?}: pressed"
            );
        }
    }
}
