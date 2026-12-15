//! The breadcrumb (KDE spec §2.7).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::query::StyleQuery;
use crate::style::{PartStyle, TextStyle};

/// A breadcrumb: a path shown as a row of items in a bar. The last item is
/// the one queried with `SELECTED`; the arrow between two items is
/// [`Marks::arrow`](crate::Marks::arrow) in the item label's colour, in a
/// room `arrow_room` wide.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BreadcrumbWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// The width of the room between two items that holds the arrow, in
    /// logical pixels; `None` where no source states it.
    pub arrow_room: Option<f32>,
    pub(crate) container: PartRules,
    pub(crate) item: PartRules,
    pub(crate) item_label: TextRules,
}

/// The parts of a breadcrumb for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BreadcrumbParts {
    /// The bar.
    pub container: PartStyle,
    /// An item.
    pub item: PartStyle,
    /// An item's text.
    pub item_label: TextStyle,
}

impl BreadcrumbWidget {
    /// A breadcrumb of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules,
        item: PartRules,
        item_label: TextRules,
        arrow_room: Option<f32>,
    ) -> Self {
        Self {
            origin,
            arrow_room,
            container,
            item,
            item_label,
        }
    }

    /// A breadcrumb that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            None,
        )
    }

    /// Whether the breadcrumb is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The bar's style for `query`.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// An item's style for `query`.
    #[must_use]
    pub fn item(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.item.eval(&query.into())
    }

    /// An item's text style for `query`.
    #[must_use]
    pub fn item_label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.item_label.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> BreadcrumbParts {
        let query = query.into();
        BreadcrumbParts {
            container: self.container.eval(&query),
            item: self.item.eval(&query),
            item_label: self.item_label.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `breadcrumb.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("breadcrumb.container", self.container.dead_rules()),
            ("breadcrumb.item", self.item.dead_rules()),
            ("breadcrumb.item_label", self.item_label.dead_rules()),
        ]
    }
}
