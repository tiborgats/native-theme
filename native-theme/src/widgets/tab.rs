//! The tab bar (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::layout::TabIndicatorSide;
use crate::query::{TabQuery, TabVariant};
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A rule set's matcher of a [`TabVariant`]: `None` matches every variant.
type TabMatcher = Option<TabVariant>;

/// How a tab bar answers the keyboard and the pointer
/// ([`TabWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TabInteraction {
    /// Qt's `QTabBar` and the `QTabWidget` that holds it, as KDE runs them
    /// (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The focus** is always the selected tab's, only the current tab
    ///   drawn focused (kde-more.md K231, K164). So a focused tab that is
    ///   not selected does not exist.
    /// * **The bar's keys**: Left and Right, with Ctrl or without, make the
    ///   previous and the next enabled tab current at once, swapped from
    ///   right to left, and stop at the ends; Home, End and every other key
    ///   do nothing (K231, K936).
    /// * **Ctrl+Tab** in a tabbed pane, from its page or its bar, makes the
    ///   next tab current and Ctrl+Shift+Tab the previous one, each going
    ///   round at the ends and passing over a disabled tab, the same from
    ///   right to left; from the page the focus goes into the new page, from
    ///   the bar it stays on the bar. Ctrl+Page Up and Ctrl+Page Down do
    ///   nothing (K936).
    /// * **The wheel** over the bar (K937): a mouse's notch (an angle of 120
    ///   eighths of a degree, up and down or sideways; Ctrl changes nothing)
    ///   makes the next tab current turned down (Qt's `angleDelta` −120) and
    ///   the previous one turned up, stopping at the ends, parts of a notch
    ///   adding up; the bar scrolls to show the tab it chose. A touchpad's
    ///   pixels sideways scroll a bar too long for its tabs by exactly those
    ///   pixels, by their own sign, the same from right to left, held at the
    ///   bar's ends, and never change the current tab; its pixels up and
    ///   down do nothing, and on a bar whose tabs fit nothing scrolls.
    ///
    /// Not measured, and so left to the toolkit's own under this rule: a
    /// held arrow's repeats, and whether a press chooses a tab at the press
    /// or at the release.
    QTabBar,
}

/// A tab bar and its tabs. The current tab is queried with `SELECTED`; its
/// indicator is `indicator(SELECTED)`, whose thickness is an exact height
/// (`min_size[1]` equal to `max_size[1]`). At rest the indicator is unstated,
/// so the line is drawn for the selected tab only.
///
/// A selected tab whose stroke has a bottom side of width 0 is open to its
/// page: the tab's fill runs on into it, the tab's side lines go down to the
/// page, and a line along the bar's or the page's edge stops at them, with
/// nothing between the two.
///
/// Every tab keeps the room of the selected tab's line: a tab's padding, at
/// rest and in every state, counts from the inner edge of
/// `tab(SELECTED)`'s stroke, side by side, each side's own width (none where
/// a side has no line), so a label does not move when its tab is chosen and
/// the tab's box is the same in every state.
///
/// The indicator states its own corners (kde-breeze the selected tab's two
/// upper ones, kde-more.md K249); where it states none they are square, not
/// the tab's. Where one is rounder than the indicator is thick, the indicator
/// is that rounded outline cut off at its thickness, not a line whose radius
/// is made smaller to fit it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between adjacent tabs, in logical pixels; `None` where no
    /// source states it.
    pub item_gap: Option<f32>,
    /// The edge of the selected tab its indicator lies along, for tabs above
    /// their pages; `None` where no source states it.
    pub indicator_side: Option<TabIndicatorSide>,
    /// The radius of the outward curves at the selected tab's two feet,
    /// which spread its fill into the bar's edge; `None` where the
    /// platform's selected tab does not curve out.
    pub active_outward_corner_radius: Option<f32>,
    /// Whether the line a document bar ([`TabVariant::Document`]) stands on,
    /// the bottom side of its `bar`'s stroke, is one device pixel thick at
    /// every display scale whatever its stated width (`true`), or is as
    /// thick as stated, in logical pixels (`false`); `None` where no source
    /// states it (the toolkit's own line). Where it is stated, the line, the
    /// framed bar's too, lies under the tabs, in the bar's last row below
    /// their height, not across the tabs' own last row: the bar is as high as
    /// its tabs and the line, the tabs standing on it.
    pub document_line_one_device_pixel: Option<bool>,
    /// How the bar answers the keyboard and the pointer: which keys and
    /// which turns of the wheel choose a tab, and where the focus stands;
    /// `None` where no source states it (the
    /// toolkit's own). A connector runs the stated model whatever the bar's
    /// look. Where it is `None` the connector leaves the keys to its
    /// toolkit's own tab bar (gpui-base's `Tabs` moves the focus with the
    /// arrows, going round, and Home and End, and chooses by Enter or Space;
    /// iced_aw's `TabBar` chooses at a left press and binds no key or wheel),
    /// and where its toolkit has none keeps a press choosing a tab, the
    /// application's callbacks and the toolkit's focus traversal, and binds
    /// no platform key.
    pub interaction: Option<TabInteraction>,
    pub(crate) bar: PartRules<TabMatcher>,
    pub(crate) tab: PartRules<TabMatcher>,
    pub(crate) label: TextRules<TabMatcher>,
    pub(crate) indicator: PartRules<TabMatcher>,
    pub(crate) close_button: PartRules<TabMatcher>,
    pub(crate) close_icon: IconRules<TabMatcher>,
    /// Where the preset derives a tab's padding above and below its label
    /// from the tab's height, which comes from the label's face (its font
    /// height), and the label's text line: that height and the width the
    /// padding above leaves out (the selected tab's line along its top), the
    /// padding below half of what the line leaves of the height, the padding
    /// above that less the width. A patch that changes the label's line alone
    /// derives them again, one that changes its face takes them away
    /// ([`ResolvedTheme::apply_patch`]).
    ///
    /// [`ResolvedTheme::apply_patch`]: crate::ResolvedTheme::apply_patch
    pub(crate) padding_from_height: Option<[f32; 2]>,
}

/// The parts of a tab bar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TabParts {
    /// The strip behind the tabs.
    pub bar: PartStyle,
    /// A tab.
    pub tab: PartStyle,
    /// A tab's text.
    pub label: TextStyle,
    /// The line that marks the current tab.
    pub indicator: PartStyle,
    /// A tab's close button.
    pub close_button: PartStyle,
    /// The close button's icon.
    pub close_icon: IconStyle,
}

impl TabWidget {
    /// A tab bar of these rule sets and metrics.
    #[allow(
        clippy::too_many_arguments,
        reason = "one rule set per part of spec §5's table, and its metrics"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        bar: PartRules<TabMatcher>,
        tab: PartRules<TabMatcher>,
        label: TextRules<TabMatcher>,
        indicator: PartRules<TabMatcher>,
        close_button: PartRules<TabMatcher>,
        close_icon: IconRules<TabMatcher>,
        item_gap: Option<f32>,
        indicator_side: Option<TabIndicatorSide>,
        active_outward_corner_radius: Option<f32>,
    ) -> Self {
        Self {
            origin,
            item_gap,
            indicator_side,
            active_outward_corner_radius,
            document_line_one_device_pixel: None,
            interaction: None,
            bar,
            tab,
            label,
            indicator,
            close_button,
            close_icon,
            padding_from_height: None,
        }
    }

    /// A tab bar that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_part(),
            unstated_part(),
            unstated_icon(),
            None,
            None,
            None,
        )
    }

    /// Whether the tab bar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The strip's style for `query`.
    #[must_use]
    pub fn bar(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.bar.eval(&query.into())
    }

    /// A tab's style for `query`.
    #[must_use]
    pub fn tab(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.tab.eval(&query.into())
    }

    /// A tab's text style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<TabQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The indicator's style for `query`: its colour is the `fill`.
    #[must_use]
    pub fn indicator(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.indicator.eval(&query.into())
    }

    /// The close button's style for `query`.
    #[must_use]
    pub fn close_button(&self, query: impl Into<TabQuery>) -> PartStyle {
        self.close_button.eval(&query.into())
    }

    /// The close icon's style for `query`.
    #[must_use]
    pub fn close_icon(&self, query: impl Into<TabQuery>) -> IconStyle {
        self.close_icon.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<TabQuery>) -> TabParts {
        let query = query.into();
        TabParts {
            bar: self.bar.eval(&query),
            tab: self.tab.eval(&query),
            label: self.label.eval(&query),
            indicator: self.indicator.eval(&query),
            close_button: self.close_button.eval(&query),
            close_icon: self.close_icon.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `tab.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("tab.bar", self.bar.dead_rules()),
            ("tab.tab", self.tab.dead_rules()),
            ("tab.label", self.label.dead_rules()),
            ("tab.indicator", self.indicator.dead_rules()),
            ("tab.close_button", self.close_button.dead_rules()),
            ("tab.close_icon", self.close_icon.dead_rules()),
        ]
    }
}
