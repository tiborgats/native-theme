//! Lengths added and taken from each other as the `f32` they are: the strict
//! panic lints (scripts/check_strict_panic.sh, `arithmetic_side_effects`) let
//! `f32`'s operators through and no others.

use gpui::{Pixels, px};

/// `a` and `b` together.
pub(super) fn plus(a: Pixels, b: Pixels) -> Pixels {
    px(f32::from(a) + f32::from(b))
}

/// `a` less `b`.
pub(super) fn minus(a: Pixels, b: Pixels) -> Pixels {
    px(f32::from(a) - f32::from(b))
}

/// `share` of `length`.
pub(super) fn times(length: Pixels, share: f32) -> Pixels {
    px(f32::from(length) * share)
}
