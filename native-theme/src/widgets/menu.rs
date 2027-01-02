//! The menu (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::geometry::Edges;
use crate::layout::{MenuCheckStyle, WholePixelCentring};
use crate::marks::MarkShape;
use crate::motion::{PanelUnroll, Transition};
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

/// How a menu and the menu bar it opens from answer the keyboard and the
/// pointer ([`MenuWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MenuInteraction {
    /// Qt's `QMenu` and the `QMenuBar` it opens from, as KDE runs them (Qt
    /// 6.12.1, Breeze 6.8.4, non-native bar, X11): the keys, the focus, the
    /// mnemonic letters, Left and Right across the titles and an empty
    /// title (kde-more.md K555 to K578, K629 to K636, K642). A click on a
    /// title opens its menu with no entry active; Left and Right open the
    /// previous or next title's menu with its first entry active, wrapping
    /// at the ends, and an empty title is lit with no popup (K629); right to
    /// left the arrows follow the screen, not the titles' order (K630); a
    /// submenu entry's letter opens its submenu with its first entry
    /// active, Left closes a submenu, and a letter steps through the entries
    /// it marks, Return triggering the active one (K642).
    ///
    /// The context menu's place and its dismissal are
    /// [`LayoutMetrics::popup_placement`](crate::LayoutMetrics::popup_placement)'s
    /// and
    /// [`LayoutMetrics::context_menu_dismissal`](crate::LayoutMetrics::context_menu_dismissal)'s.
    ///
    /// A menu taller than the screen is cut to 1 less than the screen's
    /// height and scrolls by its
    /// [`scroller`](MenuWidget::scroller)s (K823, probe Q37: Qt's
    /// `SH_Menu_Scrollable`). Measured (kde-more.md K1005, probe Q45, a
    /// menu of 60 items on a screen 600 high, light and dark at 1, light at
    /// 2): the menu stands from the screen's top and is one logical pixel
    /// less high than it (599 on a screen 600 high at 1, 299 of 300 at 2); the
    /// scrollers lie inside the panel's margin at its two ends, the bottom
    /// one at once, the top one only once the menu has scrolled; they draw
    /// no ground of their own, only their
    /// [`scroller_arrow`](MenuWidget::scroller_arrow), and clip the items'
    /// text under them. The pointer resting on a scroller scrolls one item
    /// at a time, about every 50 ms (read under load). A step brings the
    /// next hidden item's edge to the scroller's height from the menu's
    /// outer edge, the vertical margin not counted: an item then ends at
    /// the menu's height less the scroller's, or starts at the scroller's
    /// height, so its last or first margin's worth of pixels
    /// (`PM_MenuVMargin`, 4) stays under the scroller, which lies from the
    /// margin to the margin plus its height. In K1005's menu (60 items at
    /// (100, 40) on a screen 600 high) the first step is 24 at 1 and 5 at 2
    /// down, 1 at 1 and 11 at 2 up (K1005, amended); a wheel notch
    /// and Down past the last item shown scroll the same way, a key's
    /// reveal stopping at the same line. Home makes the first item current
    /// and scrolls to the top, End the last and scrolls to the end, from
    /// any current item or none (K1092). Page Down makes current the item
    /// under row H − 10 (H the menu's height), whatever item was current,
    /// and scrolls that item's top to the scroller's height from the top,
    /// or to 0 where the menu had not scrolled yet; Page Up the mirror, the
    /// item under row 9 current and its bottom
    /// scrolled to the menu's height less the scroller's, or to the
    /// menu's height where the menu was at its end; each scroll stops at the
    /// menu's end, and where that item is already current only the menu
    /// scrolls (K1090, K1091: 34 of 34 key presses at 1 and at 2, a menu of
    /// 37 items; at 2 Page Down goes 0, 9, 18, 27, 36). Page Up on the first
    /// item does nothing. With no item current (the pointer moved off the
    /// menu clears it) the page keys do nothing (K1092). Up on the first
    /// item goes to the last.
    ///
    /// Not measured: a native menu bar.
    QMenu,
    /// GTK 4's `GtkPopoverMenu` and `GtkPopoverMenuBar`, as libadwaita 1.10
    /// runs them (gnome-rows.md):
    ///
    /// * **The keys that move** (GN-27, GN-89.15, GN-89.16): the first enabled
    ///   item is current as the menu opens; Down and Up, and Tab and
    ///   Shift+Tab, move one item, past the disabled ones and round the ends.
    ///   Home, End and the page keys leave the current item and scroll a long
    ///   menu.
    /// * **The keys that act** (GN-89.16, GN-89.17): Return and Space run the
    ///   current item at the key's press, or open its submenu; a marked
    ///   letter runs its item, another letter does nothing. Right on a
    ///   submenu's item opens the submenu, Left closes it. Escape closes every
    ///   level, the focus going back to the button that opened the menu. Right
    ///   to left Left and Right keep their meaning (GN-89.18).
    /// * **The pointer** (GN-89.19 to GN-89.21): an item under it is current;
    ///   on a disabled item and off the menu the last one stays so, without
    ///   its highlight. An item runs at the release of any of the three
    ///   buttons, where the press began on it; let go elsewhere nothing runs
    ///   and the menu stays open. With the pointer off it the menu stays open
    ///   until a key or a press. A menu button opens its menu at the release.
    /// * **A menu bar** (GN-89.22 to GN-89.24): a title opens its menu at the
    ///   press, and a second press closes it; F10 gives the first title the
    ///   focus, and opens nothing. On a focused title Down, Up, Return and Space open its menu,
    ///   Left and Right go to the neighbour, round the ends; in an open menu
    ///   they open the neighbour's. Escape closes every level, and the title
    ///   has the focus, as after an item has run.
    /// * **A submenu and the pointer** (GN-84.7): in a sliding menu, the
    ///   default, the pointer resting on a submenu's item only highlights
    ///   it; in a nested one it opens the submenu after
    ///   [`UiTimings::menu_hover_open_ms`](crate::UiTimings::menu_hover_open_ms),
    ///   which closes
    ///   [`UiTimings::menu_hover_close_ms`](crate::UiTimings::menu_hover_close_ms)
    ///   after the pointer moved to another item.
    /// * **A press outside a context menu** (GN-84.8): inside the window it
    ///   closes the menu at the press and does not reach what is under it;
    ///   on the desktop it closes the menu at the release.
    ///
    /// Not measured: a press on another application's window, a letter two
    /// items share, and Left in a nested submenu under GNOME's own window
    /// manager: without one it closed the whole menu (GN-89.17).
    GtkPopoverMenu,
    /// AppKit's `NSMenu`, on macOS 15 and 26 (macos-rows.md):
    ///
    /// * **Down** makes the next item current, the first where none was,
    ///   skips a disabled item and stops at the last (F2I-11.1, MENUS-4.7).
    /// * **Right** on a submenu's item opens the submenu, **Left** closes it,
    ///   the item staying current (F2I-11.3).
    /// * **The other keys**, on 26 (MAC-63.22): Up with nothing current takes
    ///   the last item, and neither end goes round; Home and Page Up take the
    ///   first item, End, Page Down and Option+Down the last. The submenu
    ///   Right opens has its first item current; one that Up or Down comes to
    ///   opens after about 210 ms, none current. Return opens a submenu and
    ///   runs a plain item; Space and Tab do nothing; Escape closes every
    ///   level. Right to left, Left opens and Right closes.
    /// * **A letter** makes the first item that begins with it current
    ///   (F2I-11.2); letters typed one soon after the other are one word,
    ///   which a pause of about 1.0 s ends (MAC-63.21, on 26).
    /// * **The pointer** over a disabled item makes none current
    ///   (MENUS-4.7).
    /// * **An item runs** at the button's release; pressed and let go beside
    ///   it, the menu closes and nothing runs (MAC-63.23, on 26).
    /// * **A press outside a context menu** closes it and does not reach
    ///   what is under it (F2I-7.1).
    NsMenu,
    /// WinUI 3's `MenuFlyout` and the `MenuBar` it opens from, as the source
    /// of WinUI 2.7.2 has them (windows.md), with what was measured of them
    /// (windows-rows.md, the rows W):
    ///
    /// * **The item active as a menu opens** (E53) is the first that can
    ///   take the focus, at every opening; its focus look shows only where
    ///   the keyboard opened the menu.
    /// * **Down and Up** (E50) go to the next and the previous item that can
    ///   take the focus, over separators and disabled items, and wrap at the
    ///   ends. Home, End and the page keys have no rule in a menu.
    /// * **Enter and Space** (E51) show the item pressed at the press and
    ///   run it at the release; another key between the two drops it. Tab is
    ///   taken and does nothing. Typed letters do nothing: only an access
    ///   key the application set acts.
    /// * **A submenu's keys** (E52): Right, Enter and Space open it at the
    ///   press, its first item active; Left and Escape close one level, and
    ///   Escape in the top menu closes the menu. Left and Right do not trade
    ///   places from right to left.
    /// * **The pointer** (E54) only lights the item under it; the active
    ///   item stays where the keys left it. An item runs at the release of a
    ///   press that began on it; leaving it drops the press, and a release
    ///   beside the menu leaves the menu open (W-76).
    /// * **A submenu and the pointer** (E54): it opens
    ///   [`UiTimings::menu_hover_open_ms`](crate::UiTimings::menu_hover_open_ms)
    ///   after the pointer came onto its item, at once on a click, and
    ///   closes
    ///   [`UiTimings::menu_hover_close_ms`](crate::UiTimings::menu_hover_close_ms)
    ///   after the pointer left. Both are Windows' `MenuShowDelay` (W-85),
    ///   400 ms where the registry holds no value.
    /// * **The menu bar** (E55): a title opens at the button's press; while
    ///   one menu is open, another title opens its own as the pointer comes
    ///   onto it. On a focused title Down, Enter and Space open its menu,
    ///   Left and Right go to the next title. In an open menu Left and
    ///   Right open the next title's menu, except on a submenu's item, where
    ///   they are the submenu's. On the bar both wrap, trade places from
    ///   right to left and pass over a title that takes no focus. A title
    ///   without items opens nothing. Escape closes a title's menu and the
    ///   focus goes back to the title (W-76).
    ///
    /// Not read: a press outside an open menu, the pointer on a disabled
    /// item, Up on a focused title.
    WinUiMenuFlyout,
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
    /// Where a menu shows the state of its checkable items
    /// ([`check_style`](Self::check_style)): the distance of the indicator,
    /// or of a mark's square and not of its ink, from the item's leading
    /// edge, and the room added before the icon or text of every item, in
    /// logical pixels; `None` where no source states it.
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
    /// How the panel unrolls as the menu opens, beside the fade
    /// [`panel`](Self::panel)'s own transition times; `None` where no source
    /// states it (it has its whole height at once).
    pub unroll: Option<PanelUnroll>,
    /// How a submenu's panel unrolls; `None` where no source states it: as
    /// [`unroll`](Self::unroll).
    pub submenu_unroll: Option<PanelUnroll>,
    /// How the menu and the menu bar it opens from answer the keyboard and
    /// the pointer; `None` where no source states it (the toolkit's own). A
    /// connector runs the stated model whatever the menu's look, and where
    /// it is `None` leaves the keys to its toolkit's own menu, or, where the
    /// toolkit has none, binds no platform key, timer or pairing rule.
    pub interaction: Option<MenuInteraction>,
    /// How an item's label is put on whole logical pixels in its room where
    /// the spare room is odd; `None` where no source states it (the
    /// toolkit's own). The baseline inside the label's line box stays its
    /// [`centre_baseline`](TextStyle::centre_baseline)'s.
    ///
    /// The room is the item less its top padding at each end: from
    /// `padding.top` below the item's top to `padding.top` above its bottom,
    /// in an item `H` high as it is laid, whatever sets that height (the
    /// label's line, the least height, the check box, the icon). The label's
    /// line `L` (the item's [`item`](Self::item) part for the query) stands
    /// at `padding.top` plus the centring's offset of `L` in a room
    /// `H − 2 × padding.top` high; under `OddPixelBelow` its top is
    /// `padding.top + floor((H − 2 × padding.top − L) / 2)` below the
    /// item's. Where the bottom padding is larger than the top one, its
    /// excess is room: Breeze lays its margin (`MenuItem_MarginHeight`, 4)
    /// at both ends round a content the largest of the text line, 20, the
    /// check box (20) and the icon, plus one pixel, which kde-breeze states
    /// as the fifth pixel of `menu.item`'s bottom padding (padding 4 above
    /// and 5 below, least height 29). So the rule gives Breeze's
    /// `4 + floor((max(L, 20) + 1 − L) / 2)` (kde-more.md K181: twelve fonts
    /// of twelve, scale 1, a 16 px icon), and beside an icon `I` taller
    /// than 20, `4 + floor((I + 1 − L) / 2)` (K181's sizing; not measured
    /// with such an icon). Paddings other than kde-breeze's 4 above and 5
    /// below are this rule's extension and were not measured. Not measured:
    /// fractional scales.
    pub label_centring: Option<WholePixelCentring>,
    /// The least space between an item's label box and its shortcut, in
    /// logical pixels: the labels stand in one column and the shortcuts in
    /// another, each shortcut ending at the item's trailing padding; `None`
    /// where no source states it (the toolkit's own space). The label's box
    /// is the one [`width_columns`](Self::width_columns)'s width rule takes.
    pub shortcut_gap: Option<f32>,
    /// The trailing room after an item's label box where the item has no
    /// shortcut, in logical pixels, in place of [`item`](Self::item)'s
    /// trailing padding: every item of a menu none of whose items has a
    /// shortcut, and for the width rule of
    /// [`width_columns`](Self::width_columns) an item without one in a menu
    /// with shortcuts too. A submenu's arrow takes no room of its own: it is
    /// laid by [`arrow_column`](Self::arrow_column), and it may reach past
    /// this room over the widest label's last glyph (kde-more.md K875: by 2
    /// device pixels at 1). `None` where no source states it (the item's
    /// trailing padding).
    pub trailing_padding_without_shortcuts: Option<f32>,
    /// The width a menu adds to every item where any of its items has an
    /// icon, and where any is checkable, in logical pixels, both where both;
    /// a submenu's arrow and a separator add nothing, and a disabled item
    /// counts as an enabled one. With it the menu's width is stated: the
    /// panel's line and padding at both sides, plus the widest item, plus the
    /// widest shortcut. An item is [`label_inset`](Self::label_inset), its
    /// label's laid width `L`, then, with a shortcut,
    /// [`shortcut_gap`](Self::shortcut_gap) and the item's trailing padding,
    /// else
    /// [`trailing_padding_without_shortcuts`](Self::trailing_padding_without_shortcuts),
    /// plus these rooms. The widest shortcut is the greatest whole-pixel
    /// advance of the menu's shortcuts (Qt's `horizontalAdvance`; a text
    /// after a tab in a label is a shortcut): the exact advance in 1/64 px
    /// (`fonts::qt_advance`) rounded to the nearest pixel, a tie up,
    /// `floor(F + 1/2)` (kde-more.md K1053: 5519 of 5519 strings in Noto Sans 10 at
    /// 1, 1.25, 1.5 and 2, 89 ties all up; other fonts not read), added to
    /// every item, one
    /// without a shortcut too. `L` is the width of the box Qt lays the label
    /// in, its mnemonic marker left out, `QFontMetrics::boundingRect(QRect(),
    /// TextSingleLine | TextShowMnemonic, label).width()` (kde-more.md K897,
    /// K898, K899): the ceiling of the label's advance, in 1/64 px, plus the
    /// overhang of its last glyph's box past that glyph's advance rounded to
    /// a whole pixel, halves up. That is the natural width
    /// `fonts::qt_natural_width` gives (behind the `text-width` feature) for
    /// the label's text, its mnemonic markers stripped (K938: 50 790 of 50
    /// 790 labels in Noto Sans at 9, 10 and 11 pt, Hack and Noto Sans Italic
    /// at 10 pt, scales 1, 1.25 and 2). It is not the bounding width of the
    /// text that `fonts::qt_bounding_width` gives (Qt's `boundingRect(text)`,
    /// "Open" 33 where `L` is 34), nor the advance's ceiling alone. The rooms do
    /// not move a label: [`icon_text_gap`](Self::icon_text_gap) and
    /// [`check_column`](Self::check_column) place it. The width is the same
    /// in logical pixels at every scale read (1, 1.25 and 2, K901). Not
    /// read: a least width below 42, icons larger than 16 (K900, K901).
    /// `spacing_scale` scales the rooms as it scales `check_column`: each
    /// holds an icon's or an indicator's size and the spacing beside it.
    /// `None` where no source states it (the toolkit's own width).
    pub width_columns: Option<[f32; 2]>,
    /// The shape of a checked item's check mark, in place of
    /// [`Marks::check`](crate::Marks::check) in a menu alone (WinUI's menu
    /// has a thinner glyph than its check box, fits.md M6). `None` where no
    /// source states it: `Marks::check`.
    pub check_shape: Option<MarkShape>,
    /// The shape of a submenu's arrow, pointing down and turned as
    /// [`Marks::arrow`](crate::Marks::arrow) is, drawn in its place by
    /// [`submenu_arrow`](Self::submenu_arrow)'s size, colour and stroke
    /// width (WinUI's glyph E974). `None` where no source states it:
    /// `Marks::arrow`.
    pub submenu_arrow_shape: Option<MarkShape>,
    /// How often a [`scroller`](Self::scroller) under the pointer scrolls the
    /// menu one step, in milliseconds; `None` where no source states it (the
    /// toolkit's own). How far a step goes is
    /// [`interaction`](Self::interaction)'s.
    pub scroll_step_ms: Option<u32>,
    /// The part of its view, `0.0..=1.0`, by which Page Up and Page Down
    /// scroll a menu cut to its window, where
    /// [`interaction`](Self::interaction) has the page keys scroll the menu
    /// and not move over its items ([`MenuInteraction::GtkPopoverMenu`]);
    /// `None` where no source states it (the toolkit's own).
    pub page_scroll: Option<f32>,
    pub(crate) panel: PartRules,
    pub(crate) item: PartRules,
    pub(crate) item_label: TextRules,
    pub(crate) shortcut: TextRules,
    pub(crate) icon: IconRules,
    pub(crate) check: IconRules,
    pub(crate) submenu_arrow: IconRules,
    pub(crate) separator: PartRules,
    pub(crate) scroller: PartRules,
    pub(crate) scroller_arrow: IconRules,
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
    /// A checked item's mark.
    pub check: IconStyle,
    /// The arrow of an item that opens a submenu.
    pub submenu_arrow: IconStyle,
    /// The line between groups of items.
    pub separator: PartStyle,
    /// A scroller of a menu taller than the screen.
    pub scroller: PartStyle,
    /// The arrow in a scroller.
    pub scroller_arrow: IconStyle,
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
            unroll: None,
            submenu_unroll: None,
            interaction: None,
            label_centring: None,
            shortcut_gap: None,
            trailing_padding_without_shortcuts: None,
            width_columns: None,
            check_shape: None,
            submenu_arrow_shape: None,
            scroll_step_ms: None,
            page_scroll: None,
            panel,
            item,
            item_label,
            shortcut,
            icon,
            check: unstated_icon(),
            submenu_arrow,
            separator,
            scroller: unstated_part(),
            scroller_arrow: unstated_icon(),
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

    /// The style for `query` of the mark a checked item shows where
    /// [`check_style`](Self::check_style) is [`MenuCheckStyle::Mark`], asked
    /// with the item's flags: its size, its colour and its stroke width; its
    /// shape is [`check_shape`](Self::check_shape)'s. Where it states no
    /// colour, the mark has the colour of the item's text,
    /// [`item_label`](Self::item_label)'s at the same flags, and never that
    /// of a check box's mark
    /// ([`CheckboxWidget::checkmark`](crate::CheckboxWidget::checkmark)),
    /// which is made for the box's fill; where it states no size or no
    /// stroke width, those are the check box's mark's.
    #[must_use]
    pub fn check(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.check.eval(&query.into())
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

    /// The style for `query` of a scroller: a menu taller than the screen is
    /// cut to it and scrolled by its scrollers, which lie where the menu's
    /// [`interaction`](MenuWidget::interaction) says. Its box
    /// (`min_size[1]` and `max_size[1]` its height) and, where stated, its
    /// look.
    #[must_use]
    pub fn scroller(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.scroller.eval(&query.into())
    }

    /// The style for `query` of a scroller's arrow, which points the way
    /// the scroller scrolls.
    #[must_use]
    pub fn scroller_arrow(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.scroller_arrow.eval(&query.into())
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
            check: self.check.eval(&query),
            submenu_arrow: self.submenu_arrow.eval(&query),
            separator: self.separator.eval(&query),
            scroller: self.scroller.eval(&query),
            scroller_arrow: self.scroller_arrow.eval(&query),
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
            ("menu.check", self.check.dead_rules()),
            ("menu.submenu_arrow", self.submenu_arrow.dead_rules()),
            ("menu.separator", self.separator.dead_rules()),
            ("menu.scroller", self.scroller.dead_rules()),
            ("menu.scroller_arrow", self.scroller_arrow.dead_rules()),
        ]
    }
}
