//! The badge (KDE spec §2.7).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::query::StatusQuery;
use crate::roles::StatusKind;
use crate::style::{PartStyle, TextStyle};

/// A badge: a small label of a status kind, as a count beside an item. Each
/// part is asked with the badge's [`StatusKind`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BadgeWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// The space between a badge's icon and its text, in logical pixels;
    /// `None` where no source states it (the toolkit's own).
    pub icon_text_gap: Option<f32>,
    pub(crate) container: PartRules<Option<StatusKind>>,
    pub(crate) label: TextRules<Option<StatusKind>>,
}

/// The parts of a badge for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BadgeParts {
    /// The box.
    pub container: PartStyle,
    /// The text.
    pub label: TextStyle,
}

impl BadgeWidget {
    /// A badge of these rule sets, its
    /// [`icon_text_gap`](Self::icon_text_gap) unstated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules<Option<StatusKind>>,
        label: TextRules<Option<StatusKind>>,
    ) -> Self {
        Self {
            origin,
            icon_text_gap: None,
            container,
            label,
        }
    }

    /// A badge that states nothing: every part's base style empty, no rule.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, unstated_part(), unstated_text())
    }

    /// Whether the badge is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The box's style for `query`.
    #[must_use]
    pub fn container(&self, query: impl Into<StatusQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// The text's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StatusQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StatusQuery>) -> BadgeParts {
        let query = query.into();
        BadgeParts {
            container: self.container.eval(&query),
            label: self.label.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `badge.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("badge.container", self.container.dead_rules()),
            ("badge.label", self.label.dead_rules()),
        ]
    }
}
