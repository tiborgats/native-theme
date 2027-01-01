//! The fill under a dialog's buttons, `dialog.button_row`
//! (docs/platform-facts.md §2.9: WinUI's `ContentDialog`'s command space).

use gpui::IntoElement;
use native_theme::{CornerRadius, PartStated, PartStyle, WidgetState};

use crate::Mapped;
use crate::widgets::FrameParts;
use crate::widgets::frame::{Place, Spot};

/// What `row` draws over `panel`'s fill: its own, its lower corners the
/// panel's inside a line `bands` wide (top, right, bottom, left); `None`
/// where the theme states no fill for the row.
///
/// # Errors
///
/// [`Unmapped`](crate::Unmapped) where the theme states a fill or the panel
/// corners gpui cannot draw.
pub(super) fn of(row: &PartStyle, panel: &PartStyle, bands: [f32; 4]) -> Mapped<Option<PartStyle>> {
    if !row.stated.contains(PartStated::FILL) {
        return Ok(None);
    }
    let mut part = PartStyle::default();
    part.fill = row.fill.clone();
    part.opacity = row.opacity;
    part.stated |= PartStated::FILL;
    if panel.stated.contains(PartStated::CORNERS) {
        let [_, _, bottom_right, bottom_left] =
            crate::widgets::ring_corners(&panel.corners, "dialog.panel.corners")?;
        let [_, right, bottom, left] = bands;
        part.corners = panel.corners.clone();
        part.corners.radius = CornerRadius::PerCorner {
            top_left: 0.0,
            top_right: 0.0,
            bottom_right: (bottom_right - bottom.max(right)).max(0.0),
            bottom_left: (bottom_left - bottom.max(left)).max(0.0),
        };
        part.stated |= PartStated::CORNERS;
    }
    Ok(spot(&part)?.map(|_| part))
}

/// `part` over the whole of the row it is a child of.
fn spot(part: &PartStyle) -> Mapped<Option<Spot>> {
    let parts = FrameParts::of(WidgetState::NONE, |_| part.clone());
    Spot::of(&parts, "dialog.button_row", Place::Middle)
}

/// [`of`]'s part, drawn.
pub(super) fn drawn(part: &PartStyle) -> Option<impl IntoElement + use<>> {
    spot(part).ok().flatten().map(Spot::over)
}
