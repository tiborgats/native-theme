//! The mark of an open list's chosen row: `combo_box.item_check` where
//! `combo_box.item_check_placement` puts it.

use iced_core::{Color, Padding, Point, Rectangle, svg};
use native_theme::{ResolvedTheme, RowCheckPlacement, WidgetState};

use super::ROW;
use crate::widgets::mark::{MarkPaint, Turn, Written, as_check_box};
use crate::{Mapped, Unmapped};

/// How the chosen row's mark looks and where it lies.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckLook {
    /// `marks.check` at `combo_box.item_check`'s size and stroke width, the
    /// check box's mark's where it states none; `None` where the theme
    /// states no shape this crate draws.
    mark: Option<Written>,
    /// By [`ROW`]'s index, the row chosen.
    paints: [MarkPaint; 3],
    place: RowCheckPlacement,
}

impl CheckLook {
    /// `None` where `r` states no place, and no row has a mark.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] at a place this crate does not know or one that is not
    /// of lengths of 0 or more.
    pub(super) fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let c = &r.combo_box;
        let Some(place) = c.item_check_placement else {
            return Ok(None);
        };
        let length = |value: f32| value.is_finite() && value >= 0.0;
        match place {
            RowCheckPlacement::Leading { inset, room } if length(inset) && length(room) => {}
            RowCheckPlacement::Trailing => {}
            _ => return Err(Unmapped("combo_box.item_check_placement")),
        }
        let style = |state: WidgetState| c.item_check(state | WidgetState::SELECTED);
        Ok(Some(Self {
            mark: (r.marks.check.as_ref()).and_then(|shape| {
                let style = as_check_box(r, &style(WidgetState::NONE));
                Written::of(shape, &style, Turn::Down).ok()
            }),
            paints: ROW.map(|state| MarkPaint::of(&style(state))),
            place,
        }))
    }

    /// `pad`, the room round a row's content, with what the mark takes of
    /// it: the column before every row's, or the mark after the `chosen`
    /// one's.
    pub(super) fn beside(&self, pad: Padding, chosen: bool, rtl: bool) -> Padding {
        let (room, at_left) = match (self.place, &self.mark) {
            (RowCheckPlacement::Leading { room, .. }, _) => (room, !rtl),
            (RowCheckPlacement::Trailing, Some(mark)) if chosen => (mark.size, rtl),
            _ => return pad,
        };
        if at_left {
            Padding {
                left: pad.left + room,
                ..pad
            }
        } else {
            Padding {
                right: pad.right + room,
                ..pad
            }
        }
    }

    /// Draws the mark of the chosen `row`, whose `item`, the row inside the
    /// item's margin, a column's inset counts from, as a menu's does; the
    /// row's content inside `pad`; in the state at [`ROW`]'s index `at` and,
    /// where the theme states no colour, in the row's text's, `text`.
    pub(super) fn draw<Renderer: svg::Renderer>(
        &self,
        renderer: &mut Renderer,
        (row, item): (Rectangle, Rectangle),
        pad: Padding,
        (at, text): (usize, Color),
        rtl: bool,
        clip: Rectangle,
    ) {
        let Some(mark) = &self.mark else {
            return;
        };
        let (left, right) = (row.x, row.x + row.width);
        let half = mark.size / 2.0;
        let x = match (self.place, rtl) {
            (RowCheckPlacement::Leading { inset, .. }, false) => item.x + inset + half,
            (RowCheckPlacement::Leading { inset, .. }, true) => item.x + item.width - inset - half,
            (_, false) => right - pad.right - half,
            (_, true) => left + pad.left + half,
        };
        let paint = self.paints.get(at).copied().unwrap_or_default();
        mark.draw(
            renderer,
            Point::new(x, row.center_y()),
            paint.over(text),
            paint.opacity,
            clip,
        );
    }
}
