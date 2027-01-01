//! A part drawn off the place its element takes: a tab's and a segment's
//! `margin` is paint alone, the distance of the drawn box from the sides of
//! the place, below zero where it reaches over its neighbours
//! (native-theme `TabWidget::tab`, `SegmentedControlWidget::segment`).

use gpui::{Bounds, Pixels};
use native_theme::PartStyle;

use super::{Look, Looks, PartFrame, from_sides, sides_of};
use crate::{Mapped, Unmapped};

/// How far inside each side of its place, top, right, bottom, left, `part`'s
/// box is drawn, `None` where one is no finite number.
pub(crate) fn margin_of(part: &PartStyle) -> Option<[f32; 4]> {
    let margin = &part.margin;
    let sides = [margin.top, margin.right, margin.bottom, margin.left];
    sides.iter().all(|side| side.is_finite()).then_some(sides)
}

/// `place` less `margin` on each side, no smaller than nothing.
pub(crate) fn drawn_box(
    place: Bounds<Pixels>,
    [top, right, bottom, left]: [f32; 4],
) -> Bounds<Pixels> {
    let [l, t, r, b] = sides_of(place);
    let (l, t) = (l + left, t + top);
    from_sides(l, t, (r - right).max(l), (b - bottom).max(t))
}

impl PartFrame {
    /// Draws each look off the frame's place by the margin its part states;
    /// what the frame holds, and where it answers the pointer, stay.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at the part's home where a margin is not finite.
    pub(crate) fn off_its_place(mut self) -> Mapped<Self> {
        let looks: Vec<&Look> = match &self.looks {
            Looks::One(look) => vec![look],
            Looks::Three {
                rest,
                hovered,
                pressed,
                ..
            } => vec![rest, hovered, pressed],
        };
        if let Some(look) = looks.into_iter().find(|look| look.margin.is_none()) {
            return Err(Unmapped(look.home));
        }
        self.off_place = true;
        Ok(self)
    }
}

impl Look {
    /// The margin on its way from `self` to `to`, `t` of it passed; where
    /// one of the two draws neither a fill nor a line, the other's, so a fill
    /// that comes or goes stays in its place.
    pub(super) fn margin_towards(&self, to: &Self, t: f32) -> Option<[f32; 4]> {
        let draws = |look: &Self| {
            look.fill.is_some_and(|fill| fill.a > 0.0) || look.sides.iter().any(Option::is_some)
        };
        match (self.margin, to.margin) {
            (from, _) if !draws(to) => from,
            (Some([a, b, c, d]), Some([top, right, bottom, left])) if draws(self) => {
                let mixed = |from: f32, to: f32| from + (to - from) * t;
                Some([
                    mixed(a, top),
                    mixed(b, right),
                    mixed(c, bottom),
                    mixed(d, left),
                ])
            }
            (_, to) => to,
        }
    }
}
