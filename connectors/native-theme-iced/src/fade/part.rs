//! A part's change from its look in one state to its look in the next, as its
//! theme states it: by its fades, else by its transition ([`PartMoves`]); one
//! part's change under way ([`PartFade`]), and those of the many parts a
//! widget draws from one part style, its rows, of which only the ones not at
//! rest are kept ([`PartFades`]).
//!
//! iced hands a widget its theme only as it draws, so the widget's tree keeps
//! not the looks but the states they are of, each with its share.

use std::ops::Range;
use std::sync::Arc;

use iced_core::time::Instant;
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use super::{Blend, Fade, Fades, FlagRuns, MIXED, Motion, faded_look, looks};
use crate::paint::Look;

/// The states a part shows the looks of at once, each with its share: all
/// above 0 and 1 together.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shares<S>(pub(crate) Vec<(S, f32)>);

impl<S> Shares<S> {
    /// `state` alone.
    pub(crate) fn whole(state: S) -> Self {
        Self(vec![(state, 1.0)])
    }
}

impl<S: Copy + PartialEq> Blend for Shares<S> {
    /// Held to the two looks where a curve passes its end, as no share can
    /// be below 0.
    fn blend(&self, to: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut shares: Vec<_> = (self.0.iter())
            .map(|(state, share)| (*state, share * (1.0 - t)))
            .collect();
        for (state, share) in &to.0 {
            match shares.iter_mut().find(|(own, _)| own == state) {
                Some((_, own)) => *own += share * t,
                None => shares.push((*state, share * t)),
            }
        }
        shares.retain(|(_, share)| *share > 0.0);
        Self(shares)
    }
}

/// How the fill and the line of a part go from one state's to the next's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PartMoves {
    /// By the fades the part states (R13).
    Fades(FlagRuns),
    /// By the transition of the state it goes to: the motion to each that has
    /// one; to another at once.
    Transition(Arc<[(WidgetState, Motion)]>),
}

impl PartMoves {
    /// The changes of a part, its style `part` by state, between `states`,
    /// its transition and its fades stated at `homes`: by its fades where it
    /// states them, its transition then not read (the shared specification's
    /// §2.5), else by its transition; `None` where each is at once. One whose
    /// curve draws none is at once too and named ([`super::undrawn`],
    /// [`super::unshown`]), and so is a fade of a property other than the
    /// fill and the line.
    pub(crate) fn of(
        r: &ResolvedTheme,
        (home, fades_home): (&'static str, &'static str),
        states: impl IntoIterator<Item = WidgetState>,
        part: impl Fn(WidgetState) -> PartStyle,
    ) -> Option<Self> {
        let rest = part(WidgetState::NONE);
        if let Some(runs) = FlagRuns::of(r, rest.stated_fades(), fades_home, MIXED) {
            return runs.run().then_some(Self::Fades(runs));
        }
        Self::by_transition(r, home, states, part)
    }

    /// [`Self::of`] of a part whose widget draws its fades itself: `None`
    /// where it states them.
    pub(crate) fn by_transition(
        r: &ResolvedTheme,
        home: &'static str,
        states: impl IntoIterator<Item = WidgetState>,
        part: impl Fn(WidgetState) -> PartStyle,
    ) -> Option<Self> {
        if part(WidgetState::NONE).stated_fades().is_some() {
            return None;
        }
        let to: Vec<(WidgetState, Motion)> = states
            .into_iter()
            .filter_map(|state| Some((state, Motion::of(r, part(state).transition, home)?)))
            .collect();
        (!to.is_empty()).then(|| Self::Transition(to.into()))
    }
}

/// What a part keeps of its change in its widget's tree.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PartFade {
    /// The progress of the fades it states.
    fades: Fades,
    /// Its way by its transition.
    turn: Option<Turn>,
}

/// A part on its way to the look of `state`, and the last frame.
#[derive(Clone, Debug, PartialEq)]
struct Turn {
    state: WidgetState,
    fade: Fade<Shares<WidgetState>>,
    shown: Instant,
}

impl PartFade {
    /// The frame at `now` (a `RedrawRequested`'s instant) of the part at
    /// `state`, settled there in its first: a change of the state sets off by
    /// `moves` from what is shown. Whether the part still changes after it,
    /// so that the widget asks for the next frame.
    pub(crate) fn frame(
        &mut self,
        moves: Option<&PartMoves>,
        state: WidgetState,
        now: Instant,
    ) -> bool {
        self.step(moves, state, now).1
    }

    /// [`Self::frame`], and the restarting fades that went off in it.
    fn step(
        &mut self,
        moves: Option<&PartMoves>,
        state: WidgetState,
        now: Instant,
    ) -> (Vec<usize>, bool) {
        match moves {
            None => {
                *self = Self::default();
                (Vec::new(), false)
            }
            Some(PartMoves::Fades(runs)) => {
                self.turn = None;
                self.fades.frame(runs, state, now)
            }
            Some(PartMoves::Transition(to)) => {
                self.fades = Fades::default();
                let turn = self.turn.get_or_insert_with(|| Turn {
                    state,
                    fade: Fade::new(Shares::whole(state), now),
                    shown: now,
                });
                if turn.state != state {
                    let motion =
                        (to.iter()).find_map(|(at, motion)| (*at == state).then_some(*motion));
                    turn.fade.go(Shares::whole(state), motion, now);
                    turn.state = state;
                }
                turn.shown = now;
                (Vec::new(), turn.fade.is_running(now))
            }
        }
    }

    /// The part's look at `state` on its way as at the last frame, `look`
    /// giving its look at any state; `None` where it is the state's own, as
    /// where no frame has taken the change yet.
    pub(crate) fn look(
        &self,
        moves: Option<&PartMoves>,
        state: WidgetState,
        look: impl Fn(WidgetState) -> Look,
    ) -> Option<Look> {
        match moves? {
            PartMoves::Fades(runs) => {
                let drawn = self.fades.drawn(runs, state);
                if drawn.iter().all(Option::is_none) {
                    return None;
                }
                Some(faded_look(Some(runs), &self.fades, state, look))
            }
            PartMoves::Transition(_) => {
                let shown = looks(&self.turning(state)?.0, &look);
                Some(look(state).mixed(&shown, &shown))
            }
        }
    }

    /// A length of the part, `length` giving its at any state, on its way as
    /// [`Self::look`]: `None` too where the part goes by its fades, which
    /// change none.
    pub(crate) fn length(
        &self,
        moves: Option<&PartMoves>,
        state: WidgetState,
        length: impl Fn(WidgetState) -> f32,
    ) -> Option<f32> {
        let PartMoves::Transition(_) = moves? else {
            return None;
        };
        let shares = self.turning(state)?.0;
        Some(shares.iter().map(|(at, share)| length(*at) * share).sum())
    }

    /// The states shown at the last frame on the way to `state` by the
    /// transition; `None` where it is there.
    fn turning(&self, state: WidgetState) -> Option<Shares<WidgetState>> {
        let turn = (self.turn.as_ref())
            .filter(|turn| turn.state == state && turn.fade.is_running(turn.shown))?;
        Some(turn.fade.look(turn.shown))
    }

    /// Whether nothing of it moves on, also what is not drawn.
    fn stands(&self, moves: &PartMoves) -> bool {
        match moves {
            PartMoves::Fades(runs) => self.fades.stand(runs),
            PartMoves::Transition(_) => {
                (self.turn.as_ref()).is_none_or(|turn| !turn.fade.is_running(turn.shown))
            }
        }
    }
}

/// One of a widget's many parts in a frame: its index, its state and its
/// changes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShownPart<'m> {
    pub(crate) index: usize,
    pub(crate) state: WidgetState,
    pub(crate) moves: Option<&'m PartMoves>,
}

/// The changes of the many parts a widget draws from one part style, those in
/// view alone: a part at rest holds nothing here.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PartFades {
    /// In the order of their indices.
    kept: Vec<Kept>,
    /// The parts in view at the last frame, and the flags of one at rest.
    seen: Option<(Range<usize>, WidgetState)>,
}

/// One part that is not at rest.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    index: usize,
    fade: PartFade,
    stays: bool,
}

impl PartFades {
    /// Nothing kept: each part is in its state at the next frame at once, as
    /// the parts are others now.
    pub(crate) fn clear(&mut self) {
        self.kept.clear();
        self.seen = None;
    }

    /// The frame at `now` of `parts`, those in view by rising index, in a
    /// widget of whose parts one at rest holds the flags `rest`, with
    /// `DISABLED` where the part itself does: each goes on from the state it
    /// showed at the last frame, at rest where it is not kept, and one that
    /// was not in view then is in its state at once; of the parts whose
    /// restarting fade went off, only the last is drawn going off (R13).
    /// Whether one still changes after it.
    pub(crate) fn frame<'m>(
        &mut self,
        rest: WidgetState,
        parts: impl IntoIterator<Item = ShownPart<'m>>,
        now: Instant,
    ) -> bool {
        let was = self.seen.take();
        let mut seen: Option<Range<usize>> = None;
        let mut running = false;
        let mut gone: Vec<(usize, usize)> = Vec::new();
        for kept in &mut self.kept {
            kept.stays = false;
        }
        for ShownPart {
            index,
            state,
            moves,
        } in parts
        {
            let end = index.saturating_add(1);
            seen = Some(seen.map_or(index..end, |seen| seen.start..end));
            let Some(moves) = moves else {
                continue;
            };
            let off = state & WidgetState::DISABLED;
            let place = match self.kept.binary_search_by_key(&index, |kept| kept.index) {
                Ok(place) => place,
                Err(place) => {
                    let before = (was.as_ref())
                        .filter(|(seen, _)| seen.contains(&index))
                        .map(|(_, rest)| *rest | off);
                    if before.unwrap_or(rest | off) == state {
                        continue;
                    }
                    let mut fade = PartFade::default();
                    if let Some(before) = before {
                        fade.frame(Some(moves), before, now);
                    }
                    let kept = Kept {
                        index,
                        fade,
                        stays: false,
                    };
                    self.kept.insert(place, kept);
                    place
                }
            };
            if let Some(kept) = self.kept.get_mut(place) {
                let (went, runs) = kept.fade.step(Some(moves), state, now);
                running |= runs;
                gone.extend(went.into_iter().map(|fade| (index, fade)));
                kept.stays = state != rest | off || runs || !kept.fade.stands(moves);
            }
        }
        for (at, (index, fade)) in gone.iter().enumerate() {
            let mut later = gone.iter().skip(at.saturating_add(1));
            if later.any(|(_, other)| other == fade) {
                continue;
            }
            for kept in self.kept.iter_mut().filter(|kept| kept.index != *index) {
                if kept.fade.fades.leaves(*fade) {
                    kept.fade.fades.settle(*fade);
                }
            }
        }
        self.kept.retain(|kept| kept.stays);
        self.seen = seen.map(|seen| (seen, rest));
        running
    }

    /// The look of part `index` at `state` on its way; `None` where it is the
    /// state's own ([`PartFade::look`]).
    pub(crate) fn look(
        &self,
        index: usize,
        moves: Option<&PartMoves>,
        state: WidgetState,
        look: impl Fn(WidgetState) -> Look,
    ) -> Option<Look> {
        let moves = moves?;
        let place = (self.kept)
            .binary_search_by_key(&index, |kept| kept.index)
            .ok()?;
        self.kept.get(place)?.fade.look(Some(moves), state, look)
    }

    /// How many parts are kept.
    #[cfg(test)]
    pub(crate) fn kept(&self) -> usize {
        self.kept.len()
    }
}

#[cfg(test)]
mod tests;
