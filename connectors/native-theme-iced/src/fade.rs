//! A look that fades into the next one over a part's `transition`, kept in
//! a widget's tree: the look it left, the one it goes to and the time.
//!
//! A change of direction runs back from where it is, at the speed it came,
//! as Breeze's controls do (KDE fact K49). A transition the theme leaves
//! unstated, or states at 0 ms, changes the look at once, as iced's own
//! widgets change theirs; so does every transition of a theme resolved for
//! less motion than `MotionPreference::Full` ([`Motion::of`]).
//!
//! Not `iced_core::animation::Animation`: its curve is a plain `fn(f32) ->
//! f32` (iced_core 0.14.0 `src/animation.rs`, `easing`), which cannot hold
//! the numbers of a `Timing::CubicBezier` or a `Timing::Spring`.
//!
//! A part that states fades of its own (`PartStyle::fades`,
//! `IconStyle::fades`) is drawn by them in place of its transition: each
//! fade's progress kept in the widget's tree ([`Fades`]), what it shows the
//! sum the core gives ([`native_theme::fade_states`], [`faded_look`]).

use std::cell::RefCell;
use std::sync::Arc;

use iced_core::time::{Duration, Instant};
use iced_core::{Color, Shell};
use native_theme::{
    FlagFade, IconStated, IconStyle, MotionPreference, PartStated, PartStyle, ResolvedTheme,
    Timing, Transition, WidgetState,
};

use crate::paint::Look;

mod part;

pub(crate) use part::{PartFade, PartFades, PartMoves, Shares, ShownPart};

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

/// The fill and the line by [`Look::mixed`], everything else the look's it
/// goes to; held to the two where a curve overshoots.
impl Blend for Look {
    fn blend(&self, to: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let both = [(self.clone(), 1.0 - t), (to.clone(), t)];
        to.clone().mixed(&both, &both)
    }
}

/// As Breeze mixes the two colours of a fade, which K199 reads
/// premultiplied (the clamp and the transparent result where
/// the mixed alpha is not above 0 were read in KDE's code, not measured:
/// the `(KDE K243)` entry of claims read in Qt's code):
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
            // Robert Penner's easing equations (`easeInOutSine`,
            // `easeInOutQuad`), which Qt's `QEasingCurve` was read to
            // follow, not measured (the `(KDE K243)` entry of claims
            // read in Qt's code).
            Timing::SineInOut => (1.0 - (std::f32::consts::PI * t).cos()) / 2.0,
            // libadwaita's `ease_out_expo` (`src/adw-easing.c`), GNOME's
            // curve. Qt 6's `easeOutExpo` was read to be
            // 1.001 · (1 − 2^(−10t)), not measured (the same entry): the
            // two differ by under 0.001, at most 0.255 of one colour step
            // on a fade across the whole range, so this one serves both.
            Timing::ExpoOut => 1.0 - 2f32.powf(-10.0 * t),
            Timing::QuadInOut if t < 0.5 => 2.0 * t * t,
            Timing::QuadInOut => 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0,
            // A closing popup's curve (kde-more.md K59).
            Timing::QuartOut => 1.0 - (1.0 - t).powi(4),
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

thread_local! {
    /// The homes whose transition [`Motion::of`] could not draw since
    /// [`undrawn`] began, `None` outside it.
    static UNDRAWN: RefCell<Option<Vec<&'static str>>> = const { RefCell::new(None) };
    /// The homes of the stated fades [`FlagRuns::of`] and
    /// [`Motion::of_part`] could not draw as stated since [`unshown`]
    /// began, `None` outside it.
    static UNSHOWN: RefCell<Option<Vec<&'static str>>> = const { RefCell::new(None) };
}

type Homes = std::thread::LocalKey<RefCell<Option<Vec<&'static str>>>>;

/// The homes `list` gathers while `read` runs, each once, in the order met.
fn gathered(list: &'static Homes, read: impl FnOnce()) -> Vec<&'static str> {
    let _ = list.with(|cell| cell.replace(Some(Vec::new())));
    read();
    list.with(|cell| cell.replace(None)).unwrap_or_default()
}

/// `home` added to `list` where it is gathering and lacks it.
fn note(list: &'static Homes, home: &'static str) {
    list.with(|cell| {
        if let Some(homes) = cell.borrow_mut().as_mut()
            && !homes.contains(&home)
        {
            homes.push(home);
        }
    });
}

/// Names a motion stated at `home` whose curve draws none, which is then not
/// drawn ([`undrawn`]).
pub(crate) fn note_undrawn(home: &'static str) {
    note(&UNDRAWN, home);
}

/// The homes of the transitions `read`, a reading of the theme's looks,
/// meets whose curve draws none, each once, in the order met.
pub(crate) fn undrawn(read: impl FnOnce()) -> Vec<&'static str> {
    gathered(&UNDRAWN, read)
}

/// The homes of the stated fades `read`, a reading of the theme's looks,
/// meets that are not drawn as stated, each once, in the order met: one
/// whose curve draws none, one that names a property its part does not
/// mix ([`FlagRuns::of`]), and a part's whole list where the part is drawn
/// by its transition alone ([`Motion::of_part`]).
pub(crate) fn unshown(read: impl FnOnce()) -> Vec<&'static str> {
    gathered(&UNSHOWN, read)
}

/// Reads a part the widgets draw without motion, its look `part` in each of
/// `states`, stated at `homes` (its transition's, its fades'): every change
/// of its look is drawn at once. A fade it states whose curve draws none is
/// not drawn as stated, and where `r` was resolved for
/// `MotionPreference::Full` nor is one that names any property
/// ([`FlagRuns::of`], of a part that mixes nothing); where it states no
/// fades, a `transition` in one of `states` whose curve draws none is not
/// drawn ([`undrawn`]), and under full motion nor is one of more than 0 ms.
/// Under less motion a connector animates nothing, so a change drawn at
/// once is drawn as the theme asks.
pub(crate) fn drawn_at_once(
    r: &ResolvedTheme,
    part: impl Fn(WidgetState) -> PartStyle,
    states: &[WidgetState],
    (home, fades_home): (&'static str, &'static str),
) {
    let rest = part(WidgetState::NONE);
    if let Some(fades) = rest.stated_fades() {
        let _ = FlagRuns::of(r, Some(fades), fades_home, PartStated::default());
        return;
    }
    if states.iter().any(|state| moves(r, part(*state).transition)) {
        note(&UNDRAWN, home);
    }
}

/// Reads a transition of a widget the widgets draw without motion, stated
/// at `home`: one whose curve draws none, and under
/// `MotionPreference::Full` one of more than 0 ms, is not drawn
/// ([`undrawn`]).
pub(crate) fn transition_not_drawn(
    r: &ResolvedTheme,
    transition: Option<Transition>,
    home: &'static str,
) {
    if moves(r, transition) {
        note(&UNDRAWN, home);
    }
}

/// Whether `transition` is stated as a motion `r` would run: with a curve
/// that draws none, or, where `r` was resolved for
/// `MotionPreference::Full`, more than 0 ms long.
fn moves(r: &ResolvedTheme, transition: Option<Transition>) -> bool {
    transition.is_some_and(|transition| {
        Curve::of(transition.timing).is_none()
            || (r.context.motion == MotionPreference::Full && transition.duration_ms > 0)
    })
}

/// Reads an icon the widgets draw without motion, stated at `fades_home`:
/// a fade it states whose curve draws none, and under
/// `MotionPreference::Full` one that names any property, is not drawn as
/// stated ([`FlagRuns::of`], of an icon that mixes nothing).
pub(crate) fn icon_drawn_at_once(r: &ResolvedTheme, icon: &IconStyle, fades_home: &'static str) {
    let _ = FlagRuns::of(r, icon.stated_fades(), fades_home, IconStated::default());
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
    /// What its curve shows at `position`, the share of its duration passed.
    fn value(self, position: f32) -> f32 {
        self.curve.at(position, self.duration)
    }

    /// The motion of a part's `transition`, stated at `home`, in a theme
    /// `r`: `None`, at once, where it is unstated or 0 ms long, or where
    /// the theme was resolved for less motion than `MotionPreference::Full`
    /// (the shared specification's §2.5: whatever the theme states, a
    /// connector animates nothing for a user who asked for less motion).
    /// At once too where its curve's parameters draw none ([`Curve::of`]):
    /// a transition costs a part its motion, never its look, and
    /// [`crate::widgets::transitions_unmapped`] names it ([`undrawn`]).
    pub(crate) fn of(
        r: &ResolvedTheme,
        transition: Option<Transition>,
        home: &'static str,
    ) -> Option<Self> {
        let full = r.context.motion == MotionPreference::Full;
        Self::as_stated(r, transition, home).filter(|_| full)
    }

    /// [`Self::of`] of a transition drawn as the theme states it under
    /// `MotionPreference::Reduced` too, and at once under `None` alone: a
    /// hiding scroll bar's way out, which WinUI fades with the system's
    /// animations off as with them on (windows-rows.md W-99).
    pub(crate) fn as_stated(
        r: &ResolvedTheme,
        transition: Option<Transition>,
        home: &'static str,
    ) -> Option<Self> {
        let transition = transition?;
        let Some(curve) = Curve::of(transition.timing) else {
            note(&UNDRAWN, home);
            return None;
        };
        if r.context.motion == MotionPreference::None || transition.duration_ms == 0 {
            return None;
        }
        Some(Self {
            delay: Duration::from_millis(u64::from(transition.delay_ms)),
            duration: Duration::from_millis(u64::from(transition.duration_ms)),
            curve,
        })
    }

    /// The motion of `part`'s own `transition`, stated at `home`
    /// ([`Self::of`]): at once too where the part states its fades, or that
    /// it has none, as its transition is then not read (the shared
    /// specification's §2.5). The part is drawn by its transition alone, so
    /// a fade it states is not drawn, and
    /// [`crate::widgets::fades_unmapped`] names its list at `fades_home`
    /// ([`unshown`]).
    pub(crate) fn of_part(
        r: &ResolvedTheme,
        part: &PartStyle,
        (home, fades_home): (&'static str, &'static str),
    ) -> Option<Self> {
        match part.stated_fades() {
            Some(fades) => {
                if !fades.is_empty() {
                    note(&UNSHOWN, fades_home);
                }
                None
            }
            None => Self::of(r, part.transition, home),
        }
    }
}

/// A look on its way from one to another: `left` at position 0, `goes_to`
/// at position 1, the position at `mark` and the way it moves from there.
#[derive(Clone, Copy, Debug, PartialEq)]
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
        progress_at(self.position, self.forward, self.mark, motion, now)
    }

    /// The look at `now`.
    pub(crate) fn look(&self, now: Instant) -> T {
        match self.motion {
            Some(motion) => self
                .left
                .blend(&self.goes_to, motion.value(self.position_at(motion, now))),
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
    /// one it left and `motion` shows the same there as the running one; else
    /// from the look it shows now. At once where `motion`
    /// is `None`, also one on its way there: a user who asks for less
    /// motion during it.
    pub(crate) fn go(&mut self, look: T, motion: Option<Motion>, now: Instant) {
        let Some(motion) = motion else {
            *self = Self::new(look, now);
            return;
        };
        if *self.target() == look {
            return;
        }
        let other = if self.forward {
            &self.left
        } else {
            &self.goes_to
        };
        let back = (self.motion)
            .filter(|_| self.is_running(now) && *other == look)
            .map(|running| (running, self.position_at(running, now)))
            .filter(|(running, at)| motion.value(*at) == running.value(*at));
        if let Some((_, at)) = back {
            self.position = at;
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

/// Where a progress that stood at `at` at `mark` stands at `now`, moving
/// towards 1 where `on`, else towards 0: held for the motion's delay, then
/// moving by its duration.
fn progress_at(at: f32, on: bool, mark: Instant, motion: Motion, now: Instant) -> f32 {
    let since = now.saturating_duration_since(mark);
    let Some(running) = since.checked_sub(motion.delay) else {
        return at;
    };
    let moved = running.as_secs_f32() / motion.duration.as_secs_f32();
    if on {
        (at + moved).min(1.0)
    } else {
        (at - moved).max(0.0)
    }
}

/// A check's change between off and on: its curve read at the progress
/// towards on both ways, as [`native_theme::indicator_passes`] takes it and
/// as Breeze shows a value falling in its steps. A [`Fade`] from on to off
/// reads the curve at the progress towards off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Crossing {
    /// How far towards on it was at `mark`; of its way, where it set off
    /// `from` what it showed.
    at: f32,
    /// What it showed as it turned round by a motion that shows something
    /// else there: it goes on from that, the curve read at the progress of
    /// its way. `None` where its curve has it.
    from: Option<f32>,
    on: bool,
    mark: Instant,
    /// `None` where it stands at its end.
    motion: Option<Motion>,
}

impl Crossing {
    /// Standing at off or on.
    pub(crate) fn settled(on: bool, now: Instant) -> Self {
        Self {
            at: end(on),
            from: None,
            on,
            mark: now,
            motion: None,
        }
    }

    /// Sets off towards `on` at `now` by `motion` from where it stands:
    /// nothing where it is on its way there already; at once where `motion`
    /// is `None`, as [`Fade::go`].
    pub(crate) fn go(&mut self, on: bool, motion: Option<Motion>, now: Instant) {
        let Some(motion) = motion else {
            *self = Self::settled(on, now);
            return;
        };
        if self.on == on {
            return;
        }
        let (at, from) = match self.running(now) {
            None => (end(self.on), None),
            Some(_) if self.from.is_none() && self.shows_as(motion, now) => {
                (self.position(now), None)
            }
            Some(shown) => (0.0, Some(shown)),
        };
        *self = Self {
            at,
            from,
            on,
            mark: now,
            motion: Some(motion),
        };
    }

    /// Whether `motion` shows at the progress it has at `now` what its own
    /// does.
    fn shows_as(&self, motion: Motion, now: Instant) -> bool {
        let at = self.position(now);
        (self.motion).is_none_or(|own| own.value(at) == motion.value(at))
    }

    fn position(&self, now: Instant) -> f32 {
        let towards = self.on || self.from.is_some();
        match self.motion {
            Some(motion) => progress_at(self.at, towards, self.mark, motion, now),
            None => self.at,
        }
    }

    /// How far on it is at `now` while it has not reached its end, else
    /// `None`.
    pub(crate) fn running(&self, now: Instant) -> Option<f32> {
        let motion = self.motion?;
        let position = self.position(now);
        let value = motion.value(position);
        match self.from {
            None => (position != end(self.on)).then_some(value),
            Some(from) => (position < 1.0).then(|| from.blend(&end(self.on), value)),
        }
    }
}

/// Where a check's change ends: 1 on, 0 off.
fn end(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

/// A part's stated fades (the shared specification's §2.5, R13), each with
/// the motion its progress runs by: `None` for one of 0 ms, or under less
/// motion than `MotionPreference::Full`, or whose curve draws none, which
/// never runs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FlagRuns<P = PartStated> {
    fades: Arc<[FlagFade<P>]>,
    motions: Arc<[Option<Motion>]>,
}

impl<P: Copy + Into<u32>> FlagRuns<P> {
    /// The runs of `fades`, a part's or an icon's `stated_fades()` in a
    /// theme `r`, stated at `home`, of a part that mixes the properties of
    /// `mixed` and changes every other at once: `None` where the theme
    /// states none (the part is then drawn by its `transition`), an empty
    /// list where it states that it has none. A fade whose curve draws none
    /// never runs ([`Motion::of`]); it, and where `r` was resolved for
    /// `MotionPreference::Full` one that names a property outside `mixed`,
    /// are not drawn as stated, and [`crate::widgets::fades_unmapped`] names
    /// the list ([`unshown`]). Under less motion a connector animates
    /// nothing, so a property changed at once is drawn as the theme asks.
    pub(crate) fn of(
        r: &ResolvedTheme,
        fades: Option<&[FlagFade<P>]>,
        home: &'static str,
        mixed: P,
    ) -> Option<Self> {
        fades.map(|fades| Self::stated(r, fades, home, mixed))
    }

    /// The runs of the stated `fades` ([`Self::of`]).
    fn stated(r: &ResolvedTheme, fades: &[FlagFade<P>], home: &'static str, mixed: P) -> Self {
        let mixed: u32 = if r.context.motion == MotionPreference::Full {
            mixed.into()
        } else {
            u32::MAX
        };
        if fades.iter().any(|fade| {
            let named: u32 = fade.properties.into();
            named & !mixed != 0 || Curve::of(fade.transition.timing).is_none()
        }) {
            note(&UNSHOWN, home);
        }
        let motions: Vec<_> = fades
            .iter()
            .map(|fade| Motion::of(r, Some(fade.transition), home))
            .collect();
        Self {
            fades: fades.into(),
            motions: motions.into(),
        }
    }
}

impl<P: Copy> FlagRuns<P> {
    /// The fades, in the theme's order.
    pub(crate) fn fades(&self) -> &[FlagFade<P>] {
        &self.fades
    }

    /// Whether any of them ever runs.
    fn run(&self) -> bool {
        self.motions.iter().any(Option::is_some)
    }

    fn each(&self) -> impl Iterator<Item = (&FlagFade<P>, Option<Motion>)> {
        self.fades.iter().zip(self.motions.iter().copied())
    }
}

/// What a fade's progress follows: the flags it is on with and without, its
/// transition and whether it restarts. A theme whose fade at an index
/// differs in any of them is another one's progress.
type Course = (WidgetState, WidgetState, Transition, bool);

fn course<P>(fade: &FlagFade<P>) -> Course {
    (fade.flags, fade.unless, fade.transition, fade.restarts)
}

/// One fade's progress: 0 off, 1 on, `at` at `mark`, moving towards `on`
/// after the motion's delay.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Progress {
    of: Course,
    at: f32,
    on: bool,
    mark: Instant,
}

impl Progress {
    fn settled(of: Course, on: bool, now: Instant) -> Self {
        Self {
            of,
            at: if on { 1.0 } else { 0.0 },
            on,
            mark: now,
        }
    }

    /// The progress at `now`: at its end at once without a motion; else
    /// held for the delay after each turn, then moving by the duration.
    fn at(&self, motion: Option<Motion>, now: Instant) -> f32 {
        let Some(motion) = motion else {
            return if self.on { 1.0 } else { 0.0 };
        };
        progress_at(self.at, self.on, self.mark, motion, now)
    }
}

/// The progress of each of a part's fades (R13): 1 if on and 0 if off at
/// the first frame, then moving towards on or off over the fade's
/// transition, turning round from where it stands, or starting again where
/// the fade [`restarts`](FlagFade::restarts) ([`FlagFade::start`]). A fade
/// not drawn the way it moves still moves, unseen, in time.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Progresses(Vec<Progress>);

impl Progresses {
    /// Each fade settled at `state`, as at the first frame.
    pub(crate) fn settled<P: Copy>(runs: &FlagRuns<P>, state: WidgetState, now: Instant) -> Self {
        Self(
            runs.fades()
                .iter()
                .map(|fade| Progress::settled(course(fade), fade.is_on(state), now))
                .collect(),
        )
    }

    /// Each fade turned on or off at `now` by `state` ([`FlagFade::is_on`]),
    /// one that is not the fade its index had (a changed theme) settled at
    /// `state`; the indices of the fades that
    /// [`restart`](FlagFade::restarts) and went off.
    pub(crate) fn update<P: Copy>(
        &mut self,
        runs: &FlagRuns<P>,
        state: WidgetState,
        now: Instant,
    ) -> Vec<usize> {
        let mut gone = Vec::new();
        self.0.truncate(runs.fades().len());
        for (index, (fade, motion)) in runs.each().enumerate() {
            let on = fade.is_on(state);
            let of = course(fade);
            let Some(progress) = self.0.get_mut(index) else {
                self.0.push(Progress::settled(of, on, now));
                continue;
            };
            if progress.of != of {
                *progress = Progress::settled(of, on, now);
            } else if progress.on != on {
                let at = progress.at(motion, now);
                *progress = Progress {
                    of,
                    at: fade.start(on, at),
                    on,
                    mark: now,
                };
                if fade.restarts && !on {
                    gone.push(index);
                }
            }
        }
        gone
    }

    /// Fade `index` at its end at once: no longer drawn going off.
    pub(crate) fn settle(&mut self, index: usize, now: Instant) {
        if let Some(progress) = self.0.get_mut(index) {
            *progress = Progress::settled(progress.of, progress.on, now);
        }
    }

    /// Whether each fade is at its end at `now`, drawn or not.
    fn stand<P: Copy>(&self, runs: &FlagRuns<P>, now: Instant) -> bool {
        runs.each()
            .zip(&self.0)
            .all(|((_, motion), progress)| progress.at(motion, now) == end(progress.on))
    }

    /// For each fade, `Some(curve(o))` where it [`runs`](FlagFade::runs) at
    /// `now`, else `None`: what [`native_theme::fade_states`] takes. A curve
    /// that overshoots (a spring) is held to `0.0..=1.0`, as the weights of
    /// one sum.
    pub(crate) fn drawn<P: Copy>(&self, runs: &FlagRuns<P>, now: Instant) -> Vec<Option<f32>> {
        runs.each()
            .zip(&self.0)
            .map(|((fade, motion), progress)| {
                let motion = motion?;
                let o = progress.at(Some(motion), now);
                fade.runs(progress.on, o)
                    .then(|| motion.curve.at(o, motion.duration).clamp(0.0, 1.0))
            })
            .collect()
    }
}

/// What a part keeps of its fades in its widget's tree: the progress, made
/// at the first frame, and the state and the time of the last frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Fades {
    progress: Option<Progresses>,
    shown: Option<(WidgetState, Instant)>,
}

impl Fades {
    /// The frame at `now` (a `RedrawRequested`'s instant) showing `state`:
    /// the fades settled at the first frame, else turned by `state`; the
    /// indices of the restarting fades that went off, and whether a fade is
    /// drawn after it, so that the widget asks for the next frame. A flag's
    /// change is taken at the frame that shows it.
    pub(crate) fn frame<P: Copy>(
        &mut self,
        runs: &FlagRuns<P>,
        state: WidgetState,
        now: Instant,
    ) -> (Vec<usize>, bool) {
        let gone = match &mut self.progress {
            Some(progress) => progress.update(runs, state, now),
            None => {
                self.progress = Some(Progresses::settled(runs, state, now));
                Vec::new()
            }
        };
        self.shown = Some((state, now));
        let running = self
            .progress
            .as_ref()
            .is_some_and(|progress| progress.drawn(runs, now).iter().any(Option::is_some));
        (gone, running)
    }

    /// What [`native_theme::fade_states`] takes to draw the part at `state`:
    /// the fades' curves at the last frame where it showed `state`; none
    /// drawn where the part has had no frame yet or has changed since its
    /// last, which shows the change at once until a frame takes it.
    pub(crate) fn drawn<P: Copy>(
        &self,
        runs: &FlagRuns<P>,
        state: WidgetState,
    ) -> Vec<Option<f32>> {
        match (&self.progress, self.shown) {
            (Some(progress), Some((shown, now))) if shown == state => progress.drawn(runs, now),
            _ => Vec::new(),
        }
    }

    /// The states `property` is drawn from at `state`, each with its weight
    /// ([`native_theme::fade_states`]).
    pub(crate) fn states<P>(
        &self,
        runs: &FlagRuns<P>,
        state: WidgetState,
        property: P,
    ) -> Vec<(WidgetState, f32)>
    where
        P: Copy + Default + PartialEq + std::ops::BitAnd<Output = P> + Into<u32>,
    {
        native_theme::fade_states(runs.fades(), state, property, &self.drawn(runs, state))
            .unwrap_or_else(|| vec![(state, 1.0)])
    }

    /// Fade `index` at its end at once ([`Progresses::settle`]).
    pub(crate) fn settle(&mut self, index: usize) {
        if let (Some(progress), Some((_, now))) = (&mut self.progress, self.shown) {
            progress.settle(index, now);
        }
    }
}

/// The frame at `now` of the parts of one widget drawn from one part style,
/// part `i` showing `states[i]` (a tab bar's tabs, a header's sections):
/// each part's [`Fades::frame`]; and of the parts whose restarting fade went
/// off, only the last is drawn going off, the others' at their end at once
/// (R13). Whether a fade is drawn after it.
pub(crate) fn frame_parts<P: Copy>(
    parts: &mut [Fades],
    runs: &FlagRuns<P>,
    states: &[WidgetState],
    now: Instant,
) -> bool {
    let mut running = false;
    let mut gone: Vec<(usize, usize)> = Vec::new();
    for (i, (part, state)) in parts.iter_mut().zip(states).enumerate() {
        let (went, runs_on) = part.frame(runs, *state, now);
        running |= runs_on;
        gone.extend(went.into_iter().map(|fade| (i, fade)));
    }
    for (at, (i, fade)) in gone.iter().enumerate() {
        // Of the parts whose fade went off in this frame, the last.
        if gone
            .iter()
            .skip(at.saturating_add(1))
            .any(|(_, later)| later == fade)
        {
            continue;
        }
        for (j, part) in parts.iter_mut().enumerate() {
            if j != *i && part.leaves(*fade) {
                part.settle(*fade);
            }
        }
    }
    running
}

/// The properties [`faded_look`] mixes: a part's fill and its line.
pub(crate) const MIXED: PartStated = PartStated::FILL.union(PartStated::STROKE);

/// The look of a part at `state`, `look` giving its look at any state: its
/// own where it has no `runs` or none is drawn, else its fill and its line
/// each summed over the states [`native_theme::fade_states`] gives for it,
/// everything else at once (R13).
pub(crate) fn faded_look(
    runs: Option<&FlagRuns>,
    fades: &Fades,
    state: WidgetState,
    look: impl Fn(WidgetState) -> Look,
) -> Look {
    let now = look(state);
    let Some(runs) = runs else {
        return now;
    };
    if fades.drawn(runs, state).iter().all(Option::is_none) {
        return now;
    }
    let sum = |property: PartStated| looks(&fades.states(runs, state, property), &look);
    now.mixed(&sum(PartStated::FILL), &sum(PartStated::STROKE))
}

/// A part's stated fades with its look at each state they draw it from.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FadedPart {
    pub(crate) runs: FlagRuns,
    looks: Arc<[(WidgetState, Look)]>,
}

impl FadedPart {
    /// The part of `rest`, its style at rest: its fades, stated at `home`,
    /// of a part that mixes `mixed` ([`FlagRuns::of`]), and `look` at each
    /// state made of some of `flags`, but for
    /// `FOCUS_VISIBLE` without `FOCUSED`, which no fade draws from
    /// ([`FlagFade::ends`]); `None` where the theme states no fades for it.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] as `look` says.
    pub(crate) fn of(
        r: &ResolvedTheme,
        rest: &PartStyle,
        (home, mixed): (&'static str, PartStated),
        flags: &[WidgetState],
        look: impl Fn(WidgetState) -> crate::Mapped<Look>,
    ) -> crate::Mapped<Option<Self>> {
        let Some(runs) = FlagRuns::of(r, rest.stated_fades(), home, mixed) else {
            return Ok(None);
        };
        let mut states = vec![WidgetState::NONE];
        for flag in flags {
            states.extend(states.clone().into_iter().map(|state| state | *flag));
        }
        let looks = states
            .into_iter()
            .filter(|state| {
                state.contains(WidgetState::FOCUSED) || !state.contains(WidgetState::FOCUS_VISIBLE)
            })
            .map(|state| Ok((state, look(state)?)))
            .collect::<crate::Mapped<Vec<_>>>()?;
        Ok(Some(Self {
            runs,
            looks: looks.into(),
        }))
    }

    /// The part's look at `state`, `now` at a state that is not made of its
    /// flags (disabled), drawn by `fades` ([`faded_look`]).
    pub(crate) fn look(&self, fades: &Fades, state: WidgetState, now: &Look) -> Look {
        faded_look(Some(&self.runs), fades, state, |state| {
            self.at(state).unwrap_or(now).clone()
        })
    }

    /// The part's look at `state`; `None` where it is not made of its flags.
    pub(crate) fn at(&self, state: WidgetState) -> Option<&Look> {
        self.looks
            .iter()
            .find_map(|(at, look)| (*at == state).then_some(look))
    }
}

/// The look at each of `states`, with its weight.
pub(crate) fn looks<L>(
    states: &[(WidgetState, f32)],
    look: impl Fn(WidgetState) -> L,
) -> Vec<(L, f32)> {
    states.iter().map(|&(x, w)| (look(x), w)).collect()
}

/// The focus indicator of a part at `state` with the weight its colours'
/// alphas are drawn at, `shown` giving the one it shows at any state: its
/// own whole where it has no `runs`, else by `fades`' sum over the states
/// of `FOCUS`: the states that show it weigh together, and two different
/// ones are the state's own at once (R13).
pub(crate) fn faded_focus<L: PartialEq>(
    runs: Option<&FlagRuns>,
    fades: &Fades,
    state: WidgetState,
    shown: impl Fn(WidgetState) -> Option<L>,
) -> Option<(L, f32)> {
    let Some(runs) = runs else {
        return shown(state).map(|look| (look, 1.0));
    };
    let mut drawn: Option<(L, f32)> = None;
    for (look, w) in looks(&fades.states(runs, state, PartStated::FOCUS), &shown) {
        match (&mut drawn, look) {
            (Some((one, sum)), Some(look)) if *one == look => *sum += w,
            (Some(_), Some(_)) => return shown(state).map(|look| (look, 1.0)),
            (None, Some(look)) => drawn = Some((look, w)),
            (_, None) => {}
        }
    }
    drawn
}

impl Fades {
    /// Whether each fade stood at its end at the last frame.
    fn stand<P: Copy>(&self, runs: &FlagRuns<P>) -> bool {
        match (&self.progress, self.shown) {
            (Some(progress), Some((_, now))) => progress.stand(runs, now),
            _ => true,
        }
    }

    /// Whether fade `index` is off and not yet at its end.
    fn leaves(&self, index: usize) -> bool {
        self.progress
            .as_ref()
            .and_then(|progress| progress.0.get(index))
            .is_some_and(|progress| !progress.on && progress.at > 0.0)
    }
}

/// `looks`' colours summed, each by its weight, by
/// [`native_theme::Color::mix_weighted_srgb`]: one that is `None` counts as
/// the others' at alpha 0; `None` where all are.
pub(crate) fn mix_colors(looks: &[(Option<Color>, f32)]) -> Option<Color> {
    if looks.iter().all(|(c, _)| c.is_none()) {
        return None;
    }
    let native: Vec<(native_theme::Color, f32)> = looks
        .iter()
        .map(|&(c, w)| {
            let c = c.unwrap_or(Color::TRANSPARENT);
            (native_theme::Color::new(c.r, c.g, c.b, c.a), w)
        })
        .collect();
    Some(crate::to_color(native_theme::Color::mix_weighted_srgb(
        &native,
    )))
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
        let quart = |t: f32| 1.0 - (1.0 - t).powi(4);
        assert_points(
            Timing::QuartOut,
            duration,
            [0.0, quart(0.25), 0.9375, quart(0.75), 1.0],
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

    /// Less motion asked for during a fade ends it, on its way there as on
    /// its way back.
    #[test]
    fn less_motion_ends_a_running_fade() {
        let start = Instant::now();
        let linear = Some(motion(100, Timing::Linear));
        for to in [1.0, 0.0] {
            let mut fade = Fade::new(0.0_f32, start);
            fade.go(1.0, linear, start);
            fade.go(to, linear, start + ms(50));
            assert!(fade.is_running(start + ms(60)));
            fade.go(to, None, start + ms(60));
            assert!(!fade.is_running(start + ms(60)));
            assert_eq!(fade.look(start + ms(60)), to);
        }
    }

    /// A check falling shows its steps as it showed them rising (K49: 10
    /// steps, backwards the same): 25 ms after it left on, 0.7, where a fade
    /// from on to off shows 0.8; turned back it returns from where it
    /// stands; none runs at its end, after its delay, or under less motion.
    #[test]
    fn a_check_reads_its_curve_towards_on_both_ways() {
        let start = Instant::now();
        let steps = Some(motion(100, Timing::Steps(10)));
        let near = |got: Option<f32>, want: f32| got.is_some_and(|got| (got - want).abs() < 1e-4);
        let mut check = Crossing::settled(true, start);
        assert_eq!(check.running(start), None);
        check.go(false, steps, start);
        assert!(near(check.running(start), 1.0));
        assert!(near(check.running(start + ms(25)), 0.7));
        let mut fade = Fade::new(1.0_f32, start);
        fade.go(0.0, steps, start);
        assert!(near(Some(fade.look(start + ms(25))), 0.8));
        check.go(true, steps, start + ms(25));
        assert!(near(check.running(start + ms(45)), 0.9));
        assert_eq!(check.running(start + ms(50)), None);
        check.go(false, steps, start + ms(60));
        assert!(near(check.running(start + ms(155)), 0.0));
        assert_eq!(check.running(start + ms(160)), None);
        check.go(true, steps, start + ms(200));
        assert!(near(check.running(start + ms(250)), 0.5));
        check.go(true, None, start + ms(250));
        assert_eq!(check.running(start + ms(250)), None);
    }

    /// Turned back by a motion with another curve, a fade and a check go on
    /// from what they show: a quarter in by a linear motion, back by a quad
    /// one they show a quarter, half of it half the quad's time later, and
    /// end with it. On the quad's curve at that place they would jump to an
    /// eighth.
    #[test]
    fn a_turn_by_another_motion_goes_on_from_the_look_shown() {
        let start = Instant::now();
        let linear = Some(motion(100, Timing::Linear));
        let quad = Some(motion(100, Timing::QuadInOut));
        let mut fade = Fade::new(0.0_f32, start);
        let mut check = Crossing::settled(false, start);
        fade.go(1.0, linear, start);
        check.go(true, linear, start);
        fade.go(0.0, quad, start + ms(25));
        check.go(false, quad, start + ms(25));
        for (after, want) in [(0, 0.25), (50, 0.125)] {
            let now = start + ms(25 + after);
            assert!((fade.look(now) - want).abs() < 1e-4, "after {after}");
            let shown = check.running(now);
            assert!(
                shown.is_some_and(|shown| (shown - want).abs() < 1e-4),
                "{shown:?} after {after}"
            );
        }
        assert_eq!(fade.look(start + ms(125)), 0.0);
        assert_eq!(check.running(start + ms(125)), None);
        // Back on its way by the linear one, from an eighth.
        check.go(true, linear, start + ms(75));
        let shown = check.running(start + ms(75));
        assert!(
            shown.is_some_and(|shown| (shown - 0.125).abs() < 1e-4),
            "{shown:?}"
        );
        assert_eq!(check.running(start + ms(175)), None);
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

    /// Colours fade as K199 reads Breeze's mix (the clamp: the
    /// `(KDE K243)` entry, item 2): the channels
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
    fn factor_0_gives_one_frame() {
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
        assert!(Motion::of(&full, Some(transition), "test").is_some());
        for still in [MotionPreference::None, MotionPreference::Reduced] {
            assert_eq!(Motion::of(&theme(still), Some(transition), "test"), None);
        }
        let instant = Transition {
            duration_ms: 0,
            ..transition
        };
        assert_eq!(Motion::of(&full, Some(instant), "test"), None);
        assert_eq!(Motion::of(&full, None, "test"), None);

        let start = Instant::now();
        let mut fade = Fade::new(0.0_f32, start);
        fade.go(1.0, None, start);
        assert_eq!(fade.look(start), 1.0);
        assert!(!fade.is_running(start));
    }

    /// A transition whose curve draws none is at once, and named once.
    #[test]
    fn a_transition_without_a_curve_is_at_once_and_named() {
        let r = native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
            .resolve(&native_theme::ThemeContext::light());
        let broken = Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Steps(0),
        };
        let read = || Motion::of(&r, Some(broken), "button.body.transition");
        assert_eq!(read(), None);
        let named = undrawn(|| {
            assert_eq!((read(), read()), (None, None));
        });
        assert_eq!(named, ["button.body.transition"]);
        assert!(undrawn(|| {}).is_empty());
    }

    use native_theme::{FadeDrawn, fade_states};

    fn light(motion: MotionPreference) -> ResolvedTheme {
        native_theme::Theme::preset(native_theme::Preset::KdeBreeze)
            .resolve(&native_theme::ThemeContext::light().with_motion(motion))
    }

    /// A fade on `flags` of `properties`, drawn `drawn`, over `ms` ms in
    /// `timing` after `delay` ms.
    fn fade(
        flags: WidgetState,
        properties: PartStated,
        drawn: FadeDrawn,
        ms: u32,
        delay: u32,
        timing: Timing,
    ) -> FlagFade {
        FlagFade::new(
            flags,
            WidgetState::NONE,
            properties,
            drawn,
            Transition {
                duration_ms: ms,
                delay_ms: delay,
                timing,
            },
        )
    }

    fn runs_of(fades: &[FlagFade]) -> FlagRuns {
        FlagRuns::stated(&light(MotionPreference::Full), fades, "test", MIXED)
    }

    fn hover_line() -> FlagFade {
        fade(
            WidgetState::HOVER,
            PartStated::STROKE,
            FadeDrawn::Both,
            100,
            0,
            Timing::Linear,
        )
    }

    /// A theme changed while a fade runs: a fade the new theme states as it
    /// was runs on; where another stands at its index, that one is at its
    /// end at the state shown, its own time not read from the old one's
    /// start; and a fade that is gone and comes back starts settled.
    #[test]
    fn a_changed_theme_settles_the_fades_that_differ() {
        let start = Instant::now();
        let old = runs_of(&[hover_line()]);
        let longer = fade(
            WidgetState::HOVER,
            PartStated::STROKE,
            FadeDrawn::Both,
            400,
            0,
            Timing::Linear,
        );
        let hovered_half_way = || {
            let mut fades = Fades::default();
            let _ = fades.frame(&old, WidgetState::NONE, start);
            let _ = fades.frame(&old, WidgetState::HOVER, start);
            let _ = fades.frame(&old, WidgetState::HOVER, start + ms(50));
            fades
        };
        let mut fades = hovered_half_way();
        assert!(
            fades
                .frame(&old.clone(), WidgetState::HOVER, start + ms(60))
                .1
        );

        let mut fades = hovered_half_way();
        let new = runs_of(&[longer]);
        assert!(!fades.frame(&new, WidgetState::HOVER, start + ms(60)).1);
        assert_eq!(fades.drawn(&new, WidgetState::HOVER), vec![None]);
        let _ = fades.frame(&new, WidgetState::NONE, start + ms(100));
        let _ = fades.frame(&new, WidgetState::NONE, start + ms(200));
        assert_eq!(fades.drawn(&new, WidgetState::NONE), vec![Some(0.75)]);

        let mut fades = hovered_half_way();
        let _ = fades.frame(&runs_of(&[]), WidgetState::HOVER, start + ms(60));
        assert!(!fades.frame(&old, WidgetState::HOVER, start + ms(70)).1);
    }

    /// Each fade at its end in the first frame, at the state shown.
    #[test]
    fn the_first_frame_is_settled() {
        let runs = runs_of(&[hover_line()]);
        let start = Instant::now();
        let mut fades = Fades::default();
        assert!(!fades.frame(&runs, WidgetState::HOVER, start).1);
        assert_eq!(fades.drawn(&runs, WidgetState::HOVER), vec![None]);
    }

    /// On at the first frame, off at 0, back on at 30: the progress turns
    /// round from 0.7, so 0.7 at 30, 1 at 60 (R13, K49).
    #[test]
    fn a_progress_turns_round_from_where_it_stands() {
        let runs = runs_of(&[hover_line()]);
        let start = Instant::now();
        let mut fades = Fades::default();
        let _ = fades.frame(&runs, WidgetState::HOVER, start);
        let (_, running) = fades.frame(&runs, WidgetState::NONE, start);
        assert!(running);
        let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(30));
        let at = fades.drawn(&runs, WidgetState::HOVER);
        assert!(
            matches!(at.as_slice(), [Some(c)] if (c - 0.7).abs() < 1e-4),
            "{at:?}"
        );
        let (_, running) = fades.frame(&runs, WidgetState::HOVER, start + ms(60));
        assert!(!running);
        assert_eq!(fades.drawn(&runs, WidgetState::HOVER), vec![None]);
    }

    /// A fade that restarts starts again from 0 turning on and from 1
    /// turning off ([`FlagFade::start`]), where one that turns round goes
    /// on from where it stands.
    #[test]
    fn a_restarting_fade_starts_again() {
        let runs = runs_of(&[hover_line().restarting()]);
        let start = Instant::now();
        let mut fades = Fades::default();
        let _ = fades.frame(&runs, WidgetState::NONE, start);
        let _ = fades.frame(&runs, WidgetState::HOVER, start);
        let (gone, _) = fades.frame(&runs, WidgetState::NONE, start + ms(30));
        assert_eq!(gone, vec![0], "a restarting fade went off");
        let at = fades.drawn(&runs, WidgetState::NONE);
        assert!(matches!(at.as_slice(), [Some(c)] if *c == 1.0), "{at:?}");
        let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(40));
        let at = fades.drawn(&runs, WidgetState::HOVER);
        assert!(matches!(at.as_slice(), [Some(c)] if *c == 0.0), "{at:?}");
    }

    /// Of two tabs drawn from one part style, the one whose restarting fade
    /// went off last alone is drawn going off: when the second goes off, the
    /// first's progress is at its end at once (R13, the C9c bookkeeping).
    #[test]
    fn one_outgoing_part_per_restarting_fade() {
        let runs = runs_of(&[hover_line().restarting()]);
        let start = Instant::now();
        let mut tabs = [Fades::default(), Fades::default()];
        let (none, hover) = (WidgetState::NONE, WidgetState::HOVER);
        assert!(!frame_parts(&mut tabs, &runs, &[hover, none], start));
        // The pointer from the first tab to the second: the first goes off.
        assert!(frame_parts(
            &mut tabs,
            &runs,
            &[none, hover],
            start + ms(200)
        ));
        let [first, second] = &tabs;
        assert_eq!(first.drawn(&runs, none), vec![Some(1.0)]);
        assert_eq!(second.drawn(&runs, hover), vec![Some(0.0)]);
        // Off the second 30 ms later: it goes off from 1, the first is gone.
        assert!(frame_parts(
            &mut tabs,
            &runs,
            &[none, none],
            start + ms(230)
        ));
        let [first, second] = &tabs;
        assert_eq!(first.drawn(&runs, none), vec![None], "the earlier one");
        assert_eq!(second.drawn(&runs, none), vec![Some(1.0)], "the last one");
        // Both off in one frame: the last alone is drawn going off.
        let mut tabs = [Fades::default(), Fades::default()];
        let _ = frame_parts(&mut tabs, &runs, &[hover, hover], start);
        assert!(frame_parts(
            &mut tabs,
            &runs,
            &[none, none],
            start + ms(200)
        ));
        let [first, second] = &tabs;
        assert_eq!(first.drawn(&runs, none), vec![None], "the first of two");
        assert_eq!(second.drawn(&runs, none), vec![Some(1.0)], "the last");
        // A fade that turns round keeps both.
        let runs = runs_of(&[hover_line()]);
        let mut tabs = [Fades::default(), Fades::default()];
        let _ = frame_parts(&mut tabs, &runs, &[hover, none], start);
        let _ = frame_parts(&mut tabs, &runs, &[none, hover], start + ms(200));
        let _ = frame_parts(&mut tabs, &runs, &[none, none], start + ms(230));
        let [first, _] = &tabs;
        let at = first.drawn(&runs, none);
        assert!(
            matches!(at.as_slice(), [Some(c)] if (c - 0.7).abs() < 1e-4),
            "{at:?}"
        );
    }

    /// A curve that leaves `0.0..=1.0` gives no weight outside it.
    #[test]
    fn a_curve_past_its_ends_weighs_no_more_than_them() {
        let spring = Timing::Spring {
            mass: 1.0,
            stiffness: 1000.0,
            damping: 5.0,
        };
        for (timing, at, held) in [
            (Timing::CubicBezier(0.3, 2.0, 0.7, 2.0), 50, 1.0),
            (Timing::CubicBezier(0.3, -1.0, 0.7, 0.0), 30, 0.0),
            (spring, 100, 1.0),
        ] {
            let own = curve(timing).at(at as f32 / 200.0, ms(200));
            let runs = runs_of(&[fade(
                WidgetState::HOVER,
                PartStated::FILL,
                FadeDrawn::Both,
                200,
                0,
                timing,
            )]);
            assert!(!(0.0..=1.0).contains(&own), "{timing:?}: {own}");
            let start = Instant::now();
            let mut fades = Fades::default();
            let _ = fades.frame(&runs, WidgetState::NONE, start);
            let _ = fades.frame(&runs, WidgetState::HOVER, start);
            let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(at));
            assert_eq!(fades.drawn(&runs, WidgetState::HOVER), vec![Some(held)]);
        }
    }

    /// The delay is waited after each turn before the progress moves.
    #[test]
    fn the_delay_is_waited_after_each_turn() {
        let runs = runs_of(&[fade(
            WidgetState::HOVER,
            PartStated::FILL,
            FadeDrawn::Both,
            100,
            20,
            Timing::Linear,
        )]);
        let start = Instant::now();
        let mut fades = Fades::default();
        let _ = fades.frame(&runs, WidgetState::NONE, start);
        let _ = fades.frame(&runs, WidgetState::HOVER, start);
        let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(20));
        assert_eq!(fades.drawn(&runs, WidgetState::HOVER), vec![Some(0.0)]);
        let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(70));
        let at = fades.drawn(&runs, WidgetState::HOVER);
        assert!(
            matches!(at.as_slice(), [Some(c)] if (c - 0.5).abs() < 1e-4),
            "{at:?}"
        );
        let _ = fades.frame(&runs, WidgetState::NONE, start + ms(70));
        let _ = fades.frame(&runs, WidgetState::NONE, start + ms(85));
        let at = fades.drawn(&runs, WidgetState::NONE);
        assert!(
            matches!(at.as_slice(), [Some(c)] if (c - 0.5).abs() < 1e-4),
            "{at:?}"
        );
    }

    /// `Steps(10)` floors the progress to tenths in both directions.
    #[test]
    fn steps_floor_the_progress() {
        let runs = runs_of(&[fade(
            WidgetState::HOVER,
            PartStated::STROKE,
            FadeDrawn::Both,
            100,
            0,
            Timing::Steps(10),
        )]);
        let start = Instant::now();
        let mut fades = Fades::default();
        let _ = fades.frame(&runs, WidgetState::NONE, start);
        let _ = fades.frame(&runs, WidgetState::HOVER, start);
        let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(37));
        let at = fades.drawn(&runs, WidgetState::HOVER);
        assert!(
            matches!(at.as_slice(), [Some(c)] if (c - 0.3).abs() < 1e-4),
            "{at:?}"
        );
        let _ = fades.frame(&runs, WidgetState::NONE, start + ms(37));
        let _ = fades.frame(&runs, WidgetState::NONE, start + ms(45));
        let at = fades.drawn(&runs, WidgetState::NONE);
        assert!(
            matches!(at.as_slice(), [Some(c)] if (c - 0.2).abs() < 1e-4),
            "{at:?}"
        );
    }

    /// A `Leaving` fade comes at once and leaves over its time; an
    /// `Entering` one the other way round, its progress moving unseen.
    #[test]
    fn leaving_and_entering_are_drawn_one_way() {
        let start = Instant::now();
        for (drawn, on_drawn, off_drawn) in [
            (FadeDrawn::Leaving, false, true),
            (FadeDrawn::Entering, true, false),
        ] {
            let runs = runs_of(&[fade(
                WidgetState::HOVER,
                PartStated::STROKE,
                drawn,
                100,
                0,
                Timing::Linear,
            )]);
            let mut fades = Fades::default();
            let _ = fades.frame(&runs, WidgetState::NONE, start);
            let (_, running) = fades.frame(&runs, WidgetState::HOVER, start);
            assert_eq!(running, on_drawn, "{drawn:?} on");
            let _ = fades.frame(&runs, WidgetState::HOVER, start + ms(200));
            let (_, running) = fades.frame(&runs, WidgetState::NONE, start + ms(200));
            assert_eq!(running, off_drawn, "{drawn:?} off");
        }
    }

    /// Under less motion than `Full`, and at 0 ms, no fade runs: the first
    /// frame after a change shows the new state whole.
    #[test]
    fn less_motion_and_0_ms_never_run() {
        let start = Instant::now();
        for motion in [MotionPreference::None, MotionPreference::Reduced] {
            let r = light(motion);
            let runs = FlagRuns::stated(&r, &[hover_line()], "test", MIXED);
            let mut fades = Fades::default();
            let _ = fades.frame(&runs, WidgetState::NONE, start);
            assert!(!fades.frame(&runs, WidgetState::HOVER, start).1);
            assert_eq!(fades.drawn(&runs, WidgetState::HOVER), vec![None]);
        }
        let runs = runs_of(&[fade(
            WidgetState::HOVER,
            PartStated::STROKE,
            FadeDrawn::Both,
            0,
            0,
            Timing::Linear,
        )]);
        let mut fades = Fades::default();
        let _ = fades.frame(&runs, WidgetState::NONE, start);
        assert!(!fades.frame(&runs, WidgetState::HOVER, start).1);
    }

    /// Unstated fades are `None` (the part's `transition` draws it); stated
    /// none, an empty list.
    #[test]
    fn an_unstated_list_is_none_a_stated_none_is_empty() {
        let r = light(MotionPreference::Full);
        assert_eq!(FlagRuns::<PartStated>::of(&r, None, "test", MIXED), None);
        let empty = FlagRuns::<PartStated>::of(&r, Some(&[]), "test", MIXED);
        assert!(empty.is_some_and(|runs| runs.fades().is_empty()));
    }

    /// A state changed since the last frame is drawn at once until a frame
    /// takes it.
    #[test]
    fn a_change_no_frame_took_is_drawn_at_once() {
        let runs = runs_of(&[hover_line()]);
        let start = Instant::now();
        let mut fades = Fades::default();
        let _ = fades.frame(&runs, WidgetState::NONE, start);
        assert!(fades.drawn(&runs, WidgetState::HOVER).is_empty());
        let states = fade_states(
            runs.fades(),
            WidgetState::HOVER,
            PartStated::STROKE,
            &fades.drawn(&runs, WidgetState::HOVER),
        );
        assert_eq!(states, Some(vec![(WidgetState::HOVER, 1.0)]));
    }

    /// A colour mixed with none is the colour at the weight's alpha; none
    /// with none is none.
    #[test]
    fn a_missing_colour_counts_as_transparent() {
        let blue = Color::from_rgb(0.0, 0.0, 1.0);
        let half = mix_colors(&[(Some(blue), 0.5), (None, 0.5)]);
        assert_eq!(half, Some(Color { a: 0.5, ..blue }));
        assert_eq!(mix_colors(&[(None, 1.0)]), None);
    }
}
