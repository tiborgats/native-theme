//! The message (KDE spec §2.7).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Corners;
use crate::query::StatusQuery;
use crate::roles::StatusKind;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A message shown inline in a page: a box of its status kind with an icon
/// and a text. Each part is asked with the message's [`StatusKind`]; its
/// icon is the role [`IconRole::for_message`](crate::IconRole::for_message)
/// of that kind.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MessageWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// The space between the icon and the text, in logical pixels; `None`
    /// where no source states it.
    pub icon_text_gap: Option<f32>,
    /// The corners of the container's fill where they are not the
    /// container's less the line's share: the radii of the fill's own
    /// outline, used as stated; its box is still inset as the stroke's
    /// [`StrokeAlign`](crate::geometry::StrokeAlign) says. `None`: the
    /// radii by that rule too.
    pub fill_corners: Option<Corners>,
    pub(crate) container: PartRules<Option<StatusKind>>,
    pub(crate) label: TextRules<Option<StatusKind>>,
    pub(crate) icon: IconRules<Option<StatusKind>>,
}

/// The parts of a message for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MessageParts {
    /// The box.
    pub container: PartStyle,
    /// The text.
    pub label: TextStyle,
    /// The icon.
    pub icon: IconStyle,
}

impl MessageWidget {
    /// A message of these rule sets and this gap, its fill's corners
    /// unstated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules<Option<StatusKind>>,
        label: TextRules<Option<StatusKind>>,
        icon: IconRules<Option<StatusKind>>,
        icon_text_gap: Option<f32>,
    ) -> Self {
        Self {
            origin,
            icon_text_gap,
            fill_corners: None,
            container,
            label,
            icon,
        }
    }

    /// A message that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            None,
        )
    }

    /// Whether the message is the platform's own control.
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

    /// The icon's style for `query`.
    #[must_use]
    pub fn icon(&self, query: impl Into<StatusQuery>) -> IconStyle {
        self.icon.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StatusQuery>) -> MessageParts {
        let query = query.into();
        MessageParts {
            container: self.container.eval(&query),
            label: self.label.eval(&query),
            icon: self.icon.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `message.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("message.container", self.container.dead_rules()),
            ("message.label", self.label.dead_rules()),
            ("message.icon", self.icon.dead_rules()),
        ]
    }
}
