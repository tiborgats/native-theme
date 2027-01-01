//! The shadows of a switch's thumb, which no style of iced's toggler holds.

use std::sync::Arc;

use iced_core::{Background, Border, Rectangle};
use native_theme::{ResolvedTheme, ShadowLayer, WidgetState};

use crate::paint::{Look, paint_part_at, rounded_or, shadows_of};
use crate::{LineAlign, Mapped};

/// The layers of `switch.thumb`, off and on, enabled and disabled.
#[derive(Debug)]
pub(crate) struct ThumbShadows([[Arc<[ShadowLayer]>; 2]; 2]);

impl ThumbShadows {
    /// The layers `r` states, none where it states none. A disabled thumb's
    /// that are the enabled one's fade with the switch by
    /// `switch.disabled_opacity`; others are drawn as stated.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the painter draws no such layer
    /// ([`shadows_of`]).
    pub(crate) fn of(r: &ResolvedTheme, diameter: f32) -> Mapped<Self> {
        let at = |state: WidgetState| {
            shadows_of(
                &rounded_or(r.switch.thumb(state), diameter / 2.0),
                "switch.thumb(..).shadows",
            )
        };
        let opacity = (r.switch.disabled_opacity).filter(|o| (0.0..1.0).contains(o));
        let pair = |state: WidgetState| -> Mapped<[Arc<[ShadowLayer]>; 2]> {
            let on = at(state)?;
            let off = at(state | WidgetState::DISABLED)?;
            let off = match opacity {
                Some(opacity) if off == on => (off.iter())
                    .map(|layer| {
                        let mut layer = *layer;
                        layer.color.a *= opacity;
                        layer
                    })
                    .collect(),
                _ => off,
            };
            Ok([on, off])
        };
        Ok(Self([
            pair(WidgetState::NONE)?,
            pair(WidgetState::CHECKED)?,
        ]))
    }

    /// The round thumb at `bounds` over its shadows; `false`, and nothing
    /// drawn, where it has none.
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        (fill, border): (Background, Border),
        (is_toggled, enabled): (bool, bool),
    ) -> bool {
        let Self([off, on]) = self;
        let [shown, disabled] = if is_toggled { on } else { off };
        let layers = if enabled { shown } else { disabled };
        if layers.is_empty() {
            return false;
        }
        let look = Look::of_style(Some(fill), border, Arc::clone(layers), LineAlign::Inside);
        paint_part_at(renderer, bounds, &look);
        true
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{
        Color, PartPatch, Preset, SwitchRule, Theme as Model, ThemeContext, ThemePatch,
    };

    use super::*;
    use crate::paint::tests::both_renderers;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// A red line of 2 round the thumb, as a shadow of no blur.
    fn red() -> ShadowLayer {
        ShadowLayer {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 0.0,
            spread: 2.0,
            color: Color::new(1.0, 0.0, 0.0, 1.0),
            inset: false,
        }
    }

    /// A shadow a theme states for the thumb lies round it on both
    /// renderers, in a switch on and off. Without it the switch held no red.
    #[test]
    fn a_thumbs_shadow_is_drawn() -> TestResult {
        let thumb = PartPatch::new().shadows(Some(Arc::from([red()])));
        let r = Model::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().switch(SwitchRule::new().thumb(thumb)))
            .resolve(&ThemeContext::light());
        let shadows = ThumbShadows::of(&r, 20.0)?;
        let bounds = Rectangle {
            x: 10.0,
            y: 10.0,
            width: 20.0,
            height: 20.0,
        };
        let border = iced_core::border::rounded(10.0);
        for backend in both_renderers() {
            for is_toggled in [false, true] {
                let mut drawn = false;
                let seen = crate::paint::tests::painted(backend, 1.0, bounds, |renderer| {
                    crate::scale::with_scale(Some(1.0), || {
                        drawn = shadows.paint(
                            renderer,
                            bounds,
                            (iced_core::Color::WHITE.into(), border),
                            (is_toggled, true),
                        );
                    });
                })?;
                assert!(drawn, "{backend}, on {is_toggled}");
                // The rounds' edges mix a little of their neighbour in.
                let red = (seen.row.iter())
                    .filter(|[r, g, b]| *r > 250 && *g < 12 && *b < 12)
                    .count();
                assert_eq!(red, 4, "{backend}, on {is_toggled}: {:?}", seen.row);
            }
        }
        Ok(())
    }

    /// A disabled thumb's shadow fades with its switch.
    #[test]
    fn a_disabled_thumbs_shadow_fades() -> TestResult {
        let rule = SwitchRule::new().thumb(PartPatch::new().shadows(Some(Arc::from([red()]))));
        let r = Model::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().switch(rule))
            .resolve(&ThemeContext::light());
        let opacity = r.switch.disabled_opacity.ok_or("no opacity stated")?;
        let ThumbShadows([[shown, disabled], _]) = ThumbShadows::of(&r, 20.0)?;
        assert_eq!(shown.first().map(|layer| layer.color.a), Some(1.0));
        assert_eq!(disabled.first().map(|layer| layer.color.a), Some(opacity));
        Ok(())
    }

    /// No preset states one: the thumb stays the quad it was.
    #[test]
    fn a_silent_thumb_has_none() -> TestResult {
        for &preset in Preset::ALL {
            let r = Model::preset(preset).resolve(&ThemeContext::light());
            let stated = [WidgetState::NONE, WidgetState::CHECKED]
                .into_iter()
                .any(|state| r.switch.thumb(state).shadows.is_some());
            let ThumbShadows(all) = ThumbShadows::of(&r, 20.0)?;
            let none = all.iter().flatten().all(|layers| layers.is_empty());
            assert_eq!(none, !stated, "{preset:?}");
        }
        Ok(())
    }
}
