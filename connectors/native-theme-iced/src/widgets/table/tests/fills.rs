//! A highlight among stripes or grid lines
//! (`list.striped_highlight_fills_row`).

use native_theme::{Corners, Edges, PartPatch, ThemePatch};

use super::*;

/// kde-breeze's table with a highlight 2 in from its cell and rounded by 4.
fn rounded(fills: Option<bool>) -> ResolvedTheme {
    let highlight = PartPatch::new()
        .margin(Edges::all(2.0))
        .corners(Corners::uniform(4.0));
    let patch = ThemePatch::new().list(ListRule::new().highlight(highlight));
    let mut r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.list.striped_highlight_fills_row = fills;
    r
}

/// Where the theme says so the highlight of a table that shows stripes or
/// grid lines reaches its cells' corners, square; in one that shows neither,
/// and under a theme that says nothing, it keeps its margin and its corners.
/// Unread it would keep them everywhere.
#[test]
fn a_highlight_among_stripes_fills_its_row() -> TestResult {
    for (fills, grid, stripes, whole) in [
        (Some(true), false, true, true),
        (Some(true), true, false, true),
        (Some(true), false, false, false),
        (Some(false), true, true, false),
        (None, true, true, false),
    ] {
        let r = rounded(fills);
        let spec = Spec {
            selected: Some(1),
            grid: Some(grid),
            stripes: Some(stripes),
            ..Spec::default()
        };
        let (mut window, _) = table_of(&r, spec)?;
        window.focus(ID);
        let (_, _, rows) = nodes(&window);
        let cell = *rows.get(1).and_then(|row| row.first()).ok_or("no cell")?;
        let selected = fill(&r.list.highlight(q(WidgetState::SELECTED)))?;
        let shot = shot_at(&mut window, mouse::Cursor::Unavailable);
        let what = format!("{fills:?}, grid {grid}, stripes {stripes}");
        let corner = px(&window, &shot, cell.x, cell.y);
        assert_eq!(near(corner, selected, 2.0), whole, "{what}: {corner:?}");
        let inside = px(&window, &shot, cell.x + 6.0, cell.y + 3.0);
        assert!(near(inside, selected, 2.0), "{what}: inside {inside:?}");
    }
    Ok(())
}
