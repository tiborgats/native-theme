//! A check box's or radio button's indicator painted pass by pass
//! (`native_theme::indicator_passes`): Breeze lays a checked one's line
//! twice and the line under the pointer over it (kde-more.md K211), which
//! shows on the pixels the line covers partly.

use gpui::{App, Hsla, Window};
use native_theme::{
    IndicatorFill, IndicatorPass, PartStyle, ResolvedTheme, WidgetState, indicator_passes,
};

use super::fades::{Clocks, Runs, summed, summed_sides};
use super::{Look, stroke_sides_of};
use crate::{Mapped, StrokeSides, fill_of};

/// What a frame paints an indicator's passes from.
#[derive(Clone)]
pub(crate) struct Passes {
    /// The indicator of a theme at a state.
    part: fn(&ResolvedTheme, WidgetState) -> PartStyle,
    /// The indicator's state but for the pointer on it.
    state: WidgetState,
    runs: Runs,
    checked_fill_alpha: Option<f32>,
    hover_line_over: Option<bool>,
    check: Option<(WidgetState, f32)>,
}

impl Passes {
    /// The passes of `r`'s radio button at `state`, or of its check box
    /// where not `round`; `None` where the theme states no fades for its
    /// indicator, which is then drawn by its `transition`
    /// (`PartStyle::stated_fades`).
    pub(crate) fn of(r: &ResolvedTheme, round: bool, state: WidgetState) -> Option<Self> {
        let part: fn(&ResolvedTheme, WidgetState) -> PartStyle = if round {
            |r, state| r.radio.indicator(state)
        } else {
            |r, state| r.checkbox.indicator(state)
        };
        let (checked_fill_alpha, hover_line_over) = if round {
            (r.radio.checked_fill_alpha, r.radio.hover_line_over)
        } else {
            (r.checkbox.checked_fill_alpha, r.checkbox.hover_line_over)
        };
        Some(Self {
            part,
            state,
            runs: Runs::of(part(r, WidgetState::NONE).stated_fades()?),
            checked_fill_alpha,
            hover_line_over,
            check: None,
        })
    }

    /// These passes while the check changes: `check` the flag it turns on
    /// or off and how far it is on; `None` where it stands.
    pub(crate) fn changing(mut self, check: Option<(WidgetState, f32)>) -> Self {
        self.check = check;
        self
    }

    /// `look` as it is painted with `pointer` added to the state, the back
    /// pass first: each pass's fill and line at its opacity, the outer
    /// shadows under the first and the inner ones over the last. The fades
    /// go on by `clocks`; without any each change is at once.
    pub(super) fn looks(
        &self,
        look: &Look,
        pointer: WidgetState,
        clocks: Option<&Clocks>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Look> {
        let state = self.state | pointer;
        let drawn = match clocks {
            Some(clocks) => clocks.sample(&self.runs, state, None, window, cx),
            None => Vec::new(),
        };
        let passes = self.list(state, &drawn);
        let Some(crate::widgets::ThemeSource::Next(r)) = crate::widgets::ThemeSource::of(cx) else {
            return vec![look.clone()];
        };
        let last = passes.len().saturating_sub(1);
        let painted: Mapped<Vec<Look>> = passes
            .iter()
            .enumerate()
            .map(|(at, pass)| {
                let (fill, sides) = self.pass(r, look, pass)?;
                let mut painted = look.clone();
                painted.fill = fill;
                painted.sides = sides;
                painted.fine = true;
                painted.opacity = look.opacity * pass.opacity;
                painted
                    .shadows
                    .retain(|layer| at == if layer.inset { last } else { 0 });
                Ok(painted)
            })
            .collect();
        // Each look is read of a state the frame has mapped already.
        painted.unwrap_or_else(|_| vec![look.clone()])
    }

    /// The passes at `state`, the back one first, its fades `drawn`.
    pub(super) fn list(&self, state: WidgetState, drawn: &[Option<f32>]) -> Vec<IndicatorPass> {
        indicator_passes(
            self.runs.fades(),
            state,
            self.check,
            drawn,
            self.checked_fill_alpha,
            self.hover_line_over,
        )
    }

    /// The fill and the line `pass` lays, at its looks' weights.
    fn pass(
        &self,
        r: &ResolvedTheme,
        look: &Look,
        pass: &IndicatorPass,
    ) -> Mapped<(Option<Hsla>, StrokeSides)> {
        let fill = match &pass.fill {
            Some(IndicatorFill::Looks(states)) => {
                let fills: Mapped<Vec<_>> = states
                    .iter()
                    .map(|&(state, weight)| {
                        Ok((fill_of(&(self.part)(r, state), look.home)?, weight))
                    })
                    .collect();
                summed(fills?)
            }
            Some(IndicatorFill::LineColor { states, alpha }) => {
                let [first, ..] = self.line(r, look, states)?;
                first.map(|(colour, _)| Hsla {
                    a: colour.a * alpha,
                    ..colour
                })
            }
            _ => None,
        };
        Ok((fill, self.line(r, look, &pass.line)?))
    }

    /// The lines of the looks at `states` summed side by side, each colour
    /// and width by its look's weight.
    fn line(
        &self,
        r: &ResolvedTheme,
        look: &Look,
        states: &[(WidgetState, f32)],
    ) -> Mapped<StrokeSides> {
        let lines: Mapped<Vec<_>> = states
            .iter()
            .map(|&(state, weight)| {
                let sides = stroke_sides_of(&(self.part)(r, state), look.home)?;
                Ok((sides, weight))
            })
            .collect();
        Ok(summed_sides(&lines?))
    }
}
