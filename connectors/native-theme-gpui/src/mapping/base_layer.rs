//! The gpui-base values of the base layer, from the 0.8.0 model: one
//! function for each that reads a resolved theme, taking the 0.8.0
//! [`ResolvedTheme`], and returning the value, or the
//! [`Unmapped`](super::Unmapped) source it lacks.
//! [`crate::toolkit::base_layer::scrollbar_styles`] and
//! [`crate::toolkit::base_layer::apply_overrides`] take these values.

use gpui_base::ResizableTheme;
use native_theme::ResolvedTheme;

use super::Mapped;
use crate::toolkit::base_layer::ScrollbarGeometry;

/// The scrollbar's geometry, from the 0.8.0 model: the vertical track's and
/// thumb's widths, the thumb's corner radius (the layout's where the thumb
/// states none), the thumb's minimum length,
/// the track's fill, the window's border colour, and the thumb's fill at
/// rest, hovered and pressed.
pub fn scrollbar_geometry(r: &ResolvedTheme) -> Mapped<ScrollbarGeometry> {
    super::scrollbar_geometry(r)
}

/// The splitter's theme, from the 0.8.0 model: the resize-handle colours,
/// the splitter's handle fill at rest and hovered
/// (`splitter.handle(NONE).fill`, `splitter.handle(HOVER).fill`). Upstream
/// projects `border` / `drag_border` into the same two slots
/// (gpui-component `src/theme/mod.rs:481-482`); gpui-base's own line is a
/// constant 1 px (gpui-base `src/resizable/resize_handle.rs:13`), and
/// `splitter.divider_width` is drawn by the connector's own renderer,
/// [`crate::widgets::splitter_handle`], which `crate::widgets::h_resizable`,
/// `v_resizable` and `DockSkin` install.
///
/// They reach every handle gpui-base draws with its built-in line: groups
/// built with `gpui_base::h_resizable` / `v_resizable` (re-exported as
/// `gpui_kit::base::h_resizable` / `v_resizable`), which install no renderer
/// (gpui-base `src/resizable/resize_handle.rs:348-378`) — the splitter's
/// colours at that 1 px width, not `splitter.divider_width`, the hover colour
/// only while the handle is dragged. They do not reach gpui-component 0.9.1's
/// `h_resizable` / `v_resizable`, which install gpui-component's own
/// renderer (a `border` hairline and a `muted_foreground` pill,
/// gpui-component `src/resizable.rs:28-31, 119, 130-137`), nor `Settings`'
/// divider or the dock's edges, which install it internally
/// (`src/setting/settings.rs:944`, `src/dock/dock.rs:153`).
pub fn resizable_theme(r: &ResolvedTheme) -> Mapped<ResizableTheme> {
    super::resizable_theme(r)
}

#[cfg(test)]
mod tests {
    use native_theme::{Preset, Theme, ThemeContext};

    use super::*;

    /// Every public function returns what the internal mapping returns.
    #[test]
    fn every_value_is_the_internal_mappings() {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            assert_eq!(scrollbar_geometry(&r), super::super::scrollbar_geometry(&r));
            let handles = |t: Mapped<ResizableTheme>| t.map(|t| (t.handle, t.active_handle));
            assert_eq!(
                handles(resizable_theme(&r)),
                handles(super::super::resizable_theme(&r))
            );
        }
    }
}
