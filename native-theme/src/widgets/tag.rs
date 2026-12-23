//! The tag (KDE spec §2.7).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::query::StyleQuery;
use crate::style::{PartStyle, TextStyle};

/// A tag: a small labelled box that may be checked, as a filter's chip.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TagWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    pub(crate) container: PartRules,
    pub(crate) label: TextRules,
}

/// The parts of a tag for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TagParts {
    /// The box.
    pub container: PartStyle,
    /// The text.
    pub label: TextStyle,
}

impl TagWidget {
    /// A tag of these rule sets.
    pub(crate) fn new(origin: WidgetOrigin, container: PartRules, label: TextRules) -> Self {
        Self {
            origin,
            container,
            label,
        }
    }

    /// A tag that states nothing: every part's base style empty, no rule.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, unstated_part(), unstated_text())
    }

    /// Whether the tag is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The box's style for `query`.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// The text's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> TagParts {
        let query = query.into();
        TagParts {
            container: self.container.eval(&query),
            label: self.label.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `tag.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("tag.container", self.container.dead_rules()),
            ("tag.label", self.label.dead_rules()),
        ]
    }
}
