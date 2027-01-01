//! The group box (KDE spec §2.7).

use super::{PartRules, TextRules, WidgetOrigin, unstated_part, unstated_text};
use crate::geometry::Edges;
use crate::layout::{TitleAlign, TitlePlacement};
use crate::query::StyleQuery;
use crate::style::{PartStyle, TextStyle};

/// A group box: a frame round related controls, with a title.
///
/// `container.padding` is the content's distance from the line's inner edge.
/// With a title, the title stands `title_padding.top` below the line's inner
/// edge and, by `title_align`, `title_padding.left` or `.right` from its
/// sides (`Center`: centred between the two), and the content starts
/// `title_padding.bottom` below the title, in place of
/// `container.padding.top`; without a title `container.padding` applies on
/// all four sides.
///
/// So where [`title_placement`](GroupBoxWidget::title_placement) is not
/// [`TitlePlacement::Above`]; there the title's line stands on top of the
/// frame, which begins `title_padding.bottom` under it, or reaches over it by
/// so much where that is negative; `title_padding.left` or `.right` is the
/// title's distance from the frame's side, `title_padding.top` is not read,
/// and the content keeps `container.padding.top`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GroupBoxWidget {
    /// Native or synthesized. Where a preset states no part of the widget,
    /// it has not read its platform for it yet, and `Native` says nothing
    /// there.
    pub origin: WidgetOrigin,
    /// Where the title stands along the top edge; `None` where no source
    /// states it.
    pub title_align: Option<TitleAlign>,
    /// The title's distances from the line's inner edge, and below it the
    /// content's distance from the title; `None` where no source states
    /// them. Of a title above the frame, as
    /// [`title_placement`](Self::title_placement) has it.
    pub title_padding: Option<Edges>,
    /// Whether the title stands inside the frame or on top of it; `None`
    /// where no source states it: inside.
    pub title_placement: Option<TitlePlacement>,
    pub(crate) container: PartRules,
    pub(crate) title: TextRules,
}

/// The parts of a group box for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GroupBoxParts {
    /// The frame.
    pub container: PartStyle,
    /// The title.
    pub title: TextStyle,
}

impl GroupBoxWidget {
    /// A group box of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules,
        title: TextRules,
        title_align: Option<TitleAlign>,
        title_padding: Option<Edges>,
    ) -> Self {
        Self {
            origin,
            title_align,
            title_padding,
            title_placement: None,
            container,
            title,
        }
    }

    /// A group box that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, unstated_part(), unstated_text(), None, None)
    }

    /// Whether the group box is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The frame's style for `query`.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// The title's style for `query`.
    #[must_use]
    pub fn title(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.title.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> GroupBoxParts {
        let query = query.into();
        GroupBoxParts {
            container: self.container.eval(&query),
            title: self.title.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `group_box.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("group_box.container", self.container.dead_rules()),
            ("group_box.title", self.title.dead_rules()),
        ]
    }
}
