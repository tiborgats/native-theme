//! emath's places, vectors and rectangles reckoned with by their components, in `f32`: emath's and
//! epaint's own operators (`Vec2 * f32`, `Rect - Margin`) are ones the strict panic lints
//! (`scripts/check_strict_panic.sh`, `clippy::arithmetic_side_effects`) refuse.

use native_theme_egui::egui::epaint::MarginF32;
use native_theme_egui::egui::{Pos2, Rect, Vec2, pos2, vec2};

/// `v` scaled by `by`.
pub(crate) fn scaled(v: Vec2, by: f32) -> Vec2 {
    vec2(v.x * by, v.y * by)
}

/// The vector from `from` to `to`.
pub(crate) fn between(from: Pos2, to: Pos2) -> Vec2 {
    vec2(to.x - from.x, to.y - from.y)
}

/// `at` moved by `by`.
pub(crate) fn moved(at: Pos2, by: Vec2) -> Pos2 {
    pos2(at.x + by.x, at.y + by.y)
}

/// `rect` less `sides` at its edges.
pub(crate) fn within(rect: Rect, sides: impl Into<MarginF32>) -> Rect {
    let sides = sides.into();
    Rect::from_min_max(
        pos2(rect.min.x + sides.left, rect.min.y + sides.top),
        pos2(rect.max.x - sides.right, rect.max.y - sides.bottom),
    )
}
