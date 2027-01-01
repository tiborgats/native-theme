//! Whether a disabled text can be read on a chosen part's fill: for the
//! builders and, with the feature `widgets`, the theme-drawn controls.

use native_theme::{Color, PartStated, PartStyle};

/// The contrast ratio a disabled text keeps on a chosen fill to be read
/// there, whatever it has on the resting ground.
const READ: f32 = 2.0;

/// The share of its contrast on the resting ground a disabled text keeps on
/// a chosen fill to be read as well there: a tolerance, not a look.
const AS_WELL: f32 = 0.9;

/// Whether `text` could hardly be read on the fill `chosen` where it can on
/// `resting`, both as they are drawn: its contrast there is under [`READ`]
/// and under [`AS_WELL`] of its contrast on `resting`.
pub(crate) fn hardly_read(text: Color, chosen: Color, resting: Color) -> bool {
    let contrast = |ground| text.composite_over(ground).contrast_ratio(ground);
    let on = contrast(chosen);
    on < READ && on < AS_WELL * contrast(resting)
}

/// `part`'s fill as it shows over `ground`, `ground` where it has none.
pub(crate) fn filled_over(ground: Color, part: &PartStyle) -> Color {
    part.fill
        .fallback_color()
        .filter(|_| part.stated.contains(PartStated::FILL))
        .map_or(ground, |fill| fill.composite_over(ground))
}
