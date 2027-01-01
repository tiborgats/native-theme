//! A dialog's buttons each as wide as its part of the row: in equal shares of
//! it (`dialog.button_row_shares` `Equal`), or in a column, each the row's
//! whole width (`dialog.button_row_most`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Length, Pixels, Style, Window, point, px, size,
};
use gpui_base::LayoutDirection;

/// How [`Shares`] stands its buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stand {
    /// In one row of at least this many equal shares, the buttons in the
    /// trailing ones; where `stacks`, in a column as soon as one of them
    /// needs more than its share.
    Row { least: u32, stacks: bool },
    /// In a column.
    Column,
}

/// A button's place from the leading end and the top of them all, and its
/// size: `[x, y, width, height]`.
type Place = [f32; 4];

/// What the buttons need and how they stand, without their elements.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plan {
    /// Each button's own width and height, in the row's order.
    pub(super) own: Vec<[f32; 2]>,
    /// The buttons of a column from its top down, by their places in the
    /// row's order.
    pub(super) column: Vec<usize>,
    pub(super) stand: Stand,
    /// Between two buttons beside each other, and two above each other.
    pub(super) gaps: [f32; 2],
}

impl Plan {
    /// How wide the widest button is in itself.
    fn widest(&self) -> f32 {
        self.own.iter().fold(0.0, |most: f32, [w, _]| most.max(*w))
    }

    /// How many shares a row of them has.
    fn shares(&self, least: u32) -> f32 {
        (self.own.len() as f32).max(least as f32).max(1.0)
    }

    /// The width they take where nothing bounds them: each share as wide as
    /// the widest button.
    pub(super) fn natural(&self) -> f32 {
        match self.stand {
            Stand::Row { least, .. } => {
                let shares = self.shares(least);
                shares * self.widest() + (shares - 1.0) * self.gaps[0]
            }
            Stand::Column => self.widest(),
        }
    }

    /// Each button's place in a footer `width` wide, by its number in the
    /// row's order and in the order the keys go through them, and how high
    /// they are together.
    pub(super) fn places(&self, width: f32) -> (Vec<(usize, Place)>, f32) {
        if let Stand::Row { least, stacks } = self.stand {
            let [gap, _] = self.gaps;
            let shares = self.shares(least);
            let share = ((width - gap * (shares - 1.0)) / shares).max(0.0);
            // Half a logical pixel for the boxes' own device pixels.
            if !(stacks && self.widest() > share + 0.5) {
                let empty = shares - self.own.len() as f32;
                let high = self.own.iter().fold(0.0, |most: f32, [_, h]| most.max(*h));
                let places = self.own.iter().enumerate().map(|(at, [_, h])| {
                    let x = (empty + at as f32) * (share + gap);
                    (at, [x, (high - h) / 2.0, share, *h])
                });
                return (places.collect(), high);
            }
        }
        let [_, gap] = self.gaps;
        let mut places = Vec::with_capacity(self.own.len());
        let mut end: f32 = 0.0;
        for &at in &self.column {
            let Some([_, h]) = self.own.get(at).copied() else {
                continue;
            };
            let y = if places.is_empty() { 0.0 } else { end + gap };
            places.push((at, [0.0, y, width, h]));
            end = y + h;
        }
        (places, end)
    }
}

/// The buttons, drawn where their [`Plan`] puts them in the room their
/// footer leaves them.
pub(super) struct Shares {
    buttons: Vec<AnyElement>,
    column: Vec<usize>,
    stand: Stand,
    gaps: [f32; 2],
}

impl Shares {
    /// `buttons` in the row's order, standing as `stand` says; a column has
    /// them by `column`, their places in that order from the top down. The
    /// `gaps` are those of [`Plan`].
    pub(super) fn new(
        buttons: Vec<AnyElement>,
        column: Vec<usize>,
        stand: Stand,
        gaps: [f32; 2],
    ) -> Self {
        Self {
            buttons,
            column,
            stand,
            gaps,
        }
    }
}

impl IntoElement for Shares {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Shares {
    type RequestLayoutState = Rc<Plan>;
    /// The buttons in the order they are painted, which the Tab key follows.
    type PrepaintState = Vec<usize>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let room = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let mut own = Vec::with_capacity(self.buttons.len());
        for button in &mut self.buttons {
            let laid = button.layout_as_root(room, window, cx);
            own.push([f32::from(laid.width), f32::from(laid.height)]);
        }
        let plan = Rc::new(Plan {
            own,
            column: self.column.clone(),
            stand: self.stand,
            gaps: self.gaps,
        });
        let style = Style {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            min_size: size(px(0.0).into(), Length::Auto),
            ..Style::default()
        };
        let measured = plan.clone();
        let id = window.request_measured_layout(style, move |known, room, _, _| {
            let natural = measured.natural();
            let width = match (known.width, room.width) {
                (Some(width), _) => f32::from(width),
                (None, AvailableSpace::Definite(room)) => natural.min(f32::from(room)),
                _ => natural,
            };
            let (_, high) = measured.places(width);
            size(px(width), known.height.unwrap_or(px(high)))
        });
        (id, plan)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        plan: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let scale = window.scale_factor();
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Each edge on a device pixel, so that the gaps stay between them.
        let on_pixel = |v: f32| {
            if scale > 0.0 {
                (v * scale).round() / scale
            } else {
                v
            }
        };
        let (left, top) = (f32::from(bounds.left()), f32::from(bounds.top()));
        let width = f32::from(bounds.size.width);
        let (places, _) = plan.places(width);
        let mut order = Vec::with_capacity(places.len());
        for (at, [x, y, w, h]) in places {
            let Some(button) = self.buttons.get_mut(at) else {
                continue;
            };
            let x = if rtl { width - x - w } else { x };
            let (start, end) = (on_pixel(left + x), on_pixel(left + x + w));
            let room = size(
                AvailableSpace::Definite(px((end - start).max(0.0))),
                AvailableSpace::Definite(px(h)),
            );
            let origin = point(px(start), px(on_pixel(top + y)));
            button.prepaint_as_root(origin, room, window, cx);
            order.push(at);
        }
        order
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        order: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for at in order.iter() {
            if let Some(button) = self.buttons.get_mut(*at) {
                button.paint(window, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(own: &[[f32; 2]], stand: Stand) -> Plan {
        Plan {
            own: own.to_vec(),
            column: (0..own.len()).rev().collect(),
            stand,
            gaps: [12.0, 6.0],
        }
    }

    /// Two buttons of 50 and 70 in a row 252 wide, 12 apart, are 120 each;
    /// one alone of at least two shares has the trailing half, of one the
    /// whole row.
    #[test]
    fn a_row_is_divided_into_equal_shares() {
        let row = |least| Stand::Row {
            least,
            stacks: false,
        };
        let two = plan(&[[50.0, 44.0], [70.0, 44.0]], row(1));
        assert_eq!(
            two.places(252.0),
            (
                vec![(0, [0.0, 0.0, 120.0, 44.0]), (1, [132.0, 0.0, 120.0, 44.0])],
                44.0
            )
        );
        assert_eq!(two.natural(), 152.0);
        let lone = |least| plan(&[[50.0, 44.0]], row(least)).places(252.0).0;
        assert_eq!(lone(2), vec![(0, [132.0, 0.0, 120.0, 44.0])]);
        assert_eq!(lone(1), vec![(0, [0.0, 0.0, 252.0, 44.0])]);
    }

    /// A button that needs more than its share makes the column where the
    /// theme says the row stacks, and is cut to its share where it does not.
    #[test]
    fn a_share_too_narrow_makes_a_column_where_the_row_stacks() {
        let own = [[50.0, 44.0], [130.0, 44.0]];
        let stand = |stacks| Stand::Row { least: 2, stacks };
        let column = plan(&own, stand(true));
        assert_eq!(
            column.places(252.0),
            (
                vec![(1, [0.0, 0.0, 252.0, 44.0]), (0, [0.0, 50.0, 252.0, 44.0])],
                94.0
            )
        );
        assert_eq!(column.places(272.0).1, 44.0, "130 is its share of 272");
        let (cut, _) = plan(&own, stand(false)).places(252.0);
        assert_eq!(cut.last(), Some(&(1, [132.0, 0.0, 120.0, 44.0])));
    }
}
