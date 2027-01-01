//! The focus rings of parts that hold a whole control or a whole item: a
//! slider's `slider.container`, a list's, a table's or a tree's `list.row`
//! and a side bar's `sidebar.item`. Each part that states a focus of its own
//! has that one, none too; where no part of a control states any, the
//! theme's `focus_ring` is drawn where it always was.

use gpui::{App, ElementId, Window};
use native_theme::{ListKind, ListQuery, ListVariant, ResolvedTheme, StyleQuery, WidgetState};
use native_theme::{PartStated, PartStyle};

use super::dim::Dim;
use super::interaction::Toolkit;
use super::ring_fade::RingFade;
use super::{
    FocusRing, OwnTrigger, RingHomes, ThemeSource, focus_seen, focus_state, part_ring_unmapped,
    ring_corners, states_own_focus,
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
    fn round(self, part: &PartStyle, homes: &RingHomes) -> Self {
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
/// has the focus ([`focus_seen`]): each part's own where the theme states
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

/// The ring round the row under `id`, which `query` asks for, while it is
/// the `current` one of a view that has the focus: `list.row`'s own, for a
/// key that made it current where the ring's trigger is the keyboard, not
/// for a press; none where the theme states none for it.
pub(super) fn row_ring(
    id: &ElementId,
    query: ListQuery,
    current: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<FocusRing> {
    {
        let ThemeSource::Next(r) = ThemeSource::of(cx)?;
        if ![false, true]
            .into_iter()
            .any(|by_key| row_states_focus(r, query, by_key))
        {
            return None;
        }
    }
    let seen = focus_seen((id.clone(), "row-focus-visible"), current, window, cx);
    let ring = seen.and_then(|by_key| {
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
    RingFade::of((id.clone(), "row-focus-ring"), window, cx).drawn(ring, window, cx)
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
/// (`slider.container`), for a row of a list, a table or a tree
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
            (r.list.row(focus), RingHomes::LIST_ROW),
            (r.list.row(of_table), RingHomes::LIST_ROW),
            (r.sidebar.item(focus), RingHomes::SIDEBAR_ITEM),
        ]
        .into_iter()
        .filter(|(part, _)| part.stated.contains(PartStated::FOCUS))
        .find_map(|(part, homes)| part_ring_unmapped(r, &part, homes))
    })
}
