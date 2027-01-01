//! The line on the boundary of two neighbouring tabs, `tab.separator`.

use iced_core::renderer::Quad;
use iced_core::{Color, Rectangle};
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use crate::opacity::ink;
use crate::paint::pixels::whole_span;
use crate::paint::{PenAt, pen_drawn};
use crate::widgets::row::{line_opacity, pointed};
use crate::{Mapped, fill_of};

/// The flags of the two tabs a separator is asked with.
const BESIDE: WidgetState = WidgetState::SELECTED.union(WidgetState::HOVER);

/// Each union of two neighbours' [`BESIDE`] flags.
const BETWEEN: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::SELECTED,
    WidgetState::HOVER,
    BESIDE,
];

/// A separator as one state draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    color: Color,
    width: f32,
    /// The room above and below it within the tabs' height.
    above: f32,
    below: f32,
}

/// The separators of one bar, by [`BETWEEN`]; `None` where there is none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Separators([Option<Line>; 4]);

impl Separators {
    /// The separators of `r`, each asked with `always` beside its
    /// neighbours' flags, a disabled one that looks enabled dimmed as the
    /// bar's other lines are ([`line_opacity`]); `behaves` as [`pointed`]
    /// takes it.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the fill is one iced cannot draw.
    pub(super) fn of(r: &ResolvedTheme, always: WidgetState, behaves: bool) -> Mapped<Self> {
        let color = |part: &PartStyle| fill_of(part, "tab.separator(..).fill");
        let mut lines = [None; 4];
        for (line, state) in lines.iter_mut().zip(BETWEEN) {
            let part = r.tab.separator(pointed(state | always, behaves));
            let width = (part.min_size).first().copied().flatten();
            let (Some(own), Some(width)) = (color(&part)?, width) else {
                continue;
            };
            let dim = line_opacity(r, always, |off| {
                color(&r.tab.separator(pointed(state | off, behaves)))
            })?;
            let length = |side: f32| if side.is_finite() { side } else { 0.0 };
            *line = Some(Line {
                color: own.scale_alpha(dim),
                width,
                above: length(part.margin.top),
                below: length(part.margin.bottom),
            })
            .filter(|line| line.color.a > 0.0 && line.width.is_finite() && line.width > 0.0);
        }
        Ok(Self(lines))
    }

    /// Whether none is drawn in any state.
    pub(super) fn are_none(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    /// The separator on the boundary of the tab at `tab` and the one after
    /// it, at `next`, whose states together are `states`, from the right
    /// where `rtl`: in the middle of a gap it fits in, else the last of the
    /// first tab, as WinUI's (W-89), so that it takes no room.
    fn between(
        &self,
        [tab, next]: [Rectangle; 2],
        states: WidgetState,
        rtl: bool,
    ) -> Option<(Rectangle, Color)> {
        let at = BETWEEN.iter().position(|state| *state == states & BESIDE)?;
        let line = (*self.0.get(at)?)?;
        let gap = if rtl {
            tab.x - next.x - next.width
        } else {
            next.x - tab.x - tab.width
        };
        // How far past the first tab's end the line starts.
        let past = if gap >= line.width {
            (gap - line.width) / 2.0
        } else {
            -line.width
        };
        let x = if rtl {
            tab.x - past - line.width
        } else {
            tab.x + tab.width + past
        };
        let height = tab.height - line.above - line.below;
        let line_box = Rectangle {
            x,
            y: tab.y + line.above,
            width: line.width,
            height,
        };
        (height > 0.0).then_some((line_box, line.color))
    }

    /// Draws the separator between each two neighbours of `tabs`, whose
    /// states `state` gives by their index.
    pub(super) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        tabs: &[Rectangle],
        state: impl Fn(usize) -> WidgetState,
        rtl: bool,
    ) {
        for (i, pair) in tabs.windows(2).enumerate() {
            let [tab, next] = pair else { continue };
            let states = state(i) | state(i.saturating_add(1));
            let Some((line, color)) = self.between([*tab, *next], states, rtl) else {
                continue;
            };
            let (line, color) = pen_drawn(line, true, PenAt::Drawn, color);
            // The last of the first tab ends where the tab does.
            let last = !rtl && line.x < tab.x + tab.width;
            let (x, width) = whole_span((line.x, line.width), last);
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle { x, width, ..line },
                    ..Quad::default()
                },
                ink(color),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{Edges, Paint, PartPatch, Preset, TabRule, Theme, ThemeContext, ThemePatch};

    use super::*;
    use crate::paint::tests::Recorder;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// WinUI's separator (W-89): 1 wide, 8 from the tab's top and bottom,
    /// none beside the chosen and the hovered tab.
    fn winui() -> ResolvedTheme {
        let line = PartPatch::new()
            .fill(Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0)))
            .min_size([Some(1.0), None])
            .margin(Edges::symmetric(8.0, 0.0));
        let none = |state| {
            TabRule::new()
                .states(state)
                .separator(PartPatch::new().fill(Paint::None))
        };
        let patch = ThemePatch::new()
            .tab(TabRule::new().separator(line))
            .tab(none(WidgetState::SELECTED))
            .tab(none(WidgetState::HOVER));
        Theme::preset(Preset::Windows11)
            .with_patch(patch)
            .resolve(&ThemeContext::light())
    }

    /// Four tabs 139 by 32, `gap` apart, the first at 140, as they stand
    /// from left to right.
    fn tabs(gap: f32) -> [Rectangle; 4] {
        [0.0, 1.0, 2.0, 3.0].map(|i| Rectangle {
            x: 140.0 + i * (139.0 + gap),
            y: 123.0,
            width: 139.0,
            height: 32.0,
        })
    }

    fn drawn(
        separators: &Separators,
        tabs: &[Rectangle],
        states: [WidgetState; 4],
        rtl: bool,
    ) -> Vec<Rectangle> {
        let mut recorder = Recorder::default();
        let state = |i: usize| states.get(i).copied().unwrap_or_default();
        separators.paint(&mut recorder, tabs, state, rtl);
        recorder.0.iter().map(|(quad, _)| quad.bounds).collect()
    }

    fn at(x: f32) -> Rectangle {
        Rectangle {
            x,
            y: 131.0,
            width: 1.0,
            height: 16.0,
        }
    }

    /// A line on each boundary away from the chosen and the hovered tab, on
    /// the last column of the tab before it, the tabs where they were.
    /// Without the separators nothing stood between two tabs.
    #[test]
    fn a_separator_stands_on_a_boundary_of_two_plain_tabs() -> TestResult {
        let separators = Separators::of(&winui(), WidgetState::NONE, false)?;
        let rest = WidgetState::NONE;
        let (selected, hovered) = (WidgetState::SELECTED, WidgetState::HOVER);
        assert_eq!(
            drawn(&separators, &tabs(0.0), [rest; 4], false),
            [at(278.0), at(417.0), at(556.0)]
        );
        assert_eq!(
            drawn(&separators, &tabs(0.0), [selected, rest, rest, rest], false),
            [at(417.0), at(556.0)]
        );
        assert!(
            drawn(
                &separators,
                &tabs(0.0),
                [rest, hovered, selected, rest],
                false
            )
            .is_empty()
        );
        assert_eq!(
            drawn(&separators, &tabs(5.0), [rest, rest, selected, rest], false),
            [at(281.0)],
            "in the middle of a gap"
        );
        Ok(())
    }

    /// From right to left the line lies on the mirrored column.
    #[test]
    fn a_separator_mirrors() -> TestResult {
        let separators = Separators::of(&winui(), WidgetState::NONE, false)?;
        let mut mirrored = tabs(0.0);
        mirrored.reverse();
        let states = [WidgetState::NONE; 4];
        assert_eq!(
            drawn(&separators, &mirrored, states, true),
            [at(557.0), at(418.0), at(279.0)]
        );
        Ok(())
    }

    /// windows-11 alone of the presets states a separator: no other's bar
    /// draws one.
    #[test]
    fn a_silent_theme_has_no_separators() -> TestResult {
        let silent = |preset: &&Preset| **preset != Preset::Windows11;
        for &preset in Preset::ALL.iter().filter(silent) {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            for always in [WidgetState::NONE, WidgetState::DISABLED] {
                let separators = Separators::of(&r, always, false)?;
                assert!(separators.are_none(), "{preset:?} {always:?}");
            }
        }
        Ok(())
    }
}
