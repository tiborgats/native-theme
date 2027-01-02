//! The tree (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Stroke;
use crate::marks::MarkShape;
use crate::motion::Transition;
use crate::query::StyleQuery;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A tree view: what it adds to [`list`](crate::ResolvedTheme::list), which
/// its container, its rows, their highlight and their texts are.
///
/// From a row's leading edge stand the room of its levels, `indent` for each
/// one above it; the box of its arrow, [`arrow_button`](Self::arrow_button);
/// and its content. A row without children keeps that box empty, so that its
/// content begins where that of a folder beside it does. All of it is
/// mirrored where the text runs right to left, the shape of a closed folder's
/// arrow alone as [`arrow_mirrored`](Self::arrow_mirrored) says.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TreeWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// How much further in each level stands than the one above it, in
    /// logical pixels; a row of the first level is not indented. `None`
    /// where no source states it.
    pub indent: Option<f32>,
    /// The space between the arrow's box and the row's text, in logical
    /// pixels; `None` where no source states it.
    pub arrow_gap: Option<f32>,
    /// The space between the arrow's box and the row's icon, in logical
    /// pixels, where the row has one and it differs from
    /// [`arrow_gap`](Self::arrow_gap); `None` where it does not.
    pub arrow_icon_gap: Option<f32>,
    /// The shape of the arrow, pointing down as
    /// [`Marks::arrow`](crate::Marks::arrow) does, drawn in its place by
    /// [`arrow`](Self::arrow)'s size, colour and stroke width. An open
    /// folder's points down; a closed one's is the same shape with its two
    /// coordinates exchanged, so that it points to the right, mirrored right
    /// to left as [`arrow_mirrored`](Self::arrow_mirrored) says. `None`
    /// where no source states it: `Marks::arrow`.
    pub arrow_shape: Option<MarkShape>,
    /// Whether a closed folder's arrow is mirrored where the text runs right
    /// to left, and so points to the left there (`true`), or points to the
    /// right in both directions of writing (`false`), as WinUI's does, whose
    /// place alone changes sides (windows-rows.md W-152). `None` where no
    /// source states it: mirrored, pointing to the row's end.
    pub arrow_mirrored: Option<bool>,
    /// Whether the arrow opens and closes its folder at the press (`true`)
    /// or at the release (`false`); in both cases neither selects the row.
    /// `None` where no source states it.
    pub toggles_at_press: Option<bool>,
    /// Whether a row's highlight, [`list.highlight`](crate::ListWidget::highlight)
    /// with its margins, begins after the arrow's box (`true`) or at the
    /// row's own edge (`false`). It decides whose states the arrow shows:
    /// where the highlight begins after the box, the pointer on the box is
    /// not on the row, and the arrow's `HOVER` and `PRESSED` are its box's;
    /// where the highlight takes the box in, they are the row's. `None`
    /// where no source states it.
    pub highlight_after_arrow: Option<bool>,
    /// The line that joins a folder to its rows; `None` where the platform
    /// draws none or no source states it.
    ///
    /// It runs upright through the middle of the arrow's box of each level,
    /// and from there to the box's trailing edge before a row's content. In a
    /// row's own box it comes from above and ends at the row's middle, or
    /// runs on below it where the row has a further sibling; in the box of a
    /// level above, it runs the row's whole height where the row of that
    /// level has a further sibling. Before a folder it leaves the arrow's
    /// place free ([`branch_line_arrow_room`](Self::branch_line_arrow_room)).
    /// Its left edge is the whole pixel at or before that middle less half the
    /// line's width, in both directions of writing, and its upper edge the
    /// same of the row's middle.
    pub branch_line: Option<Stroke>,
    /// [`branch_line`](Self::branch_line) in a disabled tree; `None` where
    /// it is as in an enabled one.
    pub branch_line_disabled: Option<Stroke>,
    /// The side of the square that the branch lines leave free before a
    /// folder for its arrow, in logical pixels, half of it to each side of
    /// the upright line's left edge and of the lying one's upper edge; `None`
    /// where there are no lines or no source states it.
    pub branch_line_arrow_room: Option<f32>,
    /// How the rows under a folder come as it opens and go as it closes:
    /// they slide out from under the folder's row and back, the last of them
    /// first to show, and the rows below move with them. 0 ms where they
    /// come and go at once; `None` where no source states it. The arrow
    /// takes its new direction at once.
    pub rows_transition: Option<Transition>,
    pub(crate) row: PartRules,
    pub(crate) highlight: PartRules,
    pub(crate) selection_indicator: PartRules,
    pub(crate) item_label: TextRules,
    pub(crate) arrow: IconRules,
    pub(crate) arrow_button: PartRules,
}

/// The parts of a tree for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TreeParts {
    /// What a row states otherwise than a list's.
    pub row: PartStyle,
    /// What a row's highlight states otherwise than a list's.
    pub highlight: PartStyle,
    /// What the bar at a selected row's start states otherwise than a
    /// list's.
    pub selection_indicator: PartStyle,
    /// What a row's text states otherwise than a list's.
    pub item_label: TextStyle,
    /// The arrow.
    pub arrow: IconStyle,
    /// The box round the arrow.
    pub arrow_button: PartStyle,
}

impl TreeWidget {
    /// A tree of these rule sets, whose rows are a list's and whose metrics
    /// are unstated.
    pub(crate) fn new(origin: WidgetOrigin, arrow: IconRules, arrow_button: PartRules) -> Self {
        Self {
            origin,
            indent: None,
            arrow_gap: None,
            arrow_icon_gap: None,
            arrow_shape: None,
            arrow_mirrored: None,
            toggles_at_press: None,
            highlight_after_arrow: None,
            branch_line: None,
            branch_line_disabled: None,
            branch_line_arrow_room: None,
            rows_transition: None,
            row: unstated_part(),
            highlight: unstated_part(),
            selection_indicator: unstated_part(),
            item_label: unstated_text(),
            arrow,
            arrow_button,
        }
    }

    /// A tree that states nothing: every part's base style empty, no rule,
    /// no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(origin, unstated_icon(), unstated_part())
    }

    /// Whether the tree is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// What a tree's row states for `query` in place of
    /// [`list.row`](crate::ListWidget::row); what it leaves out is the
    /// list's.
    #[must_use]
    pub fn row(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.row.eval(&query.into())
    }

    /// What the highlight of a tree's row states for `query` in place of
    /// [`list.highlight`](crate::ListWidget::highlight); what it leaves out
    /// is the list's, and a fill or an outline stated as none is none.
    #[must_use]
    pub fn highlight(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.highlight.eval(&query.into())
    }

    /// What the bar at the start of a tree's selected row states for `query`
    /// in place of
    /// [`list.selection_indicator`](crate::ListWidget::selection_indicator);
    /// what it leaves out is the list's.
    #[must_use]
    pub fn selection_indicator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.selection_indicator.eval(&query.into())
    }

    /// What the text of a tree's row states for `query` in place of
    /// [`list.item_label`](crate::ListWidget::item_label); what it leaves
    /// out is the list's.
    #[must_use]
    pub fn item_label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.item_label.eval(&query.into())
    }

    /// The arrow's style for `query`, asked with `OPEN` for an open folder,
    /// with `SELECTED` on a selected row, and with the `HOVER` and `PRESSED`
    /// [`highlight_after_arrow`](Self::highlight_after_arrow) names.
    #[must_use]
    pub fn arrow(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.arrow.eval(&query.into())
    }

    /// The style for `query` of the box round the arrow, the arrow in its
    /// middle: its size the `min_size`, as high as the row where that states
    /// no height; its leading `margin` the distance of a first level's box
    /// from the row's edge, in place of the row's own padding there, which it
    /// keeps where no margin is stated. A press in this box is the arrow's,
    /// and one beside it the row's. Where it states no size, the arrow stands
    /// alone.
    #[must_use]
    pub fn arrow_button(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.arrow_button.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> TreeParts {
        let query = query.into();
        TreeParts {
            row: self.row.eval(&query),
            highlight: self.highlight.eval(&query),
            selection_indicator: self.selection_indicator.eval(&query),
            item_label: self.item_label.eval(&query),
            arrow: self.arrow.eval(&query),
            arrow_button: self.arrow_button.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `tree.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("tree.row", self.row.dead_rules()),
            ("tree.highlight", self.highlight.dead_rules()),
            (
                "tree.selection_indicator",
                self.selection_indicator.dead_rules(),
            ),
            ("tree.item_label", self.item_label.dead_rules()),
            ("tree.arrow", self.arrow.dead_rules()),
            ("tree.arrow_button", self.arrow_button.dead_rules()),
        ]
    }
}
