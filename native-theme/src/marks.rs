//! Marks: the shapes a platform draws its check mark, its half-checked mark
//! and its arrows with.

use std::sync::Arc;

/// The shape of a mark, in a square of one by one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(untagged, deny_unknown_fields)
)]
pub enum MarkShape {
    /// Open strokes through these points, one list per line; the width is the
    /// mark's `IconStyle::stroke_width`.
    Lines {
        /// The lines, each its points `[x, y]` in order.
        lines: Arc<[Arc<[[f32; 2]]>]>,
        /// Whether a line's ends and its corners are round, each a circle as
        /// wide as the stroke about its point; `false`: its ends are square
        /// and reach half the stroke's width beyond the last point, its
        /// corners mitred.
        round: bool,
    },
    /// Filled rectangles, each `[left, top, width, height]`, with this corner
    /// radius.
    Boxes {
        /// The rectangles.
        boxes: Arc<[[f32; 4]]>,
        /// Their corner radius, in the mark's square of one by one.
        corner_radius: f32,
    },
}

/// The shapes a platform draws its marks with; `None`: the toolkit's own.
///
/// Size, colour and stroke width are each part's `IconStyle`
/// (`checkbox.checkmark`, `combo_box.chevron`, `menu.submenu_arrow`, the
/// expander's arrow). `arrow` points down; the other directions are turned
/// from it, the one to the right mirrored from the one to the left.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Marks {
    /// The check mark.
    pub check: Option<MarkShape>,
    /// The mark of a half-checked box.
    pub mixed: Option<MarkShape>,
    /// An arrow, pointing down.
    pub arrow: Option<MarkShape>,
}
