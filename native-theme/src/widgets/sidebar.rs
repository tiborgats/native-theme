//! The sidebar (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::query::StyleQuery;
use crate::style::{IconStyle, PartStyle, TextStyle};

/// How a sidebar's list of pages answers the keyboard and the pointer
/// ([`SidebarWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum SidebarInteraction {
    /// KDE's `KPageView` page list (`KPageListView`, in its `FlatList` and
    /// `List` faces; Qt 6.12.1, Breeze 6.8.4): the current item, its keys and
    /// the pairing of presses of
    /// [`ListInteraction::QtItemView`](crate::ListInteraction::QtItemView)
    /// (kde-more.md K278; the page list in K537 and K549), and besides:
    /// on a current, unselected item, Enter and Return activate it at each
    /// press and leave it unselected, the page unchanged, and Space selects
    /// it again, a second Space changing nothing (K360); a key that cannot
    /// move leaves the current, unselected item so, its frame kept, and does
    /// not select it again (K301). Its part-shown row waits to be scrolled
    /// whole as a list's does, one double-click interval after a left, right
    /// or middle press, a key ending the wait and the focus leaving by Tab
    /// not (K779). A right or a middle press on a row chooses it, shows its
    /// page and gives the list the focus, as a left one; a press under the
    /// rows gives the focus and keeps the current row and its page (K789).
    /// Page Down and Page Up move the current row by the rows wholly shown
    /// less one, the page following, Ctrl+Page Down acting as Page Down, and
    /// no page key reaches what is round the list (K791).
    ///
    /// Not measured: other scales than 1, the `Tree` and `Tabbed` faces, and
    /// a `KPageDialog`.
    KPageView,
    /// libadwaita 1.10's sidebar, an `AdwSidebar`, a list box within
    /// (gnome-rows.md GN-83.19, GN-89.13, GN-89.14):
    ///
    /// * **The keys that select**: Down and Up select the next and the
    ///   previous item, Home and End the first and the last, Page Down and
    ///   Page Up move by a page, the focus going with the selection;
    ///   Shift+Down acts as Down. At an end a moving key gives the focus to
    ///   the next or the previous control and leaves the selection, where a
    ///   `GtkListBox` of the class `navigation-sidebar` stays. Left, Right
    ///   and letters do nothing.
    /// * **The focus alone**: each of them with Ctrl moves it and leaves the
    ///   selection; Space, Ctrl+Space and Return then select the focused item
    ///   and activate it.
    /// * **Tab** and Shift+Tab leave the sidebar, and into it go to the
    ///   selected item.
    /// * **A click** selects, activates and takes the focus at the release, on
    ///   the selected item too; let go on another item or off, nothing. The
    ///   secondary button opens the menu of the item pressed, at the press,
    ///   and selects nothing; the Menu key and Shift+F10 open the selected
    ///   item's.
    ///
    /// A disabled item is passed over, where GTK selects it and keeps the
    /// focus (as [`ListInteraction::GtkListBox`](crate::ListInteraction::GtkListBox)
    /// says).
    ///
    /// Not measured: right to left.
    GtkListBox,
    /// AppKit's source list, an `NSTableView` or an `NSOutlineView`, on macOS
    /// 15 and 26: it answers as
    /// [`ListInteraction::NsTableView`](crate::ListInteraction::NsTableView)
    /// in every case read (macos-rows.md F2I-3.1 to F2I-3.5, MAC-48.1,
    /// MAC-63.19 to MAC-63.21) but one: a press dragged over the rows takes
    /// the choice along and selects no range (MAC-63.20).
    NsOutlineView,
    /// WinUI 3's `NavigationView` with its pane at the side, as the source
    /// of WinUI 2.7.2 has it (windows.md):
    ///
    /// * **The focus alone** (E45): Down and Up move it, the page and the
    ///   selection staying. Down on an open parent goes to its first child,
    ///   Up on a first child to its parent, Up under an open parent to its
    ///   last shown child. Home and End focus the first and the last item of
    ///   the group the focused one is in, the menu or the footer. Nothing
    ///   wraps.
    /// * **Enter and Space** (E46) act at the press, and not again while
    ///   held: the focused item is selected and its page shown, a parent is
    ///   opened or closed. Alt+Space is the window's.
    /// * **Left and Right** (E47) are no tree's keys: they only go to the
    ///   next control on that side, inside the pane. The page keys have no
    ///   rule, and typed letters search nothing. Alt+Left closes a pane laid
    ///   over the page.
    /// * **A click** (E48) acts at the release on the item: it selects the
    ///   item, shows its page, opens or closes a parent, and then gives the
    ///   item the focus. The press shows the pressed look; a release outside
    ///   the item does nothing.
    /// * **Tab** (E49): the menu is one stop and the footer another; Tab
    ///   into a group goes to its selected item, Tab from any item leaves
    ///   the group, Shift+Tab too but from an open parent's child (below).
    ///   Where the group has no selected one (E108), Tab goes to its first
    ///   item that can take the focus and Shift+Tab to its last, inside an
    ///   open parent the last child shown; the item that had the focus before
    ///   is not remembered, and nothing is selected by it.
    ///   Shift+Tab from the last child of an open parent goes to the parent
    ///   itself, and only from there out of the group (windows-rows.md
    ///   W-144; the step after the parent was not pressed).
    ///
    /// Not read: a disabled item, Ctrl or Shift with these keys but Tab, the
    /// right and the middle button, an item shown in part.
    WinUiNavigationView,
}

/// How wide a sidebar is ([`SidebarWidget::width`]), in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum SidebarWidth {
    /// This width at every width of the window.
    Fixed(f32),
    /// A part of the window's width within two bounds.
    Fraction {
        /// The part, above 0 and at most 1.
        of_window: f32,
        /// The least width, at the theme's text scale.
        min: f32,
        /// The greatest width, at the theme's text scale; `None` where there
        /// is none.
        max: Option<f32>,
    },
}

impl SidebarWidth {
    /// The sidebar's width in a window `window_width` wide.
    #[must_use]
    pub fn in_window(self, window_width: f32) -> f32 {
        match self {
            Self::Fixed(width) => width,
            Self::Fraction {
                of_window,
                min,
                max,
            } => {
                let width = (of_window * window_width).max(min);
                max.map_or(width, |max| width.min(max))
            }
        }
    }
}

/// A sidebar: its panel, its items and the headers of its sections. The
/// selected item is the one queried with `SELECTED`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SidebarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between adjacent items, in logical pixels; `None` where no
    /// source states it.
    pub item_gap: Option<f32>,
    /// The sidebar's width; `None` where no source states it.
    pub width: Option<SidebarWidth>,
    /// An item's leading icon from the item's side, counted as the item's
    /// padding is, in logical pixels; `None` where no source states it (the
    /// icon stands at the item's padding).
    pub icon_inset: Option<f32>,
    /// The space between an item's leading icon and its text, in logical
    /// pixels; `None` where no source states it.
    pub icon_text_gap: Option<f32>,
    /// The height a leading icon adds to its item, in logical pixels: the
    /// content of an item with an icon is as high as the larger of the text's
    /// line and the icon, plus this, and the item's padding comes on top;
    /// `None` where no source states it (the larger of the two alone).
    pub icon_room: Option<f32>,
    /// The least height of a section's heading, its text centred in it, in
    /// logical pixels: a higher line of text makes it as high as the line.
    /// `None` where no source states it (the toolkit's own).
    pub section_header_height: Option<f32>,
    /// The room above a section's heading that stands after other rows, in
    /// logical pixels; `None` where no source states it (the toolkit's own).
    pub section_header_room_above: Option<f32>,
    /// The distance of a heading's text from the sidebar's side, in logical
    /// pixels; `None` where no source states it (the toolkit's own).
    pub section_header_inset: Option<f32>,
    /// How the list of pages answers the keyboard and the pointer; `None`
    /// where no source states it (the toolkit's own). A connector runs the
    /// stated model whatever the sidebar's look, and where it is `None`
    /// leaves the keys to its toolkit's own sidebar, or, where the toolkit
    /// has none, binds no platform key, timer or pairing rule.
    pub interaction: Option<SidebarInteraction>,
    /// Whether a row is chosen when it is pressed. `Some(false)`: the held
    /// row is drawn as at rest and is chosen at the release over the same
    /// row. `None` where no source states it (as [`Self::interaction`] says).
    pub selects_at_press: Option<bool>,
    pub(crate) container: PartRules,
    pub(crate) item: PartRules,
    pub(crate) item_label: TextRules,
    pub(crate) item_icon: IconRules,
    pub(crate) section_header: TextRules,
    pub(crate) item_focus: PartRules,
    pub(crate) selection_indicator: PartRules,
}

/// The parts of a sidebar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SidebarParts {
    /// The panel.
    pub container: PartStyle,
    /// An item.
    pub item: PartStyle,
    /// An item's text.
    pub item_label: TextStyle,
    /// An item's icon.
    pub item_icon: IconStyle,
    /// A section's header text.
    pub section_header: TextStyle,
    /// The bar at the start of the selected item.
    pub selection_indicator: PartStyle,
}

impl SidebarWidget {
    /// A sidebar of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules,
        item: PartRules,
        item_label: TextRules,
        item_icon: IconRules,
        section_header: TextRules,
        item_gap: Option<f32>,
    ) -> Self {
        Self {
            origin,
            item_gap,
            width: None,
            icon_inset: None,
            icon_text_gap: None,
            icon_room: None,
            section_header_height: None,
            section_header_room_above: None,
            section_header_inset: None,
            interaction: None,
            selects_at_press: None,
            container,
            item,
            item_label,
            item_icon,
            section_header,
            item_focus: unstated_part(),
            selection_indicator: unstated_part(),
        }
    }

    /// A sidebar that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_part(),
            unstated_text(),
            unstated_icon(),
            unstated_text(),
            None,
        )
    }

    /// Whether the sidebar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The panel's style for `query`.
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

    /// An item icon's style for `query`.
    #[must_use]
    pub fn item_icon(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.item_icon.eval(&query.into())
    }

    /// A section header's text style for `query`.
    #[must_use]
    pub fn section_header(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.section_header.eval(&query.into())
    }

    /// The style for `query` of the frame round the current item, the one the
    /// keys act on, of a sidebar that holds the focus: its stroke, and its
    /// fill where it states one, in the item's box inset by its `margin` and
    /// rounded by its `corners`, drawn over the [`item`](Self::item)'s fill,
    /// a hover's too. The item's box is the item's rectangle, its margin
    /// included; in an item with a leading icon it begins the item's leading
    /// margin and padding before the text, the icon outside it. It is asked
    /// for the current item alone, with the flags the item is asked with and
    /// `FOCUSED`, `FOCUS_VISIBLE` too where the keys gave the focus,
    /// `DISABLED` where the item is disabled in a sidebar that is not; never
    /// in a sidebar without the focus, a disabled one among them. Where it
    /// states neither fill nor stroke, the toolkit's own way of showing the
    /// current item. As [`ListWidget::item_focus`](crate::ListWidget::item_focus);
    /// `kde-breeze`'s sidebar is a list view and states the list's frame,
    /// the disabled item's too, which was measured on a list, not on the
    /// sidebar.
    #[must_use]
    pub fn item_focus(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.item_focus.eval(&query.into())
    }

    /// The style for `query` of the bar at the start of the selected item,
    /// asked with the item's flags and drawn over the [`item`](Self::item)'s
    /// fill, as [`ListWidget::selection_indicator`](crate::ListWidget::selection_indicator).
    #[must_use]
    pub fn selection_indicator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.selection_indicator.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> SidebarParts {
        let query = query.into();
        SidebarParts {
            container: self.container.eval(&query),
            item: self.item.eval(&query),
            item_label: self.item_label.eval(&query),
            item_icon: self.item_icon.eval(&query),
            section_header: self.section_header.eval(&query),
            selection_indicator: self.selection_indicator.eval(&query),
        }
    }

    /// The dead rules of each rule set, named `sidebar.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        vec![
            ("sidebar.container", self.container.dead_rules()),
            ("sidebar.item", self.item.dead_rules()),
            ("sidebar.item_label", self.item_label.dead_rules()),
            ("sidebar.item_icon", self.item_icon.dead_rules()),
            ("sidebar.section_header", self.section_header.dead_rules()),
            ("sidebar.item_focus", self.item_focus.dead_rules()),
            (
                "sidebar.selection_indicator",
                self.selection_indicator.dead_rules(),
            ),
        ]
    }
}
