//! Which part of a control its focus ring goes round, where the theme
//! states a focus for more than one: the whole slider and its handle, a
//! view's frame and its current row.
//!
//! A part that states a focus of its own, also that it has none, is final
//! for itself: its ring lies round it by the ring's own offset. The theme's
//! `focus_ring` is drawn round the whole only where no part of the control
//! states one.

use iced_core::keyboard;
use iced_core::{Event, Padding, Rectangle};
use native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::rows::paint_ring;
use crate::focus_ring::{Focus, RingLook, Stays, rings_stay};
use crate::paint::Look;
use crate::{Mapped, RingHomes, part_ring_look};

/// A ring for a focus a pointer gave and one a key gave.
pub(crate) type Rings = (Option<RingLook>, Option<RingLook>);

/// The states [`Rings`] are read at.
const FOCUS: [WidgetState; 2] = [
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// Whether `part` says itself how it shows the focus, also that it does not.
fn states(part: &PartStyle) -> bool {
    part.stated.contains(PartStated::FOCUS)
}

/// The ring `part`, whose home is `home`, states for itself, following its
/// corners; none where it states none or nothing.
fn own_ring(
    r: &ResolvedTheme,
    part: &PartStyle,
    (homes, home): (RingHomes, &'static str),
) -> Mapped<Option<RingLook>> {
    if !states(part) {
        return Ok(None);
    }
    part_ring_look(r, part, homes, Look::of(part, home, None)?.radius())
}

/// The rings round the whole slider and round its handle of corner
/// `radius`: each part's own, `slider.container`'s and `slider.thumb`'s,
/// and where neither states a focus the theme's `focus_ring` round the
/// whole.
///
/// # Errors
///
/// As [`part_ring_look`]; [`crate::Unmapped`] at `slider.container` where
/// it states a focus and a look the painter cannot draw.
pub(crate) fn slider_rings(
    r: &ResolvedTheme,
    whole: impl Fn(WidgetState) -> PartStyle,
    thumb: impl Fn(WidgetState) -> PartStyle,
    radius: f32,
) -> Mapped<[Rings; 2]> {
    const WHOLE: (RingHomes, &str) = (RingHomes::SLIDER_CONTAINER, "slider.container");
    let at = |flags: WidgetState| -> Mapped<[Option<RingLook>; 2]> {
        let (whole, thumb) = (whole(flags), thumb(flags));
        Ok(match (states(&whole), states(&thumb)) {
            (false, false) => [part_ring_look(r, &whole, WHOLE.0, 0.0)?, None],
            (_, own) => [
                own_ring(r, &whole, WHOLE)?,
                if own {
                    part_ring_look(r, &thumb, RingHomes::SLIDER_THUMB, radius)?
                } else {
                    None
                },
            ],
        })
    };
    let [pointer, key] = FOCUS;
    let ([whole, thumb], [whole_by_key, thumb_by_key]) = (at(pointer)?, at(key)?);
    Ok([(whole, whole_by_key), (thumb, thumb_by_key)])
}

/// The ring the theme states for a view's row: round the current row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowRing {
    /// It, by the focus; none where the row states that it has none.
    pub(crate) rings: Rings,
    /// The space between the row's edge and the part the ring goes round.
    margin: Padding,
}

impl RowRing {
    /// What `row`, whose homes are `homes` and whose part `homes.1`, states
    /// of the focus, in a view whose rows lie `margin` round it; `None`
    /// where it states nothing.
    ///
    /// # Errors
    ///
    /// As [`part_ring_look`]; [`crate::Unmapped`] at the row where it states
    /// a focus and a look the painter cannot draw.
    pub(crate) fn of(
        r: &ResolvedTheme,
        row: impl Fn(WidgetState) -> PartStyle,
        homes: (RingHomes, &'static str),
        margin: Padding,
    ) -> Mapped<Option<Self>> {
        let [pointer, key] = FOCUS.map(row);
        if !states(&pointer) && !states(&key) {
            return Ok(None);
        }
        Ok(Some(Self {
            rings: (own_ring(r, &pointer, homes)?, own_ring(r, &key, homes)?),
            margin,
        }))
    }

    /// Takes in where the focus went with `event`, already answered: shown
    /// on the row a key reached, `moved`, as on the one the focus came to by
    /// a key, and no more once a press chose a row, `pressed`.
    pub(crate) fn reached(focus: &mut Focus, event: &Event, pressed: bool, moved: bool) {
        if pressed {
            focus.keyless();
        } else if moved
            && focus.field
            && matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }))
        {
            focus.by_key = true;
        }
    }

    /// The row the ring `focus` shows lies round: `current`, the view's
    /// current one; while the ring is on its way out `last`, the one it was
    /// last shown on.
    pub(crate) fn row(
        &self,
        focus: &Focus,
        current: Option<usize>,
        last: Option<usize>,
    ) -> Option<usize> {
        let (pointer, key) = self.rings;
        if focus.held(pointer, key).is_some() {
            current
        } else {
            last
        }
    }

    /// Draws the ring `focus` shows round the row at `row`, over the view
    /// at `view`, which cuts it, and not where the row lies out of the view.
    pub(crate) fn paint<Renderer: iced_core::Renderer>(
        &self,
        renderer: &mut Renderer,
        focus: &Focus,
        (row, view): (Rectangle, Rectangle),
    ) {
        if row.intersection(&view).is_some() {
            paint_ring(renderer, focus, self.rings, row.shrink(self.margin), view);
        }
    }
}

/// The rings round a view's frame, `container` of corner `radius`, whose
/// homes are `homes`: its own where it states a focus; none where `row`, its
/// rows' ring, is where the theme shows it; else the theme's `focus_ring`.
///
/// # Errors
///
/// As [`part_ring_look`].
pub(crate) fn view_rings(
    r: &ResolvedTheme,
    container: impl Fn(WidgetState) -> PartStyle,
    (homes, radius): (RingHomes, f32),
    row: Option<&RowRing>,
) -> Mapped<Rings> {
    let [pointer, key] = FOCUS.map(|flags| {
        let part = container(flags);
        if row.is_some() && !states(&part) {
            return Ok(None);
        }
        part_ring_look(r, &part, homes, radius)
    });
    Ok((pointer?, key?))
}

/// How long the rings of a view whose frame's are `ring` and whose rows'
/// `row` stay, and how they come and go.
pub(crate) fn view_stays(ring: Rings, row: Option<&RowRing>) -> [Stays; 2] {
    [
        rings_stay(ring),
        rings_stay(row.map_or((None, None), |row| row.rings)),
    ]
}

#[cfg(test)]
mod tests;
