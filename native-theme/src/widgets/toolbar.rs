//! The toolbar (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::layout::WholePixelCentring;
use crate::query::StyleQuery;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A toolbar and its buttons. The bar's least height is `bar.min_size[1]`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ToolbarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between adjacent items, in logical pixels; `None` where no
    /// source states it.
    pub item_gap: Option<f32>,
    /// Whether a button takes the keyboard focus (is a Tab stop); `None`
    /// where no source states it.
    pub button_takes_focus: Option<bool>,
    /// The room a button keeps beside its label, in advances of its label
    /// font's space, each rounded to a whole pixel, halves up: the label
    /// takes its width and this room, alone, beside the button's icon or
    /// under it, and a text-only button's content is that, inside the
    /// button's padding, line and margin. Under KDE the label's width is its
    /// natural width (`fonts::qt_natural_width`) and the space's advance
    /// `fonts::qt_space_advance` (feature `text-width`), Qt's measure, which
    /// [`Typography::text_metrics`](crate::Typography::text_metrics) states:
    /// this field states the room alone, and a connector measures by Qt's
    /// rule where that one is stated, by its toolkit's own measure elsewhere
    /// and where it has no reading of the face. `None` where no source
    /// states it (the label's width alone).
    pub button_label_spaces: Option<f32>,
    /// How an item lower than its row is put on whole logical pixels in the
    /// row where the spare room is odd; `None` where no source states it
    /// (the toolkit's own). Under KDE (`OddPixelBelow`): a text-only button
    /// beside a higher icon button keeps its own height, centred in the row,
    /// not stretched, the odd spare pixel below it: at 9 pt the text buttons,
    /// 29 high, at y 8 in the row of 34 from y 6, at 11 pt, 33, at y 6; at
    /// 13.5 pt the icon button at y 7 in the row of 37 (kde-more.md K266, at
    /// scales 1 and 2, light). Not measured: fractional scales.
    pub item_centring: Option<WholePixelCentring>,
    pub(crate) bar: PartRules,
    pub(crate) button: PartRules,
    pub(crate) button_label: TextRules,
    pub(crate) button_icon: IconRules,
    pub(crate) separator: PartRules,
}

/// The parts of a toolbar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ToolbarParts {
    /// The bar.
    pub bar: PartStyle,
    /// A button.
    pub button: PartStyle,
    /// A button's text.
    pub button_label: TextStyle,
    /// A button's icon.
    pub button_icon: IconStyle,
    /// The line between groups of items.
    pub separator: PartStyle,
}

impl ToolbarWidget {
    /// A toolbar of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        bar: PartRules,
        button: PartRules,
        button_label: TextRules,
        button_icon: IconRules,
        separator: PartRules,
        item_gap: Option<f32>,
    ) -> Self {
        Self {
            origin,
            item_gap,
            button_takes_focus: None,
            button_label_spaces: None,
            item_centring: None,
            bar,
            button,
            button_label,
            button_icon,
            separator,
        }
    }

    /// A toolbar that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            unstated_part(),
            None,
        )
    }

    /// Whether the toolbar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The bar's style for `query`. A fill stated as none: the bar paints
    /// nothing and its ground shows (under
    /// [`ToolsAreaPlacement::QtMainWindow`](crate::ToolsAreaPlacement::QtMainWindow),
    /// the window's tools area at the top, the window's fill elsewhere).
    #[must_use]
    pub fn bar(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.bar.eval(&query.into())
    }

    /// A button's style for `query`.
    #[must_use]
    pub fn button(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.button.eval(&query.into())
    }

    /// A button's text style for `query`.
    #[must_use]
    pub fn button_label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.button_label.eval(&query.into())
    }

    /// A button icon's style for `query`.
    #[must_use]
    pub fn button_icon(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.button_icon.eval(&query.into())
    }

    /// The separator's style for `query`: its colour is the `fill`, the
    /// line's width `min_size[0]` where stated, its `margin` the room round
    /// the line; it is as high as the bar's items less that margin. In a
    /// disabled bar it is asked with `DISABLED`.
    #[must_use]
    pub fn separator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.separator.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ToolbarParts {
        let query = query.into();
        ToolbarParts {
            bar: self.bar.eval(&query),
            button: self.button.eval(&query),
            button_label: self.button_label.eval(&query),
            button_icon: self.button_icon.eval(&query),
            separator: self.separator.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `toolbar.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("toolbar.bar", self.bar.dead_rules()),
            ("toolbar.button", self.button.dead_rules()),
            ("toolbar.button_label", self.button_label.dead_rules()),
            ("toolbar.button_icon", self.button_icon.dead_rules()),
            ("toolbar.separator", self.separator.dead_rules()),
        ]
    }
}
