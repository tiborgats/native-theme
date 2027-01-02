//! A panel that unrolls from the edge it opened at
//! ([`native_theme::PanelUnroll`]): a part of its height cut off at the far
//! end, the cut running as the panel comes or goes. The panel's width, its
//! place, what the pointer meets and what the keys do are the whole panel's.

use iced_core::time::Instant;
use iced_core::{Rectangle, Renderer, Vector};
use native_theme::{PanelUnroll, ResolvedTheme, WidgetState};

use super::{Appear, Comings};
use crate::fade::Motion;

/// How a panel unrolls, or rolls up as it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Unroll {
    /// The part of the height cut off as the panel begins to come, or at the
    /// end of its exit.
    pub(super) hidden: f32,
    /// Whether the panel slides out from its opening edge; else it stands
    /// still and only the cut moves.
    moves: bool,
    pub(super) motion: Motion,
}

impl Unroll {
    /// `stated` at `home`, whose transition's home is `transition`: `None`
    /// where the theme states none, and where it is at once
    /// ([`Motion::of`]), which shows the whole panel.
    pub(super) fn of(
        r: &ResolvedTheme,
        stated: Option<PanelUnroll>,
        transition: &'static str,
    ) -> Option<Self> {
        let stated = stated?;
        let motion = Motion::of(r, Some(stated.transition), transition)?;
        stated.hidden.is_finite().then(|| Self {
            hidden: stated.hidden.clamp(0.0, 1.0),
            moves: stated.content_moves,
            motion,
        })
    }
}

impl Comings {
    /// Those of a bar's or a context menu, then of a submenu: both come by
    /// the panel's transition ([`Motion::of_part`]) and go by
    /// `menu.exit_transition`, and each unrolls by its own, a submenu by the
    /// first's where the theme states none.
    pub(crate) fn menus(r: &ResolvedTheme) -> [Self; 2] {
        let m = &r.menu;
        let homes = ("menu.panel(NONE).transition", "menu.panel(NONE).fades");
        let enter = Motion::of_part(r, &m.panel(WidgetState::NONE), homes);
        let exit = Motion::of(r, m.exit_transition, "menu.exit_transition");
        let menu = Unroll::of(r, m.unroll, "menu.unroll.transition");
        let submenu = match m.submenu_unroll {
            Some(stated) => Unroll::of(r, Some(stated), "menu.submenu_unroll.transition"),
            None => menu,
        };
        [menu, submenu].map(|unroll| Self {
            unrolls: [unroll, None],
            ..Self::new(enter, exit)
        })
    }

    /// The unrolling towards open or towards gone.
    pub(super) fn unrolls_towards(&self, open: bool) -> Option<Unroll> {
        let [enter, exit] = self.unrolls;
        if open { enter } else { exit }
    }

    /// The part of the height cut off as the panel begins to come.
    pub(super) fn begins_hidden(&self) -> Option<f32> {
        self.unrolls_towards(true).map(|unroll| unroll.hidden)
    }

    /// The cut of a panel, `hidden` of whose height is cut off
    /// ([`Appear::hidden`]), which opened downward from its opener where
    /// `down`: `None` where all of it shows.
    pub(crate) fn cut(&self, open: bool, hidden: Option<f32>, down: bool) -> Option<Cut> {
        let [enter, _] = self.unrolls;
        let hidden = hidden.filter(|hidden| *hidden > 0.0)?;
        Some(Cut {
            hidden: hidden.min(1.0),
            down,
            moves: (self.unrolls_towards(open).or(enter)).is_some_and(|unroll| unroll.moves),
        })
    }
}

/// What is cut off a panel in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cut {
    /// The part of the height that is.
    hidden: f32,
    /// Whether the panel opened downward, its far end its foot.
    down: bool,
    /// Whether what shows is the far end, slid out from the opening edge.
    moves: bool,
}

impl Cut {
    /// How far `panel` stands from its place.
    pub(crate) fn moved(self, panel: Rectangle) -> Vector {
        let by = panel.height * self.hidden;
        match (self.moves, self.down) {
            (false, _) => Vector::ZERO,
            (true, true) => Vector::new(0.0, -by),
            (true, false) => Vector::new(0.0, by),
        }
    }

    /// What shows of `area`, a part of `panel` at its place: where the panel
    /// slides, as it is moved and no farther back than the opening edge; else
    /// no farther than the cut. What the panel paints round itself on its
    /// other sides shows.
    pub(crate) fn shown(self, panel: Rectangle, area: Rectangle) -> Rectangle {
        let moved = self.moved(panel).y;
        let (top, bottom) = (area.y + moved, area.y + area.height + moved);
        let by = panel.height * self.hidden;
        let foot = panel.y + panel.height;
        let (top, bottom) = match (self.moves, self.down) {
            (true, true) => (top.max(panel.y), bottom),
            (true, false) => (top, bottom.min(foot)),
            (false, true) => (top, bottom.min(foot - by)),
            (false, false) => (top.max(panel.y + by), bottom),
        };
        Rectangle {
            y: top,
            height: (bottom - top).max(0.0),
            ..area
        }
    }

    /// [`Self::shown`] of `area`, as what is painted at the panel's place,
    /// itself moved by `own`, sees it: what is clipped there and not by a
    /// layer is clipped to this.
    pub(crate) fn seen(self, panel: Rectangle, area: Rectangle, own: Vector) -> Rectangle {
        let (shown, moved) = (self.shown(panel, area), self.moved(panel));
        Rectangle {
            x: shown.x - own.x,
            y: shown.y - moved.y - own.y,
            ..shown
        }
    }
}

/// Paints `area` of `panel` by `paint` in a layer of its own, cut and moved
/// as `cut` has it, whole where `None`.
pub(crate) fn drawn<R: Renderer>(
    cut: Option<Cut>,
    renderer: &mut R,
    panel: Rectangle,
    area: Rectangle,
    paint: impl FnOnce(&mut R),
) {
    let Some(cut) = cut else {
        renderer.with_layer(area, paint);
        return;
    };
    let shown = cut.shown(panel, area);
    if shown.height > 0.0 {
        renderer.with_layer(shown, |renderer| {
            renderer.with_translation(cut.moved(panel), paint);
        });
    }
}

/// An open menu: what tells it from another that opens in its place, and
/// whether it opened downward from its opener.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Opening {
    /// Its opener's index among the titles, or among the rows of the menu it
    /// opened from.
    pub(crate) of: usize,
    pub(crate) down: bool,
}

/// Whether a menu laid at `menu` opened downward from one of `rows`: its top
/// is then level with the row's, else its foot with the row's foot.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
pub(crate) fn opens_down(menu: Rectangle, rows: impl Iterator<Item = Rectangle>) -> bool {
    let foot = |bounds: Rectangle| bounds.y + bounds.height;
    let (tops, feet) = rows.fold((f32::INFINITY, f32::INFINITY), |(tops, feet), row| {
        (
            tops.min((row.y - menu.y).abs()),
            feet.min((foot(row) - foot(menu)).abs()),
        )
    });
    tops <= feet
}

/// How far each open menu has come and unrolled, by its depth.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Unrolls(Vec<Option<(Opening, Appear)>>);

#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
impl Unrolls {
    /// The frame at `now`, `openings` the menus open: whether another
    /// follows. A menu that opened in the place of another begins anew.
    pub(crate) fn frame(
        &mut self,
        openings: &[Option<Opening>],
        comings: &[Comings; 2],
        now: Instant,
    ) -> bool {
        self.0.resize(openings.len(), None);
        let mut running = false;
        for (depth, (slot, opening)) in self.0.iter_mut().zip(openings).enumerate() {
            let Some(opening) = opening else {
                *slot = None;
                continue;
            };
            let appear = match slot.take() {
                Some((was, appear)) if was.of == opening.of => appear,
                _ => Appear::default(),
            };
            let (_, appear) = slot.insert((*opening, appear));
            running |= appear.frame(true, of_depth(comings, depth), now);
        }
        running
    }

    /// The cut of each of the menus open at the last frame; one that no frame
    /// has shown yet is where it begins.
    pub(crate) fn cuts(
        &self,
        openings: &[Option<Opening>],
        comings: &[Comings; 2],
    ) -> Vec<Option<Cut>> {
        (openings.iter().enumerate())
            .map(|(depth, opening)| {
                let opening = (*opening)?;
                let comings = of_depth(comings, depth);
                let hidden = match self.at(depth, opening) {
                    Some(appear) => appear.hidden(true, comings),
                    None => Appear::default().hidden(true, comings),
                };
                comings.cut(true, hidden, opening.down)
            })
            .collect()
    }

    /// The opacity of each of the menus open at the last frame; one that no
    /// frame has shown yet is where it begins.
    pub(crate) fn opacities(
        &self,
        openings: &[Option<Opening>],
        comings: &[Comings; 2],
    ) -> Vec<Option<f32>> {
        (openings.iter().enumerate())
            .map(|(depth, opening)| {
                let comings = of_depth(comings, depth);
                Some(match self.at(depth, (*opening)?) {
                    Some(appear) => appear.opacity(true, comings),
                    None => Appear::default().opacity(true, comings),
                })
            })
            .collect()
    }

    /// How far the menu open at `depth` has come, where it is `opening`.
    fn at(&self, depth: usize, opening: Opening) -> Option<&Appear> {
        match self.0.get(depth) {
            Some(Some((was, appear))) if was.of == opening.of => Some(appear),
            _ => None,
        }
    }

    /// Forgets the menus that are open no more, `openings` those that are:
    /// each by its depth and how far it had come. A submenu goes with the
    /// menu it opened from.
    pub(crate) fn closed(&mut self, openings: &[Option<Opening>]) -> Vec<(usize, Appear)> {
        let mut closed = Vec::new();
        for (depth, slot) in self.0.iter_mut().enumerate() {
            let now = openings.get(depth).copied().flatten();
            let goes = !closed.is_empty();
            let left = slot.take_if(|(was, _)| goes || now.is_none_or(|now| now.of != was.of));
            closed.extend(left.map(|(_, appear)| (depth, appear)));
        }
        closed
    }
}

/// What a menu `depth` menus below the first comes and goes by.
#[cfg_attr(not(feature = "iced_aw"), allow(dead_code))]
pub(crate) fn of_depth([menu, submenu]: &[Comings; 2], depth: usize) -> &Comings {
    if depth == 0 { menu } else { submenu }
}

#[cfg(test)]
mod tests;
