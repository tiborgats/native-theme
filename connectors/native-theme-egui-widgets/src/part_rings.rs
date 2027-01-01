//! Where the focus ring of a view goes: round its current item, round the whole view, or round
//! the widget that holds the focus for it. The part that states a focus says so for itself, none
//! included; the connector draws each part's ring where it is told the part lies
//! (`register_focus_item`, `register_focus_container`).

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui::{self, CornerRadius, Id, Rect};
use native_theme_egui::native_theme::{PartStated, PartStyle, WidgetState};
use native_theme_egui::{register_focus_item, register_focus_shape};

use crate::reads;

/// Whether `part` states a focus, none included, for one that followed a key or for one that did
/// not.
pub(crate) fn states_focus(part: impl Fn(WidgetState) -> PartStyle) -> bool {
    [WidgetState::FOCUSED, WidgetState::FOCUS_VISIBLE]
        .into_iter()
        .any(|state| part(state).stated.contains(PartStated::FOCUS))
}

/// What the theme states of the ring of a view whose focus stands on a current item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ViewRing {
    /// The item's part states its focus: that ring goes round the current item, its corners
    /// these where it has none of its own.
    Item(CornerRadius),
    /// The view's own part alone states one: none goes round what holds the focus.
    View,
}

impl ViewRing {
    /// The ring of a view of parts `item` and `view`; `None` where neither states a focus, and
    /// the connector's ring goes round what holds it.
    pub(crate) fn of(
        item: impl Fn(WidgetState) -> PartStyle,
        view: impl Fn(WidgetState) -> PartStyle,
    ) -> Option<Self> {
        if states_focus(&item) {
            let radius = reads::radius_of(&item(WidgetState::FOCUSED)).unwrap_or_default();
            return Some(Self::Item(to_corner_radius(CornerRadius::ZERO, radius)));
        }
        states_focus(view).then_some(Self::View)
    }

    /// Tells the connector where this ring goes while `id` holds the focus: round the current
    /// item's rectangle, shown in the second one, or nowhere with no current item.
    pub(crate) fn tell(self, ctx: &egui::Context, id: Id, item: Option<(Rect, Rect)>) {
        match (self, item) {
            (Self::Item(corners), Some((rect, shown))) => {
                register_focus_item(ctx, id, rect, corners, shown);
            }
            (Self::Item(_), None) | (Self::View, _) => {
                register_focus_shape(ctx, id, Rect::NOTHING, CornerRadius::ZERO);
            }
        }
    }
}
