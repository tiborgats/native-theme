//! The box round an expander's arrow, `expander.arrow_button`
//! (docs/platform-facts.md §2.27: WinUI's chevron button).

use gpui::{IntoElement, ParentElement as _, Styled as _, div, prelude::FluentBuilder as _, px};
use native_theme::{ResolvedTheme, WidgetState};

use super::disabled_answers;
use crate::widgets::FrameParts;
use crate::widgets::dim::Dim;
use crate::widgets::frame::{FramePointer, Place, Spot};
use crate::{Mapped, Unmapped};

const HOME: &str = "expander.arrow_button";

/// The box an arrow stands in the middle of.
#[derive(Clone)]
pub(super) struct ArrowBox {
    /// Its fill and its line, at rest, hovered and pressed as the title row
    /// is; `None` where the theme states neither.
    drawn: Option<Spot>,
    size: [f32; 2],
    /// Its distance from the title row's edges, top, right, bottom, left,
    /// `None` on a side the theme leaves unstated.
    margin: [Option<f32>; 4],
}

impl ArrowBox {
    /// The box in a title row at `state`; `None` where the theme states no
    /// size for it: the arrow stands alone.
    ///
    /// # Errors
    ///
    /// [`Unmapped`] where the theme states a box gpui cannot draw.
    pub(super) fn of(r: &ResolvedTheme, state: WidgetState) -> Mapped<Option<Self>> {
        let part = |s: WidgetState| r.expander.arrow_button(s);
        let parts = if state.contains(WidgetState::DISABLED) {
            FrameParts::inert(state, disabled_answers(r), |s| Dim::of(r).part(s, part))
        } else {
            FrameParts::of(state, part)
        };
        let [Some(width), Some(height)] = parts.rest.min_size else {
            return Ok(None);
        };
        let size = [width, height];
        if size.iter().any(|side| !side.is_finite() || *side < 0.0) {
            return Err(Unmapped(HOME));
        }
        Ok(Some(Self {
            margin: crate::stated_margin_of(&parts.rest, [HOME; 4])?,
            drawn: Spot::boxed(&parts, HOME, Place::Middle)?.map(Spot::filling),
            size,
        }))
    }

    /// Its stated distance from the title row's edge on the side it stands
    /// at, `leading` or not, as a left-to-right layout has it.
    pub(super) fn from_edge(&self, leading: bool) -> Option<f32> {
        let [_, right, _, left] = self.margin;
        if leading { left } else { right }
    }

    /// `arrow` in its middle, drawn as the title row that shares `pointer`.
    pub(super) fn round(self, arrow: impl IntoElement, pointer: &FramePointer) -> gpui::Div {
        let [width, height] = self.size.map(px);
        let [above, _, below, _] = self.margin;
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(width)
            .h(height)
            .when_some(above, |area, above| area.mt(px(above)))
            .when_some(below, |area, below| area.mb(px(below)))
            .children(self.drawn.map(|drawn| drawn.sharing(pointer).over()))
            .child(arrow)
    }
}
