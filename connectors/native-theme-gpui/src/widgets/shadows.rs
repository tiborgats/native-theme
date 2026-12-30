//! What gpui-component casts from the surfaces it opens, for one whose theme
//! leaves its shadow unstated ([`PartFrame::casting`](super::PartFrame)).

use gpui::{BoxShadow, Hsla, black, px};
use native_theme::{PartStated, PartStyle, ResolvedTheme};

/// A layer: how far down it lies, its blur as gpui takes it, how far it
/// spreads.
type Layer = (f32, f32, f32);

/// The ink of gpui-component's shadows, in black, and of its popover's ring,
/// in the text's colour (`styled.rs`, `SURFACE_SHADOW_INK` and
/// `POPOVER_RING_INK`).
const INK: f32 = 0.1;

/// gpui-component's popover's without its ring (`styled.rs`,
/// `popover_shadow`).
const POPOVER: [Layer; 2] = [(4., 3., -1.), (2., 2., -2.)];

/// gpui's `shadow_md`, gpui-component's tooltip's (`tooltip.rs`).
const TOOLTIP: [Layer; 2] = [(4., 6., -1.), (2., 4., -2.)];

/// gpui-component's toast's (`styled.rs`, `toast_shadow`).
const TOAST: [Layer; 2] = [(10., 7.5, -3.), (4., 3., -4.)];

/// gpui-component's dialog's (`dialog/dialog.rs`, `dialog_shadow`), and its
/// sheet's, gpui's `shadow_xl` (`sheet.rs`).
const MODAL: [Layer; 2] = [(20., 25., -5.), (8., 10., -6.)];

fn layers(layers: &[Layer], ink: Hsla) -> Vec<BoxShadow> {
    let layer = |&(y, blur, spread): &Layer| {
        BoxShadow::new(px(0.), px(y), ink)
            .blur_radius(px(blur))
            .spread_radius(px(spread))
    };
    layers.iter().map(layer).collect()
}

/// `shadows` under the popover's hairline ring, which stands for a line, so
/// only where `panel` states none.
fn ringed(r: &ResolvedTheme, panel: &PartStyle, mut shadows: Vec<BoxShadow>) -> Vec<BoxShadow> {
    if let Some(text) = r.colors.window.foreground
        && !panel.stated.contains(PartStated::STROKE)
    {
        let ring = crate::hsla(text).alpha(INK);
        shadows.insert(
            0,
            BoxShadow::new(px(0.), px(0.), ring).spread_radius(px(1.)),
        );
    }
    shadows
}

/// A menu's, `panel` its panel: in the theme's shadow colour.
pub(super) fn menu(r: &ResolvedTheme, panel: &PartStyle) -> Vec<BoxShadow> {
    ringed(r, panel, layers(&POPOVER, crate::hsla(r.colors.shadow)))
}

/// A drop-down's list's or a calendar's box's, `panel` its panel.
pub(super) fn popover(r: &ResolvedTheme, panel: &PartStyle) -> Vec<BoxShadow> {
    ringed(r, panel, layers(&POPOVER, black().alpha(INK)))
}

/// A tooltip's: in the theme's shadow colour.
pub(super) fn tooltip(r: &ResolvedTheme) -> Vec<BoxShadow> {
    layers(&TOOLTIP, crate::hsla(r.colors.shadow))
}

/// A toast's while the toast is at `opacity`: its ink by the cube of it, on
/// top of the toast's own fade (`notification.rs`, `Render for
/// Notification`).
pub(super) fn toast(opacity: f32) -> Vec<BoxShadow> {
    layers(&TOAST, black().alpha(INK * opacity.powi(3)))
}

/// A dialog's or a sheet's.
pub(super) fn modal() -> Vec<BoxShadow> {
    layers(&MODAL, black().alpha(INK))
}
