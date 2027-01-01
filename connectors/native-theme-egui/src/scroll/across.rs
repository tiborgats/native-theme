//! How wide a bar laid over the content and its handle are, at rest and under the pointer, and
//! where the handle lies across the bar: `scrollbar.track`'s and `scrollbar.thumb`'s least size
//! in the bar's state. egui draws such a bar's groove and handle in one width, which goes from
//! one to another under the pointer.

use egui::{Rect, Ui};
use native_theme::{Orientation, PartStyle, ResolvedTheme, StyleQuery, WidgetState};

use super::{Bar, THUMB_TRANSITION_HOME};
use crate::convert::clamp_length;
use crate::fades::Blend;
use crate::{Motion, fade};

/// The state a bar and its handle are widest in: the pointer on the handle.
const WIDENED: WidgetState = WidgetState::HOVER.union(WidgetState::HOVER_WITHIN);

/// A bar across, its widths in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Across {
    /// The bar, from the view's edge.
    pub bar: f32,
    pub handle: f32,
    /// Between the handle and the view's edge.
    pub outer: f32,
    /// Whether the pointer is on the bar or holds it, 1 or 0, and between them on the way.
    pub near: f32,
}

/// Each part of the way, no width below 0 where a curve overshoots.
impl Blend for Across {
    fn part_way(&self, to: &Self, t: f32) -> Self {
        let width = |from: f32, to: f32| from.part_way(&to, t).max(0.0);
        Self {
            bar: width(self.bar, to.bar),
            handle: width(self.handle, to.handle),
            outer: width(self.outer, to.outer),
            near: self.near.part_way(&to.near, t).clamp(0.0, 1.0),
        }
    }
}

impl Across {
    /// A bar that scrolls along `orientation` in `state`, the handle no wider than it; `None`
    /// where the theme states not both widths. The handle is in the middle of a bar that widens
    /// with it (adwaita's: 3 in 11 at rest, 8 in 24 under the pointer); in one as wide in both
    /// states it is as far from the view's edge as the widened handle, which is in the middle
    /// (windows-11's 2 and 6 in 12, both 3 from it).
    fn of(orientation: Orientation, r: &ResolvedTheme, state: WidgetState) -> Option<Self> {
        let width = |part: PartStyle| {
            let [width, height] = part.min_size;
            let across = if orientation == Orientation::Vertical {
                width
            } else {
                height
            };
            across.filter(|w| w.is_finite()).map(clamp_length)
        };
        let at = |state| {
            let query = StyleQuery::new(state).orientation(orientation);
            let own = width(r.scrollbar.track(query))?;
            let handle = width(r.scrollbar.thumb(query))?;
            Some((own, handle.min(own)))
        };
        let (own, handle) = at(state)?;
        let (widened, wide) = at(WIDENED)?;
        let centred = if own == widened {
            wide.max(handle)
        } else {
            handle
        };
        Some(Self {
            bar: own,
            handle,
            outer: 0.5 * (own - centred),
            near: if state.contains(WidgetState::HOVER_WITHIN) {
                1.0
            } else {
                0.0
            },
        })
    }

    /// The widest the theme states either bar, away from the pointer and under it: egui has one
    /// width for both. `None` where it states not both widths of one of them.
    pub(super) fn widest(r: &ResolvedTheme) -> Option<f32> {
        let held = WIDENED | WidgetState::PRESSED;
        let mut widest = 0.0_f32;
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            for state in [WidgetState::NONE, WidgetState::HOVER_WITHIN, WIDENED, held] {
                widest = widest.max(Self::of(orientation, r, state)?.bar);
            }
        }
        Some(widest)
    }

    /// `bar`'s state in this pass and how it is drawn across, `handle` egui's rectangle of its
    /// handle; `None` where the theme states not both widths. The pointer is on the bar where it
    /// is on what the last pass drew of it, where egui takes a press too ([`Bar::sensed_in`]), so
    /// a bar that widens under it stays. The widths
    /// change as the handle does, by its transition, at once where it states its fades, none of
    /// which names a width; where it states neither, over the style's `animation_time`, as
    /// egui's own bar widens.
    pub(super) fn shown(
        bar: &Bar,
        ui: &Ui,
        r: &ResolvedTheme,
        handle: Rect,
        focused: bool,
    ) -> Option<(WidgetState, Self)> {
        let rest = Self::of(bar.orientation, r, WidgetState::NONE)?;
        let key = bar.id.with("native_theme_scroll_across");
        let last = ui.data(|data| data.get_temp::<Self>(key)).unwrap_or(rest);
        let on = last.handle_of(bar, ui, handle);
        let whole = bar.senses(last.groove_of(bar, ui, bar.strip));
        let state = bar.state(ui, on, whole, focused);
        let goes = Self::of(bar.orientation, r, state)?;
        let ctx = ui.ctx();
        let part = r.scrollbar.thumb(bar.query(state));
        let fades = part.stated_fades().is_some();
        let shown = if fades || part.transition.is_some() {
            let motion = Motion::of(r, part.transition, THUMB_TRANSITION_HOME);
            let motion = motion.ok().flatten().filter(|_| !fades);
            fade(ctx, key.with("fade"), goes, motion)
        } else {
            let time = ui.style().animation_time;
            let go =
                |what: &str, value: f32| ctx.animate_value_with_time(key.with(what), value, time);
            Self {
                bar: go("bar", goes.bar),
                handle: go("handle", goes.handle),
                outer: go("outer", goes.outer),
                near: go("near", goes.near),
            }
        };
        ui.data_mut(|data| data.insert_temp(key, shown));
        Some((state, shown))
    }

    /// The whole bar, as long as `along`.
    pub(super) fn groove_of(&self, bar: &Bar, ui: &Ui, along: Rect) -> Rect {
        bar.from_edge(ui, along, 0.0, self.bar)
    }

    /// The handle, as long as `along` and where that is.
    pub(super) fn handle_of(&self, bar: &Bar, ui: &Ui, along: Rect) -> Rect {
        bar.from_edge(ui, along, self.outer, self.handle)
    }
}
