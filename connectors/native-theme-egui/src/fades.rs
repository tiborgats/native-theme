//! Motion: a look that goes to the next one over the time and the curve the theme states, on
//! the clock of the context's input (`InputState::time`), kept in its data by a widget's id.
//!
//! Two kinds (the shared 0.8.3 specification's "How a part's `fades` are drawn"):
//!
//! - [`fade`]: a part without `fades` goes from one look to the next over its `transition`
//!   (R1).
//! - [`FlagFades`]: a part that states its `fades` keeps one progress per fade, each following
//!   its own state flags (R13).
//!
//! Not `Context::animate_bool_with_time`: it adds up the passes' own times, each held to
//! `stable_dt`, takes a curve as a plain `fn(f32) -> f32`, which cannot hold the numbers of a
//! `Timing::CubicBezier` or a `Timing::Spring`, and runs one way back as `1 - curve(1 - t)`.

use std::ops::BitAnd;

use egui::{Color32, Context, Id, Stroke};
use native_theme::{
    Color, FadeDrawn, FlagFade, IndicatorPass, MotionPreference, PartStated, ResolvedTheme, Timing,
    Transition, WidgetState, fade_states,
};

use crate::{Mapped, Unmapped, to_color32};

/// A look that can stand part of the way between two others.
pub trait Blend: Clone + PartialEq {
    /// The look `t` of the way from `self` to `to`: `t` in `0.0..=1.0`, but for a curve that
    /// overshoots (a spring).
    #[must_use]
    fn part_way(&self, to: &Self, t: f32) -> Self;
}

impl Blend for f32 {
    fn part_way(&self, to: &Self, t: f32) -> Self {
        self + (to - self) * t
    }
}

/// The four channels egui keeps, premultiplied and gamma-encoded, mixed one by one, as Breeze
/// mixes the two colours of a fade (kde-more.md K193): a fade from a transparent colour keeps
/// the colour it goes to and darkens nothing half-way. Past either end each channel is held to
/// a colour's range, red, green and blue to the alpha they are multiplied by.
impl Blend for Color32 {
    fn part_way(&self, to: &Self, t: f32) -> Self {
        let channel = |from: u8, to: u8, most: f32| {
            f32::from(from)
                .part_way(&f32::from(to), t)
                .round()
                .clamp(0.0, most)
        };
        let [r, g, b, a] = self.to_array();
        let [to_r, to_g, to_b, to_a] = to.to_array();
        let alpha = channel(a, to_a, 255.0);
        let most = if (0.0..=1.0).contains(&t) {
            255.0
        } else {
            alpha
        };
        Self::from_rgba_premultiplied(
            channel(r, to_r, most) as u8,
            channel(g, to_g, most) as u8,
            channel(b, to_b, most) as u8,
            alpha as u8,
        )
    }
}

/// Width and colour part of the way, no width below 0; a line that shows nothing (no width, or
/// transparent) is the other at alpha 0, at the other's width.
impl Blend for Stroke {
    fn part_way(&self, to: &Self, t: f32) -> Self {
        let from = if shows(self) {
            *self
        } else {
            Self::new(to.width, Color32::TRANSPARENT)
        };
        let to = if shows(to) {
            *to
        } else {
            Self::new(from.width, Color32::TRANSPARENT)
        };
        Self::new(
            from.width.part_way(&to.width, t).max(0.0),
            from.color.part_way(&to.color, t),
        )
    }
}

/// Two parts of one look, such as a box's fill and its line.
impl<A: Blend, B: Blend> Blend for (A, B) {
    fn part_way(&self, to: &Self, t: f32) -> Self {
        (self.0.part_way(&to.0, t), self.1.part_way(&to.1, t))
    }
}

/// Whether `line` draws anything.
fn shows(line: &Stroke) -> bool {
    line.width > 0.0 && line.color != Color32::TRANSPARENT
}

/// A timing curve whose parameters can draw it: [`Curve::of`] refuses the others.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Curve(Timing);

impl Curve {
    /// The curve of `timing`, `None` where its parameters draw none: a Bézier whose `x1` or
    /// `x2` lies outside `0.0..=1.0` (CSS Easing Functions Level 1: the curve is then no function
    /// of time), a spring whose mass or stiffness is not positive or whose damping is
    /// negative, no steps, a parameter that is not finite, or a timing this crate does not
    /// know.
    fn of(timing: Timing) -> Option<Self> {
        let drawn = match timing {
            Timing::Linear
            | Timing::SineInOut
            | Timing::ExpoOut
            | Timing::QuadInOut
            | Timing::QuartOut => true,
            Timing::CubicBezier(x1, y1, x2, y2) => {
                y1.is_finite()
                    && y2.is_finite()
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

    /// How far the look has gone at `t`, the share of `duration_ms` passed: 0 at the start, 1
    /// from the end on.
    fn at(self, t: f64, duration_ms: f64) -> f32 {
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        let gone = match self.0 {
            Timing::CubicBezier(x1, y1, x2, y2) => bezier([x1, y1, x2, y2].map(f64::from), t),
            Timing::Spring {
                mass,
                stiffness,
                damping,
            } => spring(
                f64::from(mass),
                f64::from(stiffness),
                f64::from(damping),
                t * duration_ms / 1000.0,
            ),
            // CSS's `steps(n)`, which jumps at the end of each step (CSS Easing Functions
            // Level 1, §2.3, `jump-end`), as Breeze shows its fades
            // (`AnimationData::digitize`); a share of the time that is a step but for a clock's
            // rounding is that step
            Timing::Steps(steps) => {
                let steps = f64::from(steps);
                (t * steps + 1e-6).floor() / steps
            }
            // Robert Penner's equations, as Qt's `QEasingCurve` draws them
            Timing::SineInOut => (1.0 - (std::f64::consts::PI * t).cos()) / 2.0,
            Timing::ExpoOut => 1.0 - 2f64.powf(-10.0 * t),
            Timing::QuadInOut if t < 0.5 => 2.0 * t * t,
            Timing::QuadInOut => 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0,
            Timing::QuartOut => 1.0 - (1.0 - t).powi(4),
            _ => t,
        };
        gone as f32
    }
}

/// The height of the Bézier curve through `(0, 0)`, `(x1, y1)`, `(x2, y2)` and `(1, 1)` where
/// it stands at `x`; `x1` and `x2` lie in `0.0..=1.0`, so the curve's `x` rises with its
/// parameter and one parameter gives `x`, found by halving the interval it lies in.
fn bezier([x1, y1, x2, y2]: [f64; 4], x: f64) -> f64 {
    let along = |p1: f64, p2: f64, s: f64| {
        let r = 1.0 - s;
        3.0 * r * r * s * p1 + 3.0 * r * s * s * p2 + s * s * s
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (low + high) / 2.0;
        if along(x1, x2, mid) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    along(y1, y2, (low + high) / 2.0)
}

/// Where a damped spring let go one unit short of its rest, at no speed, stands `seconds`
/// later, as a share of the way to its rest: one less the solution of `m x'' + c x' + k x = 0`
/// with `x(0) = 1` and `x'(0) = 0`, under, at and over critical damping.
fn spring(mass: f64, stiffness: f64, damping: f64, seconds: f64) -> f64 {
    let omega = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());
    let left = if zeta < 1.0 {
        let damped = omega * (1.0 - zeta * zeta).sqrt();
        (-zeta * omega * seconds).exp()
            * ((damped * seconds).cos() + zeta * omega / damped * (damped * seconds).sin())
    } else if zeta == 1.0 {
        (-omega * seconds).exp() * (1.0 + omega * seconds)
    } else {
        let root = (zeta * zeta - 1.0).sqrt();
        let (r1, r2) = (-omega * (zeta - root), -omega * (zeta + root));
        (r2 * (r1 * seconds).exp() - r1 * (r2 * seconds).exp()) / (r2 - r1)
    };
    1.0 - left
}

/// How a change of look runs: its delay, its duration and its curve, as [`Motion::of`] reads
/// them of a theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    delay_ms: f64,
    duration_ms: f64,
    curve: Curve,
}

impl Motion {
    /// The motion of `transition`, stated at `home`, in the theme `r`: `Ok(None)`, the change
    /// at once, where it is unstated or 0 ms long, or where `r` was resolved for less motion
    /// than [`MotionPreference::Full`] (whatever the theme states, a connector animates nothing for a user who asked for less motion).
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at `home` where its timing draws no curve (a Bézier whose `x1` or `x2` lies
    /// outside `0.0..=1.0`, a spring without positive mass and stiffness or with negative
    /// damping, no steps, a number that is not finite) or is one this crate does not know: no
    /// curve is made up, and the caller changes the look at once.
    pub fn of(
        r: &ResolvedTheme,
        transition: Option<Transition>,
        home: &'static str,
    ) -> Mapped<Option<Self>> {
        let stated = Self::but_under_none(r, transition, home)?;
        Ok(stated.filter(|_| r.context.motion == MotionPreference::Full))
    }

    /// As [`Self::of`], but under [`MotionPreference::Reduced`] as the theme states it, for what a
    /// platform goes on moving for a user who asked for less motion (a hiding scroll bar of
    /// Windows, windows-rows.md W-99), its theme stating 0 ms for what it does not.
    pub(crate) fn but_under_none(
        r: &ResolvedTheme,
        transition: Option<Transition>,
        home: &'static str,
    ) -> Mapped<Option<Self>> {
        let Some(transition) = transition else {
            return Ok(None);
        };
        let curve = Curve::of(transition.timing).ok_or(Unmapped(home))?;
        let stops = !matches!(
            r.context.motion,
            MotionPreference::Full | MotionPreference::Reduced
        );
        if stops || transition.duration_ms == 0 {
            return Ok(None);
        }
        Ok(Some(Self {
            delay_ms: f64::from(transition.delay_ms),
            duration_ms: f64::from(transition.duration_ms),
            curve,
        }))
    }

    /// The share of the duration passed `ms` after the change, the delay waited first; at most
    /// 1.
    fn passed(self, ms: f64) -> f64 {
        ((ms - self.delay_ms) / self.duration_ms).clamp(0.0, 1.0)
    }

    /// How far the look has gone `ms` after the change: 0 at the start, 1 from the end on.
    pub(crate) fn gone(self, ms: f64) -> f32 {
        self.curve.at(self.passed(ms), self.duration_ms)
    }

    /// Whether the look has arrived `ms` after the change.
    pub(crate) fn is_over(self, ms: f64) -> bool {
        self.passed(ms) >= 1.0
    }

    /// How far the look has gone where it has `position` of the duration behind it.
    fn at(self, position: f64) -> f32 {
        self.curve.at(position, self.duration_ms)
    }

    /// Asks `ctx` for the next frame, or, `ms` after the change, for the one the delay ends at.
    fn request_repaint(self, ctx: &Context, ms: f64) {
        if ms < self.delay_ms {
            ctx.request_repaint_after_secs(((self.delay_ms - ms) / 1000.0) as f32);
        } else {
            ctx.request_repaint();
        }
    }
}

/// The milliseconds from `mark` to `now`, both seconds of egui's clock, at whole microseconds:
/// a difference of two such seconds is not exact (`0.4 - 0.3` is below `0.1`).
pub(crate) fn ms_between(mark: f64, now: f64) -> f64 {
    ((now - mark) * 1e6).round().max(0.0) / 1e3
}

/// `position` moved by `passed`, up where `forward`, else down, held to `0.0..=1.0`: at whole
/// billionths, as a sum of such shares is not exact (`0.3 - 0.1 - 0.2` is not 0).
fn moved(position: f64, passed: f64, forward: bool) -> f64 {
    let to = if forward {
        position + passed
    } else {
        position - passed
    };
    ((to * 1e9).round() / 1e9).clamp(0.0, 1.0)
}

/// A look on its way from one to another: `left` at position 0, `goes_to` at position 1, the
/// position at `mark` and the way it moves from there.
#[derive(Clone, Debug)]
struct Fade<T> {
    left: T,
    goes_to: T,
    /// The share of the motion's duration behind the look at `mark`.
    position: f64,
    /// Whether it moves towards `goes_to`; else back towards `left`.
    forward: bool,
    mark: f64,
    /// `None` where the look stands at its target.
    motion: Option<Motion>,
}

impl<T: Blend> Fade<T> {
    /// A fade standing at `look`.
    fn new(look: T, now: f64) -> Self {
        Self {
            left: look.clone(),
            goes_to: look,
            position: 1.0,
            forward: true,
            mark: now,
            motion: None,
        }
    }

    /// Its position at `now`, under `motion`.
    fn position_at(&self, motion: Motion, now: f64) -> f64 {
        let passed = motion.passed(ms_between(self.mark, now));
        moved(self.position, passed, self.forward)
    }

    /// The look at `now`; arrived, its target itself, which the end of the way is not always: a
    /// line faded to none ends at a width, transparent ([`Blend`] of a [`Stroke`]).
    fn look(&self, now: f64) -> T {
        match self.motion.filter(|_| self.is_running(now)) {
            Some(motion) => self
                .left
                .part_way(&self.goes_to, motion.at(self.position_at(motion, now))),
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
    fn is_running(&self, now: f64) -> bool {
        self.motion.is_some_and(|motion| {
            let position = self.position_at(motion, now);
            if self.forward {
                position < 1.0
            } else {
                position > 0.0
            }
        })
    }

    /// Sets off towards `look` at `now`, by `motion`: nothing where it is on its way there
    /// already; back from where it stands, at the speed it came, where `look` is the one it
    /// left and `motion` the one it came by (kde-more.md K49: a change of direction runs back
    /// from where it is); else from the look it shows now, as a place on one curve is another
    /// look on another. At once where `motion` is `None`, on its way too: the user has asked
    /// for less motion since.
    fn go(&mut self, look: T, motion: Option<Motion>, now: f64) {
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
        if self.is_running(now) && self.motion == Some(motion) && *other == look {
            self.position = self.position_at(motion, now);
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
}

/// What is kept between passes, by id, with the pass it was last asked in: per viewport, as
/// egui counts passes per viewport (`Context::cumulative_pass_nr`), with the pass of its last
/// ask.
#[derive(Clone)]
struct Kept<T>(egui::ViewportIdMap<(u64, egui::IdMap<(u64, T)>)>);

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self(egui::ViewportIdMap::default())
    }
}

/// `change` on what is kept of type `T` under `id`, `None` where nothing is: never asked, or not
/// in the last pass. It gives what to keep, and the answer. What was not asked in the last pass
/// is dropped at the pass's first ask, as is what a viewport egui no longer has left.
fn with_kept<T: Clone + Send + Sync + 'static, R>(
    ctx: &Context,
    id: Id,
    change: impl FnOnce(Option<T>) -> (T, R),
) -> R {
    let (viewport, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
    let key = Id::unique("native_theme_egui::fades");
    let (answer, others) = ctx.data_mut(|data| {
        let kept = data.get_temp_mut_or_insert_with(key, Kept::<T>::default);
        let (last, by_id) = kept.0.entry(viewport).or_default();
        let first = *last != pass;
        if first {
            *last = pass;
            by_id.retain(|_, (asked, _)| asked.saturating_add(1) >= pass);
        }
        let (keep, answer) = change(by_id.remove(&id).map(|(_, kept)| kept));
        by_id.insert(id, (pass, keep));
        let others: Vec<_> = kept
            .0
            .keys()
            .filter(|other| first && **other != viewport && **other != egui::ViewportId::ROOT)
            .copied()
            .collect();
        (answer, others)
    });
    let closed: Vec<_> = others
        .into_iter()
        .filter(|other| ctx.cumulative_pass_nr_for(*other) == 0)
        .collect();
    if !closed.is_empty() {
        ctx.data_mut(|data| {
            let kept = data.get_temp_mut_or_insert_with(key, Kept::<T>::default);
            closed.iter().for_each(|closed| {
                kept.0.remove(closed);
            });
        });
    }
    answer
}

/// What is kept of type `T` under `id`, where it was asked in this pass already.
fn asked_now<T: Clone + Send + Sync + 'static>(ctx: &Context, id: Id) -> Option<T> {
    let (viewport, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
    let key = Id::unique("native_theme_egui::fades");
    ctx.data(|data| {
        let (_, by_id) = data.get_temp::<Kept<T>>(key)?.0.remove(&viewport)?;
        let (asked, kept) = by_id.get(&id)?;
        (*asked == pass).then(|| kept.clone())
    })
}

/// `look`, or the look shown on the way to it: the one look of a widget's part, kept in `ctx`
/// under `id`, goes to `look` by `motion` ([`Motion::of`] of the part's `transition` in the
/// state it goes to), the next frame asked for while it runs; at once where `motion` is `None`.
///
/// It sets off when `look` changes: back from where it stands, at the speed it came, where
/// `look` is the look it left, else from the look shown then. It stands at `look` where `id`
/// is first asked, or was not asked in the last pass: a widget first shown checked, or shown
/// again, is not animated.
///
/// Call it once per pass for an `id`, in every pass the part is drawn in. For a part that
/// states its `fades`, [`FlagFades`] is drawn in its place.
pub fn fade<T: Blend + Send + Sync + 'static>(
    ctx: &Context,
    id: Id,
    look: T,
    motion: Option<Motion>,
) -> T {
    let first = look.clone();
    fade_from(ctx, id, first, look, motion)
}

/// [`fade`] for a widget that appears by its motion, as KDE's busy indicator does: where `id` is
/// first asked, or was not asked in the last pass, it stands at `first` and sets off to `look`
/// from there.
pub fn fade_from<T: Blend + Send + Sync + 'static>(
    ctx: &Context,
    id: Id,
    first: T,
    look: T,
    motion: Option<Motion>,
) -> T {
    let now = ctx.input(|i| i.time);
    let (shown, running) = with_kept(ctx, id, |kept: Option<Fade<T>>| {
        let mut fade = kept.unwrap_or_else(|| Fade::new(first, now));
        fade.go(look, motion, now);
        let running = fade.motion.filter(|_| fade.is_running(now));
        let shown = (fade.look(now), running.zip(Some(fade.mark)));
        (fade, shown)
    });
    if let Some((motion, mark)) = running {
        motion.request_repaint(ctx, ms_between(mark, now));
    }
    shown
}

/// One fade's progress: where it stood at `mark`, and which way and by what motion it runs from
/// there.
#[derive(Clone, Copy, Debug)]
struct Progress {
    from: f64,
    on: bool,
    mark: f64,
    motion: Option<Motion>,
}

impl Progress {
    /// A progress standing at its end.
    fn at_end(on: bool, now: f64) -> Self {
        Self {
            from: if on { 1.0 } else { 0.0 },
            on,
            mark: now,
            motion: None,
        }
    }

    /// Where it stands at `now`: at its end where it has no motion.
    fn at(self, now: f64) -> f64 {
        match self.motion {
            Some(motion) => moved(
                self.from,
                motion.passed(ms_between(self.mark, now)),
                self.on,
            ),
            None => Self::at_end(self.on, now).from,
        }
    }
}

/// What is kept of a part's fades between passes.
#[derive(Clone, Debug)]
struct Record<P> {
    fades: Vec<FlagFade<P>>,
    progress: Vec<Progress>,
}

/// Whether two lists are the same fades, whatever their transitions.
fn alike<P: Copy + PartialEq>(a: &[FlagFade<P>], b: &[FlagFade<P>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            let mut a = *a;
            a.transition = b.transition;
            a == *b
        })
}

impl<P: Copy + PartialEq + BitAnd<Output = P> + Into<u32>> Record<P> {
    /// What is kept after a pass at `now` in which the part is at `state`, `kept` what was kept
    /// before it, each fade that turns setting off by its motion of `motions`; and which fades
    /// went off in it.
    fn turned(
        kept: Option<Self>,
        fades: &[FlagFade<P>],
        motions: &[Option<Motion>],
        state: WidgetState,
        now: f64,
    ) -> (Self, Vec<bool>) {
        let mut progress = kept.filter(|kept| alike(&kept.fades, fades)).map_or_else(
            || {
                let ended = |fade: &FlagFade<P>| Progress::at_end(fade.is_on(state), now);
                fades.iter().map(ended).collect::<Vec<_>>()
            },
            |kept| kept.progress,
        );
        let mut off = vec![false; fades.len()];
        let places = fades.iter().zip(motions).zip(&mut progress).zip(&mut off);
        for (((fade, motion), progress), off) in places {
            let on = fade.is_on(state);
            if on != progress.on {
                let from = fade.start(on, progress.at(now) as f32);
                *progress = Progress {
                    from: f64::from(from),
                    on,
                    mark: now,
                    motion: *motion,
                };
                *off = !on;
            }
            if motion.is_none() {
                // the user has asked for less motion since it set off
                *progress = Progress::at_end(on, now);
            }
        }
        let record = Self {
            fades: fades.to_vec(),
            progress,
        };
        (record, off)
    }

    /// Ends each fade that restarts and is going off, where `earlier` says that another part of
    /// the widget went off by it later.
    fn end_earlier(&mut self, earlier: &[bool], now: f64) {
        for ((fade, progress), earlier) in self.fades.iter().zip(&mut self.progress).zip(earlier) {
            if *earlier && fade.restarts && !progress.on {
                *progress = Progress::at_end(false, now);
            }
        }
    }

    /// Whether the fade at `place` is drawn going off at `now` and [`Self::end_earlier`] ends it
    /// once another part goes off by it.
    fn ends(&self, place: usize, now: f64) -> bool {
        let fade = self.fades.get(place).zip(self.progress.get(place));
        fade.is_some_and(|(fade, progress)| fade.restarts && !progress.on)
            && self.drawn(now).nth(place).flatten().is_some()
    }

    /// Where each fade that is drawn at `now` stands: its motion, since when, and the curve of
    /// its progress.
    fn drawn(&self, now: f64) -> impl Iterator<Item = Option<(Motion, f64, f32)>> {
        self.fades
            .iter()
            .zip(&self.progress)
            .map(move |(fade, progress)| {
                let position = progress.at(now);
                let motion = progress
                    .motion
                    .filter(|_| fade.runs(progress.on, position as f32))?;
                Some((motion, progress.mark, motion.at(position)))
            })
    }
}

/// Which part of a widget of several ([`FlagFades::of`]'s `among`) each of their fades went off
/// in last.
#[derive(Clone, Debug)]
struct LastOff<P>(Vec<Option<Id>>, std::marker::PhantomData<P>);

impl<P> LastOff<P> {
    /// Notes the fades that went `off` in the part `id`, and says of each whether another part
    /// went off by it later than `id`, or `id` never did.
    fn earlier(&mut self, id: Id, off: &[bool]) -> Vec<bool> {
        self.0.resize(off.len(), None);
        for (last, off) in self.0.iter_mut().zip(off) {
            if *off {
                *last = Some(id);
            }
        }
        self.0.iter().map(|last| *last != Some(id)).collect()
    }
}

impl<P> Default for LastOff<P> {
    fn default() -> Self {
        Self(Vec::new(), std::marker::PhantomData)
    }
}

/// A part's `fades` in one pass: which of them are drawn, and how far each has come
/// (`native_theme::FlagFade`, "How a part's fades are drawn"). It forms no weight itself: the
/// core's `fade_states` and `indicator_passes` do.
#[derive(Clone, Debug)]
pub struct FlagFades<P = PartStated> {
    fades: Vec<FlagFade<P>>,
    state: WidgetState,
    /// `Some`, the curve of the progress, where the fade of that place is drawn.
    drawn: Vec<Option<f32>>,
}

impl<P> FlagFades<P>
where
    P: Copy
        + Default
        + PartialEq
        + BitAnd<Output = P>
        + Into<u32>
        + std::fmt::Debug
        + Send
        + Sync
        + 'static,
{
    /// The `fades` a part states at its base (`PartStyle::stated_fades`), for the part `id` at
    /// `state` in this pass. Each fade's progress is kept in `ctx` under `id`: it stands at its
    /// end where the part is first drawn, was not drawn in the last pass, or states fades of
    /// other flags, properties or ways than it did; then it runs towards 1 while the fade is on
    /// and towards 0 while it is off, each time over the transition the fade has when it turns.
    /// The next frame is asked for while a fade drawn runs.
    ///
    /// `among` is the widget `id` is one of several parts of, all drawn from one part style (a
    /// header's sections, a bar's tabs), `None` for a part of its own: of those parts only the
    /// one that went off last is drawn going off by a fade that restarts. Where an earlier one was
    /// drawn before it in the same pass, that pass is discarded (`Context::request_discard`); with
    /// `Options::max_passes` 1 the earlier one is drawn a frame longer.
    ///
    /// Under less motion than full, and where a fade's timing draws no curve, the fade is at
    /// its end: its change is at once.
    ///
    /// Call it once per pass for an `id`, in every pass the part is drawn in.
    #[must_use]
    pub fn of(
        ctx: &Context,
        (id, among): (Id, Option<Id>),
        r: &ResolvedTheme,
        fades: &[FlagFade<P>],
        state: WidgetState,
    ) -> Self {
        let now = ctx.input(|i| i.time);
        let motions: Vec<_> = fades
            .iter()
            .map(|fade| Motion::of(r, Some(fade.transition), "").ok().flatten())
            .collect();
        let (mut record, off) = with_kept(ctx, id, |kept: Option<Record<P>>| {
            let (record, off) = Record::turned(kept, fades, &motions, state, now);
            (record.clone(), (record, off))
        });
        if let Some(among) = among {
            let (before, earlier) = with_kept(ctx, among, |kept: Option<LastOff<P>>| {
                let mut last = kept.unwrap_or_default();
                let before = last.0.clone();
                let earlier = last.earlier(id, &off);
                (last, (before, earlier))
            });
            record.end_earlier(&earlier, now);
            let mut went_off = before.into_iter().zip(&off).enumerate();
            let drawn_before = went_off.any(|(place, (other, off))| {
                *off && other.is_some_and(|other| {
                    asked_now(ctx, other).is_some_and(|other: Record<P>| other.ends(place, now))
                })
            });
            if drawn_before {
                ctx.request_discard("a fade restarted in another part of its widget");
            }
        }
        let mut drawn = Vec::with_capacity(fades.len());
        for shown in record.drawn(now) {
            if let Some((motion, mark, _)) = shown {
                motion.request_repaint(ctx, ms_between(mark, now));
            }
            // a share of a look, which no curve takes past the look itself
            drawn.push(shown.map(|(.., curve)| curve.clamp(0.0, 1.0)));
        }
        Self {
            fades: fades.to_vec(),
            state,
            drawn,
        }
    }

    /// Whether a fade is drawn in this pass: where none is, the part is its state's look.
    #[must_use]
    pub fn is_drawn(&self) -> bool {
        self.drawn.iter().any(Option::is_some)
    }

    /// The states whose looks are summed, each by its weight, to draw `property` (the core's
    /// `fade_states`): the state itself at weight 1 where no fade that names it is drawn.
    #[must_use]
    pub fn states(&self, property: P) -> Vec<(WidgetState, f32)> {
        fade_states(&self.fades, self.state, property, &self.drawn)
            .unwrap_or_else(|| vec![(self.state, 1.0)])
    }

    /// The colour of `property`, `look` its colour at a state: the colours of
    /// [`Self::states`] summed by weight (the core's `Color::mix_weighted_srgb`), a transparent
    /// one no fill; `look` at the state itself, at once, where it states none at one of them.
    pub fn color(
        &self,
        property: P,
        mut look: impl FnMut(WidgetState) -> Option<Color32>,
    ) -> Option<Color32> {
        Self::mix_fills(&self.states(property), &mut look).or_else(|| look(self.state))
    }

    /// The colours `look` gives at `states`, summed by weight; `None` where it gives none at one
    /// of them.
    pub fn mix_fills(
        states: &[(WidgetState, f32)],
        mut look: impl FnMut(WidgetState) -> Option<Color32>,
    ) -> Option<Color32> {
        let looks: Option<Vec<_>> = states
            .iter()
            .map(|&(state, weight)| look(state).map(|color| (color, weight)))
            .collect();
        looks.map(|looks| mix_colors(&looks))
    }

    /// The curve of the progress of the fade at `place` of the list, where it is drawn in this
    /// pass.
    #[must_use]
    pub fn progress(&self, place: usize) -> Option<f32> {
        self.drawn.get(place).copied().flatten()
    }
}

/// The states in which an indicator is on.
const ON: WidgetState = WidgetState::CHECKED.union(WidgetState::INDETERMINATE);

/// The progress of an indicator's check, kept as a fade's is: on while it is in either state, by
/// the `transition` the part states.
fn check_fade(transition: Transition) -> FlagFade {
    let none = PartStated::default();
    FlagFade::new(ON, WidgetState::NONE, none, FadeDrawn::Both, transition)
}

/// The state an indicator is on in at `state`; off, the `last` it was on in, which it leaves.
fn check_mark(last: Option<WidgetState>, state: WidgetState) -> WidgetState {
    if state.contains(WidgetState::INDETERMINATE) {
        WidgetState::INDETERMINATE
    } else if state.contains(WidgetState::CHECKED) {
        WidgetState::CHECKED
    } else {
        last.unwrap_or(WidgetState::CHECKED)
    }
}

impl FlagFades<PartStated> {
    /// How far the check of the indicator `id` has come at `state`, 0 to 1 with the curve, by
    /// the `transition` its part states there, with the state it comes to or leaves, `CHECKED`
    /// or `INDETERMINATE`: the first argument of [`Self::indicator_passes`]. `None` at its end.
    /// From one of the two states to the other the mark changes at once, a check on its way
    /// going on with the new one.
    ///
    /// Call it once per pass for an `id`, in every pass the indicator is drawn in.
    #[must_use]
    pub fn check(
        ctx: &Context,
        id: Id,
        r: &ResolvedTheme,
        transition: Option<Transition>,
        state: WidgetState,
    ) -> Option<(WidgetState, f32)> {
        let mark = with_kept(ctx, id, |last: Option<WidgetState>| {
            let mark = check_mark(last, state);
            (mark, mark)
        });
        // kept at its end where the state states no way, so that the next one sets off from there
        let at_once = Transition {
            duration_ms: 0,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        let fade = check_fade(transition.unwrap_or(at_once));
        let key = (id.with("native_theme_check"), None);
        let check = Self::of(ctx, key, r, &[fade], state);
        Some((mark, check.progress(0)?))
    }

    /// The passes that paint the fill and the line of the indicator of a check box or a radio
    /// button whose `fades` these are (the core's `indicator_passes`, its rustdoc for the three
    /// arguments).
    #[must_use]
    pub fn indicator_passes(
        &self,
        check: Option<(WidgetState, f32)>,
        checked_fill_alpha: Option<f32>,
        hover_line_over: Option<bool>,
    ) -> Vec<IndicatorPass> {
        native_theme::indicator_passes(
            &self.fades,
            self.state,
            check,
            &self.drawn,
            checked_fill_alpha,
            hover_line_over,
        )
    }

    /// The states whose lines are summed to draw the line of a scroll bar's handle whose `fades`
    /// these are, `idle_line_weight` its widget's (the core's `scrollbar_thumb_line_states`).
    pub(crate) fn thumb_line_states(
        &self,
        idle_line_weight: Option<f32>,
    ) -> Vec<(WidgetState, f32)> {
        native_theme::scrollbar_thumb_line_states(
            &self.fades,
            self.state,
            &self.drawn,
            idle_line_weight,
        )
    }

    /// The part's line, `look` the line at a state: the lines of [`Self::states`] summed by
    /// weight ([`mix_lines`](Self::mix_lines)); `look` at the state itself, at once, where it
    /// states none at one of them.
    pub fn line(&self, mut look: impl FnMut(WidgetState) -> Option<Stroke>) -> Option<Stroke> {
        Self::mix_lines(&self.states(PartStated::STROKE), &mut look).or_else(|| look(self.state))
    }

    /// The lines `look` gives at `states`, summed by weight: the width a number, the colour a
    /// colour; a state with no line gives the others' at alpha 0, at their width. `None` where
    /// `look` gives none at one of them.
    pub fn mix_lines(
        states: &[(WidgetState, f32)],
        mut look: impl FnMut(WidgetState) -> Option<Stroke>,
    ) -> Option<Stroke> {
        let lines: Vec<(Stroke, f32)> = states
            .iter()
            .map(|&(state, weight)| look(state).map(|line| (line, weight)))
            .collect::<Option<_>>()?;
        let widths = || lines.iter().filter(|(line, _)| shows(line));
        let (first, _) = widths().next()?.to_owned();
        let width = if widths().all(|(line, _)| line.width == first.width) {
            first.width
        } else {
            let weight: f32 = widths().map(|(_, weight)| weight).sum();
            let sum: f32 = widths().map(|(line, weight)| line.width * weight).sum();
            if weight > 0.0 {
                sum / weight
            } else {
                first.width
            }
        };
        let colors: Vec<_> = lines
            .iter()
            .map(|(line, weight)| {
                let color = if shows(line) {
                    line.color
                } else {
                    Color32::TRANSPARENT
                };
                (color, *weight)
            })
            .collect();
        Some(Stroke::new(width, mix_colors(&colors)))
    }
}

/// `colors` summed, each by its weight, as the core sums them (`Color::mix_weighted_srgb`); the
/// one colour itself where it is alone or every one is the same.
fn mix_colors(colors: &[(Color32, f32)]) -> Color32 {
    if let Some((first, _)) = colors.first()
        && colors.iter().all(|(color, _)| color == first)
    {
        return *first;
    }
    let looks: Vec<(Color, f32)> = colors
        .iter()
        .map(|&(color, weight)| (straight(color), weight))
        .collect();
    to_color32(Color::mix_weighted_srgb(&looks))
}

/// `color` in the model's own form, its channels divided by its alpha again.
fn straight(color: Color32) -> Color {
    let [r, g, b, a] = color.to_array().map(f32::from);
    if a <= 0.0 {
        return Color::TRANSPARENT;
    }
    Color::new(r / a, g / a, b / a, a / 255.0)
}

#[cfg(test)]
mod measured;
#[cfg(test)]
mod tests;
