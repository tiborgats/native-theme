//! The lines on the boundaries of a bar's tabs, `tab.separator`
//! (docs/platform-facts.md §2.11: WinUI's `TabSeparator`).

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Bounds, Hitbox, HitboxBehavior, IntoElement, Pixels, Styled as _, Window, canvas};
use gpui::{point, px};
use native_theme::WidgetState;

use crate::Mapped;
use crate::widgets::dim::Dim;
use crate::widgets::frame::{Place, Spot, snapped_line, snapped_line_to};
use crate::widgets::{FrameLook, FrameParts};

/// A tab's outer bounds in this frame and the hitbox laid over them.
type Laid = Option<(Bounds<Pixels>, Hitbox)>;

/// A bar's separators: what one is drawn from between two tabs neither of
/// which is the selected one, and beside that one, at rest and where either
/// tab is hovered; and the tabs as the frame has laid them out.
#[derive(Clone)]
pub(super) struct Separators {
    plain: Option<(Spot, f32)>,
    beside: Option<(Spot, f32)>,
    tabs: Rc<RefCell<Vec<Laid>>>,
}

impl Separators {
    /// The separators of a bar of `count` tabs at `state` (`DISABLED` or
    /// none); `None` where the theme states no fill or no width for them.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where the theme states one gpui cannot
    /// draw.
    pub(super) fn of(
        r: &native_theme::ResolvedTheme,
        state: WidgetState,
        count: usize,
    ) -> Mapped<Option<Self>> {
        let dim = Dim::of(r);
        let part = |s: WidgetState| dim.part(s, |s| r.tab.separator(s));
        let line = |state: WidgetState| -> Mapped<Option<(Spot, f32)>> {
            let parts = if state.contains(WidgetState::DISABLED) {
                FrameParts::inert(state, false, part)
            } else {
                FrameParts::of(state, part)
            };
            let width = [&parts.rest, &parts.hovered]
                .into_iter()
                .filter_map(|part| part.min_size[0])
                .fold(0.0, f32::max);
            let spot = Spot::of(&parts, "tab.separator", Place::Middle)?;
            Ok(spot.filter(|_| width > 0.0).map(|spot| (spot, width)))
        };
        let plain = line(state)?;
        let beside = line(state | WidgetState::SELECTED)?;
        Ok((plain.is_some() || beside.is_some()).then(|| Self {
            plain,
            beside,
            tabs: Rc::new(RefCell::new(vec![None; count])),
        }))
    }

    /// What takes the tab `ix`'s outer bounds as the frame is laid out.
    pub(super) fn recorder(
        &self,
        ix: usize,
    ) -> impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + use<> {
        let tabs = self.tabs.clone();
        move |bounds, window, _| {
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            if let Some(tab) = tabs.borrow_mut().get_mut(ix) {
                *tab = Some((bounds, hitbox));
            }
        }
    }

    /// An absolute, empty canvas that paints them once the frame has laid
    /// out the tabs, `gap` apart.
    pub(super) fn painter(self, selected: usize, gap: Pixels) -> impl IntoElement {
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                let tabs = self.tabs.borrow();
                let pairs = tabs.iter().zip(tabs.iter().skip(1)).enumerate();
                for (ix, (first, second)) in pairs {
                    let (Some((first, over)), Some((second, over_next))) = (first, second) else {
                        continue;
                    };
                    let beside = ix == selected || ix.saturating_add(1) == selected;
                    let line = if beside { &self.beside } else { &self.plain };
                    let Some((spot, width)) = line else {
                        continue;
                    };
                    let scale = window.scale_factor();
                    let gap = f32::from(gap);
                    let Some(bounds) = boundary(*first, *second, gap, *width, scale) else {
                        continue;
                    };
                    let hovered = over.is_hovered(window) || over_next.is_hovered(window);
                    let look = if hovered {
                        FrameLook::Hovered
                    } else {
                        FrameLook::Rest
                    };
                    spot.paint_at(look, bounds, window, cx);
                }
            },
        )
        .absolute()
    }
}

/// The box `width` wide on the boundary of the neighbours `first` and
/// `second`, as high as the first: in the middle of a `gap` with room for
/// it, else on the last pixels of the first tab, as WinUI's `TabSeparator`
/// lies within its tab; `None` where the two stand in different rows. It is
/// as many device pixels of `scale` wide on every boundary.
fn boundary(
    first: Bounds<Pixels>,
    second: Bounds<Pixels>,
    gap: f32,
    width: f32,
    scale: f32,
) -> Option<Bounds<Pixels>> {
    let same_row = (f32::from(first.top()) - f32::from(second.top())).abs() < 0.5;
    if !same_row {
        return None;
    }
    let onwards = f32::from(second.left()) >= f32::from(first.left());
    let [first_left, first_right] = [first.left(), first.right()].map(f32::from);
    let past = (gap - width) / 2.0;
    let (left, right) = match (gap >= width, onwards) {
        (true, true) => snapped_line(first_right + past, width, scale),
        (true, false) => snapped_line(first_left - past - width, width, scale),
        (false, true) => snapped_line_to(first_right, width, scale),
        (false, false) => snapped_line(first_left, width, scale),
    };
    Some(Bounds::from_corners(
        point(px(left), first.top()),
        point(px(right), first.bottom()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(left: f32, top: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(left), px(top)), gpui::size(px(100.0), px(32.0)))
    }

    /// Its left edge, from left to right and back, with and without a gap.
    #[test]
    fn a_separator_lies_on_the_boundary() {
        let left = |first, second, gap| {
            boundary(first, second, gap, 1.0, 1.0)
                .map(|b| (f32::from(b.left()), f32::from(b.right())))
        };
        let (a, b) = (tab(0.0, 0.0), tab(100.0, 0.0));
        assert_eq!(left(a, b, 0.0), Some((99.0, 100.0)));
        assert_eq!(left(b, a, 0.0), Some((100.0, 101.0)), "right to left");
        assert_eq!(left(a, tab(105.0, 0.0), 5.0), Some((102.0, 103.0)));
        assert_eq!(left(a, tab(0.0, 32.0), 0.0), None, "the next row's");
    }

    /// One device pixel wide on every boundary at 1.25 and 1.5, in a gap and
    /// without one, both ways. Each of its edges rounded on its own, it was
    /// two pixels on some.
    #[test]
    fn a_separator_is_as_wide_on_every_boundary() {
        for scale in [1.25_f32, 1.5] {
            for step in 0..40_u8 {
                let at = f32::from(step) * 0.37;
                for gap in [0.0, 5.0] {
                    let (a, b) = (tab(at, 0.0), tab(at + 100.0 + gap, 0.0));
                    for (first, second) in [(a, b), (b, a)] {
                        let line = boundary(first, second, gap, 1.0, scale);
                        let edges =
                            line.map(|b| [b.left(), b.right()].map(|x| f32::from(x) * scale));
                        let what = format!("{at}, gap {gap}, x {scale}: {edges:?}");
                        assert!(
                            edges.is_some_and(|[left, right]| {
                                (right - left - 1.0).abs() < 1e-3
                                    && (left - left.round()).abs() < 1e-3
                            }),
                            "{what}"
                        );
                    }
                }
            }
        }
    }
}
