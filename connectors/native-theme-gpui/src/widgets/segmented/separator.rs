//! The line between two segments, `segmented_control.separator`: as high as
//! the theme states it, in the look of what its two neighbours show
//! together (macos.md 95, macos-rows.md MAC-51.2; gnome-rows.md GN-83.7).

use gpui::{
    AnyElement, Bounds, Hsla, IntoElement as _, Pixels, Styled as _, canvas, point, px, size,
};
use native_theme::{ResolvedTheme, WidgetState};

use crate::widgets::dim::Dim;
use crate::widgets::frame::{FrameLook, FramePointer, pixel_share, snapped_line};
use crate::widgets::{Part, PartBounds};

/// What the pointer adds to the states of a line's two neighbours.
const POINTED: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::HOVER.union(WidgetState::PRESSED),
];

/// The line in one state.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    colour: Hsla,
    /// Its height, in the middle of the segments'; theirs where the theme
    /// states none.
    height: Option<f32>,
}

/// The line between two neighbours.
#[derive(Clone, Debug)]
pub(super) struct Separator {
    /// By [`POINTED`]; `None` where the theme states no colour.
    looks: [Option<Shown>; 4],
    /// `segmented_control.separator_width`.
    width: f32,
    /// `segmented_control.segment_gap`, the room between the neighbours it
    /// stands in the middle of; `None` where they adjoin the line.
    gap: Option<f32>,
}

impl Separator {
    /// The line of `width` between neighbours whose states together are
    /// `between`, `gap` apart; `dim` dims it where the whole control is
    /// disabled.
    pub(super) fn of(
        r: &ResolvedTheme,
        between: WidgetState,
        dim: Option<Dim>,
        width: f32,
        gap: Option<f32>,
    ) -> Self {
        let separator = |state: WidgetState| r.segmented_control.separator(state);
        let looks = POINTED.map(|pointed| {
            let state = between | pointed;
            let part = match dim {
                Some(dim) => dim.part(state, separator),
                None => separator(state),
            };
            let colour = crate::fill_of(&part, "segmented_control.separator.fill");
            colour.ok().flatten().map(|colour| Shown {
                colour,
                height: part.min_size[1].filter(|h| h.is_finite() && *h >= 0.0),
            })
        });
        Self { looks, width, gap }
    }

    /// Whether the gap it stands in is narrower than it, so that it reaches
    /// over its neighbours.
    pub(super) fn lies_over(&self) -> bool {
        self.gap.is_some_and(|gap| gap < self.width)
    }

    /// Its box in the slot `slot` between the segments, `height` high.
    fn placed(&self, slot: Bounds<Pixels>, rtl: bool, height: Option<f32>) -> Bounds<Pixels> {
        let left = match self.gap {
            // The slot takes no room: the gap lies on its far side.
            Some(gap) if rtl => f32::from(slot.left()) - (gap + self.width) / 2.0,
            Some(gap) => f32::from(slot.left()) + (gap - self.width) / 2.0,
            None => f32::from(slot.left()),
        };
        let all = f32::from(slot.size.height);
        let height = height.map_or(all, |height| height.min(all));
        let top = f32::from(slot.top()) + (all - height) / 2.0;
        Bounds::new(point(px(left), px(top)), size(px(self.width), px(height)))
    }

    /// The line as an item of the row, right after its first neighbour, in
    /// the look `pointers`, those of the neighbours that answer the pointer,
    /// give it; `observer` is told its bounds as its part.
    pub(super) fn draw(
        self,
        pointers: [Option<FramePointer>; 2],
        rtl: bool,
        observer: Option<(Part, PartBounds)>,
    ) -> AnyElement {
        let slot = if self.gap.is_some() { 0.0 } else { self.width };
        let laid = self.clone();
        canvas(
            move |bounds, window, cx| {
                if let Some((part, observer)) = observer {
                    let [at_rest, ..] = laid.looks;
                    let height = at_rest.and_then(|shown| shown.height);
                    observer(part, laid.placed(bounds, rtl, height), window, cx);
                }
            },
            move |bounds, (), window, _| {
                let pointed = pointers
                    .iter()
                    .flatten()
                    .map(|pointer| match pointer.look(window) {
                        FrameLook::Rest => WidgetState::NONE,
                        FrameLook::Hovered => WidgetState::HOVER,
                        FrameLook::Pressed => WidgetState::PRESSED,
                    })
                    .fold(WidgetState::NONE, WidgetState::union);
                let shown = POINTED
                    .iter()
                    .zip(self.looks)
                    .find_map(|(state, shown)| shown.filter(|_| *state == pointed));
                let Some(shown) = shown.filter(|_| self.width > 0.0) else {
                    return;
                };
                let scale = window.scale_factor();
                let line = self.placed(bounds, rtl, shown.height);
                let (left, right) = snapped_line(f32::from(line.left()), self.width, scale);
                let (top, bottom) = match shown.height {
                    Some(_) => {
                        snapped_line(f32::from(line.top()), f32::from(line.size.height), scale)
                    }
                    None => (f32::from(line.top()), f32::from(line.bottom())),
                };
                window.paint_quad(gpui::fill(
                    Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom))),
                    pixel_share(shown.colour, self.width, scale),
                ));
            },
        )
        .flex_none()
        .self_stretch()
        .w(px(slot))
        .into_any_element()
    }
}
