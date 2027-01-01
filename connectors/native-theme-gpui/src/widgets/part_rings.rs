//! The focus rings of parts that hold a whole control or a whole item: a
//! slider's `slider.container`, a switch's `switch.container`, a list's, a table's or a tree's `list.row`
//! and a side bar's `sidebar.item`. Each part that states a focus of its own
//! has that one, none too; where no part of a control states any, the
//! theme's `focus_ring` is drawn where it always was.

use std::time::Instant;

use gpui::{App, ElementId, Window};
use native_theme::{ListKind, ListQuery, ListVariant, ResolvedTheme, StyleQuery, WidgetState};
use native_theme::{PartStated, PartStyle};

use super::dim::Dim;
use super::interaction::Toolkit;
use super::ring_fade::RingFade;
use super::{
    FocusRing, OwnTrigger, RingHomes, ThemeSource, focus_state, gives_back_by_no_key,
    part_ring_unmapped, ring_corners, states_own_focus,
};
use crate::Unmapped;

impl RingHomes {
    /// The theme-drawn slider's own round the whole control,
    /// `slider.container`.
    pub const SLIDER_CONTAINER: Self = Self {
        kind: "slider.container(FOCUSED).focus.kind",
        stroke: "slider.container(FOCUSED).focus.stroke.color",
        inner_stroke: "slider.container(FOCUSED).focus.inner_stroke.color",
        corners: "slider.container(FOCUSED).focus.corners",
        offset: "slider.container(FOCUSED).focus.offset",
    };
    /// The theme-drawn switch's own round its track and its label,
    /// `switch.container`.
    pub const SWITCH_CONTAINER: Self = Self {
        kind: "switch.container(FOCUSED).focus.kind",
        stroke: "switch.container(FOCUSED).focus.stroke.color",
        inner_stroke: "switch.container(FOCUSED).focus.inner_stroke.color",
        corners: "switch.container(FOCUSED).focus.corners",
        offset: "switch.container(FOCUSED).focus.offset",
    };
    /// The current row's own in a list, a table or a tree, `list.row`.
    pub const LIST_ROW: Self = Self {
        kind: "list.row(FOCUSED).focus.kind",
        stroke: "list.row(FOCUSED).focus.stroke.color",
        inner_stroke: "list.row(FOCUSED).focus.inner_stroke.color",
        corners: "list.row(FOCUSED).focus.corners",
        offset: "list.row(FOCUSED).focus.offset",
    };
    /// The current item's own in a [`Sidebar`](super::Sidebar),
    /// `sidebar.item`.
    pub const SIDEBAR_ITEM: Self = Self {
        kind: "sidebar.item(FOCUSED).focus.kind",
        stroke: "sidebar.item(FOCUSED).focus.stroke.color",
        inner_stroke: "sidebar.item(FOCUSED).focus.inner_stroke.color",
        corners: "sidebar.item(FOCUSED).focus.corners",
        offset: "sidebar.item(FOCUSED).focus.offset",
    };
}

impl FocusRing {
    /// The ring round `part`, drawn on an element that is not rounded as the
    /// part is: one that states no corners follows the part's, moved out by
    /// its offset (native-theme `FocusIndicator::corners`).
    pub(super) fn round(self, part: &PartStyle, homes: &RingHomes) -> Self {
        if self.corners.is_some() || !part.stated.contains(PartStated::CORNERS) {
            return self;
        }
        let corners = ring_corners(&part.corners, homes.corners)
            .ok()
            .map(|radii| radii.map(|radius| radius + self.offset));
        Self { corners, ..self }
    }
}

/// The rings a slider under `id` draws, round its end thumb and round the
/// whole control, at `state` and laid out as `layout` says, `seen` how it
/// has the focus ([`super::focus_seen`]): each part's own where the theme states
/// one, and the theme's `focus_ring` round the thumb where it states a focus
/// for neither.
pub(super) fn slider_rings(
    id: &ElementId,
    (state, layout): (WidgetState, StyleQuery),
    seen: Option<bool>,
    window: &mut Window,
    cx: &mut App,
) -> [Option<FocusRing>; 2] {
    let thumb = move |r: &ResolvedTheme, focus: WidgetState| r.slider.thumb(focus | state);
    let whole =
        move |r: &ResolvedTheme, focus: WidgetState| r.slider.container(layout.with_state(focus));
    let rings = seen.and_then(|by_key| {
        let theme = ThemeSource::of(cx)?;
        let ThemeSource::Next(r) = theme;
        let held = states_own_focus(r, by_key, whole);
        let own = OwnTrigger::AnyFocus;
        let on_thumb = (!held || states_own_focus(r, by_key, thumb))
            .then(|| theme.ring(by_key, own, thumb, RingHomes::SLIDER))
            .flatten();
        let homes = RingHomes::SLIDER_CONTAINER;
        let on_whole = held
            .then(|| theme.ring(by_key, own, whole, homes))
            .flatten()
            .map(|ring| ring.round(&whole(r, focus_state(by_key)), &homes));
        Some([on_thumb, on_whole])
    });
    let [thumb, whole] = rings.unwrap_or_default();
    [
        RingFade::of((id.clone(), "focus-ring"), window, cx).drawn(thumb, window, cx),
        RingFade::of((id.clone(), "whole-focus-ring"), window, cx).drawn(whole, window, cx),
    ]
}

/// Whether the theme states a focus of its own, none too, for the row
/// `query` asks for, the focus `by_key` or not.
fn row_states_focus(r: &ResolvedTheme, query: ListQuery, by_key: bool) -> bool {
    states_own_focus(r, by_key, |r, focus| r.list.row(query.with_state(focus)))
}

/// Whether the current row of a view shows the view's focus as a key's,
/// kept with the view: its rows are drawn anew as they scroll in. A key that
/// moved the current row or brought the focus sets it, a press on any row
/// clears it, and so does a window made active again, where the theme gives
/// the focus back as no key's ([`regained`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct RowFocus {
    /// Whether the view had the focus when it was last drawn, in a window in
    /// the background too.
    holds: bool,
    by_key: bool,
    /// The row that shows the focus and whether as a key's, since when.
    came: Option<((usize, bool), Instant)>,
}

impl RowFocus {
    /// Whether the view had the focus when it was last drawn.
    pub(super) fn holds(self) -> bool {
        self.holds
    }

    /// The view drawn, `holds` whether it has the focus, `keyboard` whether
    /// the window's last input was a key, which then brought a focus that
    /// has just come.
    pub(super) fn seen(&mut self, holds: bool, keyboard: bool) {
        if !holds {
            self.by_key = false;
        } else if !self.holds {
            self.by_key = keyboard;
        }
        self.holds = holds;
    }

    /// The view is about to draw its rows at `now`, `row` the one that shows
    /// its focus, `None` without one.
    pub(super) fn stands(&mut self, row: Option<usize>, now: Instant) {
        let at = row.map(|row| (row, self.by_key));
        if self.came.map(|(at, _)| at) != at {
            self.came = at.map(|at| (at, now));
        }
    }

    /// What the row that shows the focus is drawn by: whether as a key's,
    /// and since when.
    pub(super) fn shows(self) -> (bool, Option<Instant>) {
        (self.by_key, self.came.map(|(_, since)| since))
    }

    /// The current row moved, `by_key` or not.
    pub(super) fn moved(&mut self, by_key: bool) {
        self.by_key = by_key;
    }

    /// The focus shows as no key's from now on: whether it did as one, and
    /// the view is to be drawn again.
    pub(super) fn cleared(&mut self) -> bool {
        std::mem::take(&mut self.by_key)
    }
}

/// `gone` told each time the window gives a view's focus back as no key's
/// ([`super::regained_focus_by_no_key`]), as long as what asks by `id` is
/// drawn.
pub(super) fn regained(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    gone: impl Fn(&mut App) + 'static,
) {
    window.use_keyed_state(id, cx, move |window, cx| {
        cx.observe_window_activation(window, move |_, window, cx| {
            if gives_back_by_no_key(window, cx) {
                gone(cx);
            }
        })
    });
}

/// Whether the theme states a focus of its own, none too, for the row
/// `query` asks for, however the focus came.
pub(super) fn row_has_ring(query: ListQuery, cx: &App) -> bool {
    ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
        [false, true]
            .into_iter()
            .any(|by_key| row_states_focus(r, query, by_key))
    })
}

/// The ring round the row under `id`, which `query` asks for, `seen` whether
/// a key moved or brought the focus of a view whose current row it is, and
/// since when it shows it, where the view keeps that
/// ([`RowFocus::shows`]), and `None` on every other row and without the
/// focus: `list.row`'s own, for a key's focus where the ring's trigger is
/// the keyboard, not for a press's; none where the theme states none for it.
/// A row that scrolled out and in again is drawn anew, its ring as far on
/// its way as if it had stayed.
pub(super) fn row_ring(
    id: &ElementId,
    query: ListQuery,
    seen: Option<(bool, Option<Instant>)>,
    window: &mut Window,
    cx: &mut App,
) -> Option<FocusRing> {
    if !row_has_ring(query, cx) {
        return None;
    }
    let ring = seen.and_then(|(by_key, _)| {
        let theme = ThemeSource::of(cx)?;
        let ThemeSource::Next(r) = theme;
        if !row_states_focus(r, query, by_key) {
            return None;
        }
        // At the state asked alone: a disabled row is asked without
        // `DISABLED` too.
        let row = move |r: &ResolvedTheme, state: WidgetState| r.list.row(query.state(state));
        let homes = RingHomes::LIST_ROW;
        let at = (query.state, Dim::of(r));
        let ring = theme.ring_at(by_key, OwnTrigger::KeyboardOnly, at, row, homes)?;
        Some(ring.round(&row(r, focus_state(by_key) | query.state), &homes))
    });
    let came = seen.filter(|_| ring.is_some()).and_then(|(_, since)| since);
    RingFade::of_since((id.clone(), "row-focus-ring"), came, window, cx).drawn(ring, window, cx)
}

/// Whether a list's, a table's or a tree's rows show the focus of their view
/// themselves ([`row_ring`]), the focus `by_key` or not: the theme states
/// one for `list.row`, and a `list.interaction` by which a view knows its
/// current row.
pub(super) fn rows_show_focus(r: &ResolvedTheme, by_key: bool) -> bool {
    Toolkit::list(r).is_some() && row_states_focus(r, ListQuery::new(WidgetState::NONE), by_key)
}

/// The ring round a side bar's current item at `state` once a key moved it:
/// `sidebar.item`'s own where the theme states one, none too; else the one
/// of `sidebar.container`, its homes `container`, or the theme's
/// `focus_ring` where that states none of its own either.
pub(super) fn item_ring(
    theme: ThemeSource<'_>,
    state: WidgetState,
    container: RingHomes,
) -> Option<FocusRing> {
    let ThemeSource::Next(r) = theme;
    let item = move |r: &ResolvedTheme, focus: WidgetState| r.sidebar.item(focus | state);
    let own = OwnTrigger::KeyboardOnly;
    if states_own_focus(r, true, item) {
        let homes = RingHomes::SIDEBAR_ITEM;
        let ring = theme.ring(true, own, item, homes)?;
        return Some(ring.round(&item(r, focus_state(true)), &homes));
    }
    theme.ring(true, own, |r, focus| r.sidebar.container(focus), container)
}

/// Where the theme states a focus indicator for a whole slider
/// (`slider.container`) or a whole switch (`switch.container`), for a row of a list, a table or a tree
/// (`list.row`), or for a side bar's item (`sidebar.item`) that the
/// theme-drawn controls cannot draw, its home; `None` where they draw it, or
/// the theme states none there.
#[must_use]
pub fn part_rings_unmapped(r: &ResolvedTheme) -> Option<Unmapped> {
    [false, true].into_iter().find_map(|by_key| {
        let focus = focus_state(by_key);
        let of_table = ListQuery::new(focus).variant(ListKind {
            variant: ListVariant::Table,
            alternate: false,
        });
        [
            (r.slider.container(focus), RingHomes::SLIDER_CONTAINER),
            (r.switch.container(focus), RingHomes::SWITCH_CONTAINER),
            (r.list.row(focus), RingHomes::LIST_ROW),
            (r.list.row(of_table), RingHomes::LIST_ROW),
            (r.sidebar.item(focus), RingHomes::SIDEBAR_ITEM),
        ]
        .into_iter()
        .filter(|(part, _)| part.stated.contains(PartStated::FOCUS))
        .find_map(|(part, homes)| part_ring_unmapped(r, &part, homes))
    })
}
