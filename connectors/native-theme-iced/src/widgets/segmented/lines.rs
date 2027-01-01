//! The lines of a segmented control: the one between two segments and the
//! one along the bottom of a segment.

use iced_core::renderer::Quad;
use iced_core::{Color, Rectangle};
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use super::{index_of, table_states};
use crate::opacity::ink;
use crate::paint::bar::Bar;
use crate::paint::pixels::whole_span;
use crate::paint::{PenAt, pen_drawn};
use crate::{Mapped, to_color};

/// The flags of a segment a separator beside it is asked with.
const BESIDE: WidgetState = WidgetState::SELECTED
    .union(WidgetState::HOVER)
    .union(WidgetState::PRESSED);

/// The states a separator is asked in: each union of two neighbours'
/// [`BESIDE`] flags, and a disabled control's.
const BETWEEN: [WidgetState; 10] = [
    WidgetState::NONE,
    WidgetState::SELECTED,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::SELECTED.union(WidgetState::HOVER),
    WidgetState::SELECTED.union(WidgetState::PRESSED),
    WidgetState::HOVER.union(WidgetState::PRESSED),
    BESIDE,
    WidgetState::DISABLED,
    WidgetState::DISABLED.union(WidgetState::SELECTED),
];

/// The separator in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Separator {
    color: Option<Color>,
    /// Its length, centred between the segments; as long as they are high
    /// where the theme states none.
    height: Option<f32>,
}

/// The lines of one control, read once.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lines {
    /// `segmented_control.separator_width`.
    width: f32,
    /// By [`BETWEEN`]; empty where a separator has no width.
    separators: Vec<Separator>,
    /// `segmented_control.indicator`, in the order of [`table_states`].
    indicators: Vec<Option<Bar>>,
}

impl Lines {
    /// The lines of `r`. A disabled segment's indicator drawn as the
    /// enabled one's fades with the control.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states one the painter cannot
    /// draw.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let sc = &r.segmented_control;
        let width = sc.separator_width;
        let separators = if width > 0.0 {
            let colors = crate::mapping::styles::segment_separators(r, &BETWEEN)?;
            (colors.into_iter().zip(BETWEEN))
                .map(|(color, state)| {
                    let PartStyle {
                        min_size: [_, height],
                        ..
                    } = sc.separator(state);
                    Separator { color, height }
                })
                .collect()
        } else {
            Vec::new()
        };
        let indicator =
            |state: WidgetState| Bar::of(&sc.indicator(state), "segmented_control.indicator(..)");
        let window = r.colors.window.background.map(to_color);
        let indicators = (table_states().into_iter())
            .map(|(state, _)| {
                let bar = indicator(state)?;
                match (bar, window.zip(sc.disabled_opacity)) {
                    (Some(bar), Some((window, opacity)))
                        if state.contains(WidgetState::DISABLED) =>
                    {
                        let enabled = state.difference(WidgetState::DISABLED);
                        let rest = match indicator(enabled)? {
                            Some(rest) if rest == bar => Some(rest),
                            _ => indicator(enabled.difference(WidgetState::HOVER))?,
                        };
                        Ok(Some(bar.dimmed(rest.as_ref(), window, opacity)))
                    }
                    (bar, _) => Ok(bar),
                }
            })
            .collect::<Mapped<Vec<_>>>()?;
        Ok(Self {
            width,
            separators,
            indicators,
        })
    }

    /// Whether the separators are narrower than a pixel: one so narrow has
    /// none of its own between two segments and is drawn over their fills,
    /// not under them.
    pub(super) fn are_thin(&self) -> bool {
        self.width * crate::scale::current() < 1.0 && !crate::scale::qt_raster()
    }

    /// Draws the separator between each two neighbours of `segments`, whose
    /// states are `flags`, in the middle of the room between them, from the
    /// right where `rtl`.
    pub(super) fn paint_separators<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        segments: &[Rectangle],
        flags: &[WidgetState],
        rtl: bool,
    ) {
        for (pair, states) in segments.windows(2).zip(flags.windows(2)) {
            let ([a, b], [left, right]) = (pair, states) else {
                continue;
            };
            let between = (*left | *right) & (BESIDE | WidgetState::DISABLED);
            // A disabled control's are asked without the pointer.
            let between = if between.contains(WidgetState::DISABLED) {
                between.difference(WidgetState::HOVER)
            } else {
                between
            };
            let separator = (BETWEEN.iter().zip(&self.separators))
                .find_map(|(state, separator)| (*state == between).then_some(*separator));
            let Some(Separator {
                color: Some(color),
                height,
            }) = separator
            else {
                continue;
            };
            let (start, end) = if rtl {
                (b.x + b.width, a.x)
            } else {
                (a.x + a.width, b.x)
            };
            let over = end - start - self.width;
            // No rounding moves one as wide as its room.
            let inset = if over.abs() < 0.01 { 0.0 } else { over / 2.0 };
            let height = height.map_or(a.height, |height| height.min(a.height));
            let line = Rectangle {
                x: start + inset,
                y: a.y + (a.height - height) / 2.0,
                width: self.width,
                height,
            };
            let (line, color) = pen_drawn(line, true, PenAt::Drawn, color);
            let (x, width) = whole_span((line.x, line.width), false);
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle { x, width, ..line },
                    ..Quad::default()
                },
                ink(color),
            );
        }
    }

    /// Draws the line along the bottom of the segment at `bounds` in the
    /// state `flags`.
    pub(super) fn paint_indicator<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        flags: WidgetState,
    ) {
        let bar = index_of(flags).and_then(|at| self.indicators.get(at)?.as_ref());
        if let Some(bar) = bar {
            bar.paint(renderer, bar.along_bottom(bounds));
        }
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{
        Corners, Edges, Paint, PartPatch, Preset, SegmentedControlRule, Theme, ThemeContext,
        ThemePatch,
    };

    use super::*;
    use crate::paint::tests::Recorder;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// Three segments 40 by 28, 3 apart.
    fn segments() -> [Rectangle; 3] {
        [0.0, 43.0, 86.0].map(|x| Rectangle {
            x,
            y: 10.0,
            width: 40.0,
            height: 28.0,
        })
    }

    fn adwaita(rules: impl IntoIterator<Item = SegmentedControlRule>) -> ResolvedTheme {
        let patch = rules
            .into_iter()
            .fold(ThemePatch::new(), ThemePatch::segmented_control);
        Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve(&ThemeContext::light())
    }

    /// The separators drawn between [`segments`] in the states `flags`.
    fn drawn(lines: &Lines, flags: [WidgetState; 3]) -> Vec<Rectangle> {
        let mut recorder = Recorder::default();
        lines.paint_separators(&mut recorder, &segments(), &flags, false);
        recorder.0.iter().map(|(quad, _)| quad.bounds).collect()
    }

    /// libadwaita's separator (GN-83.7): 1 by 22 in the middle of the 3
    /// between two toggles, and none beside a chosen or a hovered one. Asked
    /// once for the whole control, it stood beside the chosen one too, as
    /// high as the segments.
    #[test]
    fn a_separator_is_stated_by_its_neighbours() -> TestResult {
        let none = |state| {
            SegmentedControlRule::new()
                .states(state)
                .separator(PartPatch::new().fill(Paint::None))
        };
        let r = adwaita([
            SegmentedControlRule::new()
                .separator(PartPatch::new().min_size([Some(1.0), Some(22.0)])),
            none(WidgetState::SELECTED),
            none(WidgetState::HOVER),
        ]);
        let lines = Lines::of(&r)?;
        let rest = WidgetState::NONE;
        let at = |x: f32| Rectangle {
            x,
            y: 13.0,
            width: 1.0,
            height: 22.0,
        };
        assert_eq!(drawn(&lines, [rest; 3]), [at(41.0), at(84.0)]);
        assert_eq!(
            drawn(&lines, [WidgetState::SELECTED, rest, rest]),
            [at(84.0)]
        );
        assert!(drawn(&lines, [rest, WidgetState::HOVER, rest]).is_empty());
        Ok(())
    }

    /// WinUI's pill (W-53): 16 by 3, 1 above the chosen segment's bottom,
    /// none under another. Without the indicator nothing was drawn there.
    #[test]
    fn a_chosen_segment_has_its_indicator() -> TestResult {
        let pill = PartPatch::new()
            .fill(Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)))
            .corners(Corners::uniform(1.5))
            .min_size([Some(16.0), Some(3.0)])
            .margin(Edges {
                bottom: 1.0,
                ..Edges::ZERO
            });
        let r = adwaita([SegmentedControlRule::new()
            .states(WidgetState::SELECTED)
            .indicator(pill)]);
        let lines = Lines::of(&r)?;
        let [segment, _, _] = segments();
        let mut recorder = Recorder::default();
        lines.paint_indicator(&mut recorder, segment, WidgetState::NONE);
        assert!(recorder.0.is_empty());
        lines.paint_indicator(&mut recorder, segment, WidgetState::SELECTED);
        let bounds: Vec<Rectangle> = recorder.0.iter().map(|(quad, _)| quad.bounds).collect();
        let want = Rectangle {
            x: 12.0,
            y: 34.0,
            width: 16.0,
            height: 3.0,
        };
        assert_eq!(bounds, [want]);
        Ok(())
    }

    /// Under every preset but adwaita, which states its separator by the
    /// segments' states, and windows-11, which draws none, it is the one of a
    /// control at rest in every state, but none beside a chosen segment where
    /// the theme states none there, as macOS' do:
    /// in the style function's colour, as high as stated, else as the
    /// segments; no segment has an indicator, but windows-11's.
    #[test]
    fn a_silent_theme_keeps_its_separators() -> TestResult {
        let silent = |preset: &&Preset| !matches!(preset, Preset::Adwaita | Preset::Windows11);
        for &preset in Preset::ALL.iter().filter(silent) {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            let [_, height] = r.segmented_control.separator(WidgetState::NONE).min_size;
            let lines = Lines::of(&r)?;
            assert!(lines.indicators.iter().all(Option::is_none), "{preset:?}");
            if lines.separators.is_empty() {
                assert_eq!(r.segmented_control.separator_width, 0.0, "{preset:?}");
                continue;
            }
            for (state, separator) in BETWEEN.into_iter().zip(&lines.separators) {
                let disabled = state.contains(WidgetState::DISABLED);
                let style =
                    crate::styles::segment_separator(&r, disabled)?(&iced_core::Theme::Light);
                let drawn = separator.color.map(iced_core::Background::Color);
                let part = r.segmented_control.separator(state);
                let none = state.contains(WidgetState::SELECTED)
                    && part.stated.contains(native_theme::PartStated::FILL)
                    && part.fill == native_theme::Paint::None;
                let want = style.background.filter(|_| !none);
                assert_eq!(drawn, want, "{preset:?} {state:?}");
                assert_eq!(separator.height, height, "{preset:?} {state:?}");
            }
        }
        Ok(())
    }
}
