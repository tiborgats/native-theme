//! What of today's segmented control no style of iced's holds: every shadow
//! layer of its track, and a segment's line, shadows and curve.

use std::sync::Arc;

use iced_core::Color;
use iced_widget::button::Status;
use native_theme::{Paint, PartStated, ResolvedTheme, ShadowLayer, WidgetState};

use crate::mapping::styles::HELD;
use crate::paint::{Look, shadows_of};
use crate::{Mapped, to_color};

/// The home of a segment's part, in any state.
const SEGMENT: &str = "segmented_control.segment(..)";

/// The states a segment of today's control is drawn in, as
/// [`status_index`] gives them, a pressed one under the pointer that holds
/// it.
const STATUSES: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    HELD,
    WidgetState::DISABLED,
];

/// The index in [`STATUSES`] of the state iced's style is asked in.
fn status_index(status: Status) -> usize {
    match status {
        Status::Active => 0,
        Status::Hovered => 1,
        Status::Pressed => 2,
        Status::Disabled => 3,
    }
}

/// The parts of today's control, read once.
pub(super) struct Parts {
    /// The track's shadow layers, enabled and disabled.
    track: [Arc<[ShadowLayer]>; 2],
    /// A segment's edge ([`edge_of`]), not chosen and chosen, each in the
    /// order of [`STATUSES`].
    edges: [[Look; 4]; 2],
}

impl Parts {
    /// The parts of `r`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states a value of one the painter
    /// cannot draw ([`Look::of`]).
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let sc = &r.segmented_control;
        let track = shadows_of(
            &sc.track(WidgetState::NONE),
            "segmented_control.track(NONE).shadows",
        )?;
        let opacity = sc.disabled_opacity.filter(|opacity| opacity.is_finite());
        let off = match opacity {
            Some(opacity) => (track.iter())
                .map(|layer| {
                    let mut layer = *layer;
                    layer.color.a *= opacity;
                    layer
                })
                .collect(),
            None => Arc::clone(&track),
        };
        let window = r.colors.window.background.map(to_color);
        Ok(Self {
            track: [track, off],
            edges: [
                edges_of(r, WidgetState::NONE, window.zip(opacity))?,
                edges_of(r, WidgetState::SELECTED, window.zip(opacity))?,
            ],
        })
    }

    /// The track's shadow layers, the control `disabled` or not.
    pub(super) fn track_shadows(&self, disabled: bool) -> Arc<[ShadowLayer]> {
        let [on, off] = &self.track;
        Arc::clone(if disabled { off } else { on })
    }

    /// `look`, the style's answer for a segment in `status`, `chosen` or
    /// not, with the segment's own edge.
    pub(super) fn edged(&self, look: Look, chosen: bool, status: Status) -> Look {
        let [plain, selected] = &self.edges;
        let edges = if chosen { selected } else { plain };
        match edges.get(status_index(status)) {
            Some(edge) => look.with_edge_of(edge),
            None => look,
        }
    }
}

/// [`edge_of`] in each of [`STATUSES`] with `chosen`; a disabled one the
/// theme draws as enabled is faded with the control by `fade`, the window's
/// colour and the opacity.
fn edges_of(
    r: &ResolvedTheme,
    chosen: WidgetState,
    fade: Option<(Color, f32)>,
) -> Mapped<[Look; 4]> {
    let [rest, hover, pressed, off] = STATUSES.map(|state| edge_of(r, state | chosen));
    let (rest, off) = (rest?, off?);
    let off = match fade {
        Some((window, opacity)) => off.dimmed_over(&rest, window, opacity),
        None => off,
    };
    Ok([rest, hover?, pressed?, off])
}

/// A segment of today's control in `state` without its fill, which its
/// style draws: its shadows, its corners' curve and, chosen, its line. One
/// not chosen has no line of its own: the track's goes round them all, and
/// the separators between them.
fn edge_of(r: &ResolvedTheme, state: WidgetState) -> Mapped<Look> {
    let mut part = r.segmented_control.segment(state);
    part.fill = Paint::None;
    part.stated = part.stated.difference(PartStated::FILL);
    if !state.contains(WidgetState::SELECTED) {
        part.stated = part.stated.difference(PartStated::STROKE);
    }
    Look::of(&part, SEGMENT, None)
}

#[cfg(test)]
mod tests {
    use iced_core::{Border, Point, Rectangle, Size};
    use native_theme::{
        PartPatch, Preset, SegmentedControlRule, Stroke, Theme, ThemeContext, ThemePatch,
    };

    use super::*;
    use crate::paint::paint_part;
    use crate::paint::tests::Recorder;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const BOUNDS: Rectangle = Rectangle {
        x: 20.0,
        y: 20.0,
        width: 60.0,
        height: 24.0,
    };

    fn layer(offset_y: f32, spread: f32, alpha: f32) -> ShadowLayer {
        ShadowLayer {
            offset_x: 0.0,
            offset_y,
            blur: 0.0,
            spread,
            color: native_theme::Color::new(0.0, 0.0, 0.0, alpha),
            inset: false,
        }
    }

    fn adwaita(rule: SegmentedControlRule) -> ResolvedTheme {
        Theme::preset(Preset::Adwaita)
            .with_patch(ThemePatch::new().segmented_control(rule))
            .resolve(&ThemeContext::light())
    }

    /// The chosen segment of a theme that states it two shadow layers and a
    /// line draws all three (macOS' light segment, fits.md S23, a ring and a
    /// fall), and the ones not chosen none. Without the edges a segment was
    /// its fill alone.
    #[test]
    fn a_chosen_segment_draws_its_shadows_and_its_line() -> TestResult {
        let shadows: Arc<[ShadowLayer]> = Arc::from([layer(0.0, 1.0, 0.15), layer(1.0, -1.0, 1.0)]);
        let line = native_theme::Color::new(1.0, 0.0, 0.0, 1.0);
        let r = adwaita(
            SegmentedControlRule::new()
                .states(WidgetState::SELECTED)
                .segment(
                    PartPatch::new()
                        .shadows(Some(Arc::clone(&shadows)))
                        .stroke(Stroke::uniform(1.0, line)),
                ),
        );
        let parts = Parts::of(&r)?;
        let style = Look::of_style(
            Some(Color::WHITE.into()),
            Border::default(),
            Arc::from([]),
            crate::LineAlign::Inside,
        );
        let chosen = parts.edged(style.clone(), true, Status::Active);
        assert_eq!(chosen.shadows(), shadows);
        assert_eq!(chosen.line_width(), 1.0);
        let other = parts.edged(style.clone(), false, Status::Active);
        assert_eq!(other, style);
        let mut recorder = Recorder::default();
        paint_part(&mut recorder, BOUNDS, &chosen);
        let red = to_color(line);
        assert!(
            (recorder.0.iter()).any(|(quad, fill)| quad.border.color == red || *fill == red.into()),
            "{:?}",
            recorder.0
        );
        Ok(())
    }

    /// The track draws every layer stated, an inner one too, and a disabled
    /// control's at its opacity; iced's `Shadow` holds one layer and no
    /// spread.
    #[test]
    fn a_track_draws_every_layer() -> TestResult {
        let inner = ShadowLayer {
            inset: true,
            ..layer(1.0, 0.0, 0.2)
        };
        let shadows: Arc<[ShadowLayer]> = Arc::from([inner, layer(0.0, 1.0, 0.1)]);
        let r = adwaita(
            SegmentedControlRule::new().track(PartPatch::new().shadows(Some(Arc::clone(&shadows)))),
        );
        let opacity = (r.segmented_control.disabled_opacity).ok_or("no disabled opacity")?;
        let parts = Parts::of(&r)?;
        assert_eq!(parts.track_shadows(false), shadows);
        let alphas: Vec<f32> = (parts.track_shadows(true).iter())
            .map(|layer| layer.color.a)
            .collect();
        assert_eq!(alphas, [0.2 * opacity, 0.1 * opacity]);
        Ok(())
    }

    /// Under every preset that draws today's control a segment stays its
    /// style's look: none states a chosen segment's line or a segment's
    /// shadow, and a line one states for a hovered segment (macOS 12's) is
    /// the track's.
    #[test]
    fn a_silent_theme_leaves_a_segment_its_style() -> TestResult {
        let size = Size::new(60.0, 24.0);
        let style = Look::of_style(
            Some(Color::WHITE.into()),
            Border::default(),
            Arc::from([]),
            crate::LineAlign::Inside,
        );
        let drawn = |look: &Look| {
            let mut recorder = Recorder::default();
            paint_part(&mut recorder, Rectangle::new(Point::ORIGIN, size), look);
            recorder.0
        };
        for &preset in Preset::ALL {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            if r.segmented_control.segment_gap.is_some() {
                continue;
            }
            let parts = Parts::of(&r)?;
            for chosen in [false, true] {
                for status in [
                    Status::Active,
                    Status::Hovered,
                    Status::Pressed,
                    Status::Disabled,
                ] {
                    let edged = parts.edged(style.clone(), chosen, status);
                    assert_eq!(
                        drawn(&edged),
                        drawn(&style),
                        "{preset:?} {chosen} {status:?}"
                    );
                }
            }
        }
        Ok(())
    }
}
