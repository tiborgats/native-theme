//! Native values for the gpui-base layer, which paints scrollbars and resize
//! handles without going through gpui-component.
//!
//! gpui-component's `Theme::change`, `sync_system_appearance` and `sync_base`
//! rebuild `gpui_base::Theme` with fixed scrollbar styles (gpui-component
//! `src/theme/mod.rs:466-519`), so these values are written after every such
//! rebuild by the observer `apply` installs (`crate::apply`). The
//! rebuild also carries 0.7.0's plot theme (`:516`), which this module leaves
//! as upstream projects it.
//!
//! Upstream citations in this module are verified against gpui-component 1.2.0,
//! gpui-base 1.2.0 and gpui 0.3.0.

use gpui::{App, Hsla, Pixels, px};
use gpui_base::{ResizableTheme, Theme as BaseTheme};
use gpui_component::scroll::ScrollbarStyles;
/// The scrollbar values written onto gpui-base, computed from a
/// [`ResolvedTheme`](native_theme::ResolvedTheme).
///
/// Exists because gpui-base's style structs have private fields and derive
/// only `Clone, Default` (gpui-base `src/scrollbar.rs:705, 732, 771`),
/// so the geometry is computed into this inspectable struct, tested, and then
/// converted with one setter per field by [`scrollbar_styles`].
///
/// A geometry of its own for [`scrollbar_styles`] or [`apply_overrides`] is
/// made by [`crate::base_layer::scrollbar_geometry`] and edited field
/// by field.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ScrollbarGeometry {
    /// `scrollbar.track(NONE; orientation=Vertical).min_size[0]`, applied to
    /// all three track states.
    pub track_width: Pixels,
    /// `scrollbar.thumb(NONE; orientation=Vertical).min_size[0]`, applied to
    /// all three thumb states.
    pub thumb_width: Pixels,
    /// `scrollbar.thumb(NONE; orientation=Vertical).margin` on the side at the
    /// view's edge where stated, else `((track_width − thumb_width) /
    /// 2).max(0)`, which centres the thumb; gpui-base anchors it `inset` from
    /// the track's outer edge
    /// (gpui-base `src/scrollbar.rs:1347-1397`, painted at `:1696-1730`: 0.6.4
    /// moved the arithmetic into a private `ThumbGeometry`, which subtracts
    /// `2 × inset` from the thumb length and clamps the inset to half of it).
    /// [`scrollbar_styles`] therefore passes `min_thumb_length + 2 × inset` as
    /// the thumb's minimum, so the drawn thumb is at least the stated one; a
    /// proportional thumb still loses `2 × inset` along the axis, which the
    /// one inset gpui-base takes for both directions cannot avoid.
    pub thumb_inset: Pixels,
    /// `scrollbar.thumb(NONE; orientation=Vertical).corners` where stated
    /// as one radius (a pill as gpui-component's full radius, which
    /// gpui-base clamps to half the thumb, `clamp_thumb_radius`), else
    /// `layout.corner_radius`, upstream's projection (gpui-component
    /// `src/theme/mod.rs:482-502`). gpui-base draws square ends wherever
    /// `theme.tokens.radius.md` is 0, whatever this says (`scrollbar.rs`,
    /// `Element for Scrollbar`, `paint`).
    pub thumb_radius: Pixels,
    /// `scrollbar.min_thumb_length`, the drawn thumb's minimum length along
    /// the axis (see `thumb_inset` for what gpui-base is given).
    pub min_thumb_length: Pixels,
    /// `scrollbar.track(NONE).fill`, all three track states (upstream uses
    /// one colour).
    pub track: Hsla,
    /// `colors.window.border` for the active track border, mirroring upstream
    /// (`src/theme/mod.rs:481`).
    pub track_active_border: Hsla,
    /// `scrollbar.thumb(UNFOCUSED_VIEW).fill`, gpui-component's own
    /// `scrollbar_thumb` where the theme leaves it unstated.
    pub thumb: Hsla,
    /// `scrollbar.thumb(HOVER).fill`.
    pub thumb_hover: Hsla,
    /// `scrollbar.thumb(PRESSED).fill`, or `thumb_hover` where no rule states
    /// it for `PRESSED`; upstream
    /// itself puts the hover colour in the active slot (`theme/mod.rs:503-512`).
    pub thumb_active: Hsla,
}

/// The theme's values a [`ScrollbarGeometry`] is made of, read from the 0.8.0
/// model by the connector's `next` module and made into the geometry by
/// [`geometry_of`].
pub(crate) struct ScrollbarSource {
    /// `None` where the theme states none: gpui-base's own,
    /// [`UPSTREAM_TRACK_WIDTH`].
    pub(crate) groove_width: Option<f32>,
    /// `None` where the theme states none: gpui-base's own,
    /// [`UPSTREAM_THUMB_WIDTH`].
    pub(crate) thumb_width: Option<f32>,
    /// The thumb's distance from the track's side at the view's edge; `None`
    /// where the theme states none: it is centred.
    pub(crate) thumb_margin: Option<f32>,
    /// The thumb's own corner radius, the layout's where the theme states
    /// none for the thumb.
    pub(crate) corner_radius: f32,
    pub(crate) min_thumb_length: f32,
    pub(crate) track: Hsla,
    pub(crate) border: Hsla,
    pub(crate) thumb: Hsla,
    pub(crate) thumb_hover: Hsla,
    /// `None` where the theme leaves the pressed thumb unset (a soft option).
    pub(crate) thumb_active: Option<Hsla>,
}

/// gpui-base's own track width, `WIDTH` (gpui-base 1.0.0
/// `src/scrollbar.rs:22`), the scroll bar's where the theme states none.
pub(crate) const UPSTREAM_TRACK_WIDTH: f32 = 16.0;

/// gpui-base's own thumb width, `THUMB_WIDTH` (gpui-base 1.0.0
/// `src/scrollbar.rs:25`), which gpui-component's projection keeps on a
/// desktop (gpui-component 1.0.0 `src/theme/mod.rs:449-458`).
pub(crate) const UPSTREAM_THUMB_WIDTH: f32 = 6.0;

/// gpui-base's own thumb inset, `THUMB_INSET` (gpui-base 1.0.0
/// `src/scrollbar.rs:27`), where the theme states neither width.
const UPSTREAM_THUMB_INSET: f32 = 4.0;

/// The geometry of `s`: [`ScrollbarGeometry`]'s fields, as its field docs
/// say; where the theme states neither width, gpui-base's own widths and,
/// where it states no margin either, inset.
pub(crate) fn geometry_of(s: &ScrollbarSource) -> ScrollbarGeometry {
    let groove = s.groove_width.unwrap_or(UPSTREAM_TRACK_WIDTH);
    let thumb = s.thumb_width.unwrap_or(UPSTREAM_THUMB_WIDTH);
    let inset = match s.thumb_margin {
        Some(margin) => margin.max(0.0),
        None if s.groove_width.is_none() && s.thumb_width.is_none() => UPSTREAM_THUMB_INSET,
        None => ((groove - thumb) / 2.0).max(0.0),
    };
    ScrollbarGeometry {
        track_width: px(groove),
        thumb_width: px(thumb),
        thumb_inset: px(inset),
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
/// (gpui-base `src/scrollbar.rs:713-762`).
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
/// (`src/scrollbar.rs:1358-1363`), so the drawn thumb is at least the stated
/// minimum.
fn thumb_min_length(g: &ScrollbarGeometry) -> Pixels {
    px(f32::from(g.min_thumb_length) + 2.0 * f32::from(g.thumb_inset))
}

/// [`crate::base_layer::resizable_theme`] of the splitter's `divider`
/// and `hover` colours.
pub(crate) fn resizable_theme_of(divider: Hsla, hover: Hsla) -> ResizableTheme {
    let mut theme = ResizableTheme::default();
    theme.handle = Some(divider);
    theme.active_handle = Some(hover);
    theme
}

/// Write both onto `gpui_base::Theme`, keeping the scrollbar `mode()` and
/// `motion()` upstream projected. Never panics: `gpui_base::Theme::global_mut`
/// creates a default when the global is absent (gpui-base
/// `src/theme.rs:42-47`).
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
    use crate::{Mapped, fill, fill_of, hsla, state_fill_of, stated};
    use native_theme::{
        Orientation, PartPatch, PartStated, Preset, ScrollbarRule, StyleQuery, Theme, ThemeContext,
        ThemePatch, WidgetState,
    };

    /// The vertical bar's query at rest, where the groove's and the thumb's
    /// widths are read.
    fn vertical() -> StyleQuery {
        StyleQuery::<()>::new(WidgetState::NONE).orientation(Orientation::Vertical)
    }

    /// The groove's and the thumb's stated widths of `r`.
    fn widths(r: &native_theme::ResolvedTheme) -> Mapped<(f32, f32)> {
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

    /// The thumb's stated distance from the view's edge at the right, where
    /// these themes, resolved left to right, have their vertical bar.
    fn margin(r: &native_theme::ResolvedTheme) -> Option<f32> {
        let thumb = r.scrollbar.thumb(vertical());
        let stated = thumb.stated.contains(PartStated::MARGIN_RIGHT);
        stated.then_some(thumb.margin.right)
    }

    /// Every bundled preset, light and dark, resolved, with its label.
    fn every_resolved() -> Vec<(String, native_theme::ResolvedTheme)> {
        let mut all = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let label = format!("{preset:?}/{:?}", ctx.scheme);
                all.push((label, Theme::preset(preset).resolve(&ctx)));
            }
        }
        all
    }

    /// §8.2: every receiver value is a theme home or, for a thumb without a
    /// stated margin, the centring derivation,
    /// on every bundled preset and scheme; the thumb at rest where a preset
    /// states its fill (one that leaves it unstated takes gpui-component's,
    /// `crate::tests::an_unstated_rest_thumb_is_gpui_components_own`).
    #[test]
    fn scrollbar_geometry_matches_theme_fields() -> Mapped<()> {
        let (mut stated_thumbs, mut stated_margins) = (0usize, 0usize);
        for (at, r) in every_resolved() {
            let s = &r.scrollbar;
            let (groove, thumb) = widths(&r)?;
            let g = crate::base_layer::scrollbar_geometry(&r)?;
            assert_eq!(g.track_width, px(groove), "{at}");
            assert_eq!(g.thumb_width, px(thumb), "{at}");
            let inset = margin(&r).unwrap_or(((groove - thumb) / 2.0).max(0.0));
            assert_eq!(g.thumb_inset, px(inset), "{at}");
            stated_margins += usize::from(margin(&r).is_some());
            let corner = crate::radius_of(&s.thumb(vertical())).unwrap_or(r.layout.corner_radius);
            assert_eq!(g.thumb_radius, px(corner.max(0.0)), "{at}");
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
        assert!(stated_margins > 0, "no preset states the thumb's margin");
        Ok(())
    }

    /// 3813: the thumb's own corners where the theme states them, KDE's
    /// 4.5005 (probe FP2: the path's 4 and the pen's half, which gpui-base
    /// clamps to half the thumb, circular); the layout's radius only where
    /// they are unstated.
    #[test]
    fn a_stated_thumb_corner_is_the_thumb_radius() -> Mapped<()> {
        let kde = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(
            crate::base_layer::scrollbar_geometry(&kde)?.thumb_radius,
            px(4.5005),
            "kde-breeze's handle"
        );
        let unstated = every_resolved()
            .into_iter()
            .find(|(_, r)| crate::radius_of(&r.scrollbar.thumb(vertical())).is_none());
        if let Some((at, r)) = unstated {
            assert_eq!(
                crate::base_layer::scrollbar_geometry(&r)?.thumb_radius,
                px(r.layout.corner_radius),
                "{at}: the layout's radius"
            );
        }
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
                crate::base_layer::scrollbar_geometry(&r)?.thumb_inset,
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
            let t = crate::base_layer::resizable_theme(&r)?;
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
    /// shorter by the inset at both ends (`src/scrollbar.rs:1358-1363`), so
    /// the drawn minimum is the stated one only when `min_length` pays for
    /// both insets: kde-breeze's centred thumb takes the groove's room beside
    /// it, windows-11's twice its margin.
    #[test]
    fn the_drawn_thumb_is_at_least_the_stated_minimum() -> Mapped<()> {
        for preset in [Preset::KdeBreeze, Preset::Windows11] {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            let min = r.scrollbar.min_thumb_length;
            let (groove, thumb) = widths(&r)?;
            let g = crate::base_layer::scrollbar_geometry(&r)?;
            let insets = margin(&r).map_or(groove - thumb, |margin| 2.0 * margin);
            assert_eq!(thumb_min_length(&g), px(min + insets), "{preset:?}");
        }
        Ok(())
    }

    /// `ScrollbarStyles` is opaque (private fields, `Clone + Default` only);
    /// the conversion is one setter per field, so the test only proves it builds.
    #[test]
    fn scrollbar_styles_builds() -> Mapped<()> {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
        let _styles: ScrollbarStyles =
            scrollbar_styles(&crate::base_layer::scrollbar_geometry(&r)?);
        Ok(())
    }
}
