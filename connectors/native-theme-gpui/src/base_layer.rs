//! Native values for the gpui-base layer, which paints scrollbars and resize
//! handles without going through gpui-component.
//!
//! gpui-component's `Theme::change`, `sync_system_appearance` and `sync_base`
//! rebuild `gpui_base::Theme` with fixed scrollbar styles (gpui-component
//! `src/theme/mod.rs:412-465`), so these values are written after every such
//! rebuild by the observer `apply` installs (`crate::apply`). The
//! rebuild also carries 0.7.0's plot theme (`:462`), which this module leaves
//! as upstream projects it.
//!
//! Upstream citations in this module are verified against gpui-component 0.9.1,
//! gpui-base 0.9.1 and gpui-pre 0.3.12.

use gpui::{App, Hsla, Pixels, px};
use gpui_base::{ResizableTheme, Theme as BaseTheme};
use gpui_component::scroll::ScrollbarStyles;
use native_theme::theme::ResolvedTheme;

use crate::colors::rgba_to_hsla;

/// The scrollbar values written onto gpui-base, computed from a
/// [`ResolvedTheme`].
///
/// Exists because gpui-base's style structs have private fields and derive
/// only `Clone, Default` (gpui-base `src/scrollbar.rs:640, 667, 706`),
/// so the geometry is computed into this inspectable struct, tested, and then
/// converted with one setter per field by [`scrollbar_styles`].
///
/// A geometry of its own for [`scrollbar_styles`] or [`apply_overrides`] is
/// made by [`scrollbar_geometry`] and edited field by field.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScrollbarGeometry {
    /// `scrollbar.groove_width`, applied to all three track states.
    pub track_width: Pixels,
    /// `scrollbar.thumb_width`, applied to all three thumb states.
    pub thumb_width: Pixels,
    /// `((groove_width − thumb_width) / 2).max(0)`: centres the thumb, which
    /// gpui-base anchors `inset` from the track's outer edge
    /// (gpui-base `src/scrollbar.rs:1214-1245`, painted at `:1525-1550`: 0.6.4
    /// moved the arithmetic into a private `ThumbGeometry`, which subtracts
    /// `2 × inset` from the thumb length and clamps the inset to half of it).
    /// [`scrollbar_styles`] therefore passes `min_thumb_length + 2 × inset` as
    /// the thumb's minimum, so the drawn thumb is at least the stated one; a
    /// proportional thumb still loses `2 × inset` along the axis, which the
    /// one inset gpui-base takes for both directions cannot avoid.
    pub thumb_inset: Pixels,
    /// `defaults.border.corner_radius`, mirroring upstream's projection
    /// (gpui-component `src/theme/mod.rs:428-448`); the theme has no
    /// scrollbar radius and platform-facts records none.
    pub thumb_radius: Pixels,
    /// `scrollbar.min_thumb_length`, the drawn thumb's minimum length along
    /// the axis (see `thumb_inset` for what gpui-base is given).
    pub min_thumb_length: Pixels,
    /// `scrollbar.track_color`, all three track states (upstream uses one colour).
    pub track: Hsla,
    /// `defaults.border.color` for the active track border, mirroring upstream
    /// (`src/theme/mod.rs:427`).
    pub track_active_border: Hsla,
    /// `scrollbar.thumb_color`.
    pub thumb: Hsla,
    /// `scrollbar.thumb_hover_color`.
    pub thumb_hover: Hsla,
    /// `scrollbar.thumb_active_color`, or `thumb_hover_color` when the theme
    /// leaves it unset (a soft option); upstream
    /// itself puts the hover colour in the active slot (`theme/mod.rs:449-458`).
    pub thumb_active: Hsla,
}

/// Compute the scrollbar values: each a theme field, but the thumb's inset,
/// which centres the thumb in the groove.
#[must_use]
pub fn scrollbar_geometry(resolved: &ResolvedTheme) -> ScrollbarGeometry {
    let sb = &resolved.scrollbar;
    let d = &resolved.defaults;
    geometry_of(&ScrollbarSource {
        groove_width: sb.groove_width,
        thumb_width: sb.thumb_width,
        corner_radius: d.border.corner_radius,
        min_thumb_length: sb.min_thumb_length,
        track: rgba_to_hsla(sb.track_color),
        border: rgba_to_hsla(d.border.color),
        thumb: rgba_to_hsla(sb.thumb_color),
        thumb_hover: rgba_to_hsla(sb.thumb_hover_color),
        thumb_active: sb.thumb_active_color.map(rgba_to_hsla),
    })
}

/// The theme's values a [`ScrollbarGeometry`] is made of, read from a 0.7.2
/// resolved theme by [`scrollbar_geometry`] and from the 0.8.0 model by the
/// connector's `next` module, so both share [`geometry_of`].
pub(crate) struct ScrollbarSource {
    pub(crate) groove_width: f32,
    pub(crate) thumb_width: f32,
    pub(crate) corner_radius: f32,
    pub(crate) min_thumb_length: f32,
    pub(crate) track: Hsla,
    pub(crate) border: Hsla,
    pub(crate) thumb: Hsla,
    pub(crate) thumb_hover: Hsla,
    /// `None` where the theme leaves the pressed thumb unset (a soft option).
    pub(crate) thumb_active: Option<Hsla>,
}

/// The geometry of `s`: [`ScrollbarGeometry`]'s fields, as its field docs
/// say.
pub(crate) fn geometry_of(s: &ScrollbarSource) -> ScrollbarGeometry {
    ScrollbarGeometry {
        track_width: px(s.groove_width),
        thumb_width: px(s.thumb_width),
        thumb_inset: px(((s.groove_width - s.thumb_width) / 2.0).max(0.0)),
        thumb_radius: px(s.corner_radius),
        min_thumb_length: px(s.min_thumb_length),
        track: s.track,
        track_active_border: s.border,
        thumb: s.thumb,
        thumb_hover: s.thumb_hover,
        thumb_active: s.thumb_active.unwrap_or(s.thumb_hover),
    }
}

/// One setter per field onto gpui-base's builders
/// (gpui-base `src/scrollbar.rs:648-697`).
#[must_use]
pub fn scrollbar_styles(g: &ScrollbarGeometry) -> ScrollbarStyles {
    ScrollbarStyles::default()
        .track(|s| s.bg(g.track).width(g.track_width))
        .track_hover(|s| s.bg(g.track).width(g.track_width))
        .track_active(|s| {
            s.bg(g.track)
                .border_color(g.track_active_border)
                .width(g.track_width)
        })
        .thumb(|s| {
            s.bg(g.thumb)
                .width(g.thumb_width)
                .inset(g.thumb_inset)
                .radius(g.thumb_radius)
                .min_length(thumb_min_length(g))
        })
        .thumb_hover(|s| {
            s.bg(g.thumb_hover)
                .width(g.thumb_width)
                .inset(g.thumb_inset)
                .radius(g.thumb_radius)
                .min_length(thumb_min_length(g))
        })
        .thumb_active(|s| {
            s.bg(g.thumb_active)
                .width(g.thumb_width)
                .inset(g.thumb_inset)
                .radius(g.thumb_radius)
                .min_length(thumb_min_length(g))
        })
}

/// The `min_length` gpui-base takes for the thumb: `min_thumb_length` and the
/// inset at both ends, which gpui-base takes off the clamped length
/// (`src/scrollbar.rs:1225-1230`), so the drawn thumb is at least the stated
/// minimum.
fn thumb_min_length(g: &ScrollbarGeometry) -> Pixels {
    px(f32::from(g.min_thumb_length) + 2.0 * f32::from(g.thumb_inset))
}

/// Resize-handle colours from the splitter. Upstream projects
/// `border` / `drag_border` into the same two slots
/// (gpui-component `src/theme/mod.rs:460-461`); the handle width is a
/// constant upstream (gpui-base `src/resizable/resize_handle.rs:13`), out of
/// the caller's reach: upstream work (ROADMAP.md, *Upstream receivers for the
/// gpui connector*).
///
/// They reach every handle gpui-base draws with its built-in line: groups
/// built with `gpui_base::h_resizable` / `v_resizable` (re-exported as
/// `gpui_kit::base::h_resizable` / `v_resizable`), which install no renderer
/// (gpui-base `src/resizable/resize_handle.rs:357-384`) — the splitter's
/// colours at that 1 px width, not `splitter.divider_width`, the hover colour
/// only while the handle is dragged. They do not reach gpui-component 0.9.1's
/// `h_resizable` / `v_resizable`, which install gpui-component's own
/// renderer (a `border` hairline and a `muted_foreground` pill,
/// gpui-component `src/resizable.rs:28-31, 108, 119-126`), nor `Settings`'
/// divider or the dock's edges, which install it internally
/// (`src/setting/settings.rs:465`, `src/dock/dock.rs:142`).
#[must_use]
pub fn resizable_theme(resolved: &ResolvedTheme) -> ResizableTheme {
    resizable_theme_of(
        rgba_to_hsla(resolved.splitter.divider_color),
        rgba_to_hsla(resolved.splitter.hover_color),
    )
}

/// [`resizable_theme`] of the splitter's `divider` and `hover` colours.
pub(crate) fn resizable_theme_of(divider: Hsla, hover: Hsla) -> ResizableTheme {
    let mut theme = ResizableTheme::default();
    theme.handle = Some(divider);
    theme.active_handle = Some(hover);
    theme
}

/// Write both onto `gpui_base::Theme`, keeping the scrollbar `mode()` and
/// `motion()` upstream projected. Never panics: `gpui_base::Theme::global_mut`
/// creates a default when the global is absent (gpui-base
/// `src/theme.rs:40-45`).
///
/// Public so an application that writes the base theme itself can restore the
/// native values; the observer `crate::apply` installs calls the same function.
pub fn apply_overrides(g: &ScrollbarGeometry, r: ResizableTheme, cx: &mut App) {
    let styles = scrollbar_styles(g);
    let base = BaseTheme::global_mut(cx);
    base.scrollbar = base.scrollbar.clone().with_styles(styles);
    base.resizable = r;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{self, Mapped, fill, fill_of, hsla, state_fill_of, stated};
    use native_theme::next::{
        Orientation, PartPatch, Preset, ScrollbarRule, StyleQuery, Theme, ThemeContext, ThemePatch,
        WidgetState,
    };

    /// The vertical bar's query at rest, where the groove's and the thumb's
    /// widths are read.
    fn vertical() -> StyleQuery {
        StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical)
    }

    /// The groove's and the thumb's stated widths of `r`.
    fn widths(r: &native_theme::next::ResolvedTheme) -> Mapped<(f32, f32)> {
        let s = &r.scrollbar;
        Ok((
            stated(
                s.track(vertical()).min_size[0],
                "scrollbar.track(NONE; orientation=Vertical).min_size[0]",
            )?,
            stated(
                s.thumb(vertical()).min_size[0],
                "scrollbar.thumb(NONE; orientation=Vertical).min_size[0]",
            )?,
        ))
    }

    /// Every bundled preset, light and dark, resolved, with its label.
    fn every_resolved() -> Vec<(String, native_theme::next::ResolvedTheme)> {
        let mut all = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let label = format!("{preset:?}/{:?}", ctx.scheme);
                all.push((label, Theme::preset(preset).resolve(&ctx)));
            }
        }
        all
    }

    /// §8.2: every receiver value is a theme home or the centring derivation,
    /// on every bundled preset and scheme; the thumb at rest where a preset
    /// states its fill (one that leaves it unstated takes gpui-component's,
    /// `next::tests::an_unstated_rest_thumb_is_gpui_components_own`).
    #[test]
    fn scrollbar_geometry_matches_theme_fields() -> Mapped<()> {
        let mut stated_thumbs = 0usize;
        for (at, r) in every_resolved() {
            let s = &r.scrollbar;
            let (groove, thumb) = widths(&r)?;
            let g = next::base_layer::scrollbar_geometry(&r)?;
            assert_eq!(g.track_width, px(groove), "{at}");
            assert_eq!(g.thumb_width, px(thumb), "{at}");
            assert_eq!(g.thumb_inset, px(((groove - thumb) / 2.0).max(0.0)), "{at}");
            assert_eq!(g.thumb_radius, px(r.layout.corner_radius.max(0.0)), "{at}");
            assert_eq!(g.min_thumb_length, px(s.min_thumb_length), "{at}");
            assert_eq!(
                g.track,
                fill(&s.track(WidgetState::NONE), "scrollbar.track(NONE).fill")?,
                "{at}"
            );
            assert_eq!(
                g.track_active_border,
                hsla(stated(r.colors.window.border, "colors.window.border")?),
                "{at}"
            );
            if let Some(rest) = fill_of(
                &s.thumb(WidgetState::UNFOCUSED_VIEW),
                "scrollbar.thumb(UNFOCUSED_VIEW).fill",
            )? {
                assert_eq!(g.thumb, rest, "{at}");
                stated_thumbs += 1;
            }
            let hover = fill(&s.thumb(WidgetState::HOVER), "scrollbar.thumb(HOVER).fill")?;
            assert_eq!(g.thumb_hover, hover, "{at}");
            assert_eq!(
                g.thumb_active,
                state_fill_of(
                    &s.thumb(WidgetState::PRESSED),
                    "scrollbar.thumb(PRESSED).fill"
                )?
                .unwrap_or(hover),
                "{at}"
            );
        }
        assert!(
            stated_thumbs > 0,
            "no preset states the thumb's fill at rest, so the thumb is not checked"
        );
        Ok(())
    }

    /// The inset derivation clamps at zero when the thumb fills the groove:
    /// the vertical thumb patched 4 px wider than the groove, then as wide.
    #[test]
    fn thumb_inset_is_clamped_when_thumb_fills_the_groove() -> Mapped<()> {
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
        let (groove, _) = widths(&r)?;
        for wide in [groove + 4.0, groove] {
            r.apply_patch(
                &ThemePatch::new().scrollbar(
                    ScrollbarRule::new()
                        .orientation(Orientation::Vertical)
                        .thumb(PartPatch::new().min_size([Some(wide), None])),
                ),
            );
            assert_eq!(widths(&r)?, (groove, wide), "the patch did not take");
            assert_eq!(
                next::base_layer::scrollbar_geometry(&r)?.thumb_inset,
                px(0.0),
                "thumb {wide} px in a {groove} px groove"
            );
        }
        Ok(())
    }

    /// §8.3: upstream's two slots take the splitter's handle fills, at rest
    /// and hovered, on every bundled preset and scheme.
    #[test]
    fn resizable_theme_uses_splitter_colours() -> Mapped<()> {
        for (at, r) in every_resolved() {
            let s = &r.splitter;
            let t = next::base_layer::resizable_theme(&r)?;
            assert_eq!(
                t.handle,
                Some(fill(
                    &s.handle(WidgetState::NONE),
                    "splitter.handle(NONE).fill"
                )?),
                "{at}"
            );
            assert_eq!(
                t.active_handle,
                Some(fill(
                    &s.handle(WidgetState::HOVER),
                    "splitter.handle(HOVER).fill"
                )?),
                "{at}"
            );
        }
        Ok(())
    }

    /// gpui-base clamps the thumb's length to `min_length` and then draws it
    /// shorter by the inset at both ends (`src/scrollbar.rs:1225-1230`), so
    /// the drawn minimum is the stated one only when `min_length` pays for
    /// both insets: `min_thumb_length` and the groove's room beside the
    /// thumb, of which the inset is half
    /// (`scrollbar_geometry_matches_theme_fields`).
    #[test]
    fn the_drawn_thumb_is_at_least_the_stated_minimum() -> Mapped<()> {
        for preset in [Preset::KdeBreeze, Preset::Windows11] {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            let min = r.scrollbar.min_thumb_length;
            let (groove, thumb) = widths(&r)?;
            let g = next::base_layer::scrollbar_geometry(&r)?;
            assert_eq!(
                thumb_min_length(&g),
                px(min + (groove - thumb)),
                "{preset:?}"
            );
        }
        Ok(())
    }

    /// `ScrollbarStyles` is opaque (private fields, `Clone + Default` only);
    /// the conversion is one setter per field, so the test only proves it builds.
    #[test]
    fn scrollbar_styles_builds() -> Mapped<()> {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
        let _styles: ScrollbarStyles = scrollbar_styles(&next::base_layer::scrollbar_geometry(&r)?);
        Ok(())
    }
}
