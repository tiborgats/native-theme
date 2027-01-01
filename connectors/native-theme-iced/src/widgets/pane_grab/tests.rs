use iced_core::{Layout, Point, Rectangle, Size, mouse};
use iced_widget::pane_grid::{self, Axis};
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::text_field::tests::{TestResult, Window, kde};

const SIZE: Size = Size::new(400.0, 200.0);

/// The leeway an application takes of its own, past every strip here.
const OWN: f32 = 20.0;

/// Whether the pointer `off` from the middle of the split of two panes side
/// by side, half the grid each, takes hold of it where the grid takes
/// [`pane_grid_leeway`] of `r`, [`OWN`] where it gives none.
fn holds(r: &ResolvedTheme, off: f32) -> Result<bool, Box<dyn std::error::Error>> {
    let (mut state, first) = pane_grid::State::new(());
    state
        .split(Axis::Vertical, first, ())
        .ok_or("no vertical split")?;
    let grid = iced_widget::PaneGrid::new(&state, |_, _, _| {
        pane_grid::Content::new(iced_widget::Space::new())
    })
    .on_resize(pane_grid_leeway(r).unwrap_or(OWN), |_| ());
    let window = Window::new(crate::widgets::pane_grid_lines(r, grid)?, SIZE)?;
    let pointer = mouse::Cursor::Available(Point::new(SIZE.width / 2.0 + off, 50.0));
    Ok(window.element.as_widget().mouse_interaction(
        &window.tree,
        Layout::new(&window.node),
        pointer,
        &Rectangle::with_size(SIZE),
        &window.renderer,
    ) == mouse::Interaction::ResizingHorizontally)
}

/// A strip of 7 round a line of 1 takes the pointer 3 from the line's
/// middle and not 4, whatever leeway the application would take; without
/// the reader the application's own 20 takes both.
#[test]
fn a_split_is_taken_hold_of_in_the_stated_strip() -> TestResult {
    let mut r = kde();
    r.splitter.divider_width = 1.0;
    r.splitter.grab_width = Some(7.0);
    for side in [-1.0, 1.0] {
        assert!(holds(&r, side * 3.0)?, "{side}: 3 off");
        assert!(!holds(&r, side * 4.0)?, "{side}: 4 off");
    }
    Ok(())
}

/// A strip narrower than the line is the line: no leeway.
#[test]
fn a_strip_is_never_narrower_than_the_line() {
    let mut r = kde();
    r.splitter.divider_width = 5.0;
    r.splitter.grab_width = Some(3.0);
    assert_eq!(pane_grid_leeway(&r), Some(0.0));
}

/// A theme that states no strip leaves the application its own leeway.
#[test]
fn a_silent_theme_leaves_the_applications_leeway() -> TestResult {
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        let stated = r.splitter.grab_width.is_some();
        assert_eq!(pane_grid_leeway(&r).is_some(), stated, "{preset:?}");
    }
    let mut r = kde();
    r.splitter.grab_width = None;
    assert!(holds(&r, 9.0)?, "the application's own");
    Ok(())
}
