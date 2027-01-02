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

/// The first text painted that is `words`, or starts with them, and the clip it is painted in.
fn words_painted(
    harness: &Harness<'_, App>,
    words: &str,
) -> Option<(egui::epaint::TextShape, egui::Rect)> {
    (harness.output().shapes.iter()).find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) if text.galley.job.text.starts_with(words) => {
            Some((text.clone(), clipped.clip_rect))
        }
        _ => None,
    })
}

/// `page` under `preset` in a window tall enough to show all of it.
fn whole_page(page: Page, preset: &str) -> Harness<'static, App> {
    let mut harness = open_page_under(page, egui::Theme::Light, preset);
    harness.set_size(egui::vec2(crate::WINDOW_SIZE.x, 4.0 * crate::WINDOW_SIZE.y));
    harness.run_steps(SETTLE);
    harness
}

/// The window's toolbar lays its buttons centred on one line where they differ in height: under
/// kde-breeze, which states no least height of a tool button, with an icon theme that has the Preferences icon alone, the two buttons before
/// it, their labels in place of their icons, stand on the middle of the taller icon button. In a
/// row that grows while it is laid they stood at the middle of the height it had before that
/// button, above it. The icon theme is a fixture in a child process.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn the_toolbars_text_buttons_stand_level_with_its_icon_button() -> Result<(), String> {
    const NAME: &str = "tests::samples::the_toolbars_text_buttons_stand_level_with_its_icon_button";
    if native_theme_test_fixtures::in_child() {
        let mut harness = open_page_under(Page::Basic, egui::Theme::Light, "kde-breeze");
        harness.state_mut().settings.icon = IconSetChoice::Freedesktop("named".into());
        harness.run_steps(SETTLE);
        let [palette, reload, gear] = [
            "chrome.toolbar.command_palette",
            "chrome.toolbar.reload_theme",
            "chrome.toolbar.preferences",
        ]
        .map(|id| place_of(&harness, id));
        assert!(
            (palette.height() - gear.height()).abs() > 1.0
                && near(palette.height(), reload.height()),
            "the premise: two text buttons and an icon button of another height, {palette:?} \
             {reload:?} {gear:?}"
        );
        for text in [palette, reload] {
            assert!(
                (text.center().y - gear.center().y).abs() <= 1.0,
                "{text:?} is not level with {gear:?}"
            );
        }
        return Ok(());
    }
    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M2 2h12v12H2z"/></svg>"#;
    let child = native_theme_test_fixtures::Child {
        desktop: "sway",
        icon_theme: None,
    };
    native_theme_test_fixtures::run(NAME, child, |icons| {
        native_theme_test_fixtures::write_scalable_theme(
            icons,
            "named",
            &[("preferences-system", SVG)],
        )
    })
    .map_err(|e| e.to_string())
}

/// The Containers page's `ui.add_sized` label stands on one line in its room, as wide as the
/// label. In a room of `interact_size` it broke inside its words.
#[test]
fn the_sized_label_stands_on_one_line() -> Result<(), String> {
    for preset in ["kde-breeze", "adwaita", "windows-11", "macos-tahoe"] {
        let harness = whole_page(Page::Containers, preset);
        let (text, _) =
            words_painted(&harness, "ui.add_sized").ok_or(format!("{preset}: no label"))?;
        assert_eq!(text.galley.rows.len(), 1, "{preset}: the label's lines");
    }
    Ok(())
}

/// The lines of the Containers page's area that scrolls both ways are wider than the area, as
/// they say, so it scrolls sideways; the shorter line was narrower in a narrow face.
#[test]
fn the_both_ways_areas_lines_are_wider_than_it() -> Result<(), String> {
    for preset in ["kde-breeze", "adwaita", "windows-11", "macos-tahoe"] {
        let harness = whole_page(Page::Containers, preset);
        let (text, clip) =
            words_painted(&harness, "Row 0, a line wider").ok_or(format!("{preset}: no line"))?;
        let width = text.galley.size().x;
        assert!(
            width > clip.width(),
            "{preset}: a line of {width} in an area of {}",
            clip.width()
        );
    }
    Ok(())
}

/// A drop on the column an item is in, as a click on it is, leaves the items in their order; a
/// drop on the other column moves the item to its end. Taken out and put at the end whatever the
/// column, a click on First swapped it with Second.
#[test]
fn a_drop_on_its_own_column_leaves_the_items_order() {
    use crate::pages::containers::drop_item;
    let start = || [vec!["First", "Second"], vec!["Third"]];
    let mut columns = start();
    drop_item(&mut columns, 0, "First");
    assert_eq!(columns, start(), "First on its own column");
    drop_item(&mut columns, 1, "First");
    assert_eq!(columns, [vec!["Second"], vec!["Third", "First"]]);
    drop_item(&mut columns, 2, "Third");
    assert_eq!(
        columns,
        [vec!["Second"], vec!["Third", "First"]],
        "no third column"
    );
}

/// Widget Info's title ends before its Copy button: at a text scale of 2 the title of the
/// Buttons page's disabled button with an icon is wider than the room before Copy and is
/// clipped there. Unclipped it ran under Copy.
#[test]
fn a_long_widget_info_title_ends_before_copy() -> Result<(), String> {
    const TITLE: &str = "button (disabled, icon and text)";
    let mut harness = open_page_scaled(Page::Buttons, "kde-breeze", 2.0);
    harness.state_mut().settings.icon = IconSetChoice::Material;
    harness.set_size(egui::vec2(crate::WINDOW_SIZE.x, 2.0 * crate::WINDOW_SIZE.y));
    harness.run_steps(SETTLE);
    if !cfg!(feature = "material-icons") {
        return Ok(());
    }
    let pos = centre_of(&harness, TITLE);
    hover_and_settle(&mut harness, pos);
    let copy = place_of(&harness, "chrome.info.copy");
    let title = place_of(&harness, "chrome.info.title");
    // the title's own text, not the status bar's line of the same words
    let painted = (harness.output().shapes.iter()).find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text)
            if text.galley.job.text == TITLE && title.expand(1.0).contains(text.pos) =>
        {
            Some((text.clone(), clipped.clip_rect))
        }
        _ => None,
    });
    let (text, clip) = painted.ok_or("the title is not painted")?;
    assert!(
        text.pos.x + text.galley.size().x > copy.left(),
        "the title is no wider than the room before Copy, so this test proves nothing"
    );
    assert!(
        clip.right() <= copy.left() && title.right() <= copy.left(),
        "the title, {title:?} clipped at {clip:?}, runs under Copy at {copy:?}"
    );
    Ok(())
}

/// The Overlays page's `on_native_hover_text` sample shows its tooltip: the pointer resting on
/// the button paints the text within three seconds, under a theme that states its tooltip's
/// times and dismissal (kde-breeze, windows-11), one that states the time alone (macos-tahoe), and
/// one that states none (ios-13).
#[test]
fn the_native_hover_text_sample_shows_its_tooltip() {
    const TEXT: &str = "on_native_hover_text: the tooltip surface";
    for preset in ["kde-breeze", "windows-11", "macos-tahoe", "ios-13"] {
        let mut harness = whole_page(Page::Overlays, preset);
        assert!(words_painted(&harness, TEXT).is_none(), "{preset}: at rest");
        let pos = centre_of(&harness, "native tooltip owner");
        harness.hover_at(pos);
        let shown = (0..12).any(|_| {
            harness.run_steps(1);
            words_painted(&harness, TEXT).is_some()
        });
        assert!(shown, "{preset}: no tooltip in three seconds");
    }
}

/// The chosen tab keeps its outline under the pointer and pressed (`demo::lay_selected_lines`):
/// kde-breeze and windows-11 state the line for `SELECTED` and none for `HOVER` and `PRESSED`
/// alone, an unselected tab's, so the chosen page tab is lined in one pen at rest, hovered and
/// pressed. In the scope's hovered pen, `tab.tab(HOVER)`'s, it has none.
#[test]
fn the_chosen_tab_keeps_its_lines_under_the_pointer() -> Result<(), String> {
    for preset in ["kde-breeze", "windows-11"] {
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut harness = open_page_under(Page::Basic, theme, preset);
            harness.remove_cursor();
            harness.run_steps(SETTLE);
            let place = selected_tab_box(&harness, "chrome.page_tabs.basic")?;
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
    Ok(())
}
