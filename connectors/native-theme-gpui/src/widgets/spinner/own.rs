//! What a theme states of a spinner's own drawing (0.8.4 spec, K2): the full
//! ring under the arc, the arc that grows and shrinks while it turns and the
//! wheel of spokes, each at a moment of the clock.

use std::f32::consts::TAU;
use std::time::Duration;

use gpui::{
    App, Bounds, ElementId, Hsla, InteractiveElement as _, IntoElement, LineCap, LineJoin,
    ParentElement as _, PathBuilder, PathStyle, Pixels, StrokeOptions, Styled as _, Window, canvas,
    div, point, px,
};
use native_theme::{SpinnerKind, SpinnerWidget};

use super::{ARC_PERIOD, SpinnerLook};
use crate::widgets::lengths::{minus, plus};

/// The longest piece of a circle drawn as one curve, in radians: a third of
/// it, so that no piece's two ends meet.
const LONGEST_PIECE: f32 = TAU / 3.;

/// The shortest arc drawn as a line, in radians; a shorter one is the dot its
/// two round ends make.
const SHORTEST_LINE: f32 = 1e-3;

/// The spinner of a theme as far as it is drawn by the clock.
#[derive(Clone, Debug)]
pub(super) struct Own {
    widget: SpinnerWidget,
    /// The colour of the full ring under the arc; `None` where there is none.
    ring: Option<Hsla>,
}

impl Own {
    pub(super) fn of(r: &native_theme::ResolvedTheme) -> Self {
        Self {
            widget: r.spinner.clone(),
            ring: r.spinner.ring_color.map(crate::hsla),
        }
    }

    /// Drawn in `tint` in place of the theme's colours: the ring in it too,
    /// as faint as the theme's.
    pub(super) fn tint(&mut self, tint: Hsla) {
        self.ring = self.ring.map(|ring| Hsla {
            a: tint.a * ring.a,
            ..tint
        });
    }

    /// Whether it goes on turning under reduced motion
    /// (`spinner.ignores_motion` stated `true`).
    pub(super) fn ignores_motion(&self) -> bool {
        self.widget.ignores_motion == Some(true)
    }

    /// Whether the theme states what the arc is, by its kind or its motion:
    /// its line then has round ends, and it turns by the clock.
    pub(super) fn arc(&self) -> bool {
        self.widget.kind == Some(SpinnerKind::Arc) || self.widget.arc_motion.is_some()
    }

    /// The two ends of the arc `elapsed` after its start, as fractions of
    /// the circle clockwise from the top; `None` where the theme states no
    /// motion that has them.
    pub(super) fn ends(&self, elapsed: Duration) -> Option<(f32, f32)> {
        let [trailing, leading] = self.widget.arc_ends(elapsed)?;
        Some((trailing / 360., leading / 360.)).filter(|(a, b)| a.is_finite() && b.is_finite())
    }

    /// The two ends of the arc that stands still: where it is longest the
    /// first time, as it may have no length at its start. That is a moment
    /// before it has grown: one that shrinks in no time is at its least once
    /// it has.
    pub(super) fn still_ends(&self) -> Option<(f32, f32)> {
        let grown = Duration::from_millis(self.widget.arc_motion.as_ref()?.grow_ms.into());
        self.ends(grown.saturating_sub(Duration::from_nanos(1)))
    }

    /// One even turn: `spinner.period_ms`, else `ARC_PERIOD`. The arc drawn
    /// in place of an icon the set does not have keeps `ARC_PERIOD`: the
    /// period stated is the icon's.
    pub(super) fn period(&self, look: &SpinnerLook) -> Duration {
        look.period
            .filter(|_| look.kind != Some(SpinnerKind::Icon))
            .unwrap_or(ARC_PERIOD)
    }

    /// The ring under the arc, `spinner.ring_color` as wide as the arc's
    /// stroke; `None` where the theme states none.
    pub(super) fn ring(&self, look: SpinnerLook) -> Option<impl IntoElement + use<>> {
        let colour = self.ring?;
        Some(
            div()
                .absolute()
                .size_full()
                .rounded_full()
                .border(look.stroke.min(px(f32::from(look.diameter) / 2.)))
                .border_color(colour)
                .debug_selector(|| "native-spinner-ring".into()),
        )
    }

    /// The wheel of spokes of a theme whose spinner is one, `turned` (a
    /// fraction of a turn, clockwise) from its start; `None` where the theme
    /// states no wheel, or one of no size.
    pub(super) fn wheel(&self, look: SpinnerLook, turned: f32) -> Option<impl IntoElement + use<>> {
        let spokes = self.spokes(look)?;
        Some(
            div()
                .absolute()
                .size_full()
                .debug_selector(|| "native-spinner-wheel".into())
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds: Bounds<Pixels>, (), window, _| {
                            for spoke in &spokes {
                                spoke.paint(bounds, turned, window);
                            }
                        },
                    )
                    .size_full(),
                ),
        )
    }

    /// Whether the theme draws a wheel of spokes.
    pub(super) fn is_wheel(&self, look: SpinnerLook) -> bool {
        self.spokes(look).is_some()
    }

    fn spokes(&self, look: SpinnerLook) -> Option<Vec<Spoke>> {
        if look.kind != Some(SpinnerKind::Spokes) {
            return None;
        }
        let stated = self.widget.spokes.as_ref()?;
        let across = f32::from(look.diameter);
        let [length, width] = [stated.length, stated.width].map(|part| part * across);
        let count = stated.opacities.len();
        if !(length > 0. && length.is_finite() && width > 0. && width.is_finite()) || count == 0 {
            return None;
        }
        // The round ends lie inside the spoke's length: its line runs from
        // half a width inside the outer edge.
        let outer = (across - width) / 2.;
        let inner = (across / 2. - length + width / 2.).min(outer);
        Some(
            stated
                .opacities
                .iter()
                .enumerate()
                .map(|(ix, opacity)| Spoke {
                    at: -(ix as f32) / count as f32,
                    radii: [inner, outer],
                    width,
                    colour: super::super::colour_at(look.color, Some(*opacity)),
                })
                .collect(),
        )
    }
}

/// One spoke of a wheel.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spoke {
    /// Where it stands at the start, as a fraction of the circle clockwise
    /// from the top.
    at: f32,
    /// How far from the middle its line starts and ends.
    radii: [f32; 2],
    width: f32,
    colour: Hsla,
}

impl Spoke {
    /// The two ends of its line from the wheel's middle, `turned` from the
    /// start.
    fn line(&self, turned: f32) -> [[f32; 2]; 2] {
        self.radii
            .map(|radius| on_circle(radius, (self.at + turned) * TAU))
    }

    fn paint(&self, bounds: Bounds<Pixels>, turned: f32, window: &mut Window) {
        let middle = bounds.center();
        let [from, to] = self
            .line(turned)
            .map(|[x, y]| point(plus(middle.x, px(x)), plus(middle.y, px(y))));
        if from == to {
            dot(from, self.width, self.colour, window);
            return;
        }
        let mut path = round_line(self.width);
        path.move_to(from);
        path.line_to(to);
        if let Ok(path) = path.build() {
            window.paint_path(path, self.colour);
        }
    }
}

/// The point at `radius` from a middle, `angle` radians clockwise from the
/// top.
fn on_circle(radius: f32, angle: f32) -> [f32; 2] {
    [radius * angle.sin(), -radius * angle.cos()]
}

/// A line `width` wide with round ends.
fn round_line(width: f32) -> PathBuilder {
    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    }))
}

/// A disc `across` wide round `middle`.
fn dot(middle: gpui::Point<Pixels>, across: f32, colour: Hsla, window: &mut Window) {
    let half = px(across / 2.);
    window.paint_quad(
        gpui::fill(
            Bounds::new(
                point(minus(middle.x, half), minus(middle.y, half)),
                gpui::size(px(across), px(across)),
            ),
            colour,
        )
        .corner_radii(half),
    );
}

/// The arc of `look` from `start` to `end` (fractions of the circle) as a
/// line along its middle, each of its two ends round beyond it.
pub(super) fn round_arc(
    look: SpinnerLook,
    start: f32,
    end: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let across = f32::from(look.diameter);
    let width = f32::from(look.stroke).min(across / 2.);
    let radius = (across - width) / 2.;
    let middle = bounds.center();
    let at = |angle: f32| {
        let [x, y] = on_circle(radius, angle);
        point(plus(middle.x, px(x)), plus(middle.y, px(y)))
    };
    if width <= 0. {
        return;
    }
    let (from, length) = (start * TAU, ((end - start) * TAU).min(TAU));
    if length < SHORTEST_LINE {
        dot(at(from), width, look.color, window);
        return;
    }
    let mut path = round_line(width);
    path.move_to(at(from));
    let pieces = (length / LONGEST_PIECE).ceil().max(1.) as u8;
    for piece in 1..=pieces {
        let to = from + length * f32::from(piece) / f32::from(pieces);
        path.arc_to(point(px(radius), px(radius)), px(0.), false, true, at(to));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, look.color);
    }
}

/// How long the spinner `id` has been drawn, from the first frame that drew
/// it; the next frame is asked for, so it is for a spinner that moves.
pub(super) fn elapsed(id: &ElementId, window: &mut Window, cx: &mut App) -> Duration {
    let now = cx.background_executor().now();
    let since = window.use_keyed_state((id.clone(), "native-spinner-start"), cx, |_, _| now);
    window.request_animation_frame();
    now.saturating_duration_since(*since.read(cx))
}

/// How far `elapsed` has gone in its round of `cycle`, 0 to 1.
pub(super) fn gone(elapsed: Duration, cycle: Duration) -> f32 {
    if cycle.is_zero() {
        return 0.;
    }
    (elapsed.as_secs_f64() / cycle.as_secs_f64()).fract() as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_theme::{ArcMotion, ArcTurns, Preset, SpinnerSpokes, Theme, ThemeContext};

    /// M17's wheel (fits.md): eight spokes, the strongest at the top, the
    /// next one against the turn weaker, none beyond the spinner's edge, each
    /// its length with its round ends; a quarter turn later each stands a
    /// quarter further clockwise.
    #[test]
    fn a_wheels_spokes_stand_evenly_and_turn_clockwise() {
        let mut r = Theme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
        r.spinner.kind = Some(SpinnerKind::Spokes);
        r.spinner.diameter = 32.;
        r.spinner.spokes = Some(SpinnerSpokes::new(
            0.308,
            0.126,
            [0.29, 0.24, 0.22, 0.16, 0.15, 0.1, 0.07, 0.03],
        ));
        let look = SpinnerLook::of(&r);
        assert!(look.is_ok(), "{look:?}");
        let Ok(look) = look else { return };
        let spokes = Own::of(&r).spokes(look).unwrap_or_default();
        assert_eq!(spokes.len(), 8);
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.01;
        let (width, outer) = (32. * 0.126, 16. - 16. * 0.126);
        let inner = outer - (32. * 0.308 - width);
        for (ix, at) in [(0, [0., -1.]), (2, [-1., 0.]), (4, [0., 1.]), (6, [1., 0.])] {
            let Some(spoke) = spokes.get(ix) else {
                continue;
            };
            let on = |radius: f32, [x, y]: [f32; 2]| [x * radius, y * radius];
            let [from, to] = spoke.line(0.);
            assert!(
                near(from, on(inner, at)) && near(to, on(outer, at)),
                "{ix}: {from:?} {to:?}"
            );
            let turned = [-at[1], at[0]];
            let [_, to] = spoke.line(0.25);
            assert!(near(to, on(outer, turned)), "{ix} turned: {to:?}");
            assert!((spoke.width - width).abs() < 1e-4);
        }
        let alphas: Vec<f32> = spokes.iter().map(|spoke| spoke.colour.a).collect();
        assert!(alphas.is_sorted_by(|a, b| a > b), "{alphas:?}");
    }

    /// An arc stands still where it is longest, 103.5 degrees, whether it
    /// then shrinks (gnome.md E61), rests at once or starts again. Read at
    /// the end of its growth the last two are the shortest arc, 2.4.
    #[test]
    fn a_still_arc_is_the_longest_one() {
        let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        r.spinner.period_ms = Some(1170.);
        for (shrink, rest) in [(550, 600), (0, 600), (0, 0)] {
            let turns = ArcTurns::TrailingEnd;
            r.spinner.arc_motion = Some(ArcMotion::new(2.4, 103.5, 400, shrink, rest, turns));
            let ends = Own::of(&r).still_ends();
            let length = ends.map(|(from, to)| (to - from) * 360.);
            assert!(
                length.is_some_and(|length| (length - 103.5).abs() < 0.01),
                "{shrink}, {rest}: {length:?}"
            );
        }
    }

    #[test]
    fn a_round_is_gone_from_0_to_1_again_and_again() {
        let cycle = Duration::from_millis(800);
        for (ms, want) in [(0, 0.), (200, 0.25), (800, 0.), (1000, 0.25)] {
            let got = gone(Duration::from_millis(ms), cycle);
            assert!((got - want).abs() < 1e-6, "{ms}: {got}");
        }
        assert_eq!(gone(Duration::from_millis(5), Duration::ZERO), 0.);
    }
}
