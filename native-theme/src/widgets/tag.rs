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
    /// The space between the box the text is laid in and a closable tag's
    /// remove button, in logical pixels; `None` where no source states it
    /// (the toolkit's own). Under KDE the text's box is the text's advance
    /// rounded up to a whole logical pixel, the text centred in it, and the
    /// gap is 4: from the advance's end it is `4 + (ceil(a) − a) / 2`
    /// (kde-more.md K756: Kirigami's `Chip`, 40 of 40 closable readings at
    /// Noto Sans 10, light and dark, scales 1 and 2). Not measured: right to
    /// left, other fonts, a hovered or pressed remove button, and a chip
    /// narrower than its text.
    pub remove_gap: Option<f32>,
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
    /// A tag of these rule sets, its [`remove_gap`](Self::remove_gap)
    /// unstated.
    pub(crate) fn new(origin: WidgetOrigin, container: PartRules, label: TextRules) -> Self {
        Self {
            origin,
            remove_gap: None,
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
