//! How a part frame goes from one look to the next: a part's `transition`
//! as gpui-base's value transition (`motion::Transition`), its curve, and
//! the mixing of two colours, as the iced connector's fade draws them
//! (`connectors/native-theme-iced/src/fade.rs`, `Curve`, `Blend for
//! Color`).

use std::time::Duration;

use gpui::{App, ElementId, Hsla, Rgba, Window};
use gpui_base::{MotionStatus, TransitionState};
use native_theme::{PartStyle, Timing, Transition};

/// As Breeze mixes the two colours of a fade, `KColorUtils::mix`
/// ([kcolorutils.cpp:144-165](https://invent.kde.org/frameworks/kguiaddons/-/blob/7c766f6f99238c13acb8c50d8391600e964f3b8a/src/colors/kcolorutils.cpp#L144-L165)):
/// the alphas mixed, each sRGB channel mixed premultiplied by its alpha,
/// held to `0.0..=1.0` and divided by the mixed alpha; transparent where
/// that alpha is not above 0. So a fade from a transparent colour keeps
/// the colour it goes to and darkens nothing half-way. A curve that
/// overshoots (a spring) mixes past either end, the result held to
/// `0.0..=1.0`.
pub(crate) fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    // At either end the colour itself, not one carried through sRGB and
    // back, so a finished fade draws the look's own colour.
    if t == 0.0 {
        return from;
    }
    if t == 1.0 {
        return to;
    }
    let (a, b) = (from.to_rgb(), to.to_rgb());
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    let alpha = lerp(a.a, b.a);
    if alpha.is_nan() || alpha <= 0.0 {
        return gpui::transparent_black();
    }
    let channel = |x: f32, y: f32| (lerp(x * a.a, y * b.a).clamp(0.0, 1.0) / alpha).clamp(0.0, 1.0);
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha.min(1.0),
    }
    .into()
}

/// A part's `transition` whose curve its parameters draw: [`Motion::of`]
/// refuses the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Motion {
    delay: Duration,
    duration: Duration,
    timing: Timing,
}

impl Motion {
    /// The motion of `transition`: `Some(None)`, at once, where it is
    /// unstated or 0 ms long; `None` where its curve's parameters draw
    /// none: a Bézier whose `x1` or `x2` lies outside `0.0..=1.0` (CSS
    /// Easing Functions Level 1, §2.2: the curve is then no function of
    /// time), a spring whose mass or stiffness is not positive or whose
    /// damping is negative, no steps, a parameter that is not finite, or a
    /// timing this crate does not know.
    pub(crate) fn of(transition: Option<Transition>) -> Option<Option<Self>> {
        let Some(transition) = transition else {
            return Some(None);
        };
        let drawn = match transition.timing {
            Timing::Linear
            | Timing::SineInOut
            | Timing::ExpoOut
            | Timing::QuadInOut
            | Timing::QuartOut => true,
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
        if !drawn {
            return None;
        }
        if transition.duration_ms == 0 {
            return Some(None);
        }
        Some(Some(Self {
            delay: Duration::from_millis(u64::from(transition.delay_ms)),
            duration: Duration::from_millis(u64::from(transition.duration_ms)),
            timing: transition.timing,
        }))
    }

    /// The motion `part` changes by where no fades are drawn for it:
    /// [`Self::of`] its transition, and at once where the theme states fades
    /// for it, its transition then not read (native-theme's shared
    /// specification §2.5, R13).
    pub(crate) fn of_part(part: &PartStyle) -> Option<Option<Self>> {
        match part.stated_fades() {
            Some(_) => Some(None),
            None => Self::of(part.transition),
        }
    }

    /// The motion of `transition`, at once where [`Self::of`] refuses its
    /// curve: a part keeps its look without a fade, and
    /// [`transitions_unmapped`](super::super::transitions_unmapped) names
    /// the transition.
    pub(crate) fn drawn(transition: Option<Transition>) -> Option<Self> {
        Self::of(transition).flatten()
    }

    /// The motion as gpui-base's value transition, which finishes at once
    /// where the application asks for less motion (`ReducedMotion::Finish`,
    /// its default).
    pub(crate) fn policy(motion: Option<Self>) -> gpui_base::Transition {
        match motion {
            None => gpui_base::Transition::new(Duration::ZERO),
            Some(m) => gpui_base::Transition::new(m.duration)
                .delay(m.delay)
                .ease(move |t| at(m.timing, t, m.duration)),
        }
    }

    /// The share of the duration passed `elapsed` after the start, which
    /// the delay puts off.
    pub(super) fn passed(self, elapsed: Duration) -> f32 {
        elapsed.saturating_sub(self.delay).as_secs_f32() / self.duration.as_secs_f32()
    }

    /// How far the look has gone at `t`, the share of the duration passed.
    pub(super) fn curve(self, t: f32) -> f32 {
        at(self.timing, t, self.duration)
    }
}

/// How a panel comes and goes, in and out each with a motion of its own.
/// gpui-base's `Presence` reads how far it has come by the motion it is
/// handed, so one that turns round into another motion jumps.
#[derive(Default)]
pub(crate) struct Fade {
    share: TransitionState<f32>,
    drawn: bool,
}

impl Fade {
    /// A panel that stands whole from the start.
    pub(crate) fn whole() -> Self {
        Self {
            share: TransitionState::default(),
            drawn: true,
        }
    }

    /// How much of the panel is drawn in this frame, on its way in over
    /// `motion`, or out where it `leaves`; `None` once it is out.
    pub(crate) fn sample(
        &mut self,
        leaves: bool,
        motion: Option<Motion>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<f32> {
        self.sample_by(leaves, Motion::policy(motion), window, cx)
    }

    /// [`Self::sample`] by a transition of gpui-base's, where the motion is
    /// gpui-component's own.
    fn sample_by(
        &mut self,
        leaves: bool,
        policy: gpui_base::Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<f32> {
        if !std::mem::replace(&mut self.drawn, true) {
            self.share.sample(0.0, policy.clone(), window, cx);
        }
        let to = if leaves { 0.0 } else { 1.0 };
        let at = self.share.sample(to, policy, window, cx);
        let arrived = matches!(at.status, MotionStatus::Idle | MotionStatus::Finished);
        (!(leaves && arrived)).then_some(at.value)
    }

    /// How much of the panel named `id` is drawn in this frame, its fade
    /// kept by the window under that name.
    pub(crate) fn kept(
        id: impl Into<ElementId>,
        leaves: bool,
        policy: gpui_base::Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<f32> {
        let fade = window.use_keyed_state(id, cx, |_, _| Self::default());
        fade.update(cx, |fade, cx| fade.sample_by(leaves, policy, window, cx))
    }
}

/// How far the look has gone at `t`, the share of `duration` passed: 0 at
/// the start, 1 from the end on.
fn at(timing: Timing, t: f32, duration: Duration) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    match timing {
        Timing::CubicBezier(x1, y1, x2, y2) => bezier(x1, y1, x2, y2, t),
        Timing::Spring {
            mass,
            stiffness,
            damping,
        } => spring(mass, stiffness, damping, t * duration.as_secs_f32()),
        // CSS's `steps(n)`, which jumps at the end of each step (CSS Easing
        // Functions Level 1, §2.3, `jump-end`), as Breeze shows its fades in
        // steps (`AnimationData::digitize`).
        Timing::Steps(steps) => {
            let steps = f32::from(steps);
            (t * steps).floor() / steps
        }
        // Robert Penner's easing equations, as Qt's `QEasingCurve`
        // implements them (`easeInOutSine`, `easeInOutQuad`,
        // `easeOutQuart`).
        Timing::SineInOut => (1.0 - (std::f32::consts::PI * t).cos()) / 2.0,
        // libadwaita's `ease_out_expo` (`src/adw-easing.c`), GNOME's curve.
        // Qt 6's `easeOutExpo` (`src/corelib/tools/easing.cpp`) is
        // 1.001 · (1 − 2^(−10t)): the two differ by under 0.001, at most
        // 0.255 of one colour step on a fade across the whole range, so
        // this one serves both.
        Timing::ExpoOut => 1.0 - 2f32.powf(-10.0 * t),
        Timing::QuadInOut if t < 0.5 => 2.0 * t * t,
        Timing::QuadInOut => 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0,
        Timing::QuartOut => 1.0 - (1.0 - t).powi(4),
        _ => t,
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
