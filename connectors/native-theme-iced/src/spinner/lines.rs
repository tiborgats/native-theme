//! What a [`Spinner`](super::Spinner) draws in lines: the arc with the ring
//! under it ([`Sweep`]) and the wheel of spokes ([`Wheel`]), each on a
//! canvas.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::time::Duration;

use iced_core::{Color, Point, Radians, Rectangle, Size, Theme, mouse};
use iced_widget::canvas::{self, LineCap, Path, Stroke};
use iced_widget::graphics::geometry;
use native_theme::{SpinnerKind, SpinnerWidget};

/// The sweep, in degrees, of an arc whose length the theme does not state:
/// the widest egui's `Spinner` draws (egui 0.36.2
/// `src/widgets/spinner.rs:48-49`, `240°` times the sine of the time), kept
/// constant. A sweep of `240°` times the sine passes through nothing every π
/// seconds, so a snapshot taken then shows no arc at all.
const SWEEP_DEGREES: f32 = 240.0;

/// A line shorter than this, in logical pixels, is drawn as the dot of its
/// two round ends, as a path of no length has none.
const SHORTEST: f32 = 0.01;

/// What the theme states of its arc beyond its colour and its stroke.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ArcLook {
    /// `spinner.ring_color`: the full ring under the arc.
    pub(crate) ring: Option<Color>,
    /// The spinner that states how the arc grows and shrinks
    /// (`spinner.arc_motion`, `spinner.period_ms`).
    grows: Option<Box<SpinnerWidget>>,
    /// Whether its ends are round: where the theme states the arc, by its
    /// kind or its motion. The arc standing in for an icon or an indicator
    /// the set does not have keeps its flat ends.
    round: bool,
}

impl ArcLook {
    pub(crate) fn of(spinner: &SpinnerWidget) -> Self {
        Self {
            ring: spinner.ring_color.map(crate::to_color),
            grows: (spinner.arc_ends(Duration::ZERO).is_some()).then(|| Box::new(spinner.clone())),
            round: spinner.kind == Some(SpinnerKind::Arc) || spinner.arc_motion.is_some(),
        }
    }

    /// The arc in `color`, `stroke_width` wide, `elapsed` into its animation;
    /// held still where `None`: where the theme states how it grows, as it
    /// stands the first time it is longest, as it may have no length at its
    /// start, else from the right. `turned` is how far round an arc of a
    /// constant length is then, in radians.
    pub(super) fn at(
        &self,
        (color, stroke_width): (Color, f32),
        elapsed: Option<Duration>,
        turned: f32,
    ) -> Sweep {
        let ends = self.grows.as_ref().and_then(|spinner| {
            let grown = spinner.arc_motion.as_ref()?.grow_ms;
            // An arc that does not shrink is at its least length again in
            // the moment it has grown, so the still one stands just before.
            let longest =
                Duration::from_millis(u64::from(grown)).saturating_sub(Duration::from_nanos(1));
            spinner.arc_ends(elapsed.unwrap_or(longest))
        });
        let (start, length) = match ends {
            Some([trailing, leading]) => (
                trailing.to_radians() - FRAC_PI_2,
                (leading - trailing).to_radians().clamp(0.0, TAU),
            ),
            None => (turned, SWEEP_DEGREES.to_radians()),
        };
        Sweep {
            color,
            ring: self.ring,
            stroke_width,
            start,
            length,
            round: self.round,
        }
    }
}

/// An arc: `color` at `stroke_width`, centred on the circle half a stroke
/// inside the canvas, from `start` (radians clockwise from the right)
/// through `length`, over the full ring of the same circle and stroke in
/// `ring`; its ends, where `round`, half a circle beyond either.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sweep {
    pub(super) color: Color,
    pub(super) ring: Option<Color>,
    pub(super) stroke_width: f32,
    pub(super) start: f32,
    pub(super) length: f32,
    pub(super) round: bool,
}

impl Sweep {
    /// This arc at `opacity`, its ring too.
    pub(super) fn at_opacity(self, opacity: f32) -> Self {
        Self {
            color: self.color.scale_alpha(opacity),
            ring: self.ring.map(|color| color.scale_alpha(opacity)),
            ..self
        }
    }
}

impl<Message, Renderer> canvas::Program<Message, Theme, Renderer> for Sweep
where
    Renderer: geometry::Renderer,
{
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let radius = ((frame.width().min(frame.height()) - self.stroke_width) / 2.0).max(0.0);
        let stroke = Stroke::default().with_width(self.stroke_width);
        if let Some(ring) = self.ring {
            frame.stroke(&Path::circle(center, radius), stroke.with_color(ring));
        }
        if self.round && self.length * radius < SHORTEST {
            let (sin, cos) = self.start.sin_cos();
            let at = Point::new(center.x + radius * cos, center.y + radius * sin);
            frame.fill(&Path::circle(at, self.stroke_width / 2.0), self.color);
            return vec![frame.into_geometry(), whole_layer(renderer)];
        }
        let arc = Path::new(|path| {
            path.arc(canvas::path::Arc {
                center,
                radius,
                start_angle: Radians(self.start),
                end_angle: Radians(self.start + self.length),
            });
        });
        let cap = if self.round {
            LineCap::Round
        } else {
            LineCap::Butt
        };
        frame.stroke(&arc, stroke.with_color(self.color).with_line_cap(cap));
        vec![frame.into_geometry(), whole_layer(renderer)]
    }
}

/// One transparent pixel clipped to no less than the layer it is drawn in,
/// laid after a spinner's own lines, so that the drawings before it in the
/// layer are shown on OpenGL.
///
/// iced_wgpu draws the meshes of a layer in one multisampled pass, each
/// clipped by the scissor (iced_wgpu 0.14.0 `src/triangle.rs`, `render`), and
/// on OpenGL wgpu copies the pass to what the window shows with the last
/// mesh's scissor still on (wgpu-hal 27.0.4 `src/gles/queue.rs`,
/// `ResolveAttachment`), which cuts the copy too: of several spinners in a
/// layer the last alone was shown. wgpu's pull request 11205 mends it, merged
/// on 2026-12-07 and in no release up to 31.0.1: this can go once iced uses a
/// wgpu that holds it.
fn whole_layer<Renderer: geometry::Renderer>(renderer: &Renderer) -> canvas::Geometry<Renderer> {
    /// Farther than any layer reaches from a widget in it, in logical pixels.
    const FAR: f32 = 100_000.0;
    let everywhere = Rectangle::new(Point::new(-FAR, -FAR), Size::new(2.0 * FAR, 2.0 * FAR));
    let mut frame = canvas::Frame::with_bounds(renderer, everywhere);
    frame.fill_rectangle(Point::ORIGIN, Size::new(1.0, 1.0), Color::TRANSPARENT);
    frame.into_geometry()
}

/// The wheel of spokes a theme states (`spinner.spokes`), its lengths in
/// logical pixels.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Wheel {
    length: f32,
    width: f32,
    opacities: Arc<[f32]>,
}

impl Wheel {
    /// The wheel `spinner` states, `spinner.diameter` across; `None` where
    /// it states none, or one that cannot be drawn: no spoke, a length or a
    /// width that is not above 0, or a number that is not finite.
    pub(crate) fn of(spinner: &SpinnerWidget) -> Option<Self> {
        let spokes = spinner.spokes.as_ref()?;
        let [length, width] = [spokes.length, spokes.width].map(|part| part * spinner.diameter);
        let drawn = [length, width].iter().all(|v| v.is_finite() && *v > 0.0)
            && !spokes.opacities.is_empty()
            && spokes.opacities.iter().all(|opacity| opacity.is_finite());
        drawn.then(|| Self {
            length,
            width,
            opacities: Arc::clone(&spokes.opacities),
        })
    }

    /// This wheel at `times` its size: its lengths are parts of its diameter.
    pub(super) fn scaled(self, times: f32) -> Self {
        Self {
            length: self.length * times,
            width: self.width * times,
            ..self
        }
    }
}

/// A [`Wheel`] in `color`, turned by `turned` radians clockwise: its first
/// spoke then that far from the top, each next one as much further back.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Turned {
    pub(super) wheel: Wheel,
    pub(super) color: Color,
    pub(super) turned: f32,
}

impl<Message, Renderer> canvas::Program<Message, Theme, Renderer> for Turned
where
    Renderer: geometry::Renderer,
{
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let Wheel {
            length,
            width,
            opacities,
        } = &self.wheel;
        // The round ends are a part of a spoke's length.
        let edge = frame.width().min(frame.height()) / 2.0;
        let outer = (edge - width / 2.0).max(0.0);
        let inner = (edge - length + width / 2.0).min(outer);
        let apart = TAU / opacities.len() as f32;
        for (place, opacity) in opacities.iter().enumerate() {
            let (sin, cos) = (self.turned - apart * place as f32).sin_cos();
            let at = |radius: f32| Point::new(center.x + radius * sin, center.y - radius * cos);
            let color = self.color.scale_alpha(opacity.clamp(0.0, 1.0));
            if outer - inner < SHORTEST {
                frame.fill(&Path::circle(at(outer), width / 2.0), color);
            } else {
                frame.stroke(
                    &Path::line(at(outer), at(inner)),
                    Stroke::default()
                        .with_color(color)
                        .with_width(*width)
                        .with_line_cap(LineCap::Round),
                );
            }
        }
        vec![frame.into_geometry(), whole_layer(renderer)]
    }
}

#[cfg(test)]
mod tests;
