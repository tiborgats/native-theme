//! A dialog's buttons each as wide as its part of the row: in equal shares of
//! it (`dialog.button_row_shares` `Equal`), or in a column, each the row's
//! whole width (`dialog.button_row_max`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Length, Pixels, Style, Window, point, px, size,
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
    /// The button, by its place in the row's order, with a gap of its own
    /// above it in a column, and that gap.
    pub(super) apart: Option<(usize, f32)>,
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

    /// How wide each button of a row is, `share` the width of one share and
    /// `room` what the row leaves all of them: its share, or what it needs
    /// where that is more, those after it then sharing what is left
    /// (windows-rows.md W-39); one before it gives way as far as its own
    /// need lets it. Where they need more than the room together, each has
    /// the same part of it.
    fn widths(&self, share: f32, mut room: f32) -> Vec<f32> {
        let count = self.own.len() as f32;
        let mut needed: f32 = self.own.iter().map(|[w, _]| w).sum();
        if needed > room {
            return vec![(room / count).max(0.0); self.own.len()];
        }
        let (mut rest, mut left) = (share * count, count);
        let each = self.own.iter().map(|[own, _]| {
            needed -= own;
            let width = (rest / left).min(room - needed).max(*own);
            rest = (rest - width).max(0.0);
            left -= 1.0;
            room -= width;
            width
        });
        each.collect()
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
                let gaps = gap * (self.own.len() as f32 - 1.0).max(0.0);
                let widths = self.widths(share, width - gaps);
                let taken: f32 = widths.iter().sum();
                let high = self.own.iter().fold(0.0, |most: f32, [_, h]| most.max(*h));
                let mut x = (width - gaps - taken).max(0.0);
                let each = self.own.iter().zip(widths).enumerate();
                let places = each.map(|(at, ([_, h], w))| {
                    let start = x;
                    x += w + gap;
                    (at, [start, (high - h) / 2.0, w, *h])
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
            let gap = match self.apart {
                _ if places.is_empty() => 0.0,
                Some((apart, own)) if apart == at => own,
                _ => gap,
            };
            let y = end + gap;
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
    apart: Option<(usize, f32)>,
}

impl Shares {
    /// `buttons` in the row's order, standing as `stand` says; a column has
    /// them by `column`, their places in that order from the top down. The
    /// `gaps` and the one `apart` are those of [`Plan`].
    pub(super) fn new(
        buttons: Vec<AnyElement>,
        column: Vec<usize>,
        stand: Stand,
        (gaps, apart): ([f32; 2], Option<(usize, f32)>),
    ) -> Self {
        Self {
            buttons,
            column,
            stand,
            gaps,
            apart,
        }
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
            apart: self.apart,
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
            apart: None,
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

    /// WinUI's three buttons in a row of 270, 8 apart (windows-rows.md
    /// W-39): the shares are 84.67, the second needs 89 and has it, and the
    /// third has the 80.33 left: 85, 89 and 80 drawn. Divided alone each is
    /// 84.67, its label cut.
    #[test]
    fn a_button_that_needs_more_than_its_share_has_it() {
        let row = Stand::Row {
            least: 1,
            stacks: false,
        };
        let three = Plan {
            gaps: [8.0, 8.0],
            ..plan(&[[79.0, 32.0], [89.0, 32.0], [64.0, 32.0]], row)
        };
        let (places, _) = three.places(270.0);
        let widths: Vec<f32> = places.iter().map(|(_, [_, _, w, _])| w.round()).collect();
        assert_eq!(widths, [85.0, 89.0, 80.0]);
        let ends: Vec<f32> = places.iter().map(|(_, [x, _, w, _])| x + w).collect();
        assert!((ends[2] - 270.0).abs() < 0.01, "{ends:?}");
        assert!((ends[0] + 8.0 - places[1].1[0]).abs() < 0.01, "{places:?}");

        // A lone one of two shares of 131 grows into the empty one.
        let lone = Plan {
            own: vec![[200.0, 32.0]],
            stand: Stand::Row {
                least: 2,
                stacks: false,
            },
            ..three
        };
        assert_eq!(lone.places(270.0).0, [(0, [70.0, 0.0, 200.0, 32.0])]);
    }

    /// A button that needs more than its share makes the column where the
    /// theme says the row stacks; where it does not, one before it gives way,
    /// and two that need more than the whole row have half of it each.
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
        let row = |own: &[[f32; 2]]| plan(own, stand(false)).places(252.0).0;
        let two = |[a, b]: [f32; 2]| vec![(0, [0.0, 0.0, a, 44.0]), (1, [a + 12.0, 0.0, b, 44.0])];
        assert_eq!(row(&own), two([110.0, 130.0]));
        assert_eq!(row(&[[150.0, 44.0], [130.0, 44.0]]), two([120.0, 120.0]));
    }
}
