//! How large a [`Spinner`] is drawn in a place of the application's size.

use native_theme::SpinnerWidget;

use super::{Drawn, Spinner};

/// The sizes a theme's spinner is drawn at in such a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sizes {
    /// `spinner.min_diameter`.
    least: f32,
    /// `spinner.max_diameter`; `None` where it is unstated, and the spinner
    /// then fills every place where [`scales`](Self::scales), else keeps its
    /// `spinner.diameter` in each.
    most: Option<f32>,
    /// `spinner.stroke_scales`: the arc's stroke is the same part of its
    /// diameter at every size (`SpinnerWidget::stroke_at`).
    scales: bool,
}

impl Sizes {
    pub(crate) fn of(spinner: &SpinnerWidget) -> Self {
        Self {
            least: spinner.min_diameter,
            most: (spinner.max_diameter).filter(|most| most.is_finite() && *most > 0.0),
            scales: spinner.stroke_scales == Some(true),
        }
    }
}

impl Spinner {
    /// This spinner in the middle of a square `side` across, in place of the
    /// theme's `spinner.room`. Where the theme states `spinner.max_diameter`
    /// it fills the square up to that size, and where it states none but
    /// that the stroke grows with the spinner (`spinner.stroke_scales`) the
    /// whole square, no smaller than `spinner.min_diameter`, the wheel's
    /// spokes growing and shrinking with it, the arc's stroke where
    /// `spinner.stroke_scales` says so; elsewhere it stays `spinner.diameter` across. A `side` that
    /// is no length leaves it as it is.
    #[must_use]
    pub fn in_place(self, side: f32) -> Self {
        if !side.is_finite() || side < 0.0 {
            return self;
        }
        let filled = match self.sizes.most {
            Some(most) => side.min(most),
            None if self.sizes.scales => side,
            None => return Self { room: side, ..self },
        };
        let diameter = filled.max(self.sizes.least);
        let stroke_width = if self.sizes.scales && self.diameter > 0.0 {
            self.stroke_width * diameter / self.diameter
        } else {
            self.stroke_width
        };
        let drawn = match self.drawn {
            Drawn::Wheel(wheel) if self.diameter > 0.0 => {
                Drawn::Wheel(wheel.scaled(diameter / self.diameter))
            }
            drawn => drawn,
        };
        Self {
            drawn,
            diameter,
            stroke_width,
            room: side,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use native_theme::icons::IconSet;
    use native_theme::{Preset, ResolvedTheme, SpinnerKind, Theme, ThemeContext, ThemePatch};

    use crate::widgets::Window;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// kde-breeze with an arc 20 across in strokes of 2, from 8 to `most`.
    fn arc(most: Option<f32>, scales: bool) -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.apply_patch(&ThemePatch::from_toml(&format!(
            "[widgets.spinner]\ndiameter = 20.0\nmin_diameter = 8.0\nstroke_width = 2.0\n\
             stroke_scales = {scales}\n"
        ))?);
        r.spinner.kind = Some(SpinnerKind::Arc);
        r.spinner.max_diameter = most;
        Ok(r)
    }

    /// A spinner fills the place the application gives it up to the theme's
    /// greatest diameter and stands in a larger one at that; no smaller than
    /// the least one; its stroke the model's at that diameter. Where the
    /// theme states no greatest one it fills the whole place if its stroke
    /// grows with it, and stays at its own size if not, as it does in no
    /// such place. Without the reader each is 20 across.
    #[test]
    fn a_spinner_fills_its_place_up_to_the_greatest_diameter() -> TestResult {
        for (most, scales, side, diameter, stroke) in [
            (Some(64.0), true, 40.0, 40.0, 4.0),
            (Some(64.0), true, 100.0, 64.0, 6.4),
            (Some(64.0), false, 100.0, 64.0, 2.0),
            (Some(64.0), true, 10.0, 10.0, 1.0),
            (Some(64.0), true, 4.0, 8.0, 0.8),
            (None, true, 100.0, 100.0, 10.0),
            (None, true, 4.0, 8.0, 0.8),
            (None, false, 100.0, 20.0, 2.0),
        ] {
            let what = format!("{most:?}, {scales}, in {side}");
            let r = arc(most, scales)?;
            let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
            assert_eq!((spinner.diameter, spinner.stroke_width), (20.0, 2.0));
            let placed = spinner.in_place(side);
            assert_eq!((placed.diameter, placed.room), (diameter, side), "{what}");
            assert!((placed.stroke_width - stroke).abs() < 1e-5, "{what}");
            assert!((r.spinner.stroke_at(diameter) - stroke).abs() < 1e-5);
        }
        let r = arc(Some(64.0), true)?;
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?;
        assert_eq!(spinner.clone().in_place(f32::NAN).room, spinner.room);
        Ok(())
    }

    /// In a place of 100 the arc, 64 across in a stroke of 6.4, stands in the
    /// middle: held still it goes clockwise from the right, so at the place's
    /// middle height it is drawn from 75.6 to 82 across and not past that,
    /// nor 20 across.
    #[test]
    fn a_spinner_stands_in_the_middle_of_a_larger_place() -> TestResult {
        let r = arc(Some(64.0), true)?;
        let spinner = crate::spinner(&r, IconSet::SfSymbols, None)?.in_place(100.0);
        let shown = spinner.view::<(), _>(std::time::Duration::ZERO, true);
        let mut window = Window::new(shown, iced_core::Size::new(120.0, 120.0))?;
        let shot = window.shot(1.0);
        let inked = |x: usize, y: usize| {
            let at = (y * 120 + x) * 4;
            (shot.get(at..at + 3)).is_some_and(|px| px.iter().any(|channel| *channel < 250))
        };
        for (x, ink) in [
            (50, false),
            (59, false),
            (74, false),
            (78, true),
            (83, false),
        ] {
            assert_eq!(inked(x, 51), ink, "{x}");
        }
        Ok(())
    }
}
