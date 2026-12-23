//! Shade derivation helpers for status/chart colors and fallbacks.
//!
//! For widget-specific hover/active states (button, list, link), `colors.rs`
//! reads directly from the resolved theme. This module is retained for:
//! - `hover_color` / `active_color`: status color hover/active pairs (danger,
//!   success, warning, info) and primary button states
//! - `active_color`: the pressed fill an ordinary button falls back to where
//!   the platform states no `button.body(PRESSED).fill`
//! - `light_variant`: chart `_light` color derivation
//! - `contrast_ratio`: the contrast invariant of the theme contracts (theme-contracts spec §7)
//!
//! Uses the [`Colorize`] trait from gpui-component for lightness adjustments.

use gpui::Hsla;
use gpui_component::Colorize;

/// Derive a hover state from a base color.
///
/// Blends the background with the base at 90% opacity, producing a color
/// slightly closer to the background. Works identically for light and dark themes.
///
/// gpui-component's own hover fill for a theme that states none
/// (gpui-component 1.0.0 `theme/schema.rs`, `ThemeColor::apply_config`,
/// `hover_opacity`, the fallbacks of `primary_hover`, `secondary_hover`,
/// `success_hover` and `info_hover`, and of `warning_hover` and
/// `danger_hover` with the same factor written out):
/// `background.blend(base.opacity(0.9))`.
pub fn hover_color(base: Hsla, bg: Hsla) -> Hsla {
    bg.blend(base.opacity(0.9))
}

/// Derive an active/pressed state from a base color: darkened by 0.1 in a
/// light theme and 0.2 in a dark one, gpui-component's own pressed fill for a
/// theme that states none (gpui-component 1.0.0 `theme/schema.rs`,
/// `ThemeColor::apply_config`, `active_darken`, the fallbacks of
/// `primary_active`, `secondary_active`, `success_active`, `info_active` and
/// `danger_active`).
pub fn active_color(base: Hsla, is_dark: bool) -> Hsla {
    let active_darken = if is_dark { 0.2 } else { 0.1 };
    base.darken(active_darken)
}

/// Compute the WCAG 2.1 relative luminance contrast ratio between two colors.
///
/// Returns a value in [1.0, 21.0]. Ratios below 4.5 indicate insufficient
/// contrast for normal text (AA), below 3.0 for large text.
///
/// Test-only since C19: the mapping contract's contrast invariant is its only
/// reader -- nothing in the emitted `ThemeColor` is chosen by measuring
/// contrast any more. The iced connector states the same of its own
/// (`extended.rs:52`).
#[cfg(test)]
pub fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (lighter, darker) = if la > lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

/// WCAG 2.1 relative luminance from an Hsla color.
#[cfg(test)]
fn relative_luminance(c: Hsla) -> f32 {
    let rgba: gpui::Rgba = c.into();
    let linearize = |v: f32| -> f32 {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linearize(rgba.r) + 0.7152 * linearize(rgba.g) + 0.0722 * linearize(rgba.b)
}

/// The light variant of a base hue over the window's fill `bg`, in either
/// scheme: gpui-component's own for a theme that states none
/// (gpui-component 1.0.0 `theme/schema.rs`, `ThemeColor::apply_config`, the
/// fallbacks of `red_light` … `cyan_light`, one formula whatever the mode).
pub fn light_variant(bg: Hsla, color: Hsla) -> Hsla {
    bg.blend(color.opacity(0.8))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::hsla;

    #[test]
    fn hover_color_differs_from_base() {
        let base = hsla(0.6, 0.7, 0.5, 1.0);
        let bg = hsla(0.0, 0.0, 1.0, 1.0); // white background
        let result = hover_color(base, bg);
        // hover blends base at 0.9 opacity on bg -- should differ from base
        assert_ne!(result, base, "hover should differ from base");
    }

    #[test]
    fn active_color_light_theme_darkens() {
        let base = hsla(0.6, 0.7, 0.5, 1.0);
        let result = active_color(base, false);
        assert!(
            result.l < base.l,
            "active (light) l={} should be < base l={}",
            result.l,
            base.l
        );
    }

    #[test]
    fn active_color_dark_theme_darkens_more() {
        let base = hsla(0.6, 0.7, 0.5, 1.0);
        let light_result = active_color(base, false);
        let dark_result = active_color(base, true);
        assert!(
            dark_result.l < light_result.l,
            "dark active l={} should darken more than light active l={}",
            dark_result.l,
            light_result.l
        );
    }

    // gpui-component darkens a near-black base as any other: no lighter in
    // either scheme.
    #[test]
    fn active_color_near_black_comes_out_no_lighter() {
        let near_black = hsla(0.6, 0.7, 0.05, 1.0);
        for dark in [false, true] {
            let result = active_color(near_black, dark);
            assert!(
                result.l <= near_black.l,
                "near-black active (dark {dark}) l={} should be <= base l={}",
                result.l,
                near_black.l
            );
        }
    }

    #[test]
    fn contrast_ratio_black_white() {
        let black = hsla(0.0, 0.0, 0.0, 1.0);
        let white = hsla(0.0, 0.0, 1.0, 1.0);
        let ratio = contrast_ratio(black, white);
        assert!(
            ratio > 20.0,
            "black/white contrast should be ~21, got {}",
            ratio
        );
    }

    #[test]
    fn contrast_ratio_same_color_is_one() {
        let c = hsla(0.5, 0.5, 0.5, 1.0);
        let ratio = contrast_ratio(c, c);
        assert!(
            (ratio - 1.0).abs() < 0.01,
            "same-color contrast should be 1.0, got {}",
            ratio
        );
    }

    #[test]
    fn light_variant_light_theme_blends_toward_bg() {
        let bg = hsla(0.0, 0.0, 0.95, 1.0);
        let color = hsla(0.0, 0.8, 0.4, 1.0);
        let result = light_variant(bg, color);
        // Should be closer to bg than the original
        assert!(
            result.l > color.l,
            "light theme light_variant l={} should be > base l={}",
            result.l,
            color.l
        );
    }

    // Issue 67: hover_color near white boundary
    #[test]
    fn hover_color_near_white() {
        let near_white = hsla(0.6, 0.5, 0.95, 1.0);
        let bg = hsla(0.0, 0.0, 1.0, 1.0); // white background
        let result = hover_color(near_white, bg);
        assert_ne!(
            result, near_white,
            "hover of near-white color should still differ from input"
        );
    }

    // Issue 67: hover_color with zero saturation should still produce a different color
    #[test]
    fn hover_color_zero_saturation() {
        let gray = hsla(0.0, 0.0, 0.5, 1.0); // pure gray
        let bg = hsla(0.0, 0.0, 0.1, 1.0); // dark background
        let result = hover_color(gray, bg);
        assert_ne!(
            result, gray,
            "hover of zero-saturation gray should still differ from input"
        );
    }

    // Issue 67: hover_color with fully transparent base (alpha=0.0)
    #[test]
    fn hover_color_transparent_base() {
        let transparent = hsla(0.5, 0.5, 0.5, 0.0);
        let bg = hsla(0.0, 0.0, 1.0, 1.0);
        let result = hover_color(transparent, bg);
        // Blending a 0-alpha color at 0.9 opacity onto bg should produce
        // a color very close to bg (the transparent base contributes nothing).
        assert!(
            (result.l - bg.l).abs() < 0.05,
            "hover of transparent base l={} should be close to bg l={}",
            result.l,
            bg.l
        );
    }
}
