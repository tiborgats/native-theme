//! The shadows of a switch's thumb, which no style of iced's toggler holds.

use std::sync::Arc;

use iced_core::{Background, Border, Rectangle};
use native_theme::{ResolvedTheme, ShadowLayer, WidgetState};

use crate::paint::{Look, paint_part_at, rounded_or, shadows_of};
use crate::switch_track::Face;
use crate::{LineAlign, Mapped};

/// A thumb's face, on or not.
type Shown = (Face, bool);

/// The layers of `switch.thumb` in each of its faces, off and on.
#[derive(Debug)]
pub(crate) struct ThumbShadows(Vec<(Shown, Arc<[ShadowLayer]>)>);

impl ThumbShadows {
    /// The layers `r` states in each state, none where it states none. A
    /// disabled thumb's that are the enabled one's fade with the switch by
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
        let mut all = Vec::with_capacity(Face::ALL.len().saturating_mul(2));
        for face in Face::ALL {
            for (is_toggled, on) in [(false, WidgetState::NONE), (true, WidgetState::CHECKED)] {
                let layers = at(face.state() | on)?;
                let enabled = match face {
                    Face::Disabled => Some(Face::Rest),
                    Face::DisabledHovered => Some(Face::Hovered),
                    _ => None,
                };
                let layers = match (opacity, enabled) {
                    (Some(opacity), Some(enabled)) if layers == at(enabled.state() | on)? => layers
                        .iter()
                        .map(|layer| {
                            let mut layer = *layer;
                            layer.color.a *= opacity;
                            layer
                        })
                        .collect(),
                    _ => layers,
                };
                all.push(((face, is_toggled), layers));
            }
        }
        Ok(Self(all))
    }

    /// The layers of a thumb in `look`; none where it has none.
    fn layers(&self, look: (Face, bool)) -> Option<&Arc<[ShadowLayer]>> {
        let (_, layers) = self.0.iter().find(|(own, _)| *own == look)?;
        Some(layers).filter(|layers| !layers.is_empty())
    }

    /// The round thumb in `look` at `bounds` over its shadows; `false`, and
    /// nothing drawn, where it has none.
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        (fill, border): (Background, Border),
        look: (Face, bool),
    ) -> bool {
        let Some(layers) = self.layers(look) else {
            return false;
        };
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
                            (Face::Rest, is_toggled),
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
        let shadows = ThumbShadows::of(&r, 20.0)?;
        let alpha = |face| {
            let layers = shadows.layers((face, false))?;
            layers.first().map(|layer| layer.color.a)
        };
        assert_eq!(alpha(Face::Rest), Some(1.0));
        assert_eq!(alpha(Face::Disabled), Some(opacity));
        Ok(())
    }

    /// Under every preset a thumb has as many layers as its state states,
    /// off and on: on macOS 26 and 27 some in every enabled one, held too,
    /// and none in a disabled one. Without the disabled state read the
    /// shadow would stay under a disabled thumb.
    #[test]
    fn a_thumb_has_the_shadows_of_its_state() -> TestResult {
        for &preset in Preset::ALL {
            for context in [ThemeContext::light(), ThemeContext::dark()] {
                let r = Model::preset(preset).resolve(&context);
                let shadows = ThumbShadows::of(&r, 20.0)?;
                for face in Face::ALL {
                    for (is_toggled, on) in
                        [(false, WidgetState::NONE), (true, WidgetState::CHECKED)]
                    {
                        let stated = (r.switch.thumb(face.state() | on).shadows)
                            .filter(|layers| !layers.is_empty());
                        let drawn = shadows.layers((face, is_toggled));
                        assert_eq!(
                            drawn.map(|layers| layers.len()),
                            stated.map(|layers| layers.len()),
                            "{preset:?}, {face:?}, on {is_toggled}"
                        );
                    }
                }
            }
        }
        for preset in [Preset::MacosTahoe, Preset::MacosGoldenGate] {
            let r = Model::preset(preset).resolve(&ThemeContext::light());
            let shadows = ThumbShadows::of(&r, 20.0)?;
            for face in Face::ALL {
                let enabled = !matches!(face, Face::Disabled | Face::DisabledHovered);
                let drawn = shadows.layers((face, true)).is_some();
                assert_eq!(drawn, enabled, "{preset:?}, {face:?}");
            }
        }
        Ok(())
    }

    /// A shadow stated for the pressed thumb alone is the pressed one's
    /// alone. Without the states read it is drawn in none.
    #[test]
    fn a_held_thumbs_own_shadow_is_drawn_while_it_is_held() -> TestResult {
        let bare = SwitchRule::new().thumb(PartPatch::new().shadows(None));
        let held = SwitchRule::new()
            .states(WidgetState::PRESSED)
            .thumb(PartPatch::new().shadows(Some(Arc::from([red()]))));
        let r = Model::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().switch(bare).switch(held))
            .resolve(&ThemeContext::light());
        let shadows = ThumbShadows::of(&r, 20.0)?;
        for face in Face::ALL {
            let pressed = matches!(face, Face::Pressed | Face::PressedHovered);
            let drawn = shadows.layers((face, false)).is_some();
            assert_eq!(drawn, pressed, "{face:?}");
        }
        Ok(())
    }
}
