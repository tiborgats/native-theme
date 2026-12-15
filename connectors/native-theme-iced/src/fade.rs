//! A look that fades into the next one over a part's `transition`, kept in
//! a widget's tree: the look it left, the one it goes to and the time.
//!
//! A change of direction runs back from where it is, at the speed it came,
//! as Breeze's controls do (Qt's `QAbstractAnimation::setDirection` on a
//! running animation; KDE fact K49). A transition the theme leaves
//! unstated, or states at 0 ms, changes the look at once, as iced's own
//! widgets change theirs; so does every transition of a theme resolved for
//! less motion than `MotionPreference::Full` ([`Motion::of`]).
//!
//! Not `iced_core::animation::Animation`: its curve is a plain `fn(f32) ->
//! f32` (iced_core 0.14.0 `src/animation.rs`, `easing`), which cannot hold
//! the numbers of a `Timing::CubicBezier` or a `Timing::Spring`.

use iced_core::time::{Duration, Instant};
use iced_core::{Color, Shell};
use native_theme::{MotionPreference, ResolvedTheme, Timing, Transition};

/// A look that can stand part of the way between two others.
pub(crate) trait Blend: Clone + PartialEq {
    /// The look `t` of the way from `self` to `to`, `t` in `0.0..=1.0` but
    /// for a curve that overshoots (a spring).
    fn blend(&self, to: &Self, t: f32) -> Self;
}

impl Blend for f32 {
    fn blend(&self, to: &Self, t: f32) -> Self {
        self + (to - self) * t
    }
}

/// As Breeze mixes the two colours of a fade, `KColorUtils::mix`
/// ([kcolorutils.cpp:144-165](https://invent.kde.org/frameworks/kguiaddons/-/blob/7c766f6f99238c13acb8c50d8391600e964f3b8a/src/colors/kcolorutils.cpp#L144-L165)):
/// the alphas mixed, each sRGB channel mixed premultiplied by its alpha,
/// held to `0.0..=1.0` and divided by the mixed alpha; transparent where
/// that alpha is not above 0. So a fade from a transparent colour keeps
/// the colour it goes to and darkens nothing half-way. A curve that
/// overshoots (a spring) mixes past either end, the result held to
/// `0.0..=1.0`.
impl Blend for Color {
    fn blend(&self, to: &Self, t: f32) -> Self {
        let alpha = self.a.blend(&to.a, t);
        if alpha.is_nan() || alpha <= 0.0 {
            return Color::TRANSPARENT;
        }
        let channel = |from: f32, to_channel: f32| {
            let mixed = (from * self.a).blend(&(to_channel * to.a), t);
            (mixed / alpha).clamp(0.0, 1.0)
        };
        Color {
            r: channel(self.r, to.r),
            g: channel(self.g, to.g),
            b: channel(self.b, to.b),
            a: alpha.min(1.0),
        }
    }
}

/// A timing curve whose parameters can draw it: [`Curve::of`] refuses the
/// others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Curve(Timing);

impl Curve {
    /// The curve of `timing`, `None` where its parameters draw none: a
    /// Bézier whose `x1` or `x2` lies outside `0.0..=1.0` (CSS Easing
    /// Functions Level 1, §2.2: the curve is then no function of time), a
    /// spring whose mass or stiffness is not positive or whose damping is
    /// negative, no steps, a parameter that is not finite, or a timing
    /// this crate does not know.
    pub(crate) fn of(timing: Timing) -> Option<Self> {
        let drawn = match timing {
            Timing::Linear | Timing::SineInOut | Timing::ExpoOut | Timing::QuadInOut => true,
            Timing::CubicBezier(x1, y1, x2, y2) => {
                [x1, y1, x2, y2].iter().all(|v| v.is_finite())
                    && (0.0..=1.0).contains(&x1)
                    && (0.0..=1.0).contains(&x2)
            }
            Timing::Spring {
                mass,
                stiffness,
                damping,
            } => {
                [mass, stiffness, damping].iter().all(|v| v.is_finite())
                    && mass > 0.0
                    && stiffness > 0.0
                    && damping >= 0.0
            }
            Timing::Steps(steps) => steps > 0,
            _ => false,
        };
        drawn.then_some(Self(timing))
    }

    /// How far the look has gone at `t`, the share of `duration` passed:
    /// 0 at the start, 1 from the end on.
    pub(crate) fn at(self, t: f32, duration: Duration) -> f32 {
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        match self.0 {
            Timing::CubicBezier(x1, y1, x2, y2) => bezier(x1, y1, x2, y2, t),
            Timing::Spring {
                mass,
                stiffness,
                damping,
            } => spring(mass, stiffness, damping, t * duration.as_secs_f32()),
            // CSS's `steps(n)`, which jumps at the end of each step (CSS
            // Easing Functions Level 1, §2.3, `jump-end`), as Breeze
            // shows its fades in steps (`AnimationData::digitize`).
            Timing::Steps(steps) => {
                let steps = f32::from(steps);
                (t * steps).floor() / steps
            }
            // Robert Penner's easing equations, as Qt's `QEasingCurve`
            // implements them (`easeInOutSine`, `easeInOutQuad`).
            Timing::SineInOut => (1.0 - (std::f32::consts::PI * t).cos()) / 2.0,
            // libadwaita's `ease_out_expo` (`src/adw-easing.c`), GNOME's
            // curve. Qt 6's `easeOutExpo` (`src/corelib/tools/easing.cpp`)
            // is 1.001 · (1 − 2^(−10t)): the two differ by under 0.001, at
            // most 0.255 of one colour step on a fade across the whole
            // range, so this one serves both.
            Timing::ExpoOut => 1.0 - 2f32.powf(-10.0 * t),
            Timing::QuadInOut if t < 0.5 => 2.0 * t * t,
            Timing::QuadInOut => 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0,
            _ => t,
        }
    }
}

/// The height of the Bézier curve through `(0, 0)`, `(x1, y1)`, `(x2, y2)`
/// and `(1, 1)` where it stands at `x`, `x1` and `x2` in `0.0..=1.0`, so the
/// curve's `x` rises with its parameter and one parameter gives `x`. The
/// parameter is found by halving its interval, which never leaves it, to
/// within a millionth.
fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let along = |p1: f32, p2: f32, s: f32| {
        let r = 1.0 - s;
        3.0 * r * r * s * p1 + 3.0 * r * s * s * p2 + s * s * s
    };
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..40 {
        let mid = (low + high) / 2.0;
        if along(x1, x2, mid) < x {
            low = mid;
        } else {
            high = mid;
        }
        if high - low < 1e-6 {
            break;
        }
    }
    along(y1, y2, (low + high) / 2.0)
}

/// Where a damped spring of `mass`, `stiffness` and `damping`, let go one
/// unit short of its rest at no speed, stands `seconds` later, as a share
/// of the way to its rest: the solution of `m x'' + c x' + k x = 0` with
/// `x(0) = -1` and `x'(0) = 0`, plus one, under, at and over critical
/// damping: libadwaita's `oscillate` (`src/adw-spring-animation.c`) with
/// its start one unit from its end and no initial velocity.
fn spring(mass: f32, stiffness: f32, damping: f32, seconds: f32) -> f32 {
    let omega = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());
    let t = seconds;
    let x = if zeta < 1.0 {
        let damped = omega * (1.0 - zeta * zeta).sqrt();
        (-zeta * omega * t).exp()
            * ((damped * t).cos() + zeta * omega / damped * (damped * t).sin())
    } else if zeta == 1.0 {
        (-omega * t).exp() * (1.0 + omega * t)
    } else {
        let root = (zeta * zeta - 1.0).sqrt();
        let (r1, r2) = (-omega * (zeta - root), -omega * (zeta + root));
        (r2 * (r1 * t).exp() - r1 * (r2 * t).exp()) / (r2 - r1)
    };
    1.0 - x
}

/// How a change of look runs: its delay, its duration and its curve. `None`
/// of [`Motion::of`] is at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Motion {
    delay: Duration,
    duration: Duration,
    curve: Curve,
}

impl Motion {
    /// The motion of a part's `transition` in a theme `r`: `Ok(None)`, at
    /// once, where it is unstated or 0 ms long, or where the theme was
    /// resolved for less motion than `MotionPreference::Full` (the shared
    /// specification's §2.5: whatever the theme states, a connector
    /// animates nothing for a user who asked for less motion).
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at `home` where the transition states a curve
    /// whose parameters draw none ([`Curve::of`]).
    pub(crate) fn of(
        r: &ResolvedTheme,
        transition: Option<Transition>,
        home: &'static str,
    ) -> crate::Mapped<Option<Self>> {
        let Some(transition) = transition else {
            return Ok(None);
        };
        let curve = Curve::of(transition.timing).ok_or(crate::Unmapped(home))?;
        if r.context.motion != MotionPreference::Full || transition.duration_ms == 0 {
            return Ok(None);
        }
        Ok(Some(Self {
            delay: Duration::from_millis(u64::from(transition.delay_ms)),
            duration: Duration::from_millis(u64::from(transition.duration_ms)),
            curve,
        }))
    }
}

/// A look on its way from one to another: `left` at position 0, `goes_to`
/// at position 1, the position at `mark` and the way it moves from there.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fade<T> {
    left: T,
    goes_to: T,
    /// The share of the motion's duration passed at `mark`.
    position: f32,
    /// Whether it moves towards `goes_to`; else back towards `left`.
    forward: bool,
    mark: Instant,
    /// `None` where the look stands at its target.
    motion: Option<Motion>,
}

impl<T: Blend> Fade<T> {
    /// A fade standing at `look`.
    pub(crate) fn new(look: T, now: Instant) -> Self {
        Self {
            left: look.clone(),
            goes_to: look,
            position: 1.0,
            forward: true,
            mark: now,
            motion: None,
        }
    }

    /// The share of the duration passed at `now`, under `motion`.
    fn position_at(&self, motion: Motion, now: Instant) -> f32 {
        let since = now.saturating_duration_since(self.mark);
        let Some(running) = since.checked_sub(motion.delay) else {
            return self.position;
        };
        let moved = running.as_secs_f32() / motion.duration.as_secs_f32();
        if self.forward {
            (self.position + moved).min(1.0)
        } else {
            (self.position - moved).max(0.0)
        }
    }

    /// The look at `now`.
    pub(crate) fn look(&self, now: Instant) -> T {
        match self.motion {
            Some(motion) => self.left.blend(
                &self.goes_to,
                motion
                    .curve
                    .at(self.position_at(motion, now), motion.duration),
            ),
            None => self.target().clone(),
        }
    }

    /// The look it is on its way to.
    fn target(&self) -> &T {
        if self.forward {
            &self.goes_to
        } else {
            &self.left
        }
    }

    /// Whether the look still changes after `now`.
    pub(crate) fn is_running(&self, now: Instant) -> bool {
        self.motion.is_some_and(|motion| {
            let position = self.position_at(motion, now);
            if self.forward {
                position < 1.0
            } else {
                position > 0.0
            }
        })
    }

    /// Sets off towards `look` at `now`, by `motion`: nothing where it is on
    /// its way there already; back from where it stands where `look` is the
    /// one it left; else from the look it shows now. At once where `motion`
    /// is `None`.
    pub(crate) fn go(&mut self, look: T, motion: Option<Motion>, now: Instant) {
        if *self.target() == look {
            return;
        }
        let Some(motion) = motion else {
            *self = Self::new(look, now);
            return;
        };
        let other = if self.forward {
            &self.left
        } else {
            &self.goes_to
        };
        if self.is_running(now) && *other == look {
            if let Some(running) = self.motion {
                self.position = self.position_at(running, now);
            }
            self.forward = !self.forward;
        } else {
            self.left = self.look(now);
            self.goes_to = look;
            self.position = 0.0;
            self.forward = true;
        }
        self.mark = now;
        self.motion = Some(motion);
    }

    /// Asks `shell` for the next frame while the look still changes after
    /// `now`.
    pub(crate) fn request_frames<Message>(&self, now: Instant, shell: &mut Shell<'_, Message>) {
        if self.is_running(now) {
            shell.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The five points each curve is read at: its start, its quarters and
    /// its end.
    const POINTS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

    fn curve(timing: Timing) -> Curve {
        Curve::of(timing).unwrap_or_else(|| panic!("{timing:?} draws a curve"))
    }

    fn assert_points(timing: Timing, duration: Duration, expected: [f32; 5]) {
        for (t, want) in POINTS.into_iter().zip(expected) {
            let got = curve(timing).at(t, duration);
            assert!(
                (got - want).abs() < 1e-4,
                "{timing:?} at {t}: {got}, expected {want}"
            );
        }
    }

    /// Each curve at its start, its quarters and its end, against the
    /// closed form of its definition: `QuadInOut` 2t² to the half, then
    /// 1 − (2 − 2t)² / 2; `SineInOut` (1 − cos πt) / 2; `ExpoOut`
    /// 1 − 2^(−10t), 1 at the end; `Steps(n)` ⌊nt⌋ / n; a Bézier through
    /// (1/3, 1) and (2/3, 1), which is ease-out cubic 1 − (1 − t)³
    /// exactly, its `x` linear; a critically damped spring of mass 1,
    /// stiffness 100 and damping 20 over 400 ms, 1 − (1 + 10s) e^(−10s) at
    /// s seconds, read in real seconds and never stretched, and 1 from
    /// `duration_ms` on, where every run ends.
    #[test]
    fn each_timing_at_five_points() {
        let duration = Duration::from_millis(400);
        assert_points(Timing::Linear, duration, [0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_points(Timing::QuadInOut, duration, [0.0, 0.125, 0.5, 0.875, 1.0]);
        let sine = |t: f32| (1.0 - (std::f32::consts::PI * t).cos()) / 2.0;
        assert_points(
            Timing::SineInOut,
            duration,
            [0.0, sine(0.25), 0.5, sine(0.75), 1.0],
        );
        let expo = |t: f32| 1.0 - 2f32.powf(-10.0 * t);
        assert_points(
            Timing::ExpoOut,
            duration,
            [0.0, expo(0.25), expo(0.5), expo(0.75), 1.0],
        );
        assert_points(Timing::Steps(4), duration, [0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_points(
            Timing::Steps(3),
            duration,
            [0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0],
        );
        let cubic = |t: f32| 1.0 - (1.0 - t).powi(3);
        assert_points(
            Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0),
            duration,
            [0.0, cubic(0.25), cubic(0.5), cubic(0.75), 1.0],
        );
        let critical = |s: f32| 1.0 - (1.0 + 10.0 * s) * (-10.0 * s).exp();
        assert_points(
            Timing::Spring {
                mass: 1.0,
                stiffness: 100.0,
                damping: 20.0,
            },
            duration,
            [0.0, critical(0.1), critical(0.2), critical(0.3), 1.0],
        );
    }

    /// Under and over critical damping the spring is its closed form too,
    /// mass 1 and stiffness 100: damping 10, ζ = 0.5, oscillating at
    /// √(k/m − (c/2m)²) = √75 under an envelope e^(−5s); damping 40, ζ = 2,
    /// the sum of two decays at −10(2 ∓ √3).
    #[test]
    fn a_spring_under_and_over_critical_damping() {
        let duration = Duration::from_millis(400);
        let under = |s: f32| {
            let damped = 75f32.sqrt();
            1.0 - (-5.0 * s).exp() * ((damped * s).cos() + 5.0 / damped * (damped * s).sin())
        };
        assert_points(
            Timing::Spring {
                mass: 1.0,
                stiffness: 100.0,
                damping: 10.0,
            },
            duration,
            [0.0, under(0.1), under(0.2), under(0.3), 1.0],
        );
        let over = |s: f32| {
            let root = 3f32.sqrt();
            let (r1, r2) = (-10.0 * (2.0 - root), -10.0 * (2.0 + root));
            1.0 - (r2 * (r1 * s).exp() - r1 * (r2 * s).exp()) / (r2 - r1)
        };
        assert_points(
            Timing::Spring {
                mass: 1.0,
                stiffness: 100.0,
                damping: 40.0,
            },
            duration,
            [0.0, over(0.1), over(0.2), over(0.3), 1.0],
        );
    }

    #[test]
    fn a_curve_without_one_is_refused() {
        for timing in [
            Timing::CubicBezier(-0.1, 0.0, 0.5, 1.0),
            Timing::CubicBezier(0.1, 0.0, 1.5, 1.0),
            Timing::CubicBezier(0.1, f32::NAN, 0.5, 1.0),
            Timing::Steps(0),
            Timing::Spring {
                mass: 0.0,
                stiffness: 100.0,
                damping: 10.0,
            },
            Timing::Spring {
                mass: 1.0,
                stiffness: 100.0,
                damping: -1.0,
            },
        ] {
            assert_eq!(Curve::of(timing), None, "{timing:?}");
        }
    }

    fn motion(ms: u64, timing: Timing) -> Motion {
        Motion {
            delay: Duration::ZERO,
            duration: Duration::from_millis(ms),
            curve: curve(timing),
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// A spring runs in real seconds from its own mass, stiffness and
    /// damping, never stretched to the duration, and stands at 1 from
    /// `duration_ms` on, where the run ends (the theme states as
    /// `duration_ms` the time its platform ends the spring, libadwaita's
    /// `estimated-duration`). Mass 1, stiffness 100, damping 20 is
    /// 1 − (1 + 10s) e^(−10s) at s seconds: 0.26424 at 100 ms, 0.59399 at
    /// 200 ms, 0.99197 at 689 ms.
    #[test]
    fn a_spring_ends_at_its_duration() {
        let critical = Timing::Spring {
            mass: 1.0,
            stiffness: 100.0,
            damping: 20.0,
        };
        let start = Instant::now();
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, Some(motion(690, critical)), start);
        for (at, want) in [(100, 0.26424), (200, 0.59399), (689, 0.99197)] {
            let got = fade.look(start + ms(at));
            assert!(
                (got - want).abs() < 1e-4,
                "at {at} ms: {got}, expected {want}"
            );
            assert!(fade.is_running(start + ms(at)));
        }
        assert_eq!(fade.look(start + ms(690)), 1.0);
        assert!(!fade.is_running(start + ms(690)));

        let mut short = Fade::new(0.0_f32, start);
        short.go(1.0, Some(motion(400, critical)), start);
        assert!((short.look(start + ms(100)) - 0.26424).abs() < 1e-4);
        assert_eq!(short.look(start + ms(400)), 1.0);
        assert!(!short.is_running(start + ms(400)));

        let undamped = Timing::Spring {
            mass: 1.0,
            stiffness: 100.0,
            damping: 0.0,
        };
        let mut endless = Fade::new(0.0_f32, start);
        endless.go(1.0, Some(motion(300, undamped)), start);
        assert!(!endless.is_running(start + ms(300)));
        assert_eq!(endless.look(start + ms(300)), 1.0);
    }

    /// A hover that turns back half-way runs back from where it stands, at
    /// the speed it came: 50 ms back to the start of a 100 ms fade, not
    /// 100 ms, and never past it.
    #[test]
    fn a_hover_that_turns_back_half_way() {
        let start = Instant::now();
        let linear = Some(motion(100, Timing::Linear));
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, linear, start);
        assert!((fade.look(start + ms(50)) - 0.5).abs() < 1e-4);
        fade.go(0.0, linear, start + ms(50));
        assert!((fade.look(start + ms(50)) - 0.5).abs() < 1e-4);
        assert!((fade.look(start + ms(75)) - 0.25).abs() < 1e-4);
        assert!(fade.is_running(start + ms(75)));
        assert_eq!(fade.look(start + ms(100)), 0.0);
        assert!(!fade.is_running(start + ms(100)));
        assert_eq!(fade.look(start + ms(400)), 0.0);
    }

    /// A curve that turns back keeps its time: a quad fade turned back at
    /// its quarter shows the curve's value there, then, 12.5 ms later, the
    /// curve's value at the eighth.
    #[test]
    fn a_turn_keeps_the_curves_time() {
        let start = Instant::now();
        let quad = Some(motion(100, Timing::QuadInOut));
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, quad, start);
        fade.go(0.0, quad, start + ms(25));
        assert!((fade.look(start + ms(25)) - 0.125).abs() < 1e-4);
        let eighth = start + ms(37) + Duration::from_micros(500);
        assert!((fade.look(eighth) - 0.03125).abs() < 1e-4);
    }

    /// A third look sets off from the look shown now, and so does the look
    /// it left once the fade has ended.
    #[test]
    fn a_new_look_starts_from_the_look_shown() {
        let start = Instant::now();
        let linear = Some(motion(100, Timing::Linear));
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, linear, start);
        fade.go(3.0, linear, start + ms(50));
        assert!((fade.look(start + ms(50)) - 0.5).abs() < 1e-4);
        assert!((fade.look(start + ms(100)) - 1.75).abs() < 1e-4);
        assert_eq!(fade.look(start + ms(150)), 3.0);
        fade.go(0.5, linear, start + ms(200));
        assert_eq!(fade.look(start + ms(200)), 3.0);
        assert!((fade.look(start + ms(250)) - 1.75).abs() < 1e-4);
    }

    /// The delay holds the look where it stands before it moves.
    #[test]
    fn the_delay_holds_the_look() {
        let start = Instant::now();
        let delayed = Some(Motion {
            delay: ms(20),
            ..motion(100, Timing::Linear)
        });
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, delayed, start);
        assert_eq!(fade.look(start + ms(10)), 0.0);
        assert!(fade.is_running(start + ms(10)));
        assert!((fade.look(start + ms(70)) - 0.5).abs() < 1e-4);
    }

    /// While it runs, it asks for the next frame; once it stands, for none.
    #[test]
    fn it_asks_for_frames_while_it_runs() {
        use iced_core::window::RedrawRequest;
        let start = Instant::now();
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, Some(motion(100, Timing::Linear)), start);
        let asked = |now: Instant| {
            let mut messages: Vec<()> = Vec::new();
            let mut shell = Shell::new(&mut messages);
            fade.request_frames(now, &mut shell);
            shell.redraw_request()
        };
        assert_eq!(asked(start + ms(50)), RedrawRequest::NextFrame);
        assert_eq!(asked(start + ms(100)), RedrawRequest::Wait);
    }

    /// Colours fade as `KColorUtils::mix` mixes them: the channels
    /// premultiplied by their alphas, divided by the mixed alpha.
    /// Half-way from (0, 0.2, 1, 0) to (1, 0.6, 0, 1) that is
    /// (0.5, 0.3, 0) / 0.5 at alpha 0.5.
    #[test]
    fn a_colour_fades_by_channel() {
        let start = Instant::now();
        let from = Color::from_rgba(0.0, 0.2, 1.0, 0.0);
        let to = Color::from_rgba(1.0, 0.6, 0.0, 1.0);
        let mut fade = Fade::new(from, start);
        fade.go(to, Some(motion(100, Timing::Linear)), start);
        let half = fade.look(start + ms(50));
        for (got, want) in [(half.r, 1.0), (half.g, 0.6), (half.b, 0.0), (half.a, 0.5)] {
            assert!((got - want).abs() < 1e-4, "{half:?}");
        }
    }

    /// A fade in from transparent black keeps the colour it goes to all
    /// the way and only its alpha rises: no darker colour half-way.
    #[test]
    fn a_fade_from_transparent_does_not_darken() {
        let start = Instant::now();
        let to = Color::from_rgba(0.9, 0.8, 0.7, 1.0);
        let mut fade = Fade::new(Color::TRANSPARENT, start);
        fade.go(to, Some(motion(100, Timing::Linear)), start);
        for at in [25, 50, 75] {
            let look = fade.look(start + ms(at));
            for (got, want) in [(look.r, to.r), (look.g, to.g), (look.b, to.b)] {
                assert!((got - want).abs() < 1e-4, "at {at} ms: {look:?}");
            }
            assert!((look.a - at as f32 / 100.0).abs() < 1e-4, "{look:?}");
        }
        assert_eq!(fade.look(start), Color::TRANSPARENT);
    }

    /// A spring's overshoot past the colour it goes to does not darken it:
    /// from transparent to opaque white at t = 1.1 the colour stays white.
    #[test]
    fn an_overshoot_does_not_darken() {
        let white = Color::WHITE;
        let over = Color::TRANSPARENT.blend(&white, 1.1);
        for channel in [over.r, over.g, over.b, over.a] {
            assert!((channel - 1.0).abs() < 1e-6, "{over:?}");
        }
    }

    /// A theme resolved with `AnimationDurationFactor` 0 is
    /// `MotionPreference::None`, and one for less motion `Reduced`: either
    /// gives no motion, so the new look is there in the first frame and no
    /// further frame is asked for. So does a transition of 0 ms or none.
    #[test]
    fn factor_0_gives_one_frame() -> crate::Mapped<()> {
        use native_theme::{Preset, Theme, ThemeContext};
        let transition = Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        let theme = |motion| {
            Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_motion(motion))
        };
        let full = theme(MotionPreference::Full);
        assert!(Motion::of(&full, Some(transition), "test")?.is_some());
        for still in [MotionPreference::None, MotionPreference::Reduced] {
            assert_eq!(Motion::of(&theme(still), Some(transition), "test")?, None);
        }
        let instant = Transition {
            duration_ms: 0,
            ..transition
        };
        assert_eq!(Motion::of(&full, Some(instant), "test")?, None);
        assert_eq!(Motion::of(&full, None, "test")?, None);

        let start = Instant::now();
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, None, start);
        assert_eq!(fade.look(start), 1.0);
        assert!(!fade.is_running(start));
        Ok(())
    }

    /// A transition whose curve draws none is no value iced can take.
    #[test]
    fn a_transition_without_a_curve_is_unmapped() {
        let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
            .resolve(&native_theme::ThemeContext::light());
        let broken = Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Steps(0),
        };
        assert_eq!(
            Motion::of(&r, Some(broken), "button.body.transition"),
            Err(crate::Unmapped("button.body.transition"))
        );
    }
}
