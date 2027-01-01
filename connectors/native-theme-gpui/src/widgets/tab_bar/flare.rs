//! The room beside a revealed tab that curves out at its feet.

use gpui::{IntoElement, Pixels, ScrollHandle, Styled, canvas, point, px};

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

/// An empty canvas that, once the frame has laid out the strip `scroll`
/// tracks, moves it on where its selected tab `selected` stands at the
/// strip's very edge, as `ScrollHandle::scroll_to_item` leaves a tab it
/// reveals, so that the next frame, which it asks for, shows the flare
/// `room` wide beside it.
pub(super) fn clearing(scroll: ScrollHandle, selected: usize, room: Pixels) -> impl IntoElement {
    canvas(
        move |_, window, _| {
            let Some(tab) = scroll.bounds_for_item(selected) else {
                return;
            };
            let (strip, offset) = (scroll.bounds(), scroll.offset());
            let x = f32::from(offset.x);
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
        |_, (), _, _| {},
    )
    .absolute()
    .size(px(0.))
}

#[cfg(test)]
mod tests {
    use super::cleared;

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
