//! The fades a part states of its own (`PartStyle::fades`,
//! `IconStyle::fades`; the shared specification's §2.5, R13), each following
//! state flags by a progress of its own, in place of one transition to the
//! look shown. gpui-base's `TransitionState` is not that progress: its curve
//! is applied inside it, so one sent back in mid-course is shortened by the
//! eased value and a curve in steps does not turn round where it stands.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};
use std::time::Instant;

use gpui::{App, EntityId, Hsla, Window};
use native_theme::{
    Color, FlagFade, IconStated, IconStyle, PartStated, PartStyle, ResolvedTheme, Transition,
    WidgetState, fade_states, scrollbar_thumb_line_states,
};

use super::{FramePointer, Gradient, Look, Motion, laid, theme_shown};
use crate::StrokeSides;

/// The fades a part or an icon states, in the theme's order, each with the
/// motion its progress runs by: `None` for one of 0 ms or whose curve draws
/// none, which never runs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Runs<P = PartStated> {
    fades: Vec<FlagFade<P>>,
    motions: Vec<Option<Motion>>,
}

impl<P: Copy> Runs<P> {
    /// The runs of `fades`, a part's or an icon's `stated_fades()`.
    pub(crate) fn of(fades: &[FlagFade<P>]) -> Self {
        Self {
            fades: fades.to_vec(),
            motions: fades
                .iter()
                .map(|fade| Motion::drawn(Some(fade.transition)))
                .collect(),
        }
    }

    /// The fades, in the theme's order.
    pub(crate) fn fades(&self) -> &[FlagFade<P>] {
        &self.fades
    }
}

/// What a progress follows: the flags its fade is on with and without, its
/// transition and whether it restarts. A fade at the same place of another
/// theme's list that differs in one of them has another progress.
type Course = (WidgetState, WidgetState, Transition, bool);

/// The progress of one fade, or of a check's change: 0 off and 1 on, `at` at
/// `since`, then towards `on` at one speed, after the motion's delay,
/// turning round from where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Progress {
    at: f32,
    on: bool,
    since: Instant,
}

impl Progress {
    /// At the end `on` names.
    pub(crate) fn settled(on: bool, now: Instant) -> Self {
        Self {
            at: if on { 1.0 } else { 0.0 },
            on,
            since: now,
        }
    }

    /// Where it stands at `now`: at its end without a motion.
    pub(crate) fn position(&self, motion: Option<Motion>, now: Instant) -> f32 {
        let Some(motion) = motion else {
            return if self.on { 1.0 } else { 0.0 };
        };
        let moved = motion.passed(now.saturating_duration_since(self.since));
        if self.on {
            (self.at + moved).min(1.0)
        } else {
            (self.at - moved).max(0.0)
        }
    }

    /// Turned towards `on` at `now`, from where `start` puts the position it
    /// stands at; nothing where it goes there already.
    pub(crate) fn turn(
        &mut self,
        on: bool,
        motion: Option<Motion>,
        now: Instant,
        start: impl FnOnce(f32) -> f32,
    ) -> bool {
        if self.on == on {
            return false;
        }
        *self = Self {
            at: start(self.position(motion, now)),
            on,
            since: now,
        };
        true
    }
}

/// A check's change between off and on, kept from frame to frame: its curve
/// is read at the progress towards on both ways, as
/// [`indicator_passes`](native_theme::indicator_passes) takes it and as
/// Breeze shows a value falling in its steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Crossing(Option<(Progress, Option<Motion>)>);

impl Crossing {
    /// How far on it is in the frame at `now` that shows it `on`, going
    /// there by `motion`, and whether it is still on its way; at once in
    /// the first frame and without a motion.
    pub(crate) fn frame(&mut self, on: bool, motion: Option<Motion>, now: Instant) -> (f32, bool) {
        let (progress, by) = self.0.get_or_insert((Progress::settled(on, now), motion));
        if motion.is_none() {
            *progress = Progress::settled(on, now);
            *by = None;
        } else if progress.turn(on, *by, now, |at| at) {
            *by = motion;
        }
        let position = progress.position(*by, now);
        match by {
            Some(by) => (by.curve(position), position != if on { 1.0 } else { 0.0 }),
            None => (position, false),
        }
    }
}

/// The progress of each of a part's fades, kept from frame to frame, and the
/// theme they were last drawn under ([`theme_shown`]); its clones share both.
#[derive(Clone, Debug, Default)]
pub(crate) struct Clocks(
    Rc<RefCell<Vec<(Course, Progress)>>>,
    Rc<Cell<Option<(u64, bool)>>>,
);

/// For each restarting fade of the parts of one widget drawn from one part
/// style (a header's sections, a bar's tabs) the clocks of the one it went
/// off in last, the only one drawn going off; its clones share it.
///
/// gpui lays every part out before it paints the first, so each leaves in
/// `waiting` what its fades follow ([`Fading::wait`]), and the first one
/// painted turns them all ([`Group::turn`]): a part painted before the one
/// that ends its fade is drawn ended in the same frame.
#[derive(Clone, Default)]
pub(crate) struct Group(Rc<Shared>);

/// What the clones of one [`Group`] share.
#[derive(Default)]
struct Shared {
    last: RefCell<BTreeMap<usize, Clocks>>,
    waiting: RefCell<Vec<Waiting>>,
}

/// A part laid out in this frame and not yet painted: its fades and the
/// state they follow, the pointer's flags to be added.
struct Waiting {
    runs: Runs,
    state: WidgetState,
    holds_hover: bool,
    pointer: FramePointer,
    clocks: Clocks,
}

/// The groups of the parts of the views drawn now that share one only by
/// their view ([`Group::of_view`]).
#[derive(Default)]
struct ViewGroups(HashMap<EntityId, Weak<Shared>>);

impl gpui::Global for ViewGroups {}

impl Group {
    /// The group of the parts drawn in the current view, kept by the part
    /// `id` from frame to frame: for parts an application builds one by one
    /// inside a view that is one widget, as a table's header cells in
    /// gpui-component's `TableState`.
    pub(crate) fn of_view(
        id: impl Into<gpui::ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let view = window.current_view();
        let kept = window.use_keyed_state(id, cx, |_, cx| {
            let groups = &mut cx.default_global::<ViewGroups>().0;
            let shared = groups.get(&view).and_then(Weak::upgrade);
            let group = Self(shared.unwrap_or_default());
            groups.retain(|_, group| group.strong_count() > 0);
            groups.insert(view, Rc::downgrade(&group.0));
            group
        });
        kept.read(cx).clone()
    }

    /// Turns the fades of every part laid out since the last call, in the
    /// order they are painted.
    fn turn(&self, window: &Window, cx: &App) {
        let waiting = std::mem::take(&mut *self.0.waiting.borrow_mut());
        for part in waiting {
            let pointer = part.pointer.flags(part.pointer.look(window), window);
            let state = followed(part.state, pointer, part.holds_hover);
            part.clocks.turned(&part.runs, state, Some(self), cx);
        }
    }
}

/// The state a part's fades follow: `state` with the pointer's flags, and
/// hovered while held where it `holds_hover`.
fn followed(state: WidgetState, pointer: WidgetState, holds_hover: bool) -> WidgetState {
    let state = state | pointer;
    if holds_hover && pointer.contains(WidgetState::PRESSED) {
        state | WidgetState::HOVER
    } else {
        state
    }
}

impl Clocks {
    /// The frame at `now` that shows `state`: every fade turned on or off
    /// by it ([`FlagFade::is_on`]), each settled at the first frame and
    /// where it is `still` (an application that asks for less motion); for
    /// each the curve of its progress where it is drawn ([`FlagFade::runs`]),
    /// as [`fade_states`] takes it, held to `0.0..=1.0` where a curve
    /// overshoots. One of a `group` that restarts and went off ends the
    /// going off of the one before it.
    pub(crate) fn frame<P: Copy>(
        &self,
        runs: &Runs<P>,
        state: WidgetState,
        group: Option<&Group>,
        still: bool,
        now: Instant,
    ) -> Vec<Option<f32>> {
        let mut gone = Vec::new();
        let mut clocks = self.0.borrow_mut();
        clocks.truncate(runs.fades.len());
        let drawn = runs
            .fades
            .iter()
            .zip(&runs.motions)
            .enumerate()
            .map(|(index, (fade, motion))| {
                let motion = motion.filter(|_| !still);
                let on = fade.is_on(state);
                let course = (fade.flags, fade.unless, fade.transition, fade.restarts);
                let settled = (course, Progress::settled(on, now));
                let progress = match clocks.get_mut(index) {
                    Some(clock) => {
                        if clock.0 != course || motion.is_none() {
                            *clock = settled;
                        } else if clock.1.turn(on, motion, now, |at| fade.start(on, at))
                            && fade.restarts
                            && !on
                        {
                            gone.push(index);
                        }
                        clock.1
                    }
                    None => {
                        clocks.push(settled);
                        settled.1
                    }
                };
                let motion = motion?;
                let position = progress.position(Some(motion), now);
                fade.runs(on, position)
                    .then(|| motion.curve(position).clamp(0.0, 1.0))
            })
            .collect();
        drop(clocks);
        if let Some(Group(shared)) = group {
            for index in gone {
                let before = shared.last.borrow_mut().insert(index, self.clone());
                if let Some(before) = before.filter(|before| !Rc::ptr_eq(&before.0, &self.0)) {
                    before.end(index, now);
                }
            }
        }
        drawn
    }

    /// Fade `index` at its end at once where it goes off.
    fn end(&self, index: usize, now: Instant) {
        if let Some((_, progress)) = self.0.borrow_mut().get_mut(index)
            && !progress.on
        {
            *progress = Progress::settled(false, now);
        }
    }

    /// [`Clocks::frame`] now. A new theme ends every fade, as it is drawn at
    /// once.
    fn turned<P: Copy>(
        &self,
        runs: &Runs<P>,
        state: WidgetState,
        group: Option<&Group>,
        cx: &App,
    ) -> Vec<Option<f32>> {
        let now = cx.background_executor().now();
        let theme = theme_shown(cx);
        if self.1.replace(theme) != theme {
            self.0.borrow_mut().clear();
        }
        self.frame(runs, state, group, cx.reduce_motion(), now)
    }

    /// [`Clocks::turned`] in the frame `window` paints, which asks for the
    /// next one while a fade is drawn.
    pub(crate) fn sample<P: Copy>(
        &self,
        runs: &Runs<P>,
        state: WidgetState,
        group: Option<&Group>,
        window: &mut Window,
        cx: &App,
    ) -> Vec<Option<f32>> {
        let drawn = self.turned(runs, state, group, cx);
        if drawn.iter().any(Option::is_some) {
            window.request_animation_frame();
        }
        drawn
    }
}

/// Which line a part's states are weighed for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    /// Any part's ([`fade_states`]).
    Part,
    /// A scroll bar handle's, with `scrollbar.idle_line_weight`
    /// ([`scrollbar_thumb_line_states`]).
    Handle(Option<f32>),
}

/// A part's style at any state.
type Part = Rc<dyn Fn(&ResolvedTheme, WidgetState) -> PartStyle>;

/// A part drawn by the fades it states: its look at any state, the state it
/// is at but for the pointer, and its fades.
#[derive(Clone)]
pub(crate) struct Fading {
    part: Part,
    state: WidgetState,
    runs: Runs,
    line: Line,
    group: Option<Group>,
    holds_hover: bool,
    /// Whether the pointer on it changes nothing ([`Fading::inert`]).
    inert: bool,
}

/// The properties whose looks are summed; every other changes at once.
pub(crate) const MIXED: [PartStated; 4] = [
    PartStated::FILL,
    PartStated::STROKE,
    PartStated::OPACITY,
    PartStated::SHADOWS,
];

impl Fading {
    /// The part `part` gives in `r`, at `state` but for the pointer on it;
    /// `None` where the theme states no fades for it, which is then drawn by
    /// its `transition` (`PartStyle::stated_fades`).
    pub(crate) fn of(
        r: &ResolvedTheme,
        state: WidgetState,
        part: impl Fn(&ResolvedTheme, WidgetState) -> PartStyle + 'static,
    ) -> Option<Self> {
        let runs = Runs::of(part(r, state).stated_fades()?);
        Some(Self {
            part: Rc::new(part),
            state,
            runs,
            line: Line::Part,
            group: None,
            holds_hover: false,
            inert: false,
        })
    }

    /// Of a disabled part that answers no pointer; `None` where no fade the
    /// theme states follows `DISABLED`: the part is then disabled at once.
    pub(crate) fn inert(mut self) -> Option<Self> {
        let off = WidgetState::DISABLED;
        let follows = self.runs.fades().iter().any(|f| f.flags.contains(off));
        self.inert = true;
        follows.then_some(self)
    }

    /// A scroll bar handle's, whose line stands `idle_line_weight`
    /// (`scrollbar.idle_line_weight`) off its idle look
    /// ([`scrollbar_thumb_line_states`]).
    pub(crate) fn handle(mut self, idle_line_weight: Option<f32>) -> Self {
        self.line = Line::Handle(idle_line_weight);
        self
    }

    /// A part that is drawn hovered while it is held, wherever the pointer
    /// is: a slider's thumb.
    pub(crate) fn holding_hover(mut self) -> Self {
        self.holds_hover = true;
        self
    }

    /// One of the parts of `group`, of which a restarting fade is drawn
    /// going off in the last alone.
    pub(crate) fn among(mut self, group: &Group) -> Self {
        self.group = Some(group.clone());
        self
    }

    /// Leaves this part, laid out with `pointer` and `clocks`, in its group,
    /// where it has one, until the group's first is painted; in place of
    /// what the same part, of the same `clocks`, left in a frame that laid it
    /// out and painted nothing of the group (a hidden bar's).
    pub(super) fn wait(&self, pointer: FramePointer, clocks: &Clocks) {
        let Some(Group(shared)) = &self.group else {
            return;
        };
        let part = Waiting {
            runs: self.runs.clone(),
            state: self.state,
            holds_hover: self.holds_hover,
            pointer,
            clocks: clocks.clone(),
        };
        let mut waiting = shared.waiting.borrow_mut();
        match waiting
            .iter_mut()
            .find(|left| Rc::ptr_eq(&left.clocks.0, &clocks.0))
        {
            Some(left) => *left = part,
            None => waiting.push(part),
        }
    }

    /// `look`, the one at this part's state with `pointer` added, as its
    /// fades draw it in this frame: each property its fades name summed over
    /// the looks at the states the core gives. A pressed look is read anew,
    /// as a frame's own may leave out the pointer over it
    /// ([`FrameParts::of`](super::FrameParts::of)).
    pub(super) fn look(
        &self,
        look: Look,
        pointer: WidgetState,
        clocks: &Clocks,
        window: &mut Window,
        cx: &mut App,
    ) -> Look {
        let pointer = if self.inert {
            WidgetState::NONE
        } else {
            pointer
        };
        let state = followed(self.state, pointer, self.holds_hover);
        if let Some(group) = &self.group {
            group.turn(window, cx);
        }
        let drawn = clocks.sample(&self.runs, state, self.group.as_ref(), window, cx);
        let Some(crate::widgets::ThemeSource::Next(r)) = crate::widgets::ThemeSource::of(cx) else {
            return look;
        };
        let now = if pointer.contains(WidgetState::PRESSED) {
            self.at(r, &look, state)
        } else {
            look
        };
        if drawn.iter().all(Option::is_none) {
            return now;
        }
        let mut out = now.clone();
        for property in MIXED {
            let states = self.states(state, property, &drawn);
            if matches!(states.as_slice(), [_]) {
                continue;
            }
            let looks: Vec<_> = states
                .into_iter()
                .map(|(state, weight)| (self.at(r, &now, state), weight))
                .collect();
            out.take(property, &looks);
        }
        out
    }

    /// The states `property` is drawn from at `state`, each with its weight.
    fn states(
        &self,
        state: WidgetState,
        property: PartStated,
        drawn: &[Option<f32>],
    ) -> Vec<(WidgetState, f32)> {
        let fades = self.runs.fades();
        match self.line {
            Line::Handle(idle) if property == PartStated::STROKE => {
                scrollbar_thumb_line_states(fades, state, drawn, idle)
            }
            _ => fade_states(fades, state, property, drawn).unwrap_or_else(|| vec![(state, 1.0)]),
        }
    }

    /// The part's look at `state`; `or` where gpui cannot draw that one.
    fn at(&self, r: &ResolvedTheme, or: &Look, state: WidgetState) -> Look {
        Look::of(&(self.part)(r, state), or.home).map_or_else(
            |_| or.clone(),
            |look| Look {
                radii: or.radii,
                continuous: or.continuous,
                fill_radii: or.fill_radii,
                fine: or.fine,
                ..look
            },
        )
    }
}

/// The colour a theme states an icon in; `None` where it states none.
type Ink = Rc<dyn Fn(&ResolvedTheme, WidgetState) -> Option<Hsla>>;

/// An icon drawn by the fades it states: its colour at any state, the state
/// it is at but for the pointer, and its fades.
#[derive(Clone)]
pub(crate) struct Tint {
    ink: Ink,
    state: WidgetState,
    runs: Runs<IconStated>,
    by_text: bool,
}

impl Tint {
    /// The icon `icon` gives in `r`, at `state` but for the pointer on it;
    /// `None` where the theme states no fades for it
    /// (`IconStyle::stated_fades`).
    pub(crate) fn of(
        r: &ResolvedTheme,
        state: WidgetState,
        icon: impl Fn(&ResolvedTheme, WidgetState) -> IconStyle + 'static,
    ) -> Option<Self> {
        let runs = Runs::of(icon(r, state).stated_fades()?);
        Some(Self {
            ink: Rc::new(move |r, state| {
                let icon = icon(r, state);
                let stated = icon.stated.contains(IconStated::COLOR);
                stated.then(|| crate::icon_color(&icon))
            }),
            state,
            runs,
            by_text: false,
        })
    }

    /// The icon in a control that alone knows whether it is disabled and
    /// tells it by its text colour, transparent while it is enabled: at any
    /// other the icon is `DISABLED` too.
    pub(crate) fn disabled_by_text(mut self) -> Self {
        self.by_text = true;
        self
    }

    /// The icon's colour in this frame with `pointer` added to its state.
    pub(super) fn colour(
        &self,
        pointer: WidgetState,
        clocks: &Clocks,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Hsla> {
        let mut state = self.state | pointer;
        if self.by_text && !window.text_style().color.is_transparent() {
            state |= WidgetState::DISABLED;
        }
        let drawn = clocks.sample(&self.runs, state, None, window, cx);
        let crate::widgets::ThemeSource::Next(r) = crate::widgets::ThemeSource::of(cx)?;
        let states = fade_states(self.runs.fades(), state, IconStated::COLOR, &drawn)?;
        summed(states.into_iter().map(|(at, w)| ((self.ink)(r, at), w)))
    }
}

impl Look {
    /// Takes `property` from `looks`, summed by their weights.
    fn take(&mut self, property: PartStated, looks: &[(Self, f32)]) {
        match property {
            PartStated::FILL => {
                let weights = || looks.iter().map(|(_, w)| *w);
                let gradients: Vec<_> = looks
                    .iter()
                    .map(|(look, _)| look.gradients.as_slice())
                    .collect();
                let by_stop = Gradient::stop_by_stop(&gradients, |stop| {
                    summed(stop.iter().copied().map(Some).zip(weights()))
                });
                (self.fill, self.gradients) = match by_stop {
                    Some(gradients) => {
                        let fills = looks.iter().map(|(look, _)| look.fill);
                        (summed(fills.zip(weights())), gradients)
                    }
                    None => {
                        let fills: Vec<_> = looks
                            .iter()
                            .map(|(look, w)| (look.fill, look.gradients.as_slice(), *w))
                            .collect();
                        laid(&fills)
                    }
                };
            }
            PartStated::STROKE => {
                let sides: Vec<_> = looks.iter().map(|(look, w)| (look.sides, *w)).collect();
                if self.sides.iter().all(Option::is_none)
                    && let Some((lined, _)) = looks
                        .iter()
                        .find(|(look, _)| look.sides.iter().any(Option::is_some))
                {
                    self.align = lined.align;
                }
                self.sides = summed_sides(&sides);
            }
            PartStated::OPACITY => {
                self.opacity = looks.iter().map(|(look, w)| look.opacity * w).sum();
            }
            PartStated::SHADOWS => self.take_shadows(looks),
            _ => {}
        }
    }

    /// The colours of the shadows of `looks` summed layer by layer where
    /// their lists are alike in length and kind; else this look's own stay.
    fn take_shadows(&mut self, looks: &[(Self, f32)]) {
        let alike = looks.iter().all(|(look, _)| {
            look.shadows.len() == self.shadows.len()
                && look
                    .shadows
                    .iter()
                    .zip(&self.shadows)
                    .all(|(a, b)| a.inset == b.inset)
        });
        if !alike {
            return;
        }
        for (at, layer) in self.shadows.iter_mut().enumerate() {
            let colours: Vec<_> = looks
                .iter()
                .filter_map(|(look, w)| Some((look.shadows.get(at)?.color, *w)))
                .collect();
            layer.color = Color::mix_weighted_srgb(&colours);
        }
    }
}

/// The sum of `colours`, each by its weight, premultiplied in sRGB
/// (`Color::mix_weighted_srgb`): one that is `None` counts as the others' at
/// alpha 0; `None` where all are. One alone at its whole weight is itself,
/// not carried through sRGB and back.
pub(super) fn summed(colours: impl IntoIterator<Item = (Option<Hsla>, f32)>) -> Option<Hsla> {
    let colours: Vec<_> = colours
        .into_iter()
        .filter_map(|(colour, weight)| Some((colour?, weight)))
        .collect();
    match colours.as_slice() {
        [] => None,
        [(colour, weight)] if *weight >= 1.0 => Some(*colour),
        [(first, _), others @ ..]
            if others.iter().all(|(colour, _)| colour == first)
                && colours.iter().map(|(_, weight)| weight).sum::<f32>() >= 1.0 =>
        {
            Some(*first)
        }
        _ => {
            let colours: Vec<_> = colours
                .iter()
                .map(|&(colour, weight)| {
                    let c = colour.to_rgb();
                    (Color::new(c.r, c.g, c.b, c.a), weight)
                })
                .collect();
            Some(crate::hsla(Color::mix_weighted_srgb(&colours)))
        }
    }
}

/// The lines of `looks` summed side by side, each colour ([`summed`]) and
/// width by its look's weight; a look without a line on a side counts as the
/// others' width there.
pub(super) fn summed_sides(looks: &[(StrokeSides, f32)]) -> StrokeSides {
    let mut out = StrokeSides::default();
    for (at, side) in out.iter_mut().enumerate() {
        let lines: Vec<_> = looks
            .iter()
            .filter_map(|(sides, weight)| Some(((*sides.get(at)?)?, *weight)))
            .collect();
        let whole: f32 = lines.iter().map(|(_, weight)| weight).sum();
        let colour = summed(lines.iter().map(|&((colour, _), w)| (Some(colour), w)));
        *side = colour.filter(|_| whole > 0.0).map(|colour| {
            let width: f32 = lines.iter().map(|((_, width), w)| width * w).sum();
            (colour, width / whole)
        });
    }
    out
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use native_theme::{Stroke, StrokeAlign};

    use super::*;

    /// The look of a part with a line 2 wide placed by `align`, and of one
    /// with none.
    fn looks(align: StrokeAlign) -> (Look, Look) {
        let mut part = PartStyle::default();
        let bare = Look::of(&part, "bare").expect("a look");
        part.stroke = Stroke::Uniform {
            width: 2.0,
            color: Color::new(1.0, 0.0, 0.0, 1.0),
            align,
        };
        part.stated |= PartStated::STROKE;
        (Look::of(&part, "lined").expect("a look"), bare)
    }

    /// A part laid out frame after frame while nothing of its group is
    /// painted (a tab bar in a hidden parent) leaves one entry, not one a
    /// frame; another part of the group leaves its own.
    #[test]
    fn a_part_laid_out_again_before_a_paint_waits_once() {
        let group = Group::default();
        let fading = Fading {
            part: Rc::new(|_, _| PartStyle::default()),
            state: WidgetState::NONE,
            runs: Runs::of(&[]),
            line: Line::Part,
            group: Some(group.clone()),
            holds_hover: false,
            inert: false,
        };
        let (one, two) = (Clocks::default(), Clocks::default());
        for _ in 0..3 {
            fading.wait(FramePointer::default(), &one);
        }
        assert_eq!(group.0.waiting.borrow().len(), 1);
        fading.wait(FramePointer::default(), &two);
        assert_eq!(group.0.waiting.borrow().len(), 2);
    }

    /// A line that one end lacks keeps its width and fades by its alpha.
    #[test]
    fn a_line_one_end_lacks_fades_at_its_width() {
        let (lined, bare) = looks(StrokeAlign::Inside);
        for sides in [
            [(lined.sides, 0.25), (bare.sides, 0.75)],
            [(bare.sides, 0.75), (lined.sides, 0.25)],
        ] {
            for side in summed_sides(&sides) {
                let (colour, width) = side.expect("a line");
                assert_eq!(width, 2.0);
                assert!((colour.a - 0.25).abs() < 0.001, "{colour:?}");
                assert_eq!((colour.h, colour.s), (0.0, 1.0), "{colour:?}");
            }
        }
        assert_eq!(
            summed_sides(&[(bare.sides, 1.0)]),
            [None; 4],
            "no line at all"
        );
    }

    /// A look with no line takes the place of the line that fades out of
    /// it; one with a line keeps its own.
    #[test]
    fn a_look_without_a_line_takes_the_fading_ones_place() {
        let (lined, bare) = looks(StrokeAlign::Outside);
        let (inside, _) = looks(StrokeAlign::Inside);
        assert_eq!(bare.align, StrokeAlign::Inside);
        let weighed = [(bare.clone(), 0.5), (lined.clone(), 0.5)];
        let mut drawn = bare;
        drawn.take(PartStated::STROKE, &weighed);
        assert_eq!(drawn.align, StrokeAlign::Outside);
        let mut drawn = inside.clone();
        drawn.take(PartStated::STROKE, &[(inside, 0.5), (lined, 0.5)]);
        assert_eq!(drawn.align, StrokeAlign::Inside);
    }
}
