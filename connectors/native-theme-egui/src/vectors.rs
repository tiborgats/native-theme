//! emath's places and vectors reckoned with by their components, in `f32`: emath's own operators
//! (`Pos2 + Vec2`, `Vec2 * f32`) are ones the strict panic lints
//! (`scripts/check_strict_panic.sh`, `clippy::arithmetic_side_effects`) refuse.

use egui::{Pos2, Vec2, pos2, vec2};

/// `v` scaled by `by`.
pub(crate) fn scaled(v: Vec2, by: f32) -> Vec2 {
    vec2(v.x * by, v.y * by)
}

/// `a` and `b` together.
pub(crate) fn sum(a: Vec2, b: Vec2) -> Vec2 {
    vec2(a.x + b.x, a.y + b.y)
}

/// `a` less `b`.
pub(crate) fn less(a: Vec2, b: Vec2) -> Vec2 {
    vec2(a.x - b.x, a.y - b.y)
}

/// The vector from `from` to `to`.
pub(crate) fn between(from: Pos2, to: Pos2) -> Vec2 {
    vec2(to.x - from.x, to.y - from.y)
}

/// `at` moved by `by`.
pub(crate) fn moved(at: Pos2, by: Vec2) -> Pos2 {
    pos2(at.x + by.x, at.y + by.y)
}

/// The sum of `vectors`, each scaled by its own of `weights`.
pub(crate) fn weighted<const N: usize>(vectors: [Vec2; N], weights: [f32; N]) -> Vec2 {
    (vectors.into_iter().zip(weights))
        .map(|(v, by)| scaled(v, by))
        .fold(Vec2::ZERO, sum)
}
