//! The strip where the pointer takes hold of a splitter's handle.

use native_theme::ResolvedTheme;

/// The leeway iced's `PaneGrid::on_resize` takes for a grid whose panes
/// stand `splitter.divider_width` apart ([`super::pane_grid_lines`]), so
/// that the pointer takes hold of a split in a strip
/// `splitter.grab_width` wide, centred on the line and over the panes:
/// what the strip is wider than the line, 0 where it is not. `None` where
/// the theme states no such width: the application's own leeway, which iced
/// asks of it.
#[must_use]
pub fn pane_grid_leeway(r: &ResolvedTheme) -> Option<f32> {
    let splitter = &r.splitter;
    (splitter.grab_width).map(|strip| (strip - splitter.divider_width).max(0.0))
}

#[cfg(test)]
mod tests;
