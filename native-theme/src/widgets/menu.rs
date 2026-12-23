//! The menu (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Edges;
use crate::layout::MenuCheckStyle;
use crate::motion::Transition;
use crate::query::StyleQuery;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// A heading inside a menu, its text followed by a line to the item's end:
/// the room the heading's text and line stand in.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct MenuSection {
    /// The padding inside the item's width that the text and the line stand
    /// in, the text centred across it, in logical pixels.
    pub padding: Edges,
    /// The heading's least height, in logical pixels.
    pub min_height: f32,
    /// The space from the end of the text's advance to the line, in logical
    /// pixels.
    pub gap: f32,
}

impl MenuSection {
    /// A heading of this padding, least height and gap.
    #[must_use]
    pub fn new(padding: Edges, min_height: f32, gap: f32) -> Self {
        Self {
            padding,
            min_height,
            gap,
        }
    }
}

/// A popup menu. An item's height is `item.min_size[1]`, with `max_size[1]`
/// equal to it where the platform's row height is exact.
///
/// `panel` holds the menu's own values (its fill and any stated padding);
/// connectors fall back to `popover.panel` for the popup frame when the menu
/// states none.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MenuWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between an item's icon and its label, in logical pixels.
    pub icon_text_gap: f32,
    /// What a checkable item shows for its state; `None` where no source
    /// states it.
    pub check_style: Option<MenuCheckStyle>,
    /// Where a menu shows its check marks as indicators
    /// ([`MenuCheckStyle::Indicator`]): the indicator's distance from the
    /// item's leading edge, and the room added before the icon or text of
    /// every item, in logical pixels; `None` where no source states it.
    pub check_column: Option<[f32; 2]>,
    /// The submenu's panel from its menu's edge, and from the top of the item
    /// that opened it, in logical pixels; negative where it overlaps. `None`
    /// where no source states it.
    pub submenu_offset: Option<[f32; 2]>,
    /// A heading inside the menu, the same in every state; it states nothing
    /// where no source states one.
    pub section_label: TextStyle,
    /// A heading's room: its padding, least height and the gap from its text
    /// to its line; `None` where no source states it.
    pub section: Option<MenuSection>,
    /// The column of an item's submenu arrow: its distance from the item's
    /// trailing edge and its width, in logical pixels, the arrow centred in
    /// it; `None` where no source states it (the arrow is the row's last
    /// content).
    pub arrow_column: Option<[f32; 2]>,
    /// The label's distance from the item's leading edge in a menu none of
    /// whose items has an icon, in logical pixels; in a menu with check
    /// indicators, [`check_column`](Self::check_column)'s room is added to
    /// it. `None` where no source states it (the item's leading padding).
    pub label_inset: Option<f32>,
    /// How the panel vanishes: its opacity from 1 to 0 over this transition;
    /// `None` where no source states it (it is gone at once).
    pub exit_transition: Option<Transition>,
    pub(crate) panel: PartRules,
    pub(crate) item: PartRules,
    pub(crate) item_label: TextRules,
    pub(crate) shortcut: TextRules,
    pub(crate) icon: IconRules,
    pub(crate) submenu_arrow: IconRules,
    pub(crate) separator: PartRules,
}

/// The parts of a menu for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MenuParts {
    /// The popup's box.
    pub panel: PartStyle,
    /// An item.
    pub item: PartStyle,
    /// An item's text.
    pub item_label: TextStyle,
    /// An item's keyboard shortcut.
    pub shortcut: TextStyle,
    /// An item's icon.
    pub icon: IconStyle,
    /// The arrow of an item that opens a submenu.
    pub submenu_arrow: IconStyle,
    /// The line between groups of items.
    pub separator: PartStyle,
}

impl MenuWidget {
    /// A menu of these rule sets and metrics.
    #[allow(
        clippy::too_many_arguments,
        reason = "one rule set per part of spec §5's table, and its metric"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        panel: PartRules,
        item: PartRules,
        item_label: TextRules,
        shortcut: TextRules,
        icon: IconRules,
        submenu_arrow: IconRules,
        separator: PartRules,
        icon_text_gap: f32,
    ) -> Self {
        Self {
            origin,
            icon_text_gap,
            check_style: None,
            check_column: None,
            submenu_offset: None,
            section_label: TextStyle::default(),
            section: None,
            arrow_column: None,
            label_inset: None,
            exit_transition: None,
            panel,
            item,
            item_label,
            shortcut,
            icon,
            submenu_arrow,
            separator,
        }
    }

    /// A menu that states nothing: every part's base style empty, no rule,
    /// the metric its type's default.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_text(),
            unstated_icon(),
            unstated_icon(),
            unstated_part(),
            f32::default(),
        )
    }

    /// Whether the menu is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The popup box's style for `query`.
    #[must_use]
    pub fn panel(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.panel.eval(&query.into())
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

    /// The shortcut's text style for `query`.
    #[must_use]
    pub fn shortcut(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.shortcut.eval(&query.into())
    }

    /// An item icon's style for `query`.
    #[must_use]
    pub fn icon(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.icon.eval(&query.into())
    }

    /// The submenu arrow's style for `query`.
    #[must_use]
    pub fn submenu_arrow(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.submenu_arrow.eval(&query.into())
    }

    /// The separator's style for `query`: its colour is the `fill`.
    #[must_use]
    pub fn separator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.separator.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> MenuParts {
        let query = query.into();
        MenuParts {
            panel: self.panel.eval(&query),
            item: self.item.eval(&query),
            item_label: self.item_label.eval(&query),
            shortcut: self.shortcut.eval(&query),
            icon: self.icon.eval(&query),
            submenu_arrow: self.submenu_arrow.eval(&query),
            separator: self.separator.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `menu.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("menu.panel", self.panel.dead_rules()),
            ("menu.item", self.item.dead_rules()),
            ("menu.item_label", self.item_label.dead_rules()),
            ("menu.shortcut", self.shortcut.dead_rules()),
            ("menu.icon", self.icon.dead_rules()),
            ("menu.submenu_arrow", self.submenu_arrow.dead_rules()),
            ("menu.separator", self.separator.dead_rules()),
        ]
    }
}
