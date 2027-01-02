//! A focus ring round a part of a control's box: an editable combo box's
//! text or its arrow (`combo_box.edit_arrow_focus`).

use gpui::{ParentElement, Styled, Window, div, px};

use super::{FOCUS_RING_INNER_SELECTOR, FOCUS_RING_SELECTOR, FocusRing, band, ring_band};

/// A part of a box, as high as the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RingPart {
    /// Whether it is the part at the box's right side, else at its left.
    pub(super) right: bool,
    /// The width of the part, or, where `rest`, of the other one.
    pub(super) wide: f32,
    /// Whether it is what the other part leaves of the box.
    pub(super) rest: bool,
}

impl FocusRing {
    /// `element` with the ring over `part` of it, as [`draw`](Self::draw)
    /// puts it round the whole: its offset counted from the part's own edges,
    /// its corners square where the two parts meet and the element's, or the
    /// ring's own, at the other side.
    pub(super) fn draw_part<E: Styled + ParentElement>(
        self,
        mut element: E,
        part: RingPart,
        window: &Window,
    ) -> E {
        let rem = window.rem_size();
        let length = |l: Option<gpui::AbsoluteLength>| {
            l.map(|l| f32::from(l.to_pixels(rem))).unwrap_or_default()
        };
        let style = element.style();
        let [top, right, bottom, left] = [
            length(style.border_widths.top),
            length(style.border_widths.right),
            length(style.border_widths.bottom),
            length(style.border_widths.left),
        ];
        let radii = [
            length(style.corner_radii.top_left),
            length(style.corner_radii.top_right),
            length(style.corner_radii.bottom_right),
            length(style.corner_radii.bottom_left),
        ];
        // Top left, top right, bottom right, bottom left.
        let round = [!part.right, part.right, part.right, !part.right];
        let held = div().absolute().top(px(-top)).bottom(px(-bottom));
        let held = match (part.right, part.rest) {
            (true, false) => held.right(px(-right)).w(px(part.wide)),
            (true, true) => held.right(px(-right)).left(px(part.wide - left)),
            (false, false) => held.left(px(-left)).w(px(part.wide)),
            (false, true) => held.left(px(-left)).right(px(part.wide - right)),
        };
        let bands = move |ring: Self| {
            let ([offset, sides], width) = ring.placed();
            let [a, b, c, d] = ring.base_corners(radii);
            let [ra, rb, rc, rd] = round;
            let corners = |grow: f32| {
                [(a, ra), (b, rb), (c, rc), (d, rd)]
                    .map(|(radius, round)| if round { radius + grow } else { 0.0 })
            };
            let look = ring_band(corners(width), width, ring.color);
            let grown = [offset + width, sides + width];
            let line = band([0.0; 4], grown, Some(FOCUS_RING_SELECTOR), &look);
            let inner = ring.inner.map(|(color, width)| {
                let look = ring_band(corners(0.0), width, color);
                let out = [offset, sides];
                band([0.0; 4], out, Some(FOCUS_RING_INNER_SELECTOR), &look)
            });
            [Some(line), inner].into_iter().flatten()
        };
        element.child(held.children(super::ring_stay::staying(self, bands)))
    }
}
