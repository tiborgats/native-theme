//! The room beside a revealed tab that curves out at its feet.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    DispatchPhase, IntoElement, Pixels, ScrollEvent, ScrollHandle, Styled, canvas, point, px,
};

/// How near a tab's edge stands to the strip's where gpui has revealed it:
/// less than a device pixel's rounding.
const FLUSH: f32 = 0.5;

/// How far a strip between `strip`'s edges moves its tabs, to the right
/// where positive, so that the tab between `tab`'s edges keeps `room` beside
/// it; `None` where the tab does not stand at one of the strip's edges, or
/// the strip is too narrow for the tab and the room at both sides.
fn cleared(strip: [f32; 2], tab: [f32; 2], room: f32) -> Option<f32> {
    let [start, end] = strip;
    let [left, right] = tab;
    if room <= FLUSH || right - left + 2.0 * room > end - start {
        return None;
    }
    if (left - start).abs() < FLUSH {
        Some(start + room - left)
    } else if (right - end).abs() < FLUSH {
        Some(end - room - right)
    } else {
        None
    }
}

/// Where the user's own scrolling has left a strip, kept from frame to
/// frame.
#[derive(Clone, Default)]
pub(super) struct ByHand(Rc<Cell<Left>>);

#[derive(Clone, Copy, Default)]
struct Left {
    /// A wheel or a finger has turned over the strip since the last frame.
    turned: bool,
    /// The tab selected then.
    selected: Option<usize>,
    /// The strip's offset after the last such turn that chose no tab.
    at: Option<f32>,
}

impl ByHand {
    /// Whether the strip at `x`, `selected` its current tab, stands where
    /// the user scrolled it to, and not where a tab was revealed.
    fn stands(&self, selected: usize, x: f32) -> bool {
        let mut left = self.0.get();
        if left.selected != Some(selected) {
            left.at = None;
        } else if left.turned {
            left.at = Some(x);
        }
        left.selected = Some(selected);
        left.turned = false;
        self.0.set(left);
        left.at == Some(x)
    }

    fn turn(&self) {
        let left = self.0.get();
        self.0.set(Left {
            turned: true,
            ..left
        });
    }
}

/// An empty canvas that, once the frame has laid out the strip `scroll`
/// tracks, moves it on where its selected tab `selected` stands at the
/// strip's very edge, as `ScrollHandle::scroll_to_item` leaves a tab it
/// reveals, so that the next frame, which it asks for, shows the flare
/// `room` wide beside it. A strip the user scrolled there is left
/// (`by_hand`).
pub(super) fn clearing(
    scroll: ScrollHandle,
    selected: usize,
    room: Pixels,
    by_hand: ByHand,
) -> impl IntoElement {
    let (strip, turned) = (scroll.clone(), by_hand.clone());
    canvas(
        move |_, window, _| {
            let (strip, offset) = (scroll.bounds(), scroll.offset());
            let x = f32::from(offset.x);
            if by_hand.stands(selected, x) {
                return;
            }
            let Some(tab) = scroll.bounds_for_item(selected) else {
                return;
            };
            let Some(by) = cleared(
                [strip.left(), strip.right()].map(f32::from),
                [tab.left(), tab.right()].map(|edge| f32::from(edge) + x),
                f32::from(room),
            ) else {
                return;
            };
            let end = f32::from(scroll.max_offset().x).max(0.0);
            let to = (x + by).clamp(-end, 0.0);
            if (to - x).abs() >= FLUSH {
                scroll.set_offset(point(px(to), offset.y));
                window.request_animation_frame();
            }
        },
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, _, _| {
                if phase == DispatchPhase::Capture && strip.bounds().contains(&event.position) {
                    turned.turn();
                }
            });
        },
    )
    .absolute()
    .size(px(0.))
}

#[cfg(test)]
mod tests {
    use super::{ByHand, cleared};

    /// A strip stands by hand where a wheel left it, until another tab is
    /// selected or it stands elsewhere.
    #[test]
    fn a_strip_stands_by_hand_until_it_is_moved() {
        let hand = ByHand::default();
        assert!(!hand.stands(1, -20.0), "as it is laid out");
        hand.turn();
        assert!(hand.stands(1, -32.0), "where the wheel left it");
        assert!(hand.stands(1, -32.0), "and in the next frame");
        assert!(!hand.stands(1, -50.0), "a tab revealed since");
        hand.turn();
        assert!(!hand.stands(2, -32.0), "a turn that chose a tab");
    }

    /// A tab at the strip's start or end keeps the room beside it, one that
    /// stands clear or is cut is left, and a strip that has no room for the
    /// tab and both flares is not moved to and fro.
    #[test]
    fn a_tab_at_the_strips_edge_is_cleared_of_it() {
        let strip = [10.0, 110.0];
        assert_eq!(cleared(strip, [10.0, 60.0], 4.0), Some(4.0));
        assert_eq!(cleared(strip, [60.0, 110.0], 4.0), Some(-4.0));
        assert_eq!(cleared(strip, [14.0, 64.0], 4.0), None, "clear of it");
        assert_eq!(cleared(strip, [0.0, 50.0], 4.0), None, "scrolled away");
        assert_eq!(cleared(strip, [10.0, 104.0], 4.0), None, "no room");
    }
}
