//! How far the box drawn of a part stands from the sides of the place laid
//! out: a tab's and a segment's margin, which is paint alone (`tab.tab`,
//! `segmented_control.segment`), an open list's row's
//! (`combo_box.item`) and a menu's (`menu.item`).

use iced_core::Rectangle;
use native_theme::{PartStated, PartStyle};

/// The distances, top, right, bottom and left, none on a side the theme
/// leaves unstated; below zero where the box reaches past its place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PaintMargin([f32; 4]);

impl PaintMargin {
    pub(crate) fn of(part: &PartStyle) -> Self {
        let m = &part.margin;
        Self(
            [
                (PartStated::MARGIN_TOP, m.top),
                (PartStated::MARGIN_RIGHT, m.right),
                (PartStated::MARGIN_BOTTOM, m.bottom),
                (PartStated::MARGIN_LEFT, m.left),
            ]
            .map(|(side, margin)| {
                if part.stated.contains(side) && margin.is_finite() {
                    margin
                } else {
                    0.0
                }
            }),
        )
    }

    /// The distances, top, right, bottom and left.
    pub(crate) fn sides(self) -> [f32; 4] {
        self.0
    }

    /// The box drawn in `place`; no less than empty.
    pub(crate) fn inside(self, place: Rectangle) -> Rectangle {
        let [top, right, bottom, left] = self.0;
        Rectangle {
            x: place.x + left,
            y: place.y + top,
            width: (place.width - left - right).max(0.0),
            height: (place.height - top - bottom).max(0.0),
        }
    }

    /// Whether the box reaches past its place, over what stands beside it.
    pub(crate) fn reaches_out(self) -> bool {
        self.0.iter().any(|side| *side < 0.0)
    }
}
