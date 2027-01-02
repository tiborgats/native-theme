//! [`Table`]: egui_extras' table in the theme's frame, header and rows (the 0.8.3 spec, E7).
//!
//! A layer over [`egui_extras::TableBuilder`], which keeps the widths, resizing, scrolling and
//! virtual rows, but from right to left, and where the theme states Qt's header sections, where
//! the table resizes its columns itself ([`Look::columns`]): the frame round table and scroll
//! bar is `list.container`'s, a title ([`Look::title`]) is `list.header`'s section with its
//! label, its line to the title before it and the sort arrow, and a body row ([`Rows::row`]) is
//! filled as `list.row` and `list.highlight` state it.

pub use egui_extras;

mod column;
mod resize;
mod select;
mod walked;

pub use column::Column;
pub use select::Selection;

use std::cell::{Cell, RefCell};

use egui::response::Flags;
use egui_extras::{TableBody, TableBuilder, TableRow};
use native_theme_egui::convert::{to_corner_radius, to_margin};
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, HeaderLinePlacement, IconStated, ListInteraction, ListKind, ListQuery, ListVariant,
    PartStated, PartStyle, RasterRule, ResolvedTheme, RowEdge, StyleQuery, TextStated, TextStyle,
    TitleAlign, WidgetState,
};
use native_theme_egui::pixels::{DeviceBox, ThinPen};
use native_theme_egui::{
    NativeThemeUiExt as _, Role, RoleVariant, ScrollBars, ThemeAtlas, press_focuses_view,
    register_focus_container, register_focus_shape,
};

use crate::indicator::{
    Outline, clip_box, inset, item_focus_shapes, line_inset, under_line, under_side_line,
};
use crate::part_rings::{self, ViewRing};
use crate::row_walk::{Walk, at_release};
use crate::{fade, layers, marks, menu, motion, popups, reads, scope, small_parts, text, views};

/// A column's sort, which a sorted title shows ([`Look::title`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// An egui_extras table in the theme's look.
///
/// **Tier C** (the 0.8.3 spec, E7). [`Table::show`] opens the `Role::List` scope, draws
/// `list.container`'s frame round table and scroll bar (its fill, line, corners, padding and
/// layers; `FOCUSED` with [`Table::focused`], `HOVER` under the pointer, from one to the other by
/// the part's fades or transition, as a title's section by `list.header`'s), draws the bar as
/// [`ScrollBars`] does, and hands the caller a
/// `TableBuilder` inside it with the [`Look`] its titles and rows are drawn by. egui_extras' own
/// stripe, hover and selection fills are transparent there: [`Rows::row`] draws them under each
/// row. The focus ring of `list.row` goes round the whole current row, whichever cell holds the
/// focus, and `list.container`'s round the frame, each none where the part states none; where
/// neither says anything of a focus, the theme's ring goes round that cell. The resize lines take
/// `splitter.handle`'s colours. In a disabled `Ui` every part is asked
/// with `DISABLED`, the grid's lines in `list.grid_color_disabled`. Where the columns end before
/// the view (`TableBuilder::auto_shrink(false)`), the row of the titles goes on to its edge in
/// `list.header_rest`, in the header's look where unstated. From right to left
/// (`ThemeContext::direction`) the table is mirrored where its columns come through
/// [`Look::columns`] and its cells through [`Look::each_col`] (kde-more.md K246). With no atlas
/// installed, the builder is egui_extras' own in the calling `Ui` and the look egui's.
#[must_use = "You should call `.show(..)`"]
pub struct Table<'a> {
    ui: &'a mut egui::Ui,
    focused: Option<bool>,
    striped: Option<bool>,
    backdrop: Option<egui::Color32>,
    resizable: Option<bool>,
    vscroll: Option<bool>,
    id_salt: Option<egui::IdSalt>,
    across: bool,
    row_count: Option<usize>,
    rows_key: Option<u64>,
    sort_indicator: bool,
    changes: Vec<Change>,
    selection: Option<Selection>,
    select: Option<Vec<usize>>,
    list: bool,
    told: Option<usize>,
    disabled: Option<Vec<usize>>,
    words: Option<Box<dyn Fn(usize) -> String + 'a>>,
}

impl<'a> Table<'a> {
    /// The table as a list view's body ([`crate::list::List`]): its keys a `QListWidget`'s.
    pub(crate) fn list_view(mut self) -> Self {
        self.list = true;
        self
    }

    /// The first row the application of a list shows selected ([`crate::list::List::selected`]),
    /// laid or not: the one Tab into a `GtkListBox` goes to (GN-89.7).
    pub(crate) fn told_selected(mut self, row: Option<usize>) -> Self {
        self.told = row;
        self
    }

    /// The rows the body lays disabled ([`Rows::disabled_row`]), each by its number after the
    /// rows told inserted, removed or reordered in this pass, in place of those the passes
    /// before laid disabled: the keys, Ctrl+A and [`Table::select`] pass over a disabled row
    /// the body has not laid ([`crate::list::List::disabled`]).
    pub(crate) fn disabled_rows(mut self, rows: &[usize]) -> Self {
        self.disabled = Some(rows.to_vec());
        self
    }

    /// A table in `ui`.
    pub fn new(ui: &'a mut egui::Ui) -> Self {
        Self {
            ui,
            focused: None,
            striped: None,
            backdrop: None,
            resizable: None,
            vscroll: None,
            id_salt: None,
            across: false,
            row_count: None,
            rows_key: None,
            sort_indicator: false,
            changes: Vec::new(),
            selection: None,
            select: None,
            list: false,
            told: None,
            disabled: None,
            words: None,
        }
    }

    /// The text of each row by its number, which typed letters go to the first row beginning
    /// with, asked only as a letter is typed while the table has the focus under a model whose
    /// letters do that (`list.interaction` `NsTableView`, F2I-3.3); without it letters do
    /// nothing.
    pub fn row_text(mut self, text: impl Fn(usize) -> String + 'a) -> Self {
        self.words = Some(Box::new(text));
        self
    }

    /// The table keeps its selection itself, of rows or columns, one or several, or selects
    /// nothing, as a `QTableWidget` of that selection behaviour and mode, where the theme states
    /// `list.interaction` `QtItemView`; [`Look::selected_rows`] and [`Look::selected_columns`]
    /// read it, and the `selected` an application gives [`Rows::row`] is not read. The keys and
    /// presses change it as KDE's view (kde-more.md K274, K277, K1172, K1173; probes Q77 and
    /// Q78, K1258 to K1270, K1273 to K1279): a plain move, Tab (as Right, from a row's
    /// end to the next row's start), Shift+Tab (as Left) or a click selects its row (its
    /// column) alone, the anchor set there (K1259); a middle press acts as a left one, a
    /// press on a selected row among several keeping them until its release (K1261), any
    /// release over the row, a press held long as a short one (K474, held 1 s), one moved on
    /// the row or dragged off it and back chosen at its release over it, a release off the
    /// row changing nothing (those three not measured; the same for the Ctrl press below); a
    /// touch held past egui's click duration and a press whose body the user scrolled while it
    /// waited (not a scroll still moving at the press, nor the table's own to its current row)
    /// choose nothing at the release (not measured; [`Look::chosen_by_release`]).
    /// Ctrl+Tab and Ctrl+Shift+Tab move as Tab and Shift+Tab and change the selection as a
    /// Ctrl move (K1274; the anchor after them not measured, moved as by the Ctrl arrows);
    /// Ctrl+Shift+Home and Ctrl+Shift+End act as Ctrl+Home and Ctrl+End, no range selected
    /// (K1173, K1275). One line at a time, Ctrl turns the line over, a Ctrl move inside the
    /// selected line deselecting it and one to another selecting that alone, Ctrl+Space and a
    /// Ctrl+click turning it off and on, a Ctrl press on the selected row deselecting it at its
    /// release over the row, not at the press (K447), and Space selects the current line alone
    /// (K274 (1), K1273, K1274); one column at a time a click with Shift or Ctrl selects its
    /// column alone (K1276's set-up), a Ctrl+click on the selected column turning it off (not
    /// measured; off at the press, where a row's waits for its release, K447). Several, a Ctrl
    /// move, Ctrl with a page key too, goes
    /// without selecting, the anchor moved (K1173, K1268, K1275); Ctrl+click and Ctrl+Space turn
    /// their line over and keep the others; Space adds the current line, the others kept, and
    /// on a selected one changes nothing (K1258, K1260, K1273); Shift with a move or a
    /// click selects the range from the anchor besides what the last Ctrl+click left, the
    /// Ctrl+clicked line itself not kept (K1172, K1173, K1268, K1275), after Ctrl+A the
    /// anchor's range only (K1173), and where no anchor is kept
    /// from the current item, else from the item at the view's top left corner, nothing
    /// selected where no item lies there (K1266); Ctrl+A selects every line that is not
    /// disabled, the current item kept, none made current where none is (K1269); a right
    /// press without Shift or Ctrl selects an unselected row alone and keeps a selection it
    /// lands in, its row the anchor a later range runs from (K380, K1267, K1270), with
    /// either it moves the current item alone, the context menu still asked for (K1263,
    /// which ran views selecting several rows; one row at a time not measured, alike).
    /// Shift is not read one row at a time (K282). A column-selecting table is a row-selecting
    /// one with rows and columns traded for the keys (K1182, K1258), its selected columns'
    /// cells filled and their titles `SELECTED` (K1182, K1183); a right press there makes the
    /// pressed cell current and asks for the menu, one column at a time selecting the column
    /// alone whatever is held, several without Shift or Ctrl an unselected column alone and
    /// keeping a selection it lands in, with them nothing (K1276); a left press on a title of a
    /// table that selects columns or nothing makes the column's first cell, row 0, current,
    /// disabled or not, and chooses the column as a click does, with Shift the range from the
    /// anchor column, with Ctrl the column turned over where several are selected (K1182 to
    /// K1184, K1264, K1265); a press on a title of a row-selecting table gives the focus
    /// alone (K274 (3)), one on a column's resize handle changes neither the current item nor
    /// the selection, in every mode, and gives the focus with nothing made current (K276,
    /// K1277, K1279). A table that
    /// selects nothing rings its current cell whenever it has the focus (K1184). A disabled
    /// row is never selected, and leaves the selection as it is laid disabled (K773).
    ///
    /// The selection is kept by the rows' (the columns') numbers, as the current item is:
    /// rows inserted, removed or reordered and told ([`Table::rows_inserted`],
    /// [`Table::rows_removed`], [`Table::rows_reordered`]) move the selected rows with their
    /// rows, the removed ones dropped; the current row removed, one row at a time the row made
    /// current in its place is selected alone (K275 (7)), several at a time the row above is
    /// current, keeping its own state, the others kept (K1262; `ContiguousSelection` alike,
    /// K1278). Rows replaced ([`Table::rows_key`])
    /// leave nothing selected; rows past [`Table::row_count`] are dropped. Untold changes leave
    /// the selection on the rows' old numbers: without `row_count` or `rows_key`, rows the
    /// application removed stay selected by number and are selected again when rows come back
    /// at those numbers.
    ///
    /// Not measured, and left as egui's own model leaves them, the selection and the anchor
    /// unchanged: a click with Shift and Ctrl together; a middle press with Shift or Ctrl; in a
    /// column-selecting table a click on a cell with Shift (a Ctrl+click turns the column over,
    /// as K1276's set-up selected columns), a middle press, and
    /// Ctrl+Shift+Home and Ctrl+Shift+End (K1275 ran rows and cells); one column at a time
    /// (`SingleSelection`, which Q77 did not run) Shift with a key or a title, and
    /// Ctrl with a title or a key to another row (Ctrl+Up, Ctrl+Down, the page keys);
    /// a title pressed with another button. Not measured either, and done as stated: one column
    /// at a time a Shift+click on the selected column, which keeps it selected alone, and a
    /// Ctrl+click on it, which deselects it at the press (a row's waits for its release, K447);
    /// Ctrl+Shift with an arrow or a page key, which acts as Ctrl with it (several lines
    /// at a time the selection kept, the anchor moved; one at a time as the Ctrl move); Shift+Space
    /// and Ctrl+Shift+Space, which act as Space and Ctrl+Space (K282 ran the arrows); the
    /// anchor after [`Table::select`], at the lowest line it selects and none where it selects
    /// none (a clear from code), a range then running from the current item, else the item at
    /// the view's top left corner (K1266); several columns at a time, a plain left press on a
    /// selected column, which selects it alone at the press (K446's wait for the release ran
    /// rows); and the current row removed in a table that selects columns or nothing, the
    /// next row made current by K275 (7)'s rule ([`Table::rows_removed`]), the selection
    /// untouched. Where a right press in a column-selecting table
    /// leaves the anchor (not run in K1276: kept where the press keeps the selection). Where
    /// Tab with Ctrl leaves the table (Tab does at a disabled row 0 or 11, K277) is not
    /// measured: as Tab. Measured with one row removed at a time alone: where a disabled row
    /// lies above the current row, or several rows are removed at once, the current item moves
    /// as one row at a time, the selection only moving with its rows. A title's Shift press
    /// with no anchor and no current item selects nothing (not measured). Where several are
    /// selected, where a Space leaves the anchor (not measured; not moved). Ctrl+A where one
    /// line is selected at a time is
    /// left to the application. Ctrl+A is the key in A's place on a Latin key map as egui reads
    /// it (`Key::A`); on a key map of another script, not measured (K1271), egui's own
    /// reading of the key stands.
    ///
    /// Under `list.interaction` `GtkListBox`, `NsTableView` and `WinUiListView` a table of rows
    /// keeps them too: a key that selects selects its row alone; the left button, at the release
    /// under GTK's (GN-29) and WinUI's (E40) and at the press under AppKit's (MAC-57.22), the
    /// same, and where several may be selected with Command the row turned over and with Shift
    /// the range (F2I-3.4). Under GTK's a table, as a `GtkColumnView`, and a list of several rows,
    /// as a `GtkListView`, where several may be selected turn the row over at Ctrl with a click,
    /// Space and Ctrl+Space, and take the range from the anchor in place of the rest at Shift
    /// with a click or a key that moves, a Ctrl+Shift+click adding it; Shift+Space adds the row,
    /// Ctrl+A selects every row and Ctrl+Shift+A none (GN-89.3, GN-89.4, GN-89.6, GN-89.8); Enter
    /// activates the row and leaves the selection ([`Look::activated`]). Under WinUI's Ctrl with a click or Space turns
    /// the row over, where one row is selected too, and where several may be, Shift with a click
    /// or a key that moves selects the range from the anchor, the rest kept only with Ctrl held,
    /// and Ctrl+A every row, or none where every one is selected (E38, E40, E43). Columns are
    /// left to the application there. Under the three a theme that states `list.selects_at_press`
    /// has the left button select at its press or at its release as it says, whatever the model's
    /// own moment, and `false` draws the held row as at rest (macOS 27, MAC-57.22). Without a
    /// stated model the application's `selected` stands, as without it.
    pub fn selection(mut self, selection: Selection) -> Self {
        self.selection = Some(selection);
        self
    }

    /// The rows (where the table selects columns, the columns) the application selects, in
    /// place of those the table keeps ([`Table::selection`]), told once, in the pass it selects
    /// them in, the anchor at the lowest of them; where one line is selected at a time, the
    /// first given alone. A disabled row stays unselected. Read after the rows told inserted, removed or reordered
    /// in the same pass.
    pub fn select(mut self, lines: &[usize]) -> Self {
        self.select = Some(lines.to_vec());
        self
    }

    /// `count` rows inserted before the row numbered `at` (at the end where `at` is the number
    /// of rows), told in the pass after the application inserted them, once, in the order of its
    /// changes, its [`Table::rows_key`] kept: the current item moves with its row where they are
    /// inserted at its row's number or before it, and stays where they are inserted after it, as
    /// a `QTableWidget`'s (kde-more.md K275 (7)); nothing is selected or deselected, the
    /// selection moved with its rows where the table keeps it ([`Table::selection`]), else
    /// being the application's, and the view keeps the focus. Untold, the current item
    /// keeps its row's number.
    pub fn rows_inserted(mut self, at: usize, count: usize) -> Self {
        self.changes.push(Change::Inserted { at, count });
        self
    }

    /// The `count` rows numbered from `at` on removed, told in the pass after the application
    /// removed them, once, in the order of its changes, its [`Table::rows_key`] kept: the
    /// current item moves with its row where they lay before it and stays where they lay after
    /// it; where its row is among them, the first row after them that is not disabled is
    /// current, in the same column, and where none follows the new last row, as a
    /// `QTableWidget`'s (kde-more.md K275 (7), K277), and [`Look::chosen_by_removal`] reports
    /// that row in the same pass, laid or not, in a disabled view too (K288), which an
    /// application keeping the selection selects; where every row after them is disabled, the
    /// nearest before them that is not, and where no row is left that is not, the disabled row just before them,
    /// chosen by none (K287). The view keeps the focus. Where the current row is removed, the
    /// row made current in its place is chosen, and the view scrolls the least that shows wholly
    /// the place that row itself held before the removal (the first row after the removed rows,
    /// or the row before them where none follows), none where that place is wholly in view, then
    /// as far as the rows left allow, as KDE's views do (K275 (7), K285, K297, K298,
    /// K354). The new current row then stands as many rows above that place as were removed
    /// before it: it can lie out of view above, by one row for one removed above the view, by n
    /// for n, and also where the current row lay below the view and at least as many rows were
    /// removed before it as the view shows whole. Where the rows are not equally high, the place
    /// is the row's as many further down as were removed before it; several changes told in one
    /// pass, not measured, are each read against the rows the changes before it left, the place
    /// by the last removal that took the current row. The view's edge stands at that place's
    /// own edge, as KDE's, where egui would keep the cells' `item_spacing` between them
    /// (kde-more.md K298). In a table keeping several rows ([`Selection::Rows`]) one row removed,
    /// the current one, makes the row above current in its place, where one lies above and is
    /// not disabled (K1262), chosen by none and scrolled to by nothing (K1262 ran all rows
    /// in view: a scrolling view not measured). Untold, the current item keeps its row's
    /// number, and none is current where the rows end before it ([`Table::row_count`]).
    pub fn rows_removed(mut self, at: usize, count: usize) -> Self {
        self.changes.push(Change::Removed { at, count });
        self
    }

    /// The rows reordered by the application, by a sort or a move, told in the pass after it
    /// reordered them, once, in the order of its changes, its [`Table::rows_key`] kept: `to`
    /// holds each row's new number at its old one, a row past its end keeping its number. The
    /// current item moves with its row, its column kept, and a key's choice that waits for its
    /// row to be laid moves with it; nothing is chosen anew or selected, the selection moved
    /// with its rows (the application's, which it moves with its data, where the table keeps
    /// none, [`Table::selection`]), the view keeps the focus, and nothing
    /// scrolls, as KDE's view after a sort or a `moveRow` (kde-more.md K289); where a press's
    /// wait runs ([`Rows::row`]), its scroll at the end goes to the item's new place (K303,
    /// K348). Untold, the current item keeps its row's number.
    pub fn rows_reordered(mut self, to: &[usize]) -> Self {
        self.changes.push(Change::Reordered(to.to_vec()));
        self
    }

    /// How many rows the body holds, which the keys reach the last of ([`Rows::row`]): for a
    /// body that lays the rows in view alone (`TableBody::rows`, `heterogeneous_rows`). Unset,
    /// the rows the last pass laid, the highest `TableRow::index` and one.
    pub fn row_count(mut self, count: usize) -> Self {
        self.row_count = Some(count);
        self
    }

    /// A key of the body's rows, which the application changes where it replaces them (empties
    /// them, or lays them anew from other data), a version of its data, say: where it differs
    /// from the last pass's, the view holds no current item ([`Rows::row`]), and none comes back
    /// with the rows, as a `QTableWidget`'s after `clear()` or `setRowCount` (kde-more.md K273
    /// (5)); the view keeps the focus and its scroll, as far as the new rows reach, and the
    /// focus coming back with none current makes the first row that is not disabled current,
    /// unselected, and scrolls nothing,
    /// as KDE's after a reset (kde-more.md K355). The rows the last pass laid past
    /// [`Table::row_count`] are gone too, and with them a current item there. Unset, the rows
    /// are never replaced.
    pub fn rows_key(mut self, key: impl std::hash::Hash) -> Self {
        use std::hash::Hasher as _;
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.rows_key = Some(hasher.finish());
        self
    }

    /// Whether the table stands in a `ScrollArea` that scrolls across (`ScrollArea::horizontal`
    /// or `both`), which egui gives a widget no way to ask. From right to left a table wider
    /// than its view then overflows it at the right, inside the scroll area's content, where
    /// scrolling reaches every column: in the table's first pass that lays its columns at their
    /// own widths (not the pass egui_extras measures `Column::auto` ones in) the area is
    /// scrolled to the table's right edge, as Qt's view starts at its right edge (kde-more.md
    /// K246), where the theme states `list.interaction` `QtItemView`, else left at egui's own
    /// start, offset 0, and after it kept as far from that edge as it was, in every pass, where a column
    /// is resized or the view changes, as far as the area can scroll: where it stands at its
    /// start, the table's right edge moves in its place, and no room opens before the table.
    /// Without it such a table overflows the view at the left, which a scroll area cannot
    /// reach. Taken only where the table stands in a `ScrollArea`. Unset, `false`.
    ///
    /// The table scrolls the area by `Ui::scroll_with_delta`, at once, and egui keeps one such
    /// scroll a pass, which the first scroll area that scrolls across and ends after the table in
    /// that pass takes: one laid after the table inside the area round it, where there is such
    /// a one, and where the area round the table does not scroll across, the next one round it
    /// or after it that does. Another scroll asked by a delta in the same pass is made at once
    /// too. An `animated` area, egui's own, keeps the table's scroll as its target for the next
    /// pass, which a wheel scroll the area takes in the same pass drops, and which a scroll the
    /// area still moves towards (`Ui::scroll_to_rect` with an animation) takes on at that one's
    /// pace: the table's right edge then moves for as long.
    pub fn in_horizontal_scroll_area(mut self, across: bool) -> Self {
        self.across = across;
        self
    }

    /// Whether a column that does not say (`Column::resizable`) is resizable, in place of
    /// `TableBuilder::resizable`, which the table cannot read: handed to the builder, and from
    /// right to left the table's own handles follow it. Unset, egui_extras' own: not resizable.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = Some(resizable);
        self
    }

    /// Whether the body scrolls down where its rows overflow the view, in place of
    /// `TableBuilder::vscroll`, which the table cannot read: handed to the builder, and from
    /// right to left the columns that take the room the others leave (`Column::remainder`)
    /// share it beside the vertical scroll bar's allowance where egui_extras sets that aside, in
    /// every pass. Unset, egui_extras' own, `true`; from right to left the table then tells
    /// from the pass egui_extras first shares that room in whether it sets the allowance aside,
    /// and an application that turns `TableBuilder::vscroll` after that pass says so here.
    pub fn vscroll(mut self, vscroll: bool) -> Self {
        self.vscroll = Some(vscroll);
        self
    }

    /// The table's salt, in place of `TableBuilder::id_salt`, for two tables in one `Ui`:
    /// handed to the builder, which keys its widths by it and the `Ui`'s scope id, and the
    /// table keys what it keeps of its columns as egui_extras keys its own.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    /// Whether the view holds the focus: its frame is `list.container(FOCUSED)`'s, and the rows
    /// of a view without it are `UNFOCUSED_VIEW`'s, a selected one's fill and text, a hovered
    /// cell's line and fill (kde-more.md K310). Where not
    /// given, the view holds it while a widget inside the frame (a cell of a table that senses
    /// clicks among them, which takes it when pressed) has egui's focus in an active window, as
    /// the last pass laid it, and a press on its header or its scroll bar gives it the focus;
    /// where given, that is the application's to do too. Where not given and the theme states no
    /// `list.interaction`, a click gives the view no focus (egui's own model), so its rows are
    /// `UNFOCUSED_VIEW`'s only where egui knows the focus elsewhere: in an inactive window, while
    /// a widget outside the frame holds it, or in a disabled view, which can hold none.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }

    /// Stripe the body's second, fourth and following rows or none, over the style's
    /// `visuals.table.striped`, which the connector writes from `list.alternate_rows`; in place
    /// of `TableBuilder::striped`, which shows nothing here.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = Some(striped);
        self
    }

    /// Whether the header shows the sort indicator, as Qt's `QHeaderView::setSortIndicatorShown`:
    /// where the theme states Qt's header sections (`list.header_line_placement`
    /// `AliasedClipped`), every title keeps the indicator's room while it is shown, on a title
    /// that is not sorted, and on every title while none is, too ([`Look::title_width`];
    /// kde-more.md K1117). A title of the table given a sort, in this pass or the last, shows it
    /// for every title, as Qt's `setSortingEnabled(true)` shows it, its room per header (offscreen
    /// Qt 6.12.1). Unset, `false`.
    pub fn sort_indicator(mut self, shown: bool) -> Self {
        self.sort_indicator = shown;
        self
    }

    /// The colour behind the table, which fills the frame's two lower corners outside its arcs
    /// after the body; the calling `Ui`'s background (`UiStack::bg_color`) where not given.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    /// The table: `add` builds it from the `TableBuilder` and draws its titles and rows with
    /// the [`Look`]; its rows lie under its titles in a `Ui` that lays its widgets in a row too.
    pub fn show<R>(self, add: impl FnOnce(TableBuilder<'_>, &Look) -> R) -> R {
        let Table {
            ui,
            focused,
            striped,
            backdrop,
            resizable,
            vscroll,
            id_salt,
            across,
            row_count,
            rows_key,
            sort_indicator,
            changes,
            selection,
            select,
            list,
            told,
            disabled,
            words,
        } = self;
        let given = Given {
            striped,
            resizable,
            vscroll,
            id_salt,
            across,
            row_count,
            rows_key,
            sort_indicator,
            selection,
            list,
            told,
            fade: fade::outer_fade(ui),
            words: words.as_deref(),
        };
        let atlas =
            ThemeAtlas::from_ctx(ui.ctx()).filter(|atlas| atlas.resolved(ui.ctx()).is_some());
        let Some(atlas) = atlas else {
            return in_column(ui, |ui| {
                let look = Look::egui(ui, striped);
                add(given.builder(ui, None), &look)
            });
        };
        let backdrop = backdrop.unwrap_or_else(|| ui.stack().bg_color());
        let id = ui.next_auto_id().with("native_theme_table");
        let keep = keep_id(ui, id_salt);
        // two tables of one key would share what they keep: egui reports it, as egui_extras
        // reports its own (egui_extras-0.38.0 `src/table.rs`, `TableState::load`)
        let at = egui::Rect::from_min_size(ui.available_rect_before_wrap().min, egui::Vec2::ZERO);
        ui.ctx().check_for_id_clash(keep, at, "Table");
        let enabled = ui.is_enabled();
        scope::open_where_it_stands(ui, Role::List, enabled, |ui| {
            let at = (
                id,
                keep,
                (changes.as_slice(), select.as_deref(), disabled.as_deref()),
            );
            in_column(ui, |ui| {
                show_themed(ui, &atlas, at, (focused, given, backdrop), add)
            })
        })
    }
}

/// `add`, a table, in a column of its own where `ui` lays its widgets in a row: egui_extras lays
/// a table's body after its header by the layout of the `Ui` it stands in (egui_extras-0.38.0
/// `src/table.rs`, `new_table_ui`), which in a row is beside it.
fn in_column<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    if ui.layout().is_horizontal() {
        ui.vertical(add).inner
    } else {
        add(ui)
    }
}

/// The id a table in `ui` with `id_salt` keeps its columns by, keyed as egui_extras keys its
/// widths: by the scope id and the salt (`TableBuilder::reset`), so that it stays where widgets
/// come and go before the table.
pub(crate) fn keep_id(ui: &egui::Ui, id_salt: Option<egui::IdSalt>) -> egui::Id {
    ui.scope_id().with("native_theme_table").with(id_salt)
}

#[cfg(all(test, feature = "serde"))]
pub(crate) use resize::carried;

/// What the application gave a [`Table`] that its builder takes, and where it stands.
#[derive(Clone, Copy)]
struct Given<'a> {
    striped: Option<bool>,
    resizable: Option<bool>,
    vscroll: Option<bool>,
    id_salt: Option<egui::IdSalt>,
    /// [`Table::in_horizontal_scroll_area`].
    across: bool,
    /// [`Table::row_count`].
    row_count: Option<usize>,
    /// [`Table::rows_key`], hashed.
    rows_key: Option<u64>,
    /// [`Table::sort_indicator`].
    sort_indicator: bool,
    /// [`Table::selection`].
    selection: Option<Selection>,
    /// [`Table::list_view`].
    list: bool,
    /// [`Table::told_selected`].
    told: Option<usize>,
    /// The fade the disabled `Ui` the table is in gave its painter ([`fade::outer_fade`]).
    fade: Option<(f32, f32)>,
    /// [`Table::row_text`].
    words: Option<walked::Words<'a>>,
}

impl Given<'_> {
    /// egui_extras' builder in `ui` with what was given, its cells laid by `cells` where given.
    fn builder(self, ui: &mut egui::Ui, cells: Option<egui::Layout>) -> TableBuilder<'_> {
        let mut builder = TableBuilder::new(ui);
        if let Some(striped) = self.striped {
            builder = builder.striped(striped);
        }
        if let Some(resizable) = self.resizable {
            builder = builder.resizable(resizable);
        }
        if let Some(vscroll) = self.vscroll {
            builder = builder.vscroll(vscroll);
        }
        if let Some(salt) = self.id_salt {
            builder = builder.id_salt(salt);
        }
        if let Some(layout) = cells {
            builder = builder.cell_layout(layout);
        }
        builder
    }
}

/// The widget with egui's focus, where the window is active and it lies in `rect` on `ui`'s layer,
/// as the last pass laid it, or is a cell of `body` out of view: egui_extras lays a row more than
/// the view shows (`TableBody::rows`), whose cell, the last of them, a Shift+Tab into the table
/// gives the focus. It keeps the focus: egui takes it from a widget whose response is read
/// at a click beside it, and a row of another table clicked on its second cell has just asked for
/// it on its first.
fn focus_in(ui: &egui::Ui, rect: egui::Rect, body: Option<egui::Id>) -> Option<egui::Id> {
    let id = ui
        .memory(egui::Memory::focused)
        .filter(|_| ui.input(|i| i.focused))?;
    let held = ui.ctx().read_response(id)?;
    if ui.memory(egui::Memory::focused) != Some(id) {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
    let parent = || {
        ui.ctx()
            .viewport(|v| v.prev_pass.widgets.get(id).map(|w| w.parent_id))
    };
    let own = rect.contains(held.interact_rect.center()) || body.is_some() && parent() == body;
    (held.layer_id == ui.layer_id() && own).then_some(id)
}

/// Whether a key gave the table `id`, of the body `body`, the focus it keeps while a `QMenu` is open
/// over it in an active window (kde-more.md K1300); `None` where none is, or it had no focus.
fn kept_in(ui: &egui::Ui, id: egui::Id, body: Option<egui::Id>) -> Option<bool> {
    let ctx = ui.ctx();
    let (holder, by_key) = menu::kept_focus(ctx)?;
    let parent = ctx.viewport(|v| v.prev_pass.widgets.get(holder).map(|w| w.parent_id));
    let own = holder == id.with("view") || body.is_some() && parent == body;
    (own && ui.input(|i| i.focused)).then_some(by_key)
}

/// Gives the view of the table `id` the focus where the pointer went down on its scroll bar or its
/// header (`pressed`), which is no row to take it (kde-more.md K212): the widget of the view that
/// `held` it keeps it, though egui takes it from a widget the pointer is released beside; else a
/// stop of the view's own takes it, at `header`, so that the arrow keys go on to the rows, and
/// with no ring.
fn focus_view(
    ui: &egui::Ui,
    id: egui::Id,
    held: Option<egui::Id>,
    header: egui::Rect,
    pressed: bool,
) {
    let view = id.with("view");
    // at a release reading the response for `held` has taken the focus already (`focus_in`);
    // kept while the window is inactive, so that the view has it when the window comes back
    let sense = if held == Some(view) || ui.memory(|m| m.has_focus(view)) {
        egui::Sense::focusable_noninteractive()
    } else {
        egui::Sense::hover()
    };
    let _ = ui.interact(header, view, sense);
    register_focus_shape(
        ui.ctx(),
        view,
        egui::Rect::NOTHING,
        egui::CornerRadius::ZERO,
    );
    press_focuses_view(ui, id, held.unwrap_or(view), pressed);
}

/// A press on a row left to its release ([`Cursor::release`]): a left press without Ctrl or
/// Shift on a row the application showed selected, or a middle one without them, which acts as
/// the left (K1261), which its release chooses ([`Look::chosen_by_release`]), or a Ctrl press
/// on the row a table keeping one row ([`Selection::Row`]) holds selected, which its release
/// turns over (K447).
#[derive(Clone, Copy, Debug)]
struct Waiting {
    /// The row pressed.
    row: usize,
    /// Whether the release turns the row over (the Ctrl press) rather than choosing it.
    turns: bool,
    /// egui's time of the press.
    at: f64,
    /// Whether the press was a touch's.
    touch: bool,
}

/// One step of the table's model of its presses under Qt's model ([`Cursor`]): a pointer
/// button's press or release, or the pointer gone, in the order the pass's events came
/// (`InputState::events`), each read once against each row ([`Rows::row`]). egui's own flags
/// sum a pass up (`Response::is_pointer_button_down_on`, `Response::clicked`) and track a press
/// by the widget's id, a row's number, where one slow frame may hold a release and, after it,
/// the next press, and rows changed during a hold give the number to another row.
#[derive(Clone, Copy, Debug)]
enum PointerStep {
    /// A press of `button` at `pos` with `modifiers` held; `paired` where it pairs with the
    /// press before it as Qt pairs them ([`views::Presses`]).
    Press {
        pos: egui::Pos2,
        button: egui::PointerButton,
        modifiers: egui::Modifiers,
        paired: bool,
    },
    /// A release of `button` at `pos`; `click` where egui counts it a click, as egui reads one
    /// (egui-0.38.0 `src/input_state/mod.rs`, `PointerState::begin_pass`): the pointer moved no
    /// further than `InputOptions::max_click_dist` from the last press and the release no
    /// longer than `max_click_duration` after it ([`Clicking`]).
    Release {
        pos: egui::Pos2,
        button: egui::PointerButton,
        click: bool,
    },
    /// The pointer left the window, or a touch was cancelled (`Event::PointerGone`): no press is
    /// held after it, and a release after it chooses nothing. egui forgets the widget pressed
    /// (`interaction::interact`, `potential_click_id`) only after it has read the pass's clicks,
    /// so a release in the same pass after it is still a click to egui (`Response::clicked`):
    /// the table, stricter, chooses no item for a press the pointer left before its release
    /// (not measured).
    Gone,
}

/// What egui reads a click from, kept from pass to pass as egui keeps it in its pointer state
/// (egui-0.38.0 `src/input_state/mod.rs`, `PointerState`): where and when the last press went
/// down, none after its release, and whether the pointer moved past the click distance since.
#[derive(Clone, Copy, Debug, Default)]
struct Clicking {
    origin: Option<egui::Pos2>,
    start: Option<f64>,
    far: bool,
}

/// The steps of the pass `ctx` runs ([`PointerStep`]), each press's pairing taken from `paired` in
/// their order, egui's reading of a click kept in `clicking`.
fn steps_of(ctx: &egui::Context, clicking: &mut Clicking, paired: &[bool]) -> Vec<PointerStep> {
    let options = ctx.options(|o| o.input_options);
    ctx.input(|i| {
        let mut presses = paired.iter().copied();
        let mut steps = Vec::new();
        for event in &i.events {
            match *event {
                egui::Event::PointerMoved(pos) => {
                    if let Some(origin) = clicking.origin {
                        clicking.far |= origin.distance(pos) > options.max_click_dist;
                    }
                }
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed: true,
                    modifiers,
                } => {
                    *clicking = Clicking {
                        origin: Some(pos),
                        start: Some(i.time),
                        far: false,
                    };
                    // one pairing for each press, both read from the same events
                    let paired = presses.next().unwrap_or(false);
                    steps.push(PointerStep::Press {
                        pos,
                        button,
                        modifiers,
                        paired,
                    });
                }
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed: false,
                    ..
                } => {
                    let held = clicking.start.map(|start| i.time - start);
                    let click =
                        !clicking.far && held.is_none_or(|held| held <= options.max_click_duration);
                    clicking.origin = None;
                    clicking.start = None;
                    steps.push(PointerStep::Release { pos, button, click });
                }
                egui::Event::PointerGone => steps.push(PointerStep::Gone),
                _ => {}
            }
        }
        steps
    })
}

/// A choice of the selection a row made at a step: the step's place, the act and the lines it
/// reads ([`Look::act`]).
type Made = (usize, select::Act, usize);

/// The rooms of the rows a pass laid whose press goes to the row (an enabled row of a table
/// whose rows sense a click), each with the rectangles of the widgets of its cells that keep
/// their own press ([`Rows::lay`]).
type Rooms = Vec<(egui::Rect, Vec<egui::Rect>)>;

/// What the rows read of the table's model of its presses in a pass ([`PointerStep`]): the steps, the
/// model as the pass began, and how the rows' answers to the steps stand in the steps' order,
/// the rows being laid in theirs.
#[derive(Debug, Default)]
struct Pressing {
    steps: Vec<PointerStep>,
    /// The row the press before the pass's first went down on ([`views::Presses::on`]).
    prior: Option<usize>,
    /// [`Cursor::release`], [`Cursor::pressed_row`], [`Cursor::second`] and [`Cursor::kept`]
    /// as the pass began.
    release: Option<Waiting>,
    pressed_row: Option<usize>,
    second: bool,
    kept: bool,
    /// The place among the steps of the latest press a row answered for: of those that went
    /// down on a row, of those that made a cell current, of those that set the wait for the
    /// scroll ([`Cursor::wait`]).
    press_by: Cell<Option<usize>>,
    current_by: Cell<Option<usize>>,
    wait_by: Cell<Option<usize>>,
    /// The selection as the first press's or release's choice found it, and the choices made
    /// since, each with its step's place and the lines it reads ([`Look::act`]).
    acts: RefCell<(Option<select::Kept>, Vec<Made>)>,
    /// The rows whose click this pass is the release of a left double click's second press
    /// ([`Rows::clicked_by_double`]).
    doubles: RefCell<Vec<egui::Id>>,
}

/// Where the step at `place` of the pass `ctx` runs is the latest of those a row of any table
/// of the viewport asked egui's focus for so far in the pass, whether one asked before it, and
/// it is kept as the latest; none where a later one asked. Every table of a viewport reads the
/// pass's steps from the same events, so a place is the same step in each.
fn latest_focus(ctx: &egui::Context, place: usize) -> Option<bool> {
    // each viewport counts its own passes (`Context::cumulative_pass_nr`)
    let id = egui::Id::unique("native_theme_egui_widgets::table::focus_by").with(ctx.viewport_id());
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let seen = d.get_temp::<(u64, usize)>(id).filter(|&(at, _)| at == pass);
        if seen.is_some_and(|(_, seen)| place < seen) {
            return None;
        }
        d.insert_temp(id, (pass, place));
        Some(seen.is_some())
    })
}

/// Whether the step at `place` is the latest of those `by` has seen: where it is, `by` holds it.
fn latest(by: &Cell<Option<usize>>, place: usize) -> bool {
    let latest = by.get().is_none_or(|seen| place >= seen);
    if latest {
        by.set(Some(place));
    }
    latest
}

/// What a press on a row did ([`Rows::press`]).
#[derive(Clone, Copy, Debug)]
struct Pressed {
    /// Whether it chose the row at the press.
    chose: bool,
    /// Whether it is a left double click's second ([`Cursor::second`]), or a right or a
    /// middle one's ([`Cursor::kept`]).
    second: bool,
    kept: bool,
    /// The wait it left to its release.
    waits: Option<Waiting>,
}

/// A press that went down on a row this pass: its step's place, where it came, its button and
/// its modifiers, and what it did.
#[derive(Clone, Copy, Debug)]
struct RowPress {
    place: usize,
    pos: egui::Pos2,
    button: egui::PointerButton,
    modifiers: egui::Modifiers,
    did: Pressed,
}

/// A click egui counts that ended a press on a row over the row this pass: its step's place,
/// its button, and whether the press was a left double click's second, or a right or a middle
/// one's.
#[derive(Clone, Copy, Debug)]
struct RowClick {
    place: usize,
    button: egui::PointerButton,
    second: bool,
    kept: bool,
}

/// What the pass's steps did on a row ([`Rows::step_row`]).
#[derive(Clone, Debug, Default)]
struct OnRow {
    presses: Vec<RowPress>,
    /// Each release that chose the row: its step's place and whether it turned the row over.
    releases: Vec<(usize, bool)>,
    clicks: Vec<RowClick>,
    /// Whether a press holds the row as the pass ends.
    held: bool,
    /// Whether a press on a disabled row of an enabled view came.
    dead_pressed: bool,
    /// Whether the pointer is in the row's room, the one its presses are tested against.
    over: bool,
}

/// Whether a press under egui's own model came before every release of the pass: a press and
/// its release in one pass, a tap, where egui tells a click.
fn press_first(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        i.events
            .iter()
            .find_map(|event| match event {
                egui::Event::PointerButton { pressed, .. } => Some(*pressed),
                _ => None,
            })
            .unwrap_or(false)
    })
}

/// Whether `pos` lies in `rect` of the layer `layer` and on that layer, as
/// `Context::rect_contains_pointer` tests the pointer.
fn contains_at(
    ctx: &egui::Context,
    layer: egui::LayerId,
    rect: egui::Rect,
    pos: egui::Pos2,
) -> bool {
    let rect = global(ctx, layer, rect);
    rect.is_positive() && rect.contains(pos) && ctx.layer_id_at(pos) == Some(layer)
}

/// `rect` of the layer `layer` in the window's points, as egui places the pointer.
fn global(ctx: &egui::Context, layer: egui::LayerId, rect: egui::Rect) -> egui::Rect {
    ctx.layer_transform_to_global(layer)
        .map_or(rect, |to_global| to_global.mul_rect(rect))
}

/// What a table keeps of its current item from one pass to the next (kde-more.md K271), and of
/// the presses on its rows: the state of its model of them ([`PointerStep`]), [`Cursor::pressed_row`],
/// [`Cursor::release`], [`Cursor::second`], [`Cursor::kept`], [`Cursor::presses`] and
/// [`Cursor::clicking`], each step read in its order: a press on an enabled row holds that row,
/// is paired, chooses it, leaves it to its release or neither, and ends the wait of any other;
/// a press on no such row holds none and ends the wait; a release chooses the row its wait
/// holds where it comes over that row, counts as the held row's click where it comes over that
/// row and egui counts it a click, and ends the hold and the wait; the pointer gone ends both.
#[derive(Clone, Copy, Debug, Default)]
struct Cursor {
    /// The current item: its row's `TableRow::index` and its column's index in the
    /// application's order.
    current: Option<(usize, usize)>,
    /// Whether the view held the focus.
    focused: bool,
    /// Whether its own stop or a cell of its body has held it since its rows were last replaced.
    entered: bool,
    /// Whether the pointer went down on the view: a press gives it the focus, and chooses the
    /// cell it lands on where it lands on one.
    pressed: bool,
    /// How many rows the body laid: the highest `TableRow::index` and one.
    rows: usize,
    /// How many cells the body's rows hold, the most of any.
    columns: usize,
    /// How many rows the body's view holds whole, its height over a row's, floored.
    page: usize,
    /// The first and the last row the body's view showed whole.
    whole: Option<(usize, usize)>,
    /// The parent of the body's cells, egui's `WidgetRect::parent_id`.
    body: Option<egui::Id>,
    /// The parent of the header's cells, as the body's: that of a title ([`Look::title`]).
    header: Option<egui::Id>,
    /// [`Table::rows_key`] as given, hashed.
    rows_key: Option<u64>,
    /// The row a key chose, and whether Ctrl was held for it, which its response reports once a
    /// pass lays it, while it stays the current row.
    chosen: Option<(usize, bool)>,
    /// Whether egui's focus goes to the current cell once a pass lays it, the view's own stop
    /// holding it until then.
    follow: bool,
    /// The lowest and the highest `TableRow::index` the body laid, by their places, which rows
    /// inserted or removed after the pass do not move.
    laid: Option<(usize, usize)>,
    /// The row the body scrolls to ([`Reveal`]) that a pass was to lay and did not: the next
    /// pass scrolls to it.
    reveal: Option<usize>,
    /// The row egui_extras scrolled to in the pass before ([`Reveal::Beyond`]): the next pass
    /// asks for it once more where it lays it, which shows a row taller than the view with its
    /// top at the view's top (K540), where egui_extras shows its bottom coming from below.
    beyond: Option<usize>,
    /// The body's scroll offset down that shows that row from its top, where the pass that
    /// asked for it once more laid it elsewhere: the next pass, that one laid again, is laid at
    /// it, so that no frame shows the row where egui_extras alone left it (review X, minor 5).
    offset: Option<f32>,
    /// When the wait a press on a row started ends, in egui's time (`InputState::time`): the
    /// first pass at or after it scrolls to the item current then.
    wait: Option<f64>,
    /// How far the body's rows began below the table's room, the pass before: a change while
    /// the wait runs is a scroll of the body, which ends it ([`Rows::row`]).
    scrolled: Option<f32>,
    /// Whether the body was moving as the wait began and has moved in every pass since, no
    /// wheel, press or drag of the user's in between: that scroll ends no wait.
    coasting: bool,
    /// The modifiers held as the pass ended ([`key_went_down`]).
    modifiers: egui::Modifiers,
    /// The presses the view has seen, paired as Qt pairs them ([`views::Presses`]).
    presses: views::Presses,
    /// Whether the last press on a row was a left double click's second, which ends the wait
    /// with no scroll (K465) and leaves the current item where it is (K504), kept until the
    /// next press.
    second: bool,
    /// Whether the last press on a row was a right or a middle double click's second, which
    /// leaves the wait the first started running (K552) and the current item where it is,
    /// a key's place since the first press too (K560).
    kept: bool,
    /// The press a row left to its release ([`Waiting`]), until a release of any button, a press
    /// no row leaves to its release, the pointer gone, a scroll of the body the user made while
    /// it waited, its row removed, the rows replaced or a pass the table was not shown in ends
    /// it; rows inserted or reordered move it with its row.
    release: Option<Waiting>,
    /// Whether the table asked for a scroll to a row ([`Reveal`]) with no wheel, press or drag
    /// of the user's in that pass or since, and egui smoothing no wheel: that scroll, shown at
    /// the earliest in the pass after the ask, ends no press's wait for its release.
    revealing: bool,
    /// egui's number of the pass the table was last shown in (`Context::cumulative_pass_nr`).
    pass: u64,
    /// The enabled row the last press of any button went down on, until a release of any button
    /// or the pointer gone: rows inserted or reordered move it with its row, its row removed,
    /// the rows replaced or a pass the table was not shown in leave none. It alone is drawn
    /// pressed, and a release over it is its click ([`Rows::row`]), where egui tracks the press
    /// by the row's number, which such a change gives to another row.
    pressed_row: Option<usize>,
    /// What egui reads a click from ([`PointerStep::Release`]).
    clicking: Clicking,
    /// Where the Menu key asked for the view's menu with no current item: whether a popup has
    /// been open since, the menu it opened, whose closing makes the first row current.
    after_menu: Option<bool>,
}

/// How the body scrolls to a row, as little as shows it, the row's edge at the view's as KDE's
/// (kde-more.md K298), where egui keeps the cells' `item_spacing.y` between a row it scrolls to
/// and the view's edge (egui-0.38.0 `src/containers/scroll_area.rs`, `Prepared::end`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reveal {
    /// A row the last pass laid, which this one lays too: the table asks for it as it lays it,
    /// its rectangle moved by that spacing into the view ([`views::scroll_to_row`]).
    Laid(usize),
    /// A row beyond those the last pass laid: egui_extras scrolls to it
    /// (`TableBuilder::scroll_to_row`), its edge to the view's top where it lies above them and
    /// to its bottom where below (`edge`), and the table scrolls the body back by that spacing
    /// ([`Look::body`]); with no row laid, as egui_extras alone scrolls. egui_extras is asked
    /// with no alignment: a row the body does not lay in this pass (one past the rows a body
    /// that lays every row lays, or any where it lays none) it reaches at an infinite place
    /// (egui_extras-0.38.0 `src/table.rs`, `Table::body`), which an alignment makes a NaN
    /// offset; asked with none, egui scrolls a row out of view to the place the edge's
    /// alignment gives, its edge at the view's with the same spacing, as little as shows it
    /// (egui-0.38.0 `src/containers/scroll_area.rs`, `Prepared::end`), and one at an infinite
    /// place as far as the body scrolls.
    Beyond {
        row: usize,
        edge: Option<egui::Align>,
    },
}

/// What a key does to a view's current item (kde-more.md K271, K273, K274, K275, K277).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// An arrow, PageDown, PageUp, Home, End or Space.
    Key(egui::Key),
    /// Ctrl+Home or Ctrl+End (`last`): to the first or the last row that is not disabled.
    Corner { last: bool },
    /// Tab or Shift+Tab (`back`), with Ctrl too: to the next or the last cell along the rows.
    Along { back: bool },
}

/// What a step does ([`moved`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moved {
    /// The current item is the cell, chosen.
    To((usize, usize)),
    /// Nothing.
    Stays,
    /// The key is not the view's: the focus goes on to the next or the last widget, the current
    /// item and the selection kept (a Tab past the table's end onto a disabled row).
    Leaves,
}

/// Rows the application inserted, removed or reordered ([`Table::rows_inserted`],
/// [`Table::rows_removed`], [`Table::rows_reordered`]).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Change {
    /// `count` rows inserted at the row number `at`.
    Inserted { at: usize, count: usize },
    /// The `count` rows from the row number `at` on removed.
    Removed { at: usize, count: usize },
    /// Each row's new number at its old one, a row past the end keeping its number.
    Reordered(Vec<usize>),
}

impl Change {
    /// The number the row `row` holds after the change, none where it was removed.
    fn moved(&self, row: usize) -> Option<usize> {
        match *self {
            Self::Inserted { at, count } if row >= at => Some(row.saturating_add(count)),
            Self::Inserted { .. } => Some(row),
            Self::Removed { at, count } => match row {
                row if row < at => Some(row),
                row if row >= at.saturating_add(count) => Some(row.saturating_sub(count)),
                _ => None,
            },
            Self::Reordered(ref to) => Some(to.get(row).copied().unwrap_or(row)),
        }
    }
}

/// `cursor`'s current item, its row a key chose, the row a press left to its release and the
/// row a press went down on (none where that row was removed), the rows of the presses a double
/// click pairs ([`views::Presses::moved`], none where removed, so that a press on the item a
/// row now holds pairs with no press on the item it held), the rows it counts and the
/// `disabled` rows moved by `changes`,
/// in their order (kde-more.md K275 (7), K277): rows inserted at the current
/// row's number or before it move it by their count, rows removed wholly before it move it back,
/// rows inserted or removed after it change nothing; the current row removed, the first row after
/// the removed ones that is not disabled is current, in the same column, else the nearest one
/// before them that is not (where no row follows, the new last row, K277; where every row after
/// them is disabled, K287), and where none is left that is not, the disabled row just before
/// them, chosen by none (K287), none where there is none. `rows`: how many the application
/// says the body holds now, after all of `changes`, [`Table::row_count`]; each change is read
/// against the rows as the changes before it left them. Where the current row was removed and
/// another made current, which [`Look::chosen_by_removal`] reports so that the application
/// selects it,
/// how many rows further down that row lay before the removal: the removed rows where it
/// follows them, none where it lay before them. Where `above` (a table selecting several rows,
/// [`Selection::Rows`]) and one row is removed, the current one, the row above it is current,
/// in the same column, chosen by none (K1262); where none lies above or it is disabled, not
/// measured, as without `above`. Where `given` holds the disabled rows as they are after all of
/// `changes` ([`Table::disabled_rows`]), they replace `disabled`, read in place of the moved
/// ones by the last change.
fn changed(
    cursor: &mut Cursor,
    disabled: &mut Vec<usize>,
    (changes, above, given): (&[Change], bool, Option<&[usize]>),
    rows: Option<usize>,
) -> Option<usize> {
    let mut chose = None;
    // the rows before the changes: those the application holds now, the changes undone from the
    // last to the first, each from the count it left, else those the last pass laid
    let mut total = match rows {
        Some(now) => changes
            .iter()
            .rev()
            .fold(now, |total, change| match *change {
                Change::Inserted { count, .. } => total.saturating_sub(count),
                Change::Removed { count, .. } => total.saturating_add(count),
                Change::Reordered(_) => total,
            }),
        None => cursor.rows,
    };
    for (index, change) in changes.iter().enumerate() {
        let (current, chosen) = (cursor.current, cursor.chosen);
        let last = index.checked_add(1) == Some(changes.len());
        // the presses a double click pairs keep their rows ([`views::Presses::moved`])
        cursor.presses.moved(|row| change.moved(row));
        match *change {
            Change::Inserted { at, count } => {
                let moved = |row: usize| {
                    if row >= at {
                        row.saturating_add(count)
                    } else {
                        row
                    }
                };
                cursor.current = current.map(|(row, column)| (moved(row), column));
                cursor.chosen = chosen.map(|(row, ctrl)| (moved(row), ctrl));
                cursor.reveal = cursor.reveal.map(moved);
                cursor.release = cursor.release.map(|waiting| Waiting {
                    row: moved(waiting.row),
                    ..waiting
                });
                cursor.pressed_row = cursor.pressed_row.map(moved);
                disabled.iter_mut().for_each(|row| *row = moved(*row));
                cursor.rows = cursor.rows.saturating_add(count);
                total = total.saturating_add(count);
            }
            Change::Reordered(ref to) => {
                let moved = |row: usize| to.get(row).copied().unwrap_or(row);
                cursor.current = current.map(|(row, column)| (moved(row), column));
                cursor.chosen = chosen.map(|(row, ctrl)| (moved(row), ctrl));
                cursor.reveal = cursor.reveal.map(moved);
                cursor.release = cursor.release.map(|waiting| Waiting {
                    row: moved(waiting.row),
                    ..waiting
                });
                cursor.pressed_row = cursor.pressed_row.map(moved);
                disabled.iter_mut().for_each(|row| *row = moved(*row));
            }
            Change::Removed { at, count } => {
                let end = at.saturating_add(count);
                let moved = |row: usize| match row {
                    row if row < at => Some(row),
                    row if row >= end => Some(row.saturating_sub(count)),
                    _ => None,
                };
                disabled.retain(|row| moved(*row).is_some());
                disabled
                    .iter_mut()
                    .for_each(|row| *row = moved(*row).unwrap_or(*row));
                if let Some(rows) = given.filter(|_| last) {
                    *disabled = rows.to_vec();
                }
                cursor.rows = cursor.rows.saturating_sub(count);
                total = total.saturating_sub(count);
                cursor.chosen = chosen.and_then(|(row, ctrl)| Some((moved(row)?, ctrl)));
                cursor.reveal = cursor.reveal.and_then(moved);
                cursor.release = cursor.release.and_then(|waiting| {
                    Some(Waiting {
                        row: moved(waiting.row)?,
                        ..waiting
                    })
                });
                cursor.pressed_row = cursor.pressed_row.and_then(moved);
                // one row removed in a table selecting several rows: the row above is current,
                // not chosen (K1262); its row disabled, not measured, as a single selection
                let up = at
                    .checked_sub(1)
                    .filter(|row| above && count == 1 && !disabled.contains(row));
                cursor.current = match current {
                    Some((row, column)) => match moved(row) {
                        Some(row) => Some((row, column)),
                        None if up.is_some() => up.map(|row| (row, column)),
                        None => {
                            let enabled = |row: &usize| !disabled.contains(row);
                            let after = (at..total).find(enabled);
                            let before = (0..at.min(total)).rev().find(enabled);
                            let row = after.or(before);
                            chose = row.map(|row| if row >= at { count } else { 0 });
                            // with no row left that is not disabled, the disabled row before
                            // them, chosen by none (K287)
                            let left = at.checked_sub(1).filter(|row| *row < total);
                            row.or(left).map(|row| (row, column))
                        }
                    },
                    None => None,
                };
            }
        }
    }
    if let Some(rows) = given {
        *disabled = rows.to_vec();
    }
    chose
}

/// The nearest row to `target` that is not `disabled`, from `target` back toward `from`, `from`
/// left out; none where every row between is disabled.
fn short_of(target: usize, from: usize, disabled: &[usize]) -> Option<usize> {
    let enabled = |row: &usize| !disabled.contains(row);
    if target > from {
        (from.saturating_add(1)..=target).rev().find(enabled)
    } else {
        (target..from).find(enabled)
    }
}

/// `step` on a view with the current item `current` and `rows` rows of `columns` cells, `page`
/// in view, the rows `disabled` disabled, `rtl` from right to left ([`Moved`]). Down and Up move
/// to the next row below and above that is not disabled; PageDown and PageUp a page of rows,
/// all in the column, and Ctrl+Home and Ctrl+End to the first row's first cell and the last
/// row's last cell, each where that row is disabled to the nearest one short of it that is not
/// (kde-more.md K275 (2)); Home and End to the row's first and last cell, Right and Left to the
/// cell beside it as the view shows them (from right to left Left to the next column), none of
/// these four from a disabled row (K277); at an edge nothing; Space and Ctrl+Space keep the
/// current item; Tab and Shift+Tab move to the next and the last cell along the rows, from a
/// row's end to the next row's start, passing over disabled rows, and from the last cell to the
/// first and back, where the view leaves the key where that cell's row is disabled (K271 (5),
/// K275 (2), K277). With no current item every moving key makes the first row that is not
/// disabled current, its first cell, and Space and Ctrl+Space do nothing; with every row
/// disabled no key makes one current, and Tab leaves. A `list` (a `QListWidget`, which takes
/// no Tab) leaves Tab and Shift+Tab to the focus (with Ctrl, where it has rows, [`take_keys`]
/// takes them and they do nothing, K293), and its Home, End, PageDown and PageUp go to
/// the first row, the last, and a page down and up, the rows in view less one (K275 (3), K472),
/// nothing where that row is disabled, from a disabled current row too (K275 (2), K277).
fn moved(
    step: Step,
    current: Option<(usize, usize)>,
    (rows, columns, page, (rtl, list)): (usize, usize, usize, (bool, bool)),
    disabled: &[usize],
) -> Moved {
    use egui::Key;
    let along = matches!(step, Step::Along { .. });
    if along && list {
        return Moved::Leaves;
    }
    // a view of no rows passes Tab and Shift+Tab on (kde-more.md K295), with Ctrl too (not
    // measured)
    let Some(last_row) = rows.checked_sub(1) else {
        return if along { Moved::Leaves } else { Moved::Stays };
    };
    let last_column = columns.saturating_sub(1);
    let enabled = |row: &usize| !disabled.contains(row);
    let first_enabled = (0..=last_row).find(enabled);
    let Some((row, column)) = current else {
        return match (step, first_enabled) {
            (Step::Key(Key::Space), _) => Moved::Stays,
            (_, Some(first)) => Moved::To((first, 0)),
            (_, None) if along => Moved::Leaves,
            (_, None) => Moved::Stays,
        };
    };
    let dead = !enabled(&row);
    let next = |column: usize| column.saturating_add(1).min(last_column);
    let page = page.saturating_sub(usize::from(list)).max(1);
    // a list's own target, nothing where it is disabled
    let target = |row: usize| enabled(&row).then_some((row, column));
    let to = match (step, rtl) {
        (Step::Key(Key::Home), _) if list => target(0),
        (Step::Key(Key::End), _) if list => target(last_row),
        (Step::Key(Key::PageDown), _) if list => target(row.saturating_add(page).min(last_row)),
        (Step::Key(Key::PageUp), _) if list => target(row.saturating_sub(page)),
        (Step::Key(Key::ArrowDown), _) => (row.saturating_add(1)..=last_row)
            .find(enabled)
            .map(|row| (row, column)),
        (Step::Key(Key::ArrowUp), _) => (0..row).rev().find(enabled).map(|row| (row, column)),
        (Step::Key(Key::PageDown), _) => {
            short_of(row.saturating_add(page).min(last_row), row, disabled).map(|r| (r, column))
        }
        (Step::Key(Key::PageUp), _) => {
            short_of(row.saturating_sub(page), row, disabled).map(|r| (r, column))
        }
        (Step::Corner { last: false }, _) => first_enabled.map(|row| (row, 0)),
        (Step::Corner { last: true }, _) => (0..=last_row)
            .rev()
            .find(enabled)
            .map(|row| (row, last_column)),
        (Step::Key(Key::Home | Key::End | Key::ArrowRight | Key::ArrowLeft), _) if dead => None,
        (Step::Key(Key::Home), _) => Some((row, 0)),
        (Step::Key(Key::End), _) => Some((row, last_column)),
        (Step::Key(Key::ArrowRight), false) | (Step::Key(Key::ArrowLeft), true) => {
            Some((row, next(column)))
        }
        (Step::Key(Key::ArrowLeft), false) | (Step::Key(Key::ArrowRight), true) => {
            Some((row, column.saturating_sub(1)))
        }
        (Step::Key(Key::Space), _) => return Moved::To((row, column)),
        (Step::Along { back: false }, _) => {
            if column < last_column && !dead {
                Some((row, column.saturating_add(1)))
            } else {
                let below = (row.saturating_add(1)..=last_row).find(enabled);
                match below {
                    Some(row) => Some((row, 0)),
                    None if enabled(&0) => Some((0, 0)),
                    None => return Moved::Leaves,
                }
            }
        }
        (Step::Along { back: true }, _) => {
            if column > 0 && !dead {
                Some((row, column.saturating_sub(1)))
            } else {
                match (0..row).rev().find(enabled) {
                    Some(row) => Some((row, last_column)),
                    None if enabled(&last_row) => Some((last_row, last_column)),
                    None => return Moved::Leaves,
                }
            }
        }
        (Step::Key(_), _) => None,
    };
    match to {
        Some(to) if to != (row, column) => Moved::To(to),
        _ => Moved::Stays,
    }
}

/// The step `key` pressed with `modifiers` makes ([`moved`]), and whether Ctrl is held for it;
/// none for a key the table leaves to the application: every key with Alt or the Mac's Command
/// held. Ctrl with a key reaches the cell the key reaches without it (Ctrl+Space keeps the
/// current item, as Space), and the row it chooses reports its click with Ctrl held, which the
/// application turns the selection of over, as for a Ctrl+click (kde-more.md K274 (1), K275 (6),
/// K277; with PageDown and PageUp K290); Ctrl+Home and Ctrl+End go to the first and the
/// last row (K275 (2)). Shift is read on Tab alone: Shift
/// with another key acts as the key without it (K282).
fn step_of(key: egui::Key, modifiers: egui::Modifiers) -> Option<(Step, bool)> {
    use egui::Key;
    if modifiers.alt || modifiers.mac_cmd {
        return None;
    }
    let ctrl = modifiers.ctrl;
    let step = match key {
        Key::Tab => Step::Along {
            back: modifiers.shift,
        },
        Key::Home if ctrl => Step::Corner { last: false },
        Key::End if ctrl => Step::Corner { last: true },
        Key::Space
        | Key::ArrowRight
        | Key::ArrowLeft
        | Key::ArrowDown
        | Key::ArrowUp
        | Key::PageDown
        | Key::PageUp
        | Key::Home
        | Key::End => Step::Key(key),
        _ => return None,
    };
    Some((step, ctrl))
}

/// Whether a key went down in this pass: any key, or a modifier, which egui tells only as the
/// modifiers held changing, from `before`, those held as the last pass ended, to a set holding
/// one they did not; a release, a modifier let go while another stays held too, is none (K444:
/// a key's release ends no wait).
fn key_went_down(input: &egui::InputState, before: egui::Modifiers) -> bool {
    let mut held = before;
    input.events.iter().any(|event| match event {
        egui::Event::Key { pressed, .. } => *pressed,
        egui::Event::ModifiersChanged(now) => {
            let added = !held.contains(*now);
            held = *now;
            added
        }
        _ => false,
    })
}

/// The keys of this pass on a view whose current item `cursor` holds ([`moved`]), in the order
/// they were pressed, each taken from egui's input so no widget of the table acts on it too,
/// egui's move of its focus by Tab or an arrow called off, the rows `disabled` passed over; a Tab
/// the view leaves ([`Moved::Leaves`]) is left in the input with the keys after it, and egui
/// moves the focus on, but Ctrl+Tab and Ctrl+Shift+Tab in a `list` of rows, which do nothing and
/// keep the focus (kde-more.md K293, K363): `cursor` with the item they leave current; whether
/// one moved or chose it, the row the last one chose and whether Ctrl was held for it, and where
/// a Tab leaves, whether it is a Shift+Tab. Where the table keeps its selection (`acts`, [`Table::selection`]), what
/// each key does to it, in their order, and Ctrl+A taken too where several lines may be
/// selected (`all`).
fn take_keys(
    ui: &egui::Ui,
    cursor: &mut Cursor,
    (rows, rtl, list): (usize, bool, bool),
    disabled: &[usize],
    (mut acts, all): (Option<&mut Vec<select::Act>>, bool),
) -> (bool, Option<(usize, bool)>, Option<bool>) {
    let shape = (rows, cursor.columns, cursor.page, (rtl, list));
    let (mut moved_any, mut chosen, mut moving, mut left) = (false, None, false, None);
    ui.input_mut(|i| {
        i.events.retain(|event| {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            if left.is_some() {
                return true;
            }
            let plain = !modifiers.alt && !modifiers.shift;
            if all && *key == egui::Key::A && modifiers.ctrl && !modifiers.mac_cmd && plain {
                if let Some(acts) = acts.as_deref_mut() {
                    acts.push(select::Act::All);
                }
                return false;
            }
            let Some((step, ctrl)) = step_of(*key, *modifiers) else {
                return true;
            };
            moving |= step != Step::Key(egui::Key::Space);
            let from = cursor.current;
            let kept_tab = list && rows > 0 && ctrl && matches!(step, Step::Along { .. });
            let does = if kept_tab {
                Moved::Stays
            } else {
                moved(step, from, shape, disabled)
            };
            match does {
                Moved::To(to) => {
                    cursor.current = Some(to);
                    moved_any = true;
                    chosen = Some((to.0, ctrl));
                    if let Some(acts) = acts.as_deref_mut() {
                        acts.push(if step == Step::Key(egui::Key::Space) {
                            select::Act::Space { at: to, ctrl }
                        } else {
                            // Shift+Tab goes back; it extends nothing
                            let along = matches!(step, Step::Along { .. });
                            let shift = modifiers.shift && !along;
                            let by = match step {
                                Step::Along { back } => select::By::Tab { back },
                                Step::Corner { .. } => select::By::Corner,
                                Step::Key(_) => select::By::Key,
                            };
                            select::Act::Moved {
                                from,
                                to,
                                ctrl,
                                shift,
                                by,
                            }
                        });
                    }
                }
                Moved::Stays => {}
                Moved::Leaves => {
                    left = Some(modifiers.shift);
                    return true;
                }
            }
            false
        });
    });
    if moving && left.is_none() {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    (moved_any, chosen, left)
}

/// Where a Tab leaves the table `table` (a Shift+Tab where `back`), the focus put on its last
/// widget that takes the focus (its first), as the last pass laid them on `layer`, the cells of
/// its `body` and the widgets whose middle lies inside its rectangle, and egui's focus moved on
/// from there past the table's other widgets to the next widget after it (before it): with Ctrl
/// held too, which egui's own move by Tab does not answer.
fn leave(
    ctx: &egui::Context,
    layer: egui::LayerId,
    (table, body): (Option<egui::Rect>, Option<egui::Id>),
    back: bool,
) {
    let Some(table) = table else {
        return;
    };
    let edge = ctx.viewport(|v| {
        let laid = widgets_on(&v.prev_pass.widgets, layer);
        let mut own = laid.iter().filter(|w| {
            let inside = table.contains(w.rect.center());
            w.enabled && w.sense.is_focusable() && (inside || Some(w.parent_id) == body)
        });
        if back { own.next() } else { own.next_back() }.map(|w| w.id)
    });
    if let Some(edge) = edge {
        let way = if back {
            egui::FocusDirection::Previous
        } else {
            egui::FocusDirection::Next
        };
        ctx.memory_mut(|memory| {
            memory.request_focus(edge);
            memory.move_focus(way);
        });
    }
}

/// The resize lines egui_extras drew over the table's whole height in the shapes of `ui`'s layer
/// from `first` on, the upright lines from above `header`'s middle to below it, begun at `top`:
/// the header has lines of its own between its titles.
fn below_header(ui: &egui::Ui, first: egui::layers::ShapeIdx, header: egui::Rect, top: f32) {
    ui.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(ui.layer_id());
        for i in first.0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |drawn| {
                if let egui::Shape::LineSegment { points, .. } = &mut drawn.shape {
                    let [from, to] = points;
                    if from.x == to.x && from.y < header.center().y && to.y > top {
                        from.y = top;
                    }
                }
            });
        }
    });
}

/// The keys of a table's pass and what it is given: `id`, `keep`, the row changes and the rows
/// [`Table::select`] selects and the rows [`Table::disabled_rows`] gives ([`show_themed`]).
type Keyed<'a> = (
    egui::Id,
    egui::Id,
    (&'a [Change], Option<&'a [usize]>, Option<&'a [usize]>),
);

/// [`Table::show`] in the `Role::List` scope `ui` of the installed `atlas`; `id` keys what one
/// pass leaves the next: the frame's rectangle and whether a row was selected; `keep` what the
/// table keeps of its columns and its current item, which last where widgets come and go before
/// the table; `changes` the rows inserted and removed since the last pass.
fn show_themed<R>(
    ui: &mut egui::Ui,
    atlas: &ThemeAtlas,
    (id, keep, (changes, select, given_disabled)): Keyed<'_>,
    (focused, given, backdrop): (Option<bool>, Given<'_>, egui::Color32),
    add: impl FnOnce(TableBuilder<'_>, &Look) -> R,
) -> R {
    let striped = given.striped;
    let ctx = ui.ctx().clone();
    let (before, selected_before) = ctx.data(|d| {
        (
            d.get_temp::<egui::Rect>(id),
            d.get_temp::<bool>(id.with("selected")).unwrap_or(false),
        )
    });
    let own_focus = focused.is_none() && ui.is_enabled();
    let cursor_id = keep.with("cursor");
    let body = ctx
        .data(|d| d.get_temp::<Cursor>(cursor_id))
        .and_then(|kept| kept.body);
    let held = before.and_then(|rect| focus_in(ui, rect, body));
    // a menu open over the view has egui's focus, and the view is drawn with its own
    let under_menu = kept_in(ui, id, body).filter(|_| held.is_none());
    let focused = focused.unwrap_or(held.is_some() || under_menu.is_some());
    let mut state = WidgetState::NONE;
    if !ui.is_enabled() {
        state = WidgetState::DISABLED;
    } else if focused {
        state = state.union(WidgetState::FOCUSED);
    }
    let Some(r) = atlas.resolved(&ctx) else {
        let look = Look::egui(ui, striped);
        return add(given.builder(ui, None), &look);
    };
    // Qt's model of the view where the theme states it ([`qt_item_view`]), or GTK's, AppKit's or
    // WinUI's ([`Walk`]); else press-only
    let qt = qt_item_view(r);
    let walk = Walk::of_list(
        r,
        !given.list || given.selection.is_some_and(Selection::several),
    );
    let takes_focus = r.list.takes_focus_at_press;
    // a disabled view takes the pointer's look under Qt's model alone, as its rows ([`Rows::lay`])
    if (qt || ui.is_enabled()) && before.is_some_and(|rect| ui.rect_contains_pointer(rect)) {
        state = state.union(WidgetState::HOVER);
    }
    // a click gives a press-only view no focus, so its rows stand in a focused view's look while
    // no widget of the active window holds egui's
    let rows_focused = focused
        || (!qt && walk.is_none() || takes_focus == Some(false))
            && own_focus
            && ui.input(|i| i.focused)
            && ui.memory(egui::Memory::focused).is_none();
    // the current item (kde-more.md K271), kept from pass to pass: the keys move it while a
    // cell of the body or the view's own stop holds egui's focus, a widget inside a cell keeping
    // its own keys; none under egui's own model
    let kept = ctx
        .data(|d| d.get_temp::<Cursor>(cursor_id))
        .filter(|_| qt || walk.is_some())
        .unwrap_or_default();
    let mut cursor = kept;
    // a pass the table was not shown in may have held the release a press on a row waited for
    let this_pass = ctx.cumulative_pass_nr();
    // the rows the pass before laid whose press goes to the row, egui's hit test reading the
    // widgets of the pass before ([`Rows::lay`]); and whether the rows the table laid last
    // sense a click, kept for a pass that lays none
    let landing_id = keep.with("landing");
    let landed_before = ctx
        .data(|d| d.get_temp::<(u64, Rooms)>(landing_id))
        .filter(|(pass, _)| pass.checked_add(1) == Some(this_pass))
        .map(|(_, rooms)| rooms)
        .unwrap_or_default();
    let rows_click_id = keep.with("rows_click");
    let rows_click_before = ctx.data(|d| d.get_temp::<bool>(rows_click_id));
    if kept.pass.checked_add(1) != Some(this_pass) {
        cursor.release = None;
        cursor.pressed_row = None;
        cursor.presses.forget_items();
    }
    // the disabled rows the body laid, which the keys pass over (kde-more.md K274 (6))
    let disabled_id = keep.with("disabled");
    let mut disabled_rows = ctx
        .data(|d| d.get_temp::<Vec<usize>>(disabled_id))
        .unwrap_or_default();
    // the selection the table keeps ([`Table::selection`]), under a stated model; columns under
    // Qt's alone
    let mode = given
        .selection
        .filter(|mode| qt || walk.is_some() && !mode.columns());
    let picked_id = keep.with("selection");
    let mut picked = ctx
        .data(|d| d.get_temp::<select::Kept>(picked_id))
        .filter(|_| mode.is_some())
        .unwrap_or_default();
    let picked_before = picked.set.clone();
    // rows inserted or removed move the current item with its row (kde-more.md K275 (7), K277;
    // K1262 where several rows are selected)
    let above = mode == Some(Selection::Rows);
    let after_removal = changed(
        &mut cursor,
        &mut disabled_rows,
        (changes, above, given_disabled),
        given.row_count,
    )
    .filter(|_| walk.is_none());
    if mode.is_some_and(Selection::rows) {
        for change in changes {
            picked.moved(|row| change.moved(row));
        }
    }
    let rows = given.row_count.unwrap_or(cursor.rows);
    // rows replaced, or the current one's gone, leave none current (kde-more.md K273 (5))
    let gone = cursor
        .current
        .is_some_and(|(row, _)| given.row_count.is_some_and(|count| row >= count));
    let replaced = given.rows_key.is_some_and(|key| kept.rows_key != Some(key));
    if replaced || gone {
        cursor.current = None;
    }
    if replaced {
        picked = select::Kept::default();
        cursor.entered = false;
        cursor.release = None;
        cursor.pressed_row = None;
        cursor.presses.forget_items();
    }
    if let Some(count) = given
        .row_count
        .filter(|_| mode.is_some_and(Selection::rows))
    {
        picked.moved(|row| (row < count).then_some(row));
    }
    if let Some((mode, lines)) = mode.zip(select) {
        let enabled = |line: &usize| mode.columns() || !disabled_rows.contains(line);
        picked = select::Kept::of(mode, lines.iter().copied().filter(enabled));
    }
    // under the models of GTK, AppKit and WinUI the keys start from the row shown selected where
    // none is current, and under AppKit's, whose focus has no row of its own, wherever the
    // application selected one while the view had no focus; under WinUI's and in a `GtkListBox`
    // Tab into the list goes to the selected row (E41, GN-89.7)
    let shown_id = keep.with("shown");
    let shown_before = if walk.is_some() && given.list && mode.is_none() {
        // a row out of view too, which no pass may have laid yet
        given.told
    } else {
        ctx.data(|d| d.get_temp::<Option<usize>>(shown_id))
            .flatten()
            .filter(|_| walk.is_some() && mode.is_none() && !replaced)
            .and_then(|row| {
                let mut changes = changes.iter();
                changes.try_fold(row, |row, change| change.moved(row))
            })
    }
    .filter(|row| *row < rows);
    let shown_first = shown_before.or(picked.set.first().copied());
    let unheld = held.is_none()
        && match walk {
            Some(Walk::AppKit) => shown_before.is_some(),
            Some(Walk::WinUi | Walk::Gtk) => shown_first.is_some(),
            _ => false,
        };
    if walk.is_some() && (cursor.current.is_none() || unheld) {
        let row = shown_first;
        cursor.current = row.map(|row| (row, 0));
    }
    let stop = id.with("view");
    let parent =
        |held: egui::Id| ctx.viewport(|v| v.prev_pass.widgets.get(held).map(|w| w.parent_id));
    let title_held = held.is_some_and(|held| {
        kept.header
            .is_some_and(|header| parent(held) == Some(header))
    });
    // under the models of GTK, AppKit and WinUI a Tab that gave a title of the header the focus
    // came into the view: it goes on to the row it enters at, and the title has the rows' keys
    // where there is none; not where the application lays the view's focus ([`Table::focused`])
    let tabbed_title = own_focus
        && walk.is_some()
        && title_held
        && held.is_some_and(|held| native_theme_egui::focus_by_key(&ctx, held));
    // the view's own stop or a cell of its body, where one holds egui's focus
    let holder = held
        .filter(|&held| {
            held == stop || tabbed_title || kept.body.is_some_and(|body| parent(held) == Some(body))
        })
        .filter(|_| qt || walk.is_some());
    // the focus that comes to a `GtkListView` or a `GtkColumnView` otherwise than by a press goes
    // to its first row, whatever is selected, where it had none before (GN-89.7)
    let first_focus = walk == Some(Walk::GtkView)
        && holder.is_some()
        && !kept.pressed
        && (!cursor.entered || gone && cursor.current.is_none());
    cursor.entered |= holder.is_some();
    let unplaced = walk == Some(Walk::WinUi) && holder.is_some() && cursor.current.is_none();
    if unplaced || first_focus {
        // in WinUI's with no row selected Tab and Shift+Tab go to the row that had the focus
        // last, which stays current, where none had it to the first enabled one (E107)
        let first = (0..rows).find(|row| !disabled_rows.contains(row));
        cursor.current = first.map(|row| (row, 0));
    }
    // a menu or another popup open over the view has the keys
    let holder_on = holder.filter(|_| ui.is_enabled());
    let keyed = holder_on.is_some_and(|holder| !popups::have_keys_of(ui, holder));
    // Escape leaves the view the focus, the current item and the selection, as KDE's view in a
    // window (K381), where egui would take the focus away (`Focus::begin_pass`); the key is not
    // consumed, so in a dialog it reaches the dialog, which closes, as KDE's (K445); behind an
    // open menu too, which it closes (K1300)
    if let Some(holder) = holder_on.filter(|_| qt) {
        let escape = egui::EventFilter {
            escape: true,
            ..Default::default()
        };
        ctx.memory_mut(|memory| memory.set_focus_lock_filter(holder, escape));
        crate::dialog::keep_tab(&ctx, holder);
    }
    // a view of no rows has no cell to take the focus a Tab gave a cell of its header, a title:
    // its own stop takes it, so that the next Tab or Shift+Tab goes on past the view (kde-more.md
    // K295); not where the application lays the view's focus ([`Table::focused`]), which lays no
    // stop, and not from a widget the application put in a header cell, whose parent is the
    // cell's `Ui`
    if qt && own_focus && rows == 0 && title_held && holder.is_none() {
        ctx.memory_mut(|memory| memory.request_focus(stop));
    }
    let rtl = r.context.direction == Direction::Rtl;
    let row_count = given.row_count;
    // any key the view receives while it holds the focus, one that changes nothing too (F5, a
    // lone Shift, a letter no row starts with), Tab among them, ends the wait a press started,
    // with no scroll at its end (kde-more.md K362, K363), Escape too
    let keyed_on = keyed && ctx.input(|i| key_went_down(i, kept.modifiers));
    let mut acts = Vec::new();
    let several = matches!(mode, Some(Selection::Rows | Selection::Columns));
    let typed = keep.with("typed");
    if walk.is_some() && !keyed {
        walked::end_word(&ctx, typed);
    }
    // the view taking the focus otherwise than by a press
    let gained = focused && !kept.focused && !kept.pressed;
    let mut activated = None;
    let (mut stepped, chosen, left) = if let Some(walk) = walk.filter(|_| keyed) {
        // Tab into a `GtkListBox` of no selected row goes to its first enabled one, Shift+Tab to
        // the last, which is then selected (GN-89.7)
        let mut entered = walked::Keys::default();
        if walk == Walk::Gtk && gained && shown_first.is_none() {
            let live = |row: &usize| !disabled_rows.contains(row);
            let row = match ctx.memory(egui::Memory::focused_via) {
                Some(egui::FocusDirection::Next) => (0..rows).find(live),
                Some(egui::FocusDirection::Previous) => (0..rows).rfind(live),
                _ => None,
            };
            if let Some(row) = row {
                entered.chose(&mut cursor, row);
            }
        }
        let typed = (typed, given.words);
        let held = (rows, disabled_rows.as_slice(), several);
        let keys = walked::take(ui, &mut cursor, walk, held, typed);
        if keys.shown.is_some() {
            cursor.reveal = keys.shown;
        }
        activated = keys.activated;
        acts.extend(entered.acts);
        acts.extend(keys.acts);
        (
            entered.stepped || keys.stepped,
            keys.chosen.or(entered.chosen),
            keys.left,
        )
    } else if keyed {
        let acts = (mode.is_some().then_some(&mut acts), several);
        take_keys(
            ui,
            &mut cursor,
            (rows, rtl, given.list),
            &disabled_rows,
            acts,
        )
    } else {
        (false, None, None)
    };
    if let Some(mode) = mode {
        let lines = if mode.columns() { cursor.columns } else { rows };
        let enabled = |line: usize| mode.columns() || !disabled_rows.contains(&line);
        for act in acts {
            picked.apply(mode, act, lines, enabled);
        }
    }
    let key_step = stepped;
    if let Some(back) = left {
        leave(&ctx, ui.layer_id(), (before, kept.body), back);
    }
    // the row made current where its row was removed is chosen at once, laid or not
    // ([`Look::chosen_by_removal`]), in a disabled view too, and the body scrolls to the place it
    // held before the removal, as many rows further down as were removed before it, as little as
    // shows that place, as far as the body scrolls (kde-more.md K275 (7), K277, K285, K288,
    // K297, K298; where the rows are not equally high, the place of the row that many further
    // down)
    let mut ahead = 0;
    let mut by_removal = None;
    if let Some(removed) = after_removal
        && !replaced
        && !gone
        && chosen.is_none()
    {
        stepped = true;
        by_removal = cursor.current.map(|(row, _)| row);
        ahead = removed;
        // the row made current in the removed one's place selected alone, one row at a time
        // (K275 (7)); where several may be selected, the selection only moves with its rows
        // (K1262; the cases it did not run as well)
        let one = mode.filter(|mode| *mode == Selection::Row);
        if let Some((mode, at)) = one.zip(cursor.current) {
            let chose = select::Act::Chose {
                at,
                ctrl: false,
                shift: false,
                from: None,
            };
            picked.apply(mode, chose, rows, |row| !disabled_rows.contains(&row));
        }
    }
    // the view taking the focus otherwise than by a press, with no current item, makes the first
    // row that is not disabled current, its first cell, unselected (kde-more.md K271 (1), K275
    // (2): KDE's list; KDE's table makes none current where its first row is disabled, a defect
    // not copied); a press on a row chooses it, one elsewhere leaves none
    if qt && gained && cursor.current.is_none() {
        let first = (0..rows).find(|row| !disabled_rows.contains(row));
        cursor.current = first.map(|row| (row, 0));
    }
    // the menu the Menu key opened with no current item closed: the first row that is not
    // disabled is current, its first cell, nothing selected, as KDE's view takes the focus back
    // from it (kde-more.md K1220); a popup open in the pass after the key is that menu, and
    // none open then means the application opened none
    let popup_open = egui::Popup::is_any_open(&ctx);
    cursor.after_menu = match kept.after_menu {
        Some(_) if popup_open => Some(true),
        Some(true) => {
            if cursor.current.is_none() {
                let first = (0..rows).find(|row| !disabled_rows.contains(row));
                cursor.current = first.map(|row| (row, 0));
            }
            None
        }
        Some(false) | None => None,
    };
    let by_key = held.map_or(under_menu == Some(true), |held| {
        native_theme_egui::focus_by_key(&ctx, held)
    });
    // a key's choice waits for its row, the current row the body scrolls to, to be laid (a body
    // may lay the rows in view alone); egui's focus goes to the current cell where a key moved
    // the item or took the focus into the view (a Tab lands on the first cell, a Shift+Tab on
    // the last), as the keys act there, once that cell is laid, and while the view holds the
    // focus
    if chosen.is_some() {
        cursor.chosen = chosen;
    }
    let row_now = cursor.current.map(|(row, _)| row);
    cursor.chosen = cursor.chosen.filter(|&(row, _)| Some(row) == row_now);
    cursor.follow = held.is_some()
        && row_now.is_some()
        && (cursor.follow || stepped || gained && by_key || first_focus);
    // WinUI's row that takes the focus is scrolled into view (windows.md E35), where KDE's view
    // scrolls nothing as Tab enters it (K355); GTK's only from out of it, so that the keys start
    // in sight (not measured; one shown in part moved nothing, GN-37)
    let unlaid = |row: &usize| {
        kept.laid
            .is_some_and(|(first, last)| !(first..=last).contains(row))
    };
    if gained && walk == Some(Walk::WinUi) {
        cursor.reveal = cursor.reveal.or(row_now);
    } else if gained && walk == Some(Walk::Gtk) || first_focus {
        cursor.reveal = cursor.reveal.or(row_now.filter(unlaid));
    }
    // a press on a row scrolls nothing; the double-click interval and 100 ms after it
    // (`timings.row_reveal_wait_ms()`, counted from the press, each press on a row starting it
    // anew: [`Rows::row`]; K503) the body scrolls to the item current then, as little as shows
    // it, as a key's choice, as KDE's views do (kde-more.md K303, K348); a key the view receives or a scroll
    // of the body ends it with no scroll, rows inserted or removed do not (K362, K363)
    let now = ctx.input(|i| i.time);
    let kept_wait = kept.wait.filter(|_| !keyed_on);
    let waited = kept_wait.is_some_and(|end| now >= end);
    let wait = kept_wait.filter(|_| !waited);
    let shown_row = row_now
        .filter(|_| stepped)
        .map(|row| row.saturating_add(ahead))
        .or(cursor.reveal.filter(|_| !replaced && !gone))
        .or(row_now.filter(|_| waited))
        // a place past the rows' new end is their last row's: the body scrolls as far as the
        // rows left allow (kde-more.md K298, K354), and egui_extras is never asked
        // for a row it does not lay, which it reaches at an infinite place
        .and_then(|row| row.min(rows.checked_sub(1)?).into());
    let reveal = shown_row.map(|row| match kept.laid {
        Some((first, last)) if (first..=last).contains(&row) => Reveal::Laid(row),
        Some((first, _)) => {
            let edge = if row < first {
                egui::Align::TOP
            } else {
                egui::Align::BOTTOM
            };
            Reveal::Beyond {
                row,
                edge: Some(edge),
            }
        }
        None => Reveal::Beyond { row, edge: None },
    });
    // a key's scroll is shown in the key's own frame, as KDE's view, which sets the scroll in the
    // key's handler and paints the row in the first frame after it (K569): made at once, and the
    // pass, laid at the offset before, discarded where it asks for one, so that egui lays the
    // frame again at the new offset (`Context::request_discard`)
    let at_once = key_step && reveal.is_some();
    // the row egui_extras scrolled to in the pass before, asked for once more as this pass lays
    // it ([`Cursor::beyond`])
    let again = kept
        .beyond
        .filter(|_| reveal.is_none() && !replaced && !gone)
        .filter(|_| cursor.current.is_some() || walk.is_some());
    // ringed while the view holds the focus in an active window, with `FOCUS_VISIBLE` where a
    // key gave it
    let ring = (focused && ui.is_enabled() && ctx.input(|i| i.focused)).then_some(by_key);
    let variant = if given.list {
        ListVariant::Plain
    } else {
        ListVariant::Table
    };
    let container = |state| r.list.container(query_of(variant, state, false));
    let part = container(state);
    let (mut painted, inner) = frame_of(&part);
    let under = fade::ground_of(r, backdrop.blend(painted.fill));
    let parts = (&container(WidgetState::NONE), &part);
    let look = |state| {
        let (frame, _) = frame_of(&container(state));
        (frame.fill, frame.stroke)
    };
    ((painted.fill, painted.stroke), _) = motion::shown(&ctx, (id, None), r, parts, state, look);
    // the frame's fill and line take their room in the frame but are drawn here: the fill under
    // the table, in a slot, as far under the line as the theme says; the line once, after the
    // table and the corners laid over it ([`corners`]), so a translucent one is not drawn twice
    let frame = painted
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(
            painted.stroke.width,
            egui::Color32::TRANSPARENT,
        ));
    let header_before = ctx
        .data(|d| d.get_temp::<Option<egui::Rect>>(id.with("header")))
        .flatten();
    let table_before = ctx.data(|d| d.get_temp::<egui::Rect>(id.with("table")));
    // how far the frame's inside stands right of its outer edge
    let inset = frame.total_margin().left;
    let across_id = keep.with("across");
    let slot = layers::Slot::take(ui);
    let ground = ui.painter().add(egui::Shape::Noop);
    let shown = frame.show(ui, |ui| {
        if !ui.is_enabled() {
            disabled(ui.visuals_mut(), r);
        }
        if given.list {
            plain_list(ui.visuals_mut(), r);
        }
        let own = ui.visuals().clone();
        let table = &mut ui.visuals_mut().table;
        table.outer_stroke = egui::Stroke::NONE;
        table.corner_radius = to_corner_radius(egui::CornerRadius::ZERO, inner);
        // the header's last cell meets the frame's top right corner only where nothing lies
        // between them, as the vertical bar does where it takes room: where the header the last
        // pass drew ended short of its table, the header's fill is not rounded there (and a pass
        // whose header ends otherwise is laid again)
        if ends_short(header_before, table_before) {
            table.corner_radius.ne = 0;
        }
        table.stripe_fill = Some(egui::Color32::TRANSPARENT);
        table.hovered_row_fill = Some(egui::Color32::TRANSPARENT);
        table.selected_row_fill = Some(egui::Color32::TRANSPARENT);
        // the header's share of a column line is the line between two titles where the theme
        // states one (`Look::title`), so no pixel takes both: egui_extras draws the header's in
        // its cells from this colour, the gap's width kept; `body` gives the rows theirs back
        let column = table.column_stroke;
        let gridded = !column.is_empty() || !table.row_stroke.is_empty();
        let lined = title_line(r).is_some()
            && reads::fill_of(
                &r.list.header_separator(query(WidgetState::NONE, false)),
                "list.header_separator(NONE).fill",
            )
            .ok()
            .flatten()
            .is_some();
        if lined {
            table.column_stroke.color = egui::Color32::TRANSPARENT;
        }
        // where the rows run across the view (`list.rows_end_at_last_column` `Some(false)`) the
        // lines egui_extras draws between them are drawn across it where they lie next to a row
        // of [`Rows::row`] ([`Look::finish_rows`])
        let rows_across = r.list.rows_end_at_last_column == Some(false);
        // egui_extras draws the resize lines after the body from these two of the table's `Ui`
        // (`Ui::resize_line_stroke`): the splitter's, given back to the cells by `body` and
        // `title`
        // read in a child laid in no room of the table's, so the table starts at the frame's
        // inside and not one `item_spacing` below the scope's empty response
        let splitter = ui
            .new_child(egui::UiBuilder::new())
            .native_scope(Role::Splitter, RoleVariant::Normal, |ui| {
                let w = &ui.visuals().widgets;
                [w.hovered.fg_stroke, w.active.fg_stroke]
            })
            .inner;
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.hovered.fg_stroke = splitter[0];
        widgets.active.fg_stroke = splitter[1];
        let strip = ui.painter().add(egui::Shape::Noop);
        let header = header_height(ui, r);
        let rtl = r.context.direction == Direction::Rtl;
        // [`Table::in_horizontal_scroll_area`], where the table stands in a scroll area at all
        let across = given.across
            && ui
                .stack()
                .iter()
                .any(|frame| frame.kind() == Some(egui::UiKind::ScrollArea));
        // from right to left the table resizes its columns itself, a drag of a handle before
        // the table is laid; from left to right too where the theme states Qt's header sections
        // (`list.header_line_placement` `AliasedClipped`, kde-more.md K1085), whose widths
        // egui_extras does not lay
        let room = ui.available_rect_before_wrap();
        let mut sizes = resize::Sizes::load(&ctx, keep);
        let turned = sizes.turn(rtl);
        sizes.resizable(given.resizable.unwrap_or_default());
        sizes.vscroll(given.vscroll);
        sizes.qt_sections(aliased_clipped(r));
        let owns = sizes.owns();
        let grown = owns
            .then(|| sizes.follow(&ctx, id, room.width()))
            .filter(|_| rtl);
        // from right to left the columns end at the view's right edge: they are laid that much
        // further right as the last pass left room beyond them, or further left as it lacked
        // room (none known, none lacked), more what the view widened by and less what the
        // columns grew by since, so that the right edge stays; where they lack room the table
        // overflows the view at the left, as a table overflows it at the right from left to
        // right. In a scroll area that scrolls across it overflows at the right, where scrolling
        // reaches it, laid from the room's left: in a pass its overflow changes in, as much
        // further left as it grew by, and as long as the area has not made the scroll the table
        // asked for it, so that its right edge holds in every pass; but no further right than
        // the room its columns leave in the view or the area can still scroll left by, its
        // offset, so that no room opens before it where the area stands at its start: its right
        // edge moves left in place of the area, which is asked that much less; that bound never
        // lays it left of its room, into what stands before it in the area; in its first pass
        // at its columns' own widths from the room's left, the area scrolled to its right edge
        // after
        // ([`Table::in_horizontal_scroll_area`])
        let rest_id = keep.with("rest");
        let kept_rest = ctx
            .data(|d| d.get_temp::<(f32, f32)>(rest_id))
            .filter(|_| !turned);
        let seen = ui.clip_rect().left() - room.left();
        let scrolled = ctx
            .data(|d| d.get_temp::<Scrolled>(across_id))
            .filter(|_| across && !turned);
        let unmade = scrolled.and_then(|scrolled| scrolled.unmade(seen));
        // the area's offset, at least: how far the view's left edge stands right of the frame's
        // outer one, which the area's content begins at or right of
        let reach = seen + inset;
        // where the columns are laid from the room's left, and how much less far right than
        // their right edge would hold at
        let laid_at = grown
            .and_then(|grown| match kept_rest {
                Some((rest, view)) if across && scrolled.is_some() => {
                    let free = rest + room.width() - view - grown;
                    let mut held = rest.max(0.0) + room.width() - view - grown;
                    if let Some(unmade) = unmade {
                        held -= unmade;
                    }
                    let shift = held.min(free.max(reach).max(0.0));
                    Some((shift, held - shift))
                }
                // the first pass at the columns' own widths, after a pass egui_extras measured
                // them in or none
                _ if across => None,
                Some((rest, view)) => Some((rest + room.width() - view - grown, 0.0)),
                None => Some((-grown, 0.0)),
            })
            .filter(|(rest, cut)| rest.is_finite() && cut.is_finite() && *rest < room.width());
        let mut inside = room;
        let mut cut = 0.0;
        if let Some((rest, short)) = laid_at {
            inside.min.x += rest;
            cut = short;
        }
        // from right to left, where the columns stand at the right with room before them, the
        // header's fill is not rounded at the frame's top left corner, as this pass lays them and
        // the leftmost title's section takes it ([`Look::finish_titles`])
        let shifted = inside.left() > room.left();
        if shifted {
            ui.visuals_mut().table.corner_radius.nw = 0;
        }
        // in a scroll area that scrolls across, how far left of its room the table is laid,
        // where it is
        let before_room = laid_at
            .filter(|_| across)
            .map(|(rest, _)| rest)
            .filter(|rest| *rest < 0.0);
        // so laid ahead of the area's scroll where the room before the table is in view, the
        // pass would draw over what stands there, at the offset before: it is discarded, and
        // egui lays the next at the offset the area steps to before it paints (an `animated`
        // area's second pass, the first of its frame; a pass a column grows in)
        if before_room.is_some() && ui.clip_rect().left() < room.left() {
            ctx.request_discard("a table laid ahead of its area's scroll");
        }
        // every press of the pass, paired with the one before by the theme's double-click
        // interval and distance (`views::Presses::take`); none paired under egui's own model,
        // whose double click is egui's
        let mut presses = cursor.presses;
        let mut clicking = cursor.clicking;
        // the pass's presses, releases and the pointer gone in their order, the table's model
        // of its presses ([`PointerStep`]), as the pass began; none under egui's own model
        let pressing = if qt {
            let (prior, paired) = presses.take_each(&ctx, &r.timings);
            Pressing {
                steps: steps_of(&ctx, &mut clicking, &paired),
                prior,
                release: cursor.release,
                pressed_row: cursor.pressed_row,
                second: cursor.second,
                kept: cursor.kept,
                ..Pressing::default()
            }
        } else {
            Pressing::default()
        };
        // with steps, the model as they leave it: none held and none waiting unless the last
        // is a press on a row, which that row sets
        let stepped = !pressing.steps.is_empty();
        let look = Look {
            measure: ui.painter().clone(),
            own_font: egui::FontSelection::Default.resolve(ui.style()),
            // the view's, as from left to right, where the columns are laid further left or right
            width: room.width(),
            inside,
            open_right: !rtl || across,
            corners: to_corner_radius(egui::CornerRadius::ZERO, inner),
            sticks_out: Cell::new(0.0),
            sticks_down: Cell::new((0.0, 0.0)),
            titles: RefCell::new(Vec::new()),
            pending: RefCell::new(Vec::new()),
            body_painter: RefCell::new(None),
            #[cfg(test)]
            title_strokes: RefCell::new(Vec::new()),
            themed: Some(Themed::of(ui, id, atlas, r, (given.sort_indicator, under))),
            fade: given.fade,
            variant,
            row_height: row_height(ui, r, variant),
            header_height: header.0,
            header_overrun: header.1,
            caller: (own.widgets.hovered.fg_stroke, own.widgets.active.fg_stroke),
            scroll: ui.spacing().scroll,
            // the scope's two of a table are the theme's own table rows'; a list's are egui's
            own_fills: if given.list {
                (own.widgets.hovered.weak_bg_fill, own.selection.bg_fill)
            } else {
                (own.table_hovered_row_fill(), own.table_selected_row_fill())
            },
            stripe: own.table_stripe_fill(),
            striped: striped.unwrap_or(own.table_striped()),
            gridded,
            focused,
            rows_focused,
            selected_before,
            selected: Cell::new(false),
            header: Cell::new(None),
            lines: RefCell::new(Vec::new()),
            bar: Cell::new(0.0),
            shift: Cell::new(egui::Vec2::ZERO),
            rise: Cell::new(Rise::default()),
            // as `Given::builder` hands it to egui_extras, which keys it by `IdSalt::new` of
            // it, else egui_extras' own (egui_extras-0.38.0 `src/table.rs`, `TableBuilder::new`)
            extras_salt: Some(
                given
                    .id_salt
                    .map_or_else(|| egui::IdSalt::new("__table_state"), egui::IdSalt::new),
            ),
            extras_state: Cell::new(None),
            column,
            rtl,
            shifted,
            current: Cell::new(None),
            fitted: RefCell::new(Vec::new()),
            sizes: RefCell::new(Some(sizes)),
            laid: RefCell::new(None),
            cursor: Cell::new(Cursor {
                current: cursor.current,
                focused,
                entered: cursor.entered,
                body: kept.body,
                rows_key: given.rows_key,
                chosen: cursor.chosen,
                follow: cursor.follow,
                wait,
                presses,
                second: cursor.second,
                kept: cursor.kept,
                release: cursor.release.filter(|_| !stepped),
                pressed_row: cursor.pressed_row.filter(|_| !stepped),
                clicking,
                after_menu: cursor.after_menu,
                ..Cursor::default()
            }),
            double_clicked: Cell::new(None),
            qt,
            walk,
            takes_focus,
            at_release: !qt && at_release(r.list.selects_at_press, walk),
            held_at_rest: !qt && r.list.selects_at_press == Some(false),
            shown_row: Cell::new(None),
            reveal_wait: views::reveal_wait(&r.timings)
                .filter(|_| qt || walk == Some(Walk::AppKit)),
            body_top: Cell::new(None),
            ring,
            row_pressed: Cell::new(false),
            current_cell: Cell::new(None),
            menu_key: Cell::new(None),
            menu_anchor: Cell::new(None),
            body_view: Cell::new(None),
            frame_before: before,
            dead_current: cursor
                .current
                .is_some_and(|(row, _)| disabled_rows.contains(&row)),
            refocus: Cell::new(false),
            laid_rows: RefCell::new(Vec::new()),
            disabled_pressed: Cell::new(false),
            rows_click: Cell::new(None),
            landed_before,
            landing: RefCell::new(Vec::new()),
            key_clicks: RefCell::new(Vec::new()),
            current_dead: Cell::new(false),
            by_removal,
            by_press: Cell::new(None),
            by_release: Cell::new(None),
            activated: Cell::new(activated),
            pressing,
            #[cfg(test)]
            drawn_pressed: RefCell::new(Vec::new()),
            reveal: Cell::new(match reveal {
                Some(Reveal::Laid(row)) => Some(row),
                Some(Reveal::Beyond { .. }) => None,
                None => again,
            }),
            reveal_again: reveal.is_none() && again.is_some(),
            reveal_at_once: at_once,
            reveal_offset: Cell::new(None),
            content_top: Cell::new(None),
            // where the body does not scroll, its scroll area takes the target and no delta
            reveal_edge: Cell::new(match reveal {
                Some(Reveal::Beyond { edge, .. }) if given.vscroll != Some(false) => edge,
                _ => None,
            }),
            mode,
            picked: RefCell::new(picked),
            rows_held: (disabled_rows.clone(), rows),
        };
        let sorted_before = look.themed.as_ref().and_then(Themed::sorted_at);
        let bars = ScrollBars::begin(ui);
        let first = ctx.graphics_mut(|graphics| graphics.entry(ui.layer_id()).next_idx());
        // a cell's contents from its right edge, as the cells' order from the table's
        let cells = rtl.then(|| mirrored_layout(*ui.layout()));
        // in a scope of its own whether laid further right or not, so that its cells keep their
        // ids from one pass to the next
        let shifted = egui::UiBuilder::new().max_rect(inside).layout(*ui.layout());
        // striped by the table's own rows, not egui_extras'
        let given = Given {
            striped: None,
            ..given
        };
        let laid_out = ui.scope_builder(shifted, |ui| {
            // egui_extras' table `Ui` takes this one's scope id (`new_table_ui`), its state id
            // that with the salt (`Table::ui`)
            let state = look.extras_salt.map(|salt| ui.scope_id().with(salt));
            look.extras_state.set(state);
            scope::stated_edge_fade(ui);
            let mut builder = given.builder(ui, cells);
            if turned {
                builder.reset();
            }
            if let Some(Reveal::Beyond { row, .. }) = reveal {
                // a row the body does not lay egui_extras reaches at an infinite place, whose
                // animated scroll egui's first step at no time gone makes NaN (`emath::lerp` of
                // an infinite range by 0); which row the body lays is known only once it is
                // laid, so every such scroll is made at once
                builder = builder.scroll_to_row(row, None).animate_scrolling(false);
                if at_once {
                    ctx.request_discard("a table's key scrolls to a row it does not lay");
                }
            }
            if at_once {
                builder = builder.animate_scrolling(false);
            }
            if let Some(offset) = kept.offset.filter(|_| given.vscroll != Some(false)) {
                builder = builder.vertical_scroll_offset(offset);
            }
            add(builder, &look)
        });
        let out = laid_out.inner;
        // a sort set or taken away in this pass laid the titles before the sorted one without
        // the indicator's room, or kept it on every title one pass longer: one more pass, in
        // which all titles agree
        if let Some(themed) = look.themed.as_ref() {
            let pass = ctx.cumulative_pass_nr();
            let was = sorted_before.is_some_and(|at| at.saturating_add(1) == pass);
            if was != (themed.sorted_at() == Some(pass)) {
                ctx.request_repaint();
            }
        }
        // a double click's second press leaves the focus on the current item's cell, which egui
        // takes from it at a click elsewhere (`SurrenderFocusOn::Clicks`)
        if look.refocus.get()
            && let Some(cell) = look.current_cell.get()
            && !ctx.memory(|m| m.has_focus(cell))
        {
            ctx.memory_mut(|m| m.request_focus(cell));
        }
        let mut span = None;
        // how many columns the body laid, which tells the rightmost title
        let mut columns = None;
        // whether egui_extras measured its columns in this pass, at widths not yet theirs
        let mut sizing = false;
        if let Some(mut sizes) = look.sizes.take() {
            if let Some(laid) = look.laid.take() {
                // the table's own width: with `TableBuilder::edge_margin` off the edge cells'
                // margins stick out of it
                span = Some(laid.span(column.width) - laid.out);
                columns = Some(laid.widths.len());
                sizing = laid.sizing;
                // the handles reach from the header's top to the last row's bottom, or the
                // view's, as egui_extras' lines do
                let bottom = look
                    .pending
                    .borrow()
                    .iter()
                    .map(|row| row.rect.bottom())
                    .fold(laid.top, f32::max)
                    .min(laid_out.response.rect.bottom());
                let rows = egui::Rangef::new(inside.top(), bottom);
                // where the theme says so (`list.grid_line_after_last_column`), the grid has a
                // line at the last column's far edge as on every column's (each column's right
                // edge, from right to left its left edge), across the rows only, as Breeze's
                // (kde-more.md K256); unstated, egui_extras' own: only those between two columns.
                // Where the columns end at the view's edge, the frame's inside, the table's own
                // edge or the vertical bar, no room is left for it beyond them: it lies on the last
                // column's own last pixels, inside the view, as each of Breeze's lies in its
                // column
                let half = 0.5 * column.width;
                let far = if rtl {
                    let end = laid.left;
                    let fills = end >= room.left() - 0.5 && end - column.width < room.left();
                    if fills {
                        room.left() + half
                    } else {
                        end - half
                    }
                } else {
                    let end = laid.left + laid.span(column.width);
                    // the table's own right edge, short of the frame's inside where nothing
                    // stands beyond its columns: the frame ends there
                    let table = laid_out.response.rect.right();
                    let edge = inside.right().min(table) - look.bar.get();
                    let shown = end - laid.end_out;
                    let fills = shown <= edge + 0.5 && shown + column.width > edge;
                    if fills { edge - half } else { end + half }
                };
                // from left to right egui_extras draws a last resizable column's resize line at
                // the far edge in its place, as it draws one between two columns in place of the
                // column line; where the table keeps the widths itself its own handle stands on
                // it
                let far_line = r.list.grid_line_after_last_column == Some(true)
                    && !given.list
                    && !laid.widths.is_empty()
                    && bottom > laid.top
                    && (rtl || !sizes.last_resizes(laid.widths.len()));
                let ppp = ui.pixels_per_point();
                if far_line {
                    let rows = egui::Rangef::new(laid.top, bottom);
                    let at = (ppp, qt_raster(r));
                    let line = grid_line((far, Rise::default()), rows, look.column, true, at);
                    ui.painter().with_clip_rect(laid.clip).add(line);
                }
                // the table's far edge, where the outermost column's handle stands: with
                // `TableBuilder::edge_margin` off the edge cells' margins stick out of it; from
                // left to right egui_extras' own (`Table::body`, `table_rect`)
                let edge = if far_line {
                    far
                } else if rtl {
                    laid.left.max(inside.left())
                } else {
                    laid.left + laid.span(column.width) - laid.end_out
                };
                let mut waits = sizes.read(&laid, (inside.width(), column.width));
                if owns {
                    let lines = (edge, far_line, column);
                    waits |= resize::handles(ui, id, &mut sizes, &laid, lines, rows);
                }
                if waits {
                    ctx.request_repaint();
                }
            }
            sizes.store(&ctx, keep);
        }
        // the table's own rectangle from the room's left, the rest of its header in it
        ui.expand_to_include_x(room.left());
        if let Some(header) = look.header.get().filter(|_| lined) {
            below_header(
                ui,
                first,
                header,
                header.bottom() + ui.visuals().table.header_stroke.width,
            );
        }
        // the rows' view: as wide as the table, as high as the body's clip
        let table = laid_out.response.rect;
        let rows = look.body_view.get().unwrap_or(table);
        let view = egui::Rect::from_x_y_ranges(table.x_range(), rows.y_range());
        let mut pressed = bars.paint(ui, view, focused) || look.disabled_pressed.get();
        let any_pressed = ui.input(|i| i.pointer.any_pressed());
        // a press on a header section, or on the handle between two, gives the view the focus and
        // leaves the current item and the selection as they were, none current where none was, as
        // a row-selecting `QTableWidget`'s (kde-more.md K274 (3), K276 (1), (2)); a press on the
        // scroll bar the same (K273 (2), K276 (4))
        let header_pressed = look
            .header
            .get()
            .is_some_and(|header| any_pressed && ui.rect_contains_pointer(header));
        pressed |= header_pressed;
        // the view's empty room under its last row takes the focus as its header does, the
        // current item kept (kde-more.md K271 (1), K276 (5))
        // where egui laid the rows, which it tests the pointer against
        let rows_end = look
            .pending
            .borrow()
            .iter()
            .map(|row| row.rect.bottom() + look.shift.get().y)
            .fold(
                look.header.get().map_or(inside.top(), |h| h.bottom()),
                f32::max,
            );
        let table_now = ui.min_rect();
        let empty = egui::Rect::from_x_y_ranges(table_now.x_range(), rows_end..=table_now.bottom());
        pressed |= any_pressed && empty.height() > 0.0 && ui.rect_contains_pointer(empty);
        let mut left = look.cursor.get();
        left.pressed = pressed || look.row_pressed.get();
        left.reveal = look.reveal.get().filter(|&row| again != Some(row));
        left.beyond = match reveal {
            Some(Reveal::Beyond { row, .. }) => Some(row),
            _ => None,
        };
        left.offset = look.reveal_offset.get();
        // a scroll of the body while the wait runs ends it, whatever scrolled it and even where
        // it is put back in a later pass (K362); not one still moving at the press, egui's
        // smoothing of a wheel's notch or an animated scroll, until the body stands still or
        // the user scrolls it again (review S, question (a))
        let top = look.body_top.get();
        let moved = kept
            .scrolled
            .zip(top)
            .is_some_and(|(before, now)| before.to_bits() != now.to_bits());
        let started = left.wait.is_some() && left.wait != kept_wait;
        let (user, smoothing) = ctx.input(|i| {
            let wheel = i
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::MouseWheel { .. }));
            let dragged = i.pointer.any_down() && i.pointer.delta() != egui::Vec2::ZERO;
            (
                wheel || dragged || i.pointer.any_pressed(),
                i.is_scrolling(),
            )
        });
        // the rows lie on whole pixels, so a slow scroll may stand still for a pass while egui
        // still smooths the wheel's notch
        left.coasting = (moved || smoothing) && (started || kept.coasting && !user);
        if kept_wait.is_some() && moved && !started && !left.coasting {
            left.wait = None;
        }
        left.scrolled = top.or(kept.scrolled);
        left.modifiers = ctx.input(|i| i.modifiers);
        // the pass's steps left the press waiting for its release as the rows read them
        // ([`PointerStep`]); a pass of no step leaves it to a scroll of the body the user made while
        // it waits, a touch's drag that scrolls the body too, as K362 ends the reveal wait at a
        // scroll (not measured); not the table's own scroll to a row, asked in an earlier pass
        // with no wheel, press or drag of the user's in that pass or since and while egui
        // smooths no wheel, which shows at the earliest in the pass after the ask, nor one still
        // moving at the press; a drag of the user's in the pass that shows the table's scroll
        // ends it
        let asked = reveal.is_some() || again.is_some();
        left.revealing = (asked || kept.revealing) && !user && !smoothing;
        let by_user = moved && !left.coasting && (!kept.revealing || user);
        if look.pressing.steps.is_empty() && by_user {
            left.release = None;
        }
        left.pass = this_pass;
        if let Some(end) = left.wait {
            ctx.request_repaint_after_secs((end - now).max(0.0) as f32);
        }
        ctx.data_mut(|d| {
            d.insert_temp(cursor_id, left);
            d.insert_temp(landing_id, (this_pass, look.landing.take()));
        });
        // the disabled rows: those this pass laid as it laid them, the others as earlier passes
        // left them, none once the rows are replaced; those given ([`Table::disabled_rows`])
        let mut dead = if replaced && given_disabled.is_none() {
            Vec::new()
        } else {
            disabled_rows
        };
        let laid_rows = look.laid_rows.take();
        if walk.is_some() {
            let unlaid = shown_before.filter(|row| !laid_rows.iter().any(|(laid, _)| laid == row));
            let shown = look.shown_row.get().or(unlaid);
            ctx.data_mut(|d| d.insert_temp(shown_id, shown));
        }
        dead.retain(|row| {
            row_count.is_none_or(|count| row < &count)
                && !laid_rows.iter().any(|(laid, _)| laid == row)
        });
        dead.extend(
            laid_rows
                .iter()
                .filter(|(_, dead)| *dead)
                .map(|(row, _)| *row),
        );
        // the selection the table keeps, a row laid disabled losing its own (K773), and the pass
        // laid again where this one changed it after its rows were drawn
        let mut chosen_now = look.picked.borrow().clone();
        if mode.is_some_and(Selection::rows) {
            chosen_now.moved(|row| (!dead.contains(&row)).then_some(row));
        }
        if mode.is_some() {
            if chosen_now.set != picked_before {
                ctx.request_repaint();
            }
            ctx.data_mut(|d| d.insert_temp(picked_id, chosen_now));
        }
        ctx.data_mut(|d| d.insert_temp(disabled_id, dead));
        // the line under the header lies in a gap the header's cells do not fill
        // (`TableStyle::header_stroke`): the header's fill under it
        let painter = ui.painter();
        if let Some(header) = look.header.get() {
            let line = ui.visuals().table.header_stroke.width;
            let under = egui::Rect::from_x_y_ranges(
                header.x_range(),
                header.bottom()..=header.bottom() + line,
            );
            painter.set(
                strip,
                egui::Shape::rect_filled(
                    under,
                    egui::CornerRadius::ZERO,
                    ui.visuals().table.header_fill,
                ),
            );
        }
        if let Some(header) = look.header.get() {
            header_rest(ui, r, header, look.bar.get(), inner);
        }
        // the room the columns leave in the view, which the next pass lays them right of, less
        // where they overflow it, with a header or without; none known where neither the body
        // nor the header has a cell: the columns' width as the body lays them, else the header's
        // as its cells were laid less what they stick out of the table, both this pass's, and
        // their right edge no further than the view's
        let mut first_over = None;
        let header_out = if look.sticks_out.get() > 0.0 {
            ui.visuals().table.cell_margin.sum().x
        } else {
            0.0
        };
        let header_wide = look.header.get().map(|header| header.width() - header_out);
        if let Some(wide) = span.or(header_wide) {
            let free =
                ui.min_rect().right().min(room.right()) - look.bar.get() - room.left() - wide;
            if free.is_finite() {
                ctx.data_mut(|d| {
                    if rtl {
                        d.insert_temp(rest_id, (free, room.width()));
                    } else {
                        d.remove::<(f32, f32)>(rest_id);
                    }
                });
            }
            // in a scroll area that scrolls across the table overflows at the right: the area
            // is scrolled by as much as the overflow grew, as much as the columns were laid
            // further left for it, so that it stays as far from the table's right edge as it
            // was, less to the left by what they were laid short of that; in the first pass at
            // the columns' own widths, where no overflow was kept, to the table's right edge
            if rtl && across && free.is_finite() {
                let over = (-free).max(0.0);
                match scrolled {
                    Some(was) => {
                        let asked = over - was.over + cut;
                        if asked != 0.0 {
                            scroll_across(ui, asked);
                        }
                        let next = was.then(over, unmade, asked, seen);
                        ctx.data_mut(|d| d.insert_temp(across_id, next));
                    }
                    // kept once the frame is laid, with the scroll asked then; not in a pass
                    // egui_extras measures its columns in, which the next lays at other widths
                    None if sizing => {}
                    None => first_over = Some((over, seen)),
                }
            }
        }
        // the lines between titles over the column lines egui_extras draws after the body; one
        // thinner than a device pixel one device column at the floor of the scale times the
        // column it stands on at scale 1, at its share of the colour, as a `QHeaderView`'s
        // inner separator (the ruling on scales below 1, PEN; the measured amendments 3, F5),
        // and only where that column lies in the device columns of the title it is drawn in
        // (CHILD, K409), as Qt clips it to its section: from right to left, at the left edge c of
        // the title before, where floor(s × c) is not short of r(s × c), so where the fraction of
        // s × c is under a half (amendments 4, G10); at 1 and above on the device columns rule R
        // gives ([`line_across`], K721), cut to the same title's columns; over a section showing
        // a fill of its own, opaque by Qt's 8-bit composite where the theme states Qt's raster
        // ([`laid_colour`], K152); all that where the theme states
        // `list.header_line_placement` `AliasedClipped` (K721), elsewhere the line as laid
        let ppp = ui.pixels_per_point();
        let aliased = aliased_clipped(r);
        let raster = qt_raster(r);
        for line in look.lines.take() {
            let rect = line.rect;
            let laid = line_across(rect.left(), rect.width(), ppp, aliased).and_then(
                |(across, coverage)| Some((across, DeviceBox::of_widget(rect, ppp)?.y, coverage)),
            );
            let Some((across, along, coverage)) = laid else {
                painter.rect_filled(rect, egui::CornerRadius::ZERO, line.colour);
                continue;
            };
            let Some(across) = cut_to_title(across, line.within, ppp) else {
                continue;
            };
            let over = line.over.filter(|_| raster);
            let colour = laid_colour(line.colour, over, coverage);
            if let Some(laid) = DeviceBox::new(across, along, ppp).to_rect() {
                painter.rect_filled(laid, egui::CornerRadius::ZERO, colour);
            }
        }
        // where the theme says a table's rows run across the view
        // (`list.rows_end_at_last_column` `Some(false)`), their fills and the lines between them
        // reach across the table's own rectangle, from the room's left to the vertical bar, as
        // far as the table's `Ui` shows; else, and unstated, egui_extras' own: they end at the
        // last column's far edge (kde-more.md K256)
        let view = rows_across.then(|| {
            let table = ui.min_rect();
            let across = egui::Rangef::new(table.left(), table.right() - look.bar.get());
            across.intersection(ui.clip_rect().x_range())
        });
        look.finish_titles(ui.min_rect(), columns);
        if let Some(header) = look.header.get() {
            let table = ui.min_rect();
            let left = header.left().max(look.inside.left()).min(table.left());
            let right =
                (header.right() - look.sticks_out.get()).max(table.right() - look.bar.get());
            header_layers(ui, r, header.with_min_x(left).with_max_x(right), inner);
        }
        // the rows' fills, now that the table's own rectangle is known: with
        // `TableBuilder::edge_margin` off the edge cells' margins stick out of it
        look.finish_rows(r, ui.min_rect(), view);
        let table = ui.min_rect();
        // egui drops the focus of a widget a pass does not lay: while the current cell waits to
        // be laid, or where the cell that held the focus is gone (scrolled out of the rows a body
        // lays, its rows replaced), or where the current cell lies in a disabled row, which takes
        // no focus (kde-more.md K275 (5)), the view's own stop takes it, so that the view keeps
        // the focus and the keys
        if own_focus
            && let Some(holder) = holder
            && ctx.memory(egui::Memory::focused) == Some(holder)
        {
            let laid =
                holder == stop || ctx.viewport(|v| v.this_pass.widgets.get(holder).is_some());
            let dead_cell = holder != stop && look.current_dead.get();
            if left.follow || !laid || dead_cell {
                ctx.memory_mut(|memory| memory.request_focus(stop));
            }
        }
        // a Tab that gave a title the focus goes on to the current cell; where that cell is not
        // laid (a body that lays the rows in view alone, scrolled away from it), the view's own
        // stop takes it meanwhile, so that the keys act from the current item (kde-more.md
        // K355: Down then chooses the next row)
        if own_focus
            && left.follow
            && title_held
            && held.is_some()
            && ctx.memory(egui::Memory::focused) == held
        {
            ctx.memory_mut(|memory| memory.request_focus(stop));
        }
        let rows_click = look.rows_click.get();
        if let Some(senses) = rows_click {
            ctx.data_mut(|d| d.insert_temp(rows_click_id, senses));
        }
        if own_focus && !qt && takes_focus == Some(false) {
            let pressed = look.by_press.get().is_some();
            walked::spare_focus(&ctx, keep.with("spared"), pressed);
        }
        if own_focus && (qt || walk.is_some()) {
            let top = egui::Rect::from_x_y_ranges(table.x_range(), table.top()..=table.top());
            // rows that sense the hover alone leave every press to egui, as an enabled row's,
            // so a press on a disabled row, the header, the scroll bar or the room under the
            // rows gives the view no focus either (not measured); as the rows the table laid
            // last sense, in a pass that lays none too, a click where it has laid none yet;
            // under Qt's model alone. Under the others a press on a disabled row does nothing
            // (GN-89.10 (a); AppKit's and WinUI's not measured): the focus the view has stays,
            // which egui takes at a click beside its widget
            let pressed = if qt {
                pressed && rows_click.or(rows_click_before) != Some(false)
            } else {
                held.is_some() && look.disabled_pressed.get()
            };
            focus_view(ui, id, held, look.header.get().unwrap_or(top), pressed);
        }
        (
            out,
            (look.selected.get(), look.current_cell.get()),
            look.header.get(),
            table,
            (first_over, before_room, sizing),
        )
    });
    let (out, selected, header, table, (first_over, before_room, sizing)) = shown.inner;
    let (selected, current_cell) = selected;
    let rect = shown.response.rect;
    if part_rings::states_focus(|state| r.list.container(state)) {
        for id in current_cell.into_iter().chain([id.with("view")]) {
            register_focus_container(&ctx, id, rect, ui.clip_rect());
        }
    }
    // a table laid left of its room in a scroll area that scrolls across ends as far left of
    // where it rests, which shrinks the area's content, measured from its start: by as much as
    // the room before the table, and the scroll asked would be cut to it; the calling `Ui` keeps
    // the width the table takes at rest, outside the view (egui-0.38.0
    // `src/containers/scroll_area.rs`, `Prepared::end`, `content_ui.min_size()`)
    if let Some(by) = before_room {
        ui.expand_to_include_x(rect.right() - by);
    }
    // from right to left a view starts at its right edge where the theme runs Qt's item view
    // (kde-more.md K246, `list.interaction` `QtItemView`): in the first pass at the columns' own
    // widths the area is scrolled by as much as the area's content ends past the view's right
    // edge, its clip, the frame's right edge and the room the area keeps beyond it
    // ([`content_end_room`]), mirrored as that room stands before the frame at the area's start;
    // and that kept as asked, so that the next pass, which an `animated` area lays at the offset
    // before, is laid as far further left; where it does not, egui's own `ScrollArea` start,
    // offset 0
    let end = content_end_room(ui).map_or(rect.right(), |room| rect.right() + room);
    let past = end - ui.clip_rect().right();
    if let Some((over, seen)) = first_over {
        let asked = (past > 0.0 && qt).then_some(past);
        if let Some(by) = asked {
            scroll_across(ui, by);
        }
        let first = Scrolled::first(over, asked, seen);
        ctx.data_mut(|d| d.insert_temp(across_id, first));
    }
    let end = under_line(&part);
    let drawn =
        layers::Drawn::framed(rect, &painted).filled_to(end, crate::indicator::line_inset(&part));
    slot.fill(ui, &part, drawn);
    let edge = Outline::Box(rect, painted.corner_radius);
    let hidden = egui::Stroke::new(painted.stroke.width, egui::Color32::TRANSPARENT);
    let fill = edge.shapes_at(ui.painter(), Some(painted.fill), hidden, (end, None));
    ui.painter().set(ground, egui::Shape::Vec(fill));
    corners(ui, rect, &painted, backdrop, (&part, drawn));
    ctx.data_mut(|d| {
        d.insert_temp(id, rect);
        d.insert_temp(id.with("selected"), selected);
        // none of a pass egui_extras measured its columns in, at widths not yet theirs, and
        // drew nothing in
        d.insert_temp(id.with("header"), header.filter(|_| !sizing));
        d.insert_temp(id.with("table"), table);
    });
    if selected != selected_before || header != header_before || Some(table) != table_before {
        ctx.request_repaint();
    }
    // the header's fill was left square at the frame's top right corner as the last pass's header
    // ended short of its table, before this pass's was laid: where this one reaches the corner,
    // the last title's section, rounded there as this pass lays it ([`Look::finish_titles`]),
    // would show that fill's corner past its arc, so the pass is laid again with this header
    // known (a fill rounded under a square section shows nothing)
    if !sizing && ends_short(header_before, table_before) && !ends_short(header, Some(table)) {
        ctx.request_discard("a table's header ends otherwise at its top right corner");
    }
    out
}

/// Whether `r` lays a header's lines as Qt's `QHeaderView` does (`list.header_line_placement`
/// `AliasedClipped`, K721): a line thinner than a device pixel as Qt's thin pen, a separator
/// clipped to its title ([`cut_to_title`]), the empty rest's line unclipped, at 1 and above on
/// rule R's device pixels ([`line_across`]).
fn aliased_clipped(r: &ResolvedTheme) -> bool {
    r.list.header_line_placement == Some(HeaderLinePlacement::AliasedClipped)
}

/// What a section sized to its contents takes beside its label's width in the bold copy of the
/// header's font, where the theme states Qt's sections: 12 (`AliasedClipped`; K1117, 34 of 34
/// labels).
const QT_SECTION_SIDES: f32 = 12.0;

/// What every section sized to its contents takes more while the header shows the sort
/// indicator, where the theme states Qt's sections: 14, sorted or not (`AliasedClipped`; K1117).
const QT_SECTION_SORT_INDICATOR: f32 = 14.0;

/// Whether `r` lays a line thinner than a device pixel as Qt's raster engine does
/// (`layout.raster_rule` `QtRaster`, K252): the grid's lines below scale 1 ([`grid_line`]).
fn qt_raster(r: &ResolvedTheme) -> bool {
    r.layout.raster_rule == Some(RasterRule::QtRaster)
}

/// Whether `r` runs a view as Qt's item view runs it (`list.interaction` `QtItemView`): its
/// current item, its keys, the pairing of presses at Qt's two levels and the wait a press starts
/// ([`Rows::row`]). Where it is `None` the view is press-only: a press on a row chooses it
/// ([`Look::chosen_by_press`]), egui's focus moves through its cells, its double click is egui's
/// ([`Look::double_clicked`]), and it binds no key, timer or pairing rule of a platform.
pub(crate) fn qt_item_view(r: &ResolvedTheme) -> bool {
    r.list.interaction == Some(ListInteraction::QtItemView)
}

/// Whether the device columns `columns` of a line between titles, the first and the one past
/// the last, lie in the device columns of the title it is drawn in, whose logical edges are
/// `within`'s finite ends, at `pixels_per_point`: a title's columns run from r(s × a) to
/// r(s × b), r(v) being floor(v + 0.5) (CHILD, kde-more.md K409), as Qt clips the separator to
/// its section (amendments 4, K454): where [`cut_to_title`] leaves a line of one column whole.
#[cfg(test)]
pub(crate) fn in_title(columns: (f64, f64), within: egui::Rangef, pixels_per_point: f32) -> bool {
    let scale = native_theme_egui::pixels::device_scale(pixels_per_point);
    let device = |x: f32| (scale * f64::from(x) + 0.5).floor();
    (!within.min.is_finite() || columns.0 >= device(within.min))
        && (!within.max.is_finite() || columns.1 <= device(within.max))
}

/// The device columns `columns` of a line between titles, the first and the one past the last,
/// cut to the device columns of the title it is drawn in, whose logical edges are `within`'s
/// finite ends, at `pixels_per_point`: a title's columns run from r(s × a) to r(s × b), r(v)
/// being floor(v + 0.5) (CHILD, kde-more.md K409), as Qt clips the separator to its section
/// (amendments 4; K454: at 2 a line of two columns cut to one; K721: right to left the inner
/// line clipped to begin at r(s × L)). `None` where none is left.
fn cut_to_title(
    columns: (f64, f64),
    within: egui::Rangef,
    pixels_per_point: f32,
) -> Option<(f64, f64)> {
    let scale = native_theme_egui::pixels::device_scale(pixels_per_point);
    let device = |x: f32| (scale * f64::from(x) + 0.5).floor();
    let first = if within.min.is_finite() {
        columns.0.max(device(within.min))
    } else {
        columns.0
    };
    let end = if within.max.is_finite() {
        columns.1.min(device(within.max))
    } else {
        columns.1
    };
    (first < end).then_some((first, end))
}

/// The device columns or rows, the first and the one past the last, that a line of a header
/// `width` wide covers at `pixels_per_point`, `c` the logical column or row it is drawn at (a
/// separator's column, the logical row of the line under the titles), and the coverage of 255
/// Qt lays them at, where the theme lays the header's lines as `QHeaderView` does (`aliased`,
/// `list.header_line_placement` `AliasedClipped`): below scale 1, where the pen is thinner than a
/// device pixel, the one at floor(s × c) at the pen's whole pass ([`ThinPen`]); at 1 and above,
/// wholly, those whose middle lies in (s (c − 1/2), s (c + 1/2)] (rule R, kde-more.md K721: at 2
/// the line half a pixel up and left, at 4 [4c − 2, 4c + 2)). `None` where not `aliased` or a
/// value is not finite: the line is then laid as egui lays it.
fn line_across(
    c: f32,
    width: f32,
    pixels_per_point: f32,
    aliased: bool,
) -> Option<((f64, f64), u8)> {
    if !aliased {
        return None;
    }
    if let Some(pen) = ThinPen::at(c, width, pixels_per_point) {
        // the share is 0 to 1; clamped, the cast cannot wrap
        let coverage = (pen.share.clamp(0.0, 1.0) * f32::from(u8::MAX)).round() as u8;
        return Some((pen.across(), coverage));
    }
    let s = native_theme_egui::pixels::device_scale(pixels_per_point);
    let c = f64::from(c);
    if !(s >= 1.0 && s.is_finite() && c.is_finite()) {
        return None;
    }
    let first = (s * (c - 0.5) - 0.5).floor() + 1.0;
    let end = (s * (c + 0.5) - 0.5).floor() + 1.0;
    Some(((first, end), u8::MAX))
}

/// The colour a line of a header in `colour` is laid in on the device pixels it covers at
/// `coverage` of 255 ([`line_across`]): where `over` gives its colour as the theme states it and
/// the opaque colour under it, the pixel Qt's 8-bit composite leaves there, opaque (Breeze lays
/// the header's line over a hovered or selected section's own fill: #b2c5ce / #566a76 over
/// #d6ecf8 / #2d4655, kde-more.md K152); else `colour` at that share, as egui blends it over
/// what lies under it.
fn laid_colour(
    colour: egui::Color32,
    over: Option<(native_theme_egui::native_theme::Color, egui::Color32)>,
    coverage: u8,
) -> egui::Color32 {
    let composited =
        over.filter(|(_, ground)| ground.a() == u8::MAX)
            .and_then(|(stated, ground)| {
                let source = native_theme_egui::native_theme::qt_raster_source8(stated, 1.0)?;
                let ground = [ground.r(), ground.g(), ground.b()];
                native_theme_egui::native_theme::qt_raster_composite(ground, source, &[coverage])
            });
    match composited {
        Some([r, g, b]) => egui::Color32::from_rgb(r, g, b),
        None => colour.gamma_multiply(f32::from(coverage) / f32::from(u8::MAX)),
    }
}

/// The one colour `paint` states, where it is one.
fn solid(
    paint: &native_theme_egui::native_theme::Paint,
) -> Option<native_theme_egui::native_theme::Color> {
    match paint {
        native_theme_egui::native_theme::Paint::Solid(colour) => Some(*colour),
        _ => None,
    }
}

/// The colour `part` states for the line on its bottom side, where it states one there
/// ([`native_theme_egui::edge_strokes_of`]) and it is one colour.
fn bottom_colour(part: &PartStyle) -> Option<native_theme_egui::native_theme::Color> {
    use native_theme_egui::native_theme::Stroke;
    let [_, _, bottom, _] = native_theme_egui::edge_strokes_of(part);
    bottom?;
    match &part.stroke {
        Stroke::Uniform { color, .. } => Some(*color),
        Stroke::Complex(sides) => solid(&sides.bottom.paint),
        _ => None,
    }
}

/// How far egui's scroll area laid the body's content off the table's frame this pass, and the
/// table `Ui` egui_extras lays the table in, as it was made (`Table::body`, `new_table_ui`), from
/// `ui`, a `Ui` of the body: a rectangle of the body less the shift is that rectangle in the
/// frame, the header's, which stands where the table is laid, as KDE draws a widget from the
/// window's origin (kde-more.md K426, K454). The area puts its content on device pixels
/// (egui-0.38.0 `src/containers/scroll_area.rs`, `ScrollArea::begin`, `round_to_pixels` then
/// `round_ui`), the header in the table `Ui` stays where laid: across, the shift is the
/// content's left less the table `Ui`'s; down, the content stands on device row m and the body's
/// top at rest, below the `header` (`Some` in a themed table; the titles' row of
/// [`Look::title`] and the line under it, else the table `Ui`'s top), on the row k the area
/// rounds it to, so the body is scrolled up by k − m whole device pixels and the frame's content
/// origin stands that much above the body's top at rest. No shift in egui's own look, or where
/// no scroll area holds `ui`, the table `Ui` then `ui`'s own rectangle.
///
/// Last, the shift down in its two parts ([`Rise`]), with the area's scroll offset as egui holds
/// it, unrounded, where it is read ([`scroll_offset`]); `salt` is the salt egui_extras keys the
/// table by.
fn body_shift(
    ui: &egui::Ui,
    header: Option<Option<(egui::Rect, f32)>>,
    salt: Option<egui::IdSalt>,
) -> (egui::Vec2, egui::Rect, Rise) {
    let mut stack = ui.stack().iter();
    let area = stack.find(|frame| frame.kind() == Some(egui::UiKind::ScrollArea));
    let Some((content, table)) =
        area.and_then(|area| Some((area.max_rect, area.parent.as_ref()?.max_rect)))
    else {
        return (egui::Vec2::ZERO, ui.max_rect(), Rise::default());
    };
    let Some(header) = header else {
        return (egui::Vec2::ZERO, table, Rise::default());
    };
    let s = ui.pixels_per_point();
    let rest = header.map_or(table.top(), |(header, line)| header.bottom() + line);
    // the rows egui's own `round_to_pixels` gives, in `f32`, halves away from zero
    let k = f64::from((rest * s).round());
    let m = f64::from((content.top() * s).round());
    let origin = f64::from(rest) - (k - m) / f64::from(s);
    let down = f64::from(content.top()) - origin;
    let scrolled = area
        .and_then(|area| Some((area.parent.as_ref()?.scope_id, salt?)))
        .map(|(scope, salt)| scroll_offset(ui.ctx(), scope, salt))
        .filter(|v| f64::from(((rest - v) * s).round()) == m)
        .map(f64::from);
    let rise = Rise {
        off: content.top() - rest,
        whole: k - m,
        scrolled,
    };
    (
        egui::vec2(content.left() - table.left(), down as f32),
        table,
        rise,
    )
}

/// The offset down that egui's scroll area of a table keyed by `salt` in a `Ui` of `scope` lays
/// its content at this pass, unrounded: the one its state holds as the pass begins, which the
/// area loads, its own default state before it has stored one, and lays the content at before
/// it takes the pass's input (egui-0.38.0 `src/containers/scroll_area.rs`, `ScrollArea::begin`,
/// `State::unclamped_offset`). The area's id is egui_extras' (egui_extras-0.38.0
/// `src/table.rs`, `Table::body`: its salt `state_id.with("__scroll_area")`, `state_id` the
/// table `Ui`'s scope id with the builder's salt). An offset the builder is handed
/// (`TableBuilder::vertical_scroll_offset`) the area lays at before it stores it: the caller
/// checks the offset against the place egui rounded the content to.
fn scroll_offset(ctx: &egui::Context, scope: egui::Id, salt: egui::IdSalt) -> f32 {
    let state_id = scope.with(salt);
    let id = scope.with(egui::IdSalt::new(state_id.with("__scroll_area")));
    let state = egui::scroll_area::State::load(ctx, id).unwrap_or_default();
    state.unclamped_offset().y
}

/// The body's content against the table's frame, down ([`body_shift`]), in two parts: `off`, the
/// content's top less the body's top at rest, in points, and `whole`, the device pixels egui
/// scrolled the content up by. A place in the body less `off` is its place in the frame at rest,
/// and its device row in the frame is that place's less `whole`: so the scale's product of a
/// place that is whole at rest stays whole when scrolled, where one shift in points, a third or
/// a fifth of a point at 0.75 and 0.6, would move it off by the `f32` error of its subtraction.
/// `scrolled`, where read, is the area's scroll offset v as egui holds it, unrounded, which a
/// line between two rows is laid by ([`grid_line`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rise {
    off: f32,
    whole: f64,
    scrolled: Option<f64>,
}

/// A line of the body's grid in the table's frame, its middle at `c`, `stroke` wide, along
/// `along`, upright between two columns or `upright` false between two rows: below scale 1 one
/// thinner than a device pixel one device column or row at the floor of the scale times `c`, the middle of the
/// logical pixel a line one wide stands on (rule PEN, kde-more.md K152; the measured amendments
/// 2, item 1), along the device pixels the rows or columns cover (CHILD, K409), at its share of
/// the colour, where `qt` (the theme states `layout.raster_rule` `QtRaster`, [`qt_raster`]);
/// else, at scale 1 and above too (the 3a ruling, 4), egui's line, at `c` in the frame. A line
/// between two rows of a scrolled body, `c` its place at rest, is moved by `rise` ([`Rise`]):
/// the thin pen's at `floor(s × (c − v))`, v the scroll offset unrounded, where it is read, as
/// Qt lays every line of a scrolled view on the window's device grid (kde-more.md K720: not
/// the body moved as one); egui's line, and the thin pen's where v is not read, the whole
/// device pixels egui moved the content by above that.
fn grid_line(
    (c, rise): (f32, Rise),
    along: egui::Rangef,
    stroke: egui::Stroke,
    upright: bool,
    (pixels_per_point, qt): (f32, bool),
) -> egui::Shape {
    let up = rise.whole;
    let plain = || {
        let c = (f64::from(c) - up / f64::from(pixels_per_point)) as f32;
        if upright {
            egui::Shape::vline(c, along, stroke)
        } else {
            egui::Shape::hline(along, c, stroke)
        }
    };
    let pen = ThinPen::at(c, stroke.width, pixels_per_point);
    let Some(mut pen) = pen.filter(|_| qt && pixels_per_point < 1.0) else {
        return plain();
    };
    let scale = native_theme_egui::pixels::device_scale(pixels_per_point);
    pen.device = pen_row(c, rise, scale);
    let span = native_theme_egui::pixels::device_span(along.min, along.span(), pixels_per_point);
    let device = span.and_then(|span| {
        let (x, y) = if upright {
            (pen.across(), span)
        } else {
            (span, pen.across())
        };
        DeviceBox::new(x, y, pixels_per_point).to_rect()
    });
    match device {
        Some(line) => {
            egui::Shape::rect_filled(line, egui::CornerRadius::ZERO, pen.color(stroke.color))
        }
        None => plain(),
    }
}

/// The device row the thin pen lays a line of the body's grid on ([`grid_line`]) at `scale` (as
/// stated, `native_theme_egui::pixels::device_scale`), `c` the line's middle at rest in the
/// table's frame, moved by `rise`: `floor(s × (c − v))`, v the scroll offset unrounded, where it
/// is read (kde-more.md K720), else `floor(s × c)` less the whole device pixels egui moved the
/// content by.
fn pen_row(c: f32, rise: Rise, scale: f64) -> f64 {
    match rise.scrolled {
        Some(v) => (scale * (f64::from(c) - v)).floor(),
        None => (scale * f64::from(c)).floor() - rise.whole,
    }
}

/// Whether the header `header` a pass drew ended short of the right edge of its table `table`,
/// both where known.
fn ends_short(header: Option<egui::Rect>, table: Option<egui::Rect>) -> bool {
    header
        .zip(table)
        .is_some_and(|(header, table)| header.right() < table.right() - 0.5)
}

/// The passes after the one a scroll is asked in that an `animated` scroll area, egui's own
/// kind, still lays its content in at the offset before: it takes the scroll as it ends the
/// pass asked in, and steps its offset to it as it begins the next, after it placed its content
/// at the offset it had (egui-0.38.0 `src/containers/scroll_area.rs`, `ScrollArea::begin`,
/// `content_max_rect` before the step towards `offset_target`, and `Prepared::end`). An area
/// that is not `animated` lays it in the next pass.
const UNMADE_PASSES: u8 = 1;

/// What a table in a scroll area that scrolls across keeps from one pass for the next
/// ([`Table::in_horizontal_scroll_area`]).
#[derive(Clone, Copy, Debug)]
struct Scrolled {
    /// How far the table overflowed the view at the right.
    over: f32,
    /// How far the area had yet to scroll of what the table asked when the pass was laid, to
    /// the left where less than 0, and in how many passes after the pass egui may still lay the
    /// area's content at the offset before it ([`UNMADE_PASSES`]); none where nothing is asked.
    unmade: Option<(f32, u8)>,
    /// How far the view's left edge stood right of the room's left edge: the area's offset, up
    /// to what stays from one pass to the next.
    seen: f32,
}

impl Scrolled {
    /// The first pass's: the overflow `over`, the scroll to the table's right edge `asked` where
    /// one was, the view's left edge `seen` right of the room's.
    fn first(over: f32, asked: Option<f32>, seen: f32) -> Self {
        Self {
            over,
            unmade: asked.map(|asked| (asked, UNMADE_PASSES)),
            seen,
        }
    }

    /// What the area has yet to scroll of what the table asked, in a pass laid with the view's
    /// left edge `seen` right of the room's: as much as it has not scrolled since the last pass,
    /// within what was asked; none once egui lays the area's content at the scroll asked, or
    /// would, where the area cannot scroll that far.
    fn unmade(self, seen: f32) -> Option<f32> {
        let (unmade, _) = self.unmade.filter(|&(_, passes)| passes > 0)?;
        let made = seen - self.seen;
        Some((unmade - made).clamp(unmade.min(0.0), unmade.max(0.0)))
    }

    /// The next pass's, after a pass laid with the view's left edge `seen` right of the room's,
    /// in which the table overflowed by `over`, the area had yet to scroll `unmade`
    /// ([`Scrolled::unmade`]) and the table asked it to scroll `asked` further.
    fn then(self, over: f32, unmade: Option<f32>, asked: f32, seen: f32) -> Self {
        let unmade = if asked != 0.0 {
            Some((unmade.map_or(asked, |unmade| unmade + asked), UNMADE_PASSES))
        } else {
            unmade
                .zip(self.unmade)
                .map(|(unmade, (_, passes))| (unmade, passes.saturating_sub(1)))
        };
        Self { over, unmade, seen }
    }
}

/// A row's `rect` cut to `table` across, and down where the margins of the first and the last row
/// stick out of it by no more than `sticks` ([`Look::sticks_down`]). One the view cuts, which
/// reaches further, keeps its height, so that its margin, its corners and its line lie at the
/// row's own edges, with the rows of `table` it is clipped to.
fn within_table(
    rect: egui::Rect,
    table: egui::Rect,
    sticks: (f32, f32),
) -> (egui::Rect, Option<egui::Rect>) {
    let (mut top, mut bottom) = (rect.top(), rect.bottom());
    if table.top() - top <= sticks.0 {
        top = top.max(table.top());
    }
    if bottom - table.bottom() <= sticks.1 {
        bottom = bottom.min(table.bottom());
    }
    let across = rect.x_range().intersection(table.x_range());
    let cut = top < table.top() || bottom > table.bottom();
    let seen = cut.then(|| egui::Rect::from_x_y_ranges(egui::Rangef::EVERYTHING, table.y_range()));
    (egui::Rect::from_x_y_ranges(across, top..=bottom), seen)
}

/// `clip` widened across `x`.
fn widen(clip: &mut egui::Rect, x: egui::Rangef) {
    clip.min.x = clip.min.x.min(x.min);
    clip.max.x = clip.max.x.max(x.max);
}

/// The room the nearest scroll area round `ui` keeps in its content right of what it holds: the
/// right side of the frame egui lays the area's content in (its `content_margin`, and the frame's
/// line and outer margin), the `Ui` right inside the area's own in `ui`'s stack; none where `ui`
/// stands in no scroll area or no frame stands right inside it (egui-0.38.0
/// `src/containers/scroll_area.rs`, `ScrollArea::show_viewport_dyn`, its `Frame::NONE
/// .inner_margin(margin)`, and `Prepared::end`, whose `content_size` holds it).
fn content_end_room(ui: &egui::Ui) -> Option<f32> {
    let stack = ui.stack();
    let mut inside: Option<&egui::UiStack> = None;
    for frame in stack.iter() {
        if frame.kind() == Some(egui::UiKind::ScrollArea) {
            return inside
                .filter(|inside| inside.kind() == Some(egui::UiKind::Frame))
                .map(|inside| inside.frame().total_margin().right);
        }
        inside = Some(frame);
    }
    None
}

/// Scrolls the scroll area round `ui` that scrolls across by `by` further to the right, at once,
/// as the area ends this pass (`Ui::scroll_with_delta_animation`), and asks for the next pass,
/// which is laid at the new offset.
fn scroll_across(ui: &egui::Ui, by: f32) {
    let at_once = egui::style::ScrollAnimation::none();
    ui.scroll_with_delta_animation(egui::vec2(-by, 0.0), at_once);
    ui.ctx().request_repaint();
}

/// The row of the titles `header` beyond its last one, to the view's right edge in the table's
/// scope `ui`, before a vertical bar `bar` wide, where the columns end before it:
/// `list.header_rest`'s fill and bottom line over the line under the header, each the header's
/// where unstated, its corner the table's `radius` where it meets that; and the last title's own
/// separator before it.
fn header_rest(ui: &egui::Ui, r: &ResolvedTheme, header: egui::Rect, bar: f32, radius: f32) {
    if !header.is_finite() {
        // a header laid in no rectangle
        return;
    }
    let table = ui.min_rect();
    let end = table.right() - bar;
    let round = to_corner_radius(egui::CornerRadius::ZERO, radius);
    if end > header.right() + 0.5 {
        let mut corners = egui::CornerRadius::ZERO;
        if end >= table.right() - 0.5 {
            corners.ne = round.ne;
        }
        let rest = header.right()..=end;
        rest_of_header(ui, r, header, (rest, corners, header.right()));
    }
    // from right to left the columns stand at the view's right edge, the rest before them
    if header.left() > table.left() + 0.5 {
        let corners = egui::CornerRadius {
            nw: round.nw,
            ..egui::CornerRadius::ZERO
        };
        let rest = table.left()..=header.left();
        rest_of_header(ui, r, header, (rest, corners, header.left()));
    }
}

/// `list.header`'s inner layers over the whole row of the titles `header`, its rest included, in
/// the table's scope `ui`, the line under it within its box: a second row above that line where the
/// theme draws it so (macos-rows.md MAC-57.31, MAC-58.52). Its corners above are the table's
/// `radius`.
fn header_layers(ui: &egui::Ui, r: &ResolvedTheme, header: egui::Rect, radius: f32) {
    if !header.is_finite() {
        return;
    }
    let state = if ui.is_enabled() {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    };
    let part = r.list.header(query(state, false));
    let own = ui.visuals().table;
    let round = to_corner_radius(egui::CornerRadius::ZERO, radius);
    let corners = egui::CornerRadius {
        sw: 0,
        se: 0,
        ..round
    };
    let header = header.with_max_y(header.bottom() + own.header_stroke.width);
    let drawn = layers::Drawn::filled(header, corners, own.header_fill);
    layers::paint_inner(ui, &part, drawn);
}

/// [`header_rest`] across `rest` beside `header`, with `corners`, and the line of the title at
/// `edge` beside it, inside the rest.
fn rest_of_header(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    header: egui::Rect,
    (rest, corners, edge): (std::ops::RangeInclusive<f32>, egui::CornerRadius, f32),
) {
    let state = if ui.is_enabled() {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    };
    let q = query(state, false);
    let part = r.list.header_rest(q);
    let own = ui.visuals().table;
    let rest = egui::Rect::from_x_y_ranges(
        rest,
        header.top()..=header.bottom() + own.header_stroke.width,
    );
    let painter = ui.painter();
    let fill = reads::fill_of(&part, "list.header_rest(NONE).fill");
    let fill = fill.ok().flatten().unwrap_or(own.header_fill);
    painter.rect_filled(rest, corners, fill);
    let line = if part.stated.contains(PartStated::STROKE) {
        let [_, _, bottom, _] = native_theme_egui::edge_strokes_of(&part);
        bottom.unwrap_or(egui::Stroke::NONE)
    } else {
        own.header_stroke
    };
    let under =
        egui::Rect::from_x_y_ranges(rest.x_range(), rest.bottom() - line.width..=rest.bottom());
    let ppp = ui.pixels_per_point();
    let aliased = aliased_clipped(r);
    let width = title_line(r);
    // where the theme states `list.header_line_placement` `AliasedClipped` (K721), on the device
    // rows of the line under the titles ([`line_across`]), at its share of the colour, from left
    // to right from the first device column of the last title's line, where the empty area
    // starts (K721), else across the columns the rest covers (CHILD, K409); else as laid
    let laid = line_across(under.top(), line.width, ppp, aliased).and_then(|(rows, coverage)| {
        let mut columns = DeviceBox::of_widget(under, ppp)?.x;
        if edge <= rest.left()
            && let Some(((first, _), _)) =
                width.and_then(|width| line_across(edge, width, ppp, aliased))
        {
            columns.0 = first;
        }
        let laid = DeviceBox::new(columns, rows, ppp).to_rect()?;
        Some((laid, laid_colour(line.color, None, coverage)))
    });
    let (under, colour) = laid.unwrap_or((under, line.color));
    painter.rect_filled(under, egui::CornerRadius::ZERO, colour);
    let separator = reads::fill_of(
        &r.list.header_separator(q),
        "list.header_separator(NONE).fill",
    );
    if let Some(width) = width
        && let Some(fill) = separator.ok().flatten()
    {
        let x = if edge <= rest.left() {
            edge..=(edge + width).min(rest.right())
        } else {
            (edge - width).max(rest.left())..=edge
        };
        let line = egui::Rect::from_x_y_ranges(x, header.y_range());
        // one thinner than a device pixel one device column at the floor of the scale times its
        // column, at its share of the colour, at 1 and above the device columns rule R gives
        // (K721), not clipped (the empty area's own line, K458: floor(s (H + 199)); K454 from
        // right to left: floor(s c2)), where the theme states `list.header_line_placement`
        // `AliasedClipped` (K721)
        let thin =
            line_across(line.left(), line.width(), ppp, aliased).and_then(|(across, coverage)| {
                let along = DeviceBox::of_widget(line, ppp)?.y;
                DeviceBox::new(across, along, ppp)
                    .to_rect()
                    .map(|thin| (thin, laid_colour(fill, None, coverage)))
            });
        let (line, fill) = thin.unwrap_or((line, fill));
        painter.rect_filled(line, egui::CornerRadius::ZERO, fill);
    }
}

/// The colours of a disabled table in the scope's `visuals`, each where stated: the header's fill
/// in `list.header(DISABLED)`'s and the line under it in the bottom side of its stroke (kde.md
/// B22), and the grid's lines in `list.grid_color_disabled`.
fn disabled(visuals: &mut egui::Visuals, r: &ResolvedTheme) {
    let q = query(WidgetState::DISABLED, false);
    let grid = r.list.grid_color_disabled.map(reads::to_color32);
    let part = r.list.header(q);
    let header = reads::fill_of(&part, "list.header(NONE).fill");
    let [_, _, line, _] = native_theme_egui::edge_strokes_of(&part);
    let table = &mut visuals.table;
    if let Some(fill) = header.ok().flatten() {
        table.header_fill = fill;
    }
    if let Some(line) = line {
        table.header_stroke.color = line.color;
    }
    if let Some(color) = grid.filter(|_| !table.column_stroke.is_empty()) {
        let rows_too = table.row_stroke == table.column_stroke;
        table.column_stroke.color = color;
        if rows_too {
            table.row_stroke = table.column_stroke;
        }
        table.resize_stroke = Some(table.column_stroke);
    }
}

/// The frame of `list.container` `part`: its fill, line, corners and padding where stated, else
/// egui's own, `Frame::NONE`'s; and the radius of the table's corners inside it, the frame's
/// less its line and its padding, at least 0.
fn frame_of(part: &PartStyle) -> (egui::Frame, f32) {
    let own = egui::Frame::NONE;
    let mut frame = own;
    if let Some(fill) = reads::fill_of(part, "list.container(NONE).fill")
        .ok()
        .flatten()
    {
        frame = frame.fill(fill);
    }
    if let (Some(width), Some(colour)) =
        (reads::stroke_width_of(part), reads::stroke_color_of(part))
    {
        frame = frame.stroke(egui::Stroke::new(width, colour));
    }
    let radius = reads::radius_of(part).unwrap_or(f32::from(own.corner_radius.nw));
    frame = frame.corner_radius(to_corner_radius(own.corner_radius, radius));
    let padding = native_theme_egui::padding_of(part).map(|v| v.and_then(scope::length));
    frame = frame.inner_margin(to_margin(own.inner_margin, padding));
    let m = frame.inner_margin;
    let inner = radius - frame.stroke.width - f32::from(m.top.max(m.left));
    (frame, inner.max(0.0))
}

/// The frame's four corners after the table: outside each arc `backdrop`, over it the part's
/// outer layers again where it states some (`layers`, the slot's, cut to the corner's square),
/// then the frame's line, drawn this once, so a fill reaching a corner square (a row scrolled to
/// the edge, a header of a table that states its own) does not stick out of the arc
/// (`TableStyle::corner_radius`: egui_extras rounds the fills of the top row and of the last row
/// of `rows` alone).
fn corners(
    ui: &egui::Ui,
    rect: egui::Rect,
    frame: &egui::Frame,
    backdrop: egui::Color32,
    (part, drawn): (&PartStyle, layers::Drawn),
) {
    use egui::epaint::tessellator::path::add_circle_quadrant;
    let painter = ui.painter();
    let radius = frame.corner_radius;
    let [nw, ne, sw, se] = [radius.nw, radius.ne, radius.sw, radius.se].map(f32::from);
    // in the order of `add_circle_quadrant`'s quadrants: right bottom, left bottom, left top,
    // right top
    let mut squares = Vec::new();
    for (quadrant, (corner, r, centre)) in (u8::MIN..).zip([
        (
            rect.right_bottom(),
            se,
            egui::pos2(rect.right() - se, rect.bottom() - se),
        ),
        (
            rect.left_bottom(),
            sw,
            egui::pos2(rect.left() + sw, rect.bottom() - sw),
        ),
        (
            rect.left_top(),
            nw,
            egui::pos2(rect.left() + nw, rect.top() + nw),
        ),
        (
            rect.right_top(),
            ne,
            egui::pos2(rect.right() - ne, rect.top() + ne),
        ),
    ]) {
        let quadrant = f32::from(quadrant);
        if r <= 0.0 {
            continue;
        }
        let mut arc = Vec::new();
        add_circle_quadrant(&mut arc, centre, r, quadrant);
        let mut mesh = egui::epaint::Mesh::default();
        mesh.colored_vertex(corner, backdrop);
        let mut next: u32 = 1;
        for (k, p) in arc.iter().enumerate() {
            mesh.colored_vertex(*p, backdrop);
            if k > 0 {
                mesh.add_triangle(0, next.saturating_sub(1), next);
            }
            next = next.saturating_add(1);
        }
        painter.add(mesh);
        squares.push(egui::Rect::from_two_pos(corner, centre));
    }
    layers::paint_outer_in(ui, part, drawn, &squares);
    let bed = (under_line(part), line_inset(part));
    Outline::Box(rect, radius).paint_at(painter, None, frame.stroke, bed);
}

/// The query of a table's part in `state`, of an `alternate` row or not.
fn query(state: WidgetState, alternate: bool) -> ListQuery {
    query_of(ListVariant::Table, state, alternate)
}

/// The query of a part of a view of `variant` in `state`, of an `alternate` row or not.
fn query_of(variant: ListVariant, state: WidgetState, alternate: bool) -> ListQuery {
    ListQuery::new(state).variant(ListKind { variant, alternate })
}

/// The visuals of a plain list in the scope's `visuals`, which the connector writes for a table:
/// no grid, whose lines are a table's, and `list.row(NONE)`'s padding of a plain list's row as
/// the cells' margin, egui's own where unstated.
fn plain_list(visuals: &mut egui::Visuals, r: &ResolvedTheme) {
    let row = r
        .list
        .row(query_of(ListVariant::Plain, WidgetState::NONE, false));
    let padding = native_theme_egui::padding_of(&row).map(|v| v.and_then(scope::length));
    let table = &mut visuals.table;
    table.cell_margin = to_margin(egui::style::TableStyle::default().cell_margin, padding);
    table.row_stroke = egui::Stroke::NONE;
    table.column_stroke = egui::Stroke::NONE;
    table.resize_stroke = Some(egui::Stroke::NONE);
}

/// The width of the line between two column titles, `list.header_separator(NONE).min_size[0]`
/// (kde-more.md K818: 1 logical px); `None` where the theme states no length there.
fn title_line(r: &ResolvedTheme) -> Option<f32> {
    r.list
        .header_separator(query(WidgetState::NONE, false))
        .min_size[0]
        .and_then(scope::length)
}

/// The line box of `text` of the theme `r`: its own `line_height` where stated, else its size
/// times `typography.line_height_multiplier`.
fn line_box(r: &ResolvedTheme, text: &TextStyle) -> f32 {
    if text.stated.contains(TextStated::LINE_HEIGHT) {
        text.line_height
    } else {
        text.size_px * r.typography.line_height_multiplier
    }
}

/// A stated height of the theme `r` by the control-height rule: verbatim at a text scale of 1
/// or less; above, at least `line` rounded up with `padding` and `rule`.
fn grown(r: &ResolvedTheme, stated: f32, line: f32, padding: f32, rule: f32) -> f32 {
    if r.context.text_scale <= 1.0 {
        return stated;
    }
    stated.max(line.ceil() + padding + rule)
}

/// The height a line of text lettered `label` and drawn in `font` takes in the table's scope
/// `ui`: the theme's `line_height` where stated, else its line box as egui lays a galley, in
/// whole pixels, and no lower than `font`'s own row. egui_extras lays a row lower than its
/// contents as high as its rectangle, and the next one below the contents, with the ground
/// between the two (adwaita's 17.73, its galley 18).
fn laid_line(ui: &egui::Ui, r: &ResolvedTheme, label: &TextStyle, font: &egui::FontId) -> f32 {
    use egui::emath::GuiRounding as _;
    let line = line_box(r, label);
    if label.stated.contains(TextStated::LINE_HEIGHT) || !line.is_finite() {
        return line;
    }
    let row = ui.fonts_mut(|f| f.row_height(font));
    line.max(row)
        .round_to_pixels(ui.pixels_per_point())
        .round_ui()
}

/// The inner height of a row of `part` lettered `label` in `font`, under it a line `rule` wide, in
/// the table's scope `ui`: the part's stated least height grown to hold its line ([`grown`]), less
/// the cell margin above and below and the line; else the label's line as egui lays it
/// ([`laid_line`]) with the part's padding (the margin's where unstated), less the margin, the
/// line below it (kde-breeze's header: 6 + 18 + 5, its line 1, kde.md B22); egui's own row,
/// `interact_size.y`, where that is not finite. With it, how much it falls short of 0, which the
/// row is taller than stated by (0 where it does not).
fn inner_height(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    part: &PartStyle,
    label: &TextStyle,
    font: &egui::FontId,
    rule: f32,
) -> (f32, f32) {
    let m = ui.visuals().table.cell_margin;
    let (top, bottom) = (f32::from(m.top), f32::from(m.bottom));
    let line = line_box(r, label);
    let [pt, _, pb, _] = native_theme_egui::padding_of(part);
    let padding = pt.unwrap_or(top) + pb.unwrap_or(bottom);
    let height = match part.min_size[1] {
        Some(stated) => grown(r, stated, line, padding, rule) - top - bottom - rule,
        None => laid_line(ui, r, label, font) + padding - top - bottom,
    };
    match scope::length(height) {
        Some(inner) => (inner, (inner - height).max(0.0)),
        None => (ui.spacing().interact_size.y, 0.0),
    }
}

/// The current column's cell in the first and the last row a pass laid, each the row's
/// `TableRow::index`, the row's rectangle and the cell's, which place the current item's cell
/// where its row is not laid ([`Look::menu_key_point`]).
#[derive(Clone, Copy, Debug)]
struct MenuAnchor {
    first: (usize, egui::Rect, egui::Rect),
    last: (usize, egui::Rect, egui::Rect),
    /// Whether every row laid is as high as the first: rows of one height
    /// (`TableBody::rows`), which a pitch places.
    even: bool,
}

impl MenuAnchor {
    /// The current column's cell in the row `row`: the first laid row's moved by the rows'
    /// pitch, from the two rows laid, else the one row's height (egui_extras lays the rows with
    /// no spacing between them); none where the rows laid differ in height
    /// (`TableBody::heterogeneous_rows`), whose rows not laid no pitch places.
    fn place(self, row: usize) -> Option<egui::Rect> {
        if !self.even {
            return None;
        }
        let (first, laid, cell) = self.first;
        let (last, last_laid, _) = self.last;
        let pitch = if last == first {
            laid.height()
        } else {
            (last_laid.top() - laid.top()) / (last as f32 - first as f32)
        };
        let by = (row as f32 - first as f32) * pitch;
        by.is_finite().then(|| cell.translate(egui::vec2(0.0, by)))
    }
}

/// [`Look::row_height`] in the table's scope `ui`.
fn row_height(ui: &egui::Ui, r: &ResolvedTheme, variant: ListVariant) -> f32 {
    let q = query_of(variant, WidgetState::NONE, false);
    let rule = ui.visuals().table.row_stroke.width;
    let font = egui::FontSelection::Default.resolve(ui.style());
    inner_height(ui, r, &r.list.row(q), &r.list.item_label(q), &font, rule).0
}

/// [`Look::header_height`] and [`Look::header_overrun`] in the table's scope `ui`: a stated
/// height holds the line under the header, a padding does not. A header that states neither a
/// height nor a padding above and below is a row (windows-11: 40).
fn header_height(ui: &egui::Ui, r: &ResolvedTheme) -> (f32, f32) {
    let q = query(WidgetState::NONE, false);
    let rule = ui.visuals().table.header_stroke.width;
    let mut header = r.list.header(q);
    if let ([None, _, None, _], None) = (native_theme_egui::padding_of(&header), header.min_size[1])
    {
        header.min_size[1] = r.list.row(q).min_size[1];
    }
    let font = ThemeAtlas::from_ctx(ui.ctx())
        .and_then(|atlas| atlas.list_header_font(ui.ctx().theme()).ok())
        .unwrap_or_else(|| egui::FontSelection::Default.resolve(ui.style()));
    inner_height(ui, r, &header, &r.list.header_label(q), &font, rule)
}

/// What a themed table reads once.
struct Themed {
    /// What the header's sections are parts of, for their fades.
    id: egui::Id,
    atlas: ThemeAtlas,
    ctx: egui::Context,
    /// The table scope's painter, under no cell's clip: the titles' sections, labels and lines.
    painter: egui::Painter,
    /// The scope's cell margin.
    margin: egui::Margin,
    /// The scope's text colour, a title's where the theme states none.
    text: egui::Color32,
    /// What the scope fades a disabled view by (`Visuals::disabled_alpha`).
    disabled_alpha: f32,
    font: egui::FontId,
    /// The title of a section that holds a selected cell: `font`'s size in the face of
    /// `list.header_label(SELECTED)` (kde-more.md K248: bold), which a title's width is measured
    /// in whatever its state, so that nothing moves when it turns bold.
    selected_font: egui::FontId,
    /// The line between two titles ([`title_line`]); `None` where not a length.
    separator: Option<f32>,
    arrow: marks::Arrow,
    /// The arrow's box: `list.sort_arrow(NONE)`'s size where stated (kde-more.md K817: 10), else
    /// the title's text's.
    arrow_size: f32,
    /// The room before the arrow: `list.sort_arrow_gap`, else `layout.widget_gap`, else the
    /// scope's `spacing.icon_spacing`.
    arrow_gap: f32,
    /// A line's pen where the sort arrow states none (K42, K817: 1.001 where stated): the
    /// scope's own.
    pen: f32,
    /// The width of the line under the header (`TableStyle::header_stroke`), which egui_extras
    /// lays below the titles' cells.
    header_line: f32,
    /// The header's fill (`TableStyle::header_fill`), under a section's own.
    header_fill: egui::Color32,
    /// The opaque colour under the header and the rows ([`fade::ground_of`]): the backdrop's with
    /// the frame's fill over it.
    ground: Option<egui::Color32>,
    /// Whether the header shows the sort indicator ([`Table::sort_indicator`]).
    sort_indicator: bool,
}

impl Themed {
    fn of(
        ui: &egui::Ui,
        id: egui::Id,
        atlas: &ThemeAtlas,
        r: &ResolvedTheme,
        (sort_indicator, ground): (bool, Option<egui::Color32>),
    ) -> Self {
        let sort = r.list.sort_arrow(query(WidgetState::NONE, false));
        let v = ui.visuals();
        let font = atlas
            .list_header_font(ui.ctx().theme())
            .unwrap_or_else(|_| egui::TextStyle::Body.resolve(ui.style()));
        let selected = r.list.header_label(query(WidgetState::SELECTED, false));
        let font_size = font.size;
        let selected_font = egui::FontId::new(font_size, atlas.font_family(&selected));
        Self {
            id,
            atlas: atlas.clone(),
            ctx: ui.ctx().clone(),
            painter: ui.painter().clone(),
            margin: v.table.cell_margin,
            text: v.text_color(),
            disabled_alpha: v.disabled_alpha(),
            font,
            selected_font,
            separator: title_line(r),
            arrow: marks::Arrow::of(r, &sort),
            arrow_size: sort
                .stated
                .contains(IconStated::SIZE)
                .then_some(sort.size)
                .and_then(scope::length)
                .unwrap_or(font_size),
            arrow_gap: [r.list.sort_arrow_gap, r.layout.widget_gap]
                .into_iter()
                .flatten()
                .find_map(scope::length)
                .unwrap_or(ui.spacing().icon_spacing),
            pen: v.widgets.inactive.fg_stroke.width,
            header_line: v.table.header_stroke.width,
            header_fill: v.table.header_fill,
            ground,
            sort_indicator,
        }
    }

    fn theme(&self) -> Option<&ResolvedTheme> {
        self.atlas.resolved(&self.ctx)
    }

    /// The key under which the table keeps the pass it last laid a sorted title in.
    fn sorted_key(&self) -> egui::Id {
        self.id.with("native_theme_sorted_title")
    }

    /// Records that this pass lays a sorted title: Qt shows the sort indicator then, with its
    /// room in every section (kde-more.md K1117, `setSortingEnabled`).
    fn sorted_now(&self) {
        let pass = self.ctx.cumulative_pass_nr();
        let key = self.sorted_key();
        self.ctx.data_mut(|d| d.insert_temp(key, pass));
    }

    /// The pass the table last laid a sorted title in ([`Themed::sorted_now`]).
    fn sorted_at(&self) -> Option<u64> {
        let key = self.sorted_key();
        self.ctx.data(|d| d.get_temp::<u64>(key))
    }

    /// Whether the table laid a sorted title in the last pass or this one ([`Themed::sorted_now`]).
    fn sorted_lately(&self) -> bool {
        let pass = self.ctx.cumulative_pass_nr();
        let key = self.sorted_key();
        self.ctx
            .data(|d| d.get_temp::<u64>(key))
            .is_some_and(|at| at.saturating_add(1) >= pass)
    }
}

/// The look a [`Table`]'s titles and rows are drawn in, handed to [`Table::show`]'s closure.
pub struct Look {
    themed: Option<Themed>,
    /// The fade of a disabled calling `Ui` ([`fade::outer_fade`]), which a row's label with a
    /// disabled colour of its own does not take ([`Rows::lift_label`]).
    fade: Option<(f32, f32)>,
    /// Which view's rows the theme is asked for: a list view's plain ones ([`Table::list_view`]),
    /// else a table's.
    variant: ListVariant,
    row_height: f32,
    header_height: f32,
    header_overrun: f32,
    /// The scope's `widgets.hovered.fg_stroke` and `widgets.active.fg_stroke`, which the
    /// splitter's replace in the table's `Ui`.
    caller: (egui::Stroke, egui::Stroke),
    /// The scope's scroll style, which `ScrollBars::begin` changes in the table's `Ui`.
    scroll: egui::style::ScrollStyle,
    /// The scope's hovered and selected row fills, where the theme states no highlight.
    own_fills: (egui::Color32, egui::Color32),
    stripe: egui::Color32,
    striped: bool,
    /// Whether lines are drawn between the columns or the rows.
    gridded: bool,
    focused: bool,
    /// Whether the rows are drawn as a focused view's, else `UNFOCUSED_VIEW` ([`Table::focused`]).
    rows_focused: bool,
    selected_before: bool,
    selected: Cell<bool>,
    header: Cell<Option<egui::Rect>>,
    /// The lines between titles ([`Separator`]).
    lines: RefCell<Vec<Separator>>,
    /// The room the vertical bar takes beside the body.
    bar: Cell<f32>,
    /// How far egui's scroll area laid the body's content off the table's frame this pass
    /// ([`body_shift`]): a body rectangle less it is that rectangle in the frame.
    shift: Cell<egui::Vec2>,
    /// The shift down in its two parts, for the lines between the rows ([`Rise`]).
    rise: Cell<Rise>,
    /// The salt egui_extras keys the table by, which its scroll area's id is made from
    /// ([`scroll_offset`]); none in egui's own look.
    extras_salt: Option<egui::IdSalt>,
    /// egui_extras' state id of the table, its `Ui`'s scope id with [`Look::extras_salt`], set
    /// as the builder is made, which its resize handles' ids are made from
    /// ([`Look::on_resize_handle`]); none in egui's own look.
    extras_state: Cell<Option<egui::Id>>,
    /// The scope's line between two columns, which `body` gives the rows back where the
    /// header's share is the line between two titles.
    column: egui::Stroke,
    /// The table `Ui`'s painter, which lays out a title to measure it.
    measure: egui::Painter,
    /// The font of a label in the table's `Ui`: a title's without an atlas.
    own_font: egui::FontId,
    /// The view's available width: inside the frame, before the scroll bar.
    width: f32,
    /// The room inside the frame, its line and its padding, as the table began: its left and top
    /// cut the titles, and its right where the table cannot overflow at the right
    /// (`TableBuilder::edge_margin` off lets the edge cells' margins stick out of it).
    inside: egui::Rect,
    /// Whether the table may overflow its view at the right, where a scroll area may reach it:
    /// from left to right, and from right to left in a scroll area that scrolls across
    /// ([`Table::in_horizontal_scroll_area`]). Its titles are then not cut at the right of
    /// [`Look::inside`], but by their cells and the scroll area.
    open_right: bool,
    /// The table's own corners inside the frame, which a section meeting the table's top left or
    /// top right corner takes this pass ([`Look::finish_titles`]).
    corners: egui::CornerRadius,
    /// How far the last column's cell sticks out of [`Look::inside`] at the right, which
    /// egui_extras trims from its fills: its right margin with `TableBuilder::edge_margin` off,
    /// as the first title laid this pass tells, else 0.
    sticks_out: Cell<f32>,
    /// How far the first row's cells stick out of the table at its top and the last one's at its
    /// foot, which egui_extras trims from their fills too: their margins with
    /// `TableBuilder::edge_margin` off down, else 0.
    sticks_down: Cell<(f32, f32)>,
    /// The titles laid this pass, drawn once the table's rectangle is known.
    titles: RefCell<Vec<Titled>>,
    /// The rows drawn this pass, filled once the table's rectangle is known.
    pending: RefCell<Vec<Pending>>,
    /// The body's painter, which the rows' fills are set in.
    body_painter: RefCell<Option<egui::Painter>>,
    /// The hovered and active strokes each title's cell was given, for the tests.
    #[cfg(test)]
    pub(crate) title_strokes: RefCell<Vec<(egui::Stroke, egui::Stroke)>>,
    /// Whether the theme reads from right to left.
    rtl: bool,
    /// Whether the columns are laid right of room the header's rest fills, from right to left.
    shifted: bool,
    /// The application's index of the cell [`Look::each_col`] lays now.
    current: Cell<Option<usize>>,
    /// Whether each of the application's columns given to [`Look::columns`] this pass is sized
    /// to its contents ([`Look::fits_contents`]).
    fitted: RefCell<Vec<bool>>,
    /// In a themed table, the widths the table keeps of its columns, which [`Look::columns`]
    /// hands egui_extras.
    sizes: RefCell<Option<resize::Sizes>>,
    /// In a themed table, how egui_extras laid the body, which [`Look::body`] reads.
    laid: RefCell<Option<resize::Laid>>,
    /// The current item as this pass leaves it, and what the body laid of its rows so far.
    cursor: Cell<Cursor>,
    /// Where the current item is ringed, the view holding the focus in an active window: whether
    /// a key gave the focus (`FOCUS_VISIBLE`).
    ring: Option<bool>,
    /// Whether the pointer went down on a row this pass.
    row_pressed: Cell<bool>,
    /// The cell of the current item, where this pass laid it in a row that is not disabled.
    current_cell: Cell<Option<egui::Id>>,
    /// Where the Menu key asked for the view's context menu this pass ([`Look::menu_key_point`]).
    menu_key: Cell<Option<egui::Pos2>>,
    /// The current column's cell in the first and the last row this pass laid.
    menu_anchor: Cell<Option<MenuAnchor>>,
    /// The body's view, as its scroll area clips it, once the body is laid.
    body_view: Cell<Option<egui::Rect>>,
    /// The view's rectangle, its frame, header and scroll bar in it, as the last pass laid it.
    frame_before: Option<egui::Rect>,
    /// Whether the current item lies in a row an earlier pass laid disabled.
    dead_current: bool,
    /// Whether a double click's second press or its release on a row this pass leaves egui's
    /// focus on [`Look::current_cell`] rather than on the row's cell.
    refocus: Cell<bool>,
    /// The rows this pass laid, each its `TableRow::index` and whether it is a disabled row.
    laid_rows: RefCell<Vec<(usize, bool)>>,
    /// Whether the pointer went down on a disabled row of an enabled view this pass.
    disabled_pressed: Cell<bool>,
    /// Whether the rows this pass laid sense a click (`TableBuilder::sense`), none where it laid
    /// none: rows that sense the hover alone leave every press to egui, and no press gives the
    /// view the focus.
    rows_click: Cell<Option<bool>>,
    /// The rooms of the rows the pass before laid whose press goes to the row, and those this
    /// pass lays ([`Rooms`]).
    landed_before: Rooms,
    landing: RefCell<Rooms>,
    /// The rows a key's choice reported as clicked this pass, each its response's id and
    /// whether Ctrl was held for the key ([`Rows::clicked_with_ctrl`]).
    key_clicks: RefCell<Vec<(egui::Id, bool)>>,
    /// Whether the current item lies in a disabled row of an enabled view this pass, whose cell
    /// takes no focus.
    current_dead: Cell<bool>,
    /// The row a double click's second press went down on this pass, and its button
    /// ([`Look::double_clicked`]).
    double_clicked: Cell<Option<(usize, egui::PointerButton)>>,
    /// Whether the view runs Qt's model of its current item, keys and presses
    /// ([`qt_item_view`]); else a press chooses, with egui's own focus and double click.
    qt: bool,
    /// GTK's, AppKit's or WinUI's model of them, where the theme states it.
    walk: Option<Walk>,
    /// Whether a press on a row gives the view the focus (`list.takes_focus_at_press`).
    takes_focus: Option<bool>,
    /// Whether the left button chooses at its release where the view runs no Qt model
    /// ([`at_release`]), and whether a held row is drawn as at rest, as a theme that states
    /// `list.selects_at_press` `false` has it.
    at_release: bool,
    held_at_rest: bool,
    /// The first row the application showed selected of those this pass laid.
    shown_row: Cell<Option<usize>>,
    /// How long the wait a press on a row starts lasts, in seconds ([`Cursor::wait`],
    /// [`views::reveal_wait`]); none where the theme states no interval, or neither Qt's model
    /// nor AppKit's.
    reveal_wait: Option<f64>,
    /// How far the body's rows begin below the table's room this pass ([`Cursor::scrolled`]).
    body_top: Cell<Option<f32>>,
    /// The row made current this pass where rows told removed took the current one
    /// ([`Look::chosen_by_removal`]).
    by_removal: Option<usize>,
    /// The enabled row the pointer went down on this pass, the button, and whether the press
    /// chose it ([`Look::pressed_row`], [`Look::chosen_by_press`]).
    by_press: Cell<Option<(usize, egui::PointerButton, bool)>>,
    /// The row a left press left to its release, released on it this pass
    /// ([`Look::chosen_by_release`]).
    by_release: Cell<Option<usize>>,
    /// The row a key or a click activated this pass ([`Look::activated`]).
    activated: Cell<Option<usize>>,
    /// The table's model of its presses in this pass ([`PointerStep`]).
    pressing: Pressing,
    /// The rows drawn `PRESSED` this pass ([`Look::drawn_pressed`]).
    #[cfg(test)]
    drawn_pressed: RefCell<Vec<usize>>,
    /// The row the body scrolls to this pass, as it lays it, until it is laid
    /// ([`Reveal::Laid`]).
    reveal: Cell<Option<usize>>,
    /// Whether that row is the one egui_extras scrolled to in the pass before
    /// ([`Cursor::beyond`]).
    reveal_again: bool,
    /// Whether a key chose that row this pass: its scroll is made at once and the pass discarded
    /// where it asks for one.
    reveal_at_once: bool,
    /// The body's scroll offset down that shows that row from its top, where this pass laid it
    /// elsewhere ([`Cursor::offset`]).
    reveal_offset: Cell<Option<f32>>,
    /// The top of the content of the scroll area the body is laid in, as egui laid it this pass:
    /// a place in the body less it is that place's offset down from the content's top.
    content_top: Cell<Option<f32>>,
    /// The edge of the view egui_extras scrolls a row to this pass, where the table takes back
    /// the spacing egui keeps there ([`Reveal::Beyond`]).
    reveal_edge: Cell<Option<egui::Align>>,
    /// What the table selects where it keeps its selection ([`Table::selection`]) under a
    /// stated model, and that selection as this pass leaves it.
    mode: Option<Selection>,
    picked: RefCell<select::Kept>,
    /// The rows the keys pass over, disabled as earlier passes laid them, and how many rows the
    /// body holds: what a press's choice reads where the table keeps its selection.
    rows_held: (Vec<usize>, usize),
}

/// The indices `0..count` in the order a row's cells are laid: from right to left (`rtl`) the
/// last first.
fn order(rtl: bool, count: usize) -> Box<dyn Iterator<Item = usize>> {
    if rtl {
        Box::new((0..count).rev())
    } else {
        Box::new(0..count)
    }
}

/// The widgets laid on `layer` this pass so far, in the order they were added.
fn widgets_on(widgets: &egui::WidgetRects, layer: egui::LayerId) -> &[egui::WidgetRect] {
    widgets
        .layers()
        .find(|(id, _)| **id == layer)
        .map(|(_, laid)| laid)
        .unwrap_or_default()
}

/// The rectangle of a row's cells as this pass laid them: the widgets added on `layer` from the
/// `before`th on that share the parent of `first`, the row's first cell, each cell's `Ui` dropped
/// and its rectangle this pass's, where a cell's response holds the last pass's (`Ui::response`);
/// none where `first` is not among them.
fn laid_cells(
    ctx: &egui::Context,
    layer: egui::LayerId,
    before: usize,
    first: egui::Id,
) -> Option<egui::Rect> {
    ctx.viewport(|v| {
        let added = widgets_on(&v.this_pass.widgets, layer).get(before..)?;
        let parent = added.iter().find(|widget| widget.id == first)?.parent_id;
        added
            .iter()
            .filter(|widget| widget.parent_id == parent)
            .map(|widget| widget.rect)
            .reduce(egui::Rect::union)
    })
}

/// `layout` mirrored: from right to left where it runs from left to right and the other way, its
/// widgets at its right where they stood at its left.
fn mirrored_layout(layout: egui::Layout) -> egui::Layout {
    let flip = |align| match align {
        egui::Align::Min => egui::Align::Max,
        egui::Align::Max => egui::Align::Min,
        egui::Align::Center => egui::Align::Center,
    };
    let mut mirrored = layout;
    // a horizontal layout aligns a justified widget's contents by `main_align`
    // (`Layout::horizontal_align`)
    match layout.main_dir {
        egui::Direction::LeftToRight => {
            mirrored.main_dir = egui::Direction::RightToLeft;
            mirrored.main_align = flip(layout.main_align);
        }
        egui::Direction::RightToLeft => {
            mirrored.main_dir = egui::Direction::LeftToRight;
            mirrored.main_align = flip(layout.main_align);
        }
        egui::Direction::TopDown | egui::Direction::BottomUp => {
            mirrored.cross_align = flip(layout.cross_align);
        }
    }
    mirrored
}

/// A title whose section, label and arrow wait for the table's rectangle ([`Look::finish_titles`]):
/// its reserved shapes, one for each it draws, its cell's outer rectangle, its section's fill,
/// how far the section goes under the line under the header less than its box, its cell's index
/// in the laid order, whether it is the leftmost, the query of its parts, its label's colour, its
/// text and its sort.
struct Titled {
    slots: Vec<egui::layers::ShapeIdx>,
    outer: egui::Rect,
    fill: egui::Color32,
    under: f32,
    column: usize,
    leftmost: bool,
    query: ListQuery,
    colour: egui::Color32,
    text: String,
    sorted: Option<Sort>,
}

/// A line between two titles ([`Look::paint_title`]), laid once the table is laid.
struct Separator {
    /// Its rectangle as laid.
    rect: egui::Rect,
    /// Its colour.
    colour: egui::Color32,
    /// The side of the title it lies in that it stays on: from left to right before the title's
    /// right edge, from right to left after its left one.
    within: egui::Rangef,
    /// Its colour as the theme states it and the opaque colour under it, the shown fill of the
    /// title it lies in over the header's, where that title shows a fill of its own and the
    /// colour is one stated colour ([`laid_colour`]).
    over: Option<(native_theme_egui::native_theme::Color, egui::Color32)>,
}

/// A body row whose fills wait for the table's rectangle: its reserved shapes, its cells'
/// rectangle as this pass laid them ([`laid_cells`]), the query of its parts, and whether it is
/// striped, selected and hovered; its rectangles in the table's frame ([`body_shift`]).
struct Pending {
    /// The first of the [`ROW_PIECES`] shapes reserved one after the other for its fills.
    slot: egui::layers::ShapeIdx,
    /// The shape drawn just before the row's, and the next drawn after it: where the row has one,
    /// the line egui_extras draws in the gap above it, before it lays the row, and the one below
    /// it, after (`TableBody::row`, `rows`, `heterogeneous_rows`; [`Look::finish_rows`]); none
    /// where egui_extras draws no line between rows ([`Rows::row_lines`]).
    around: (
        Option<egui::layers::ShapeIdx>,
        Option<egui::layers::ShapeIdx>,
    ),
    /// The next shape drawn after the row's own, its cells' and their contents.
    end: egui::layers::ShapeIdx,
    rect: egui::Rect,
    query: ListQuery,
    /// Where the row holds the current item of a focused view, the query of `list.item_focus`
    /// and the current cell's rectangle.
    current: Option<(ListQuery, egui::Rect)>,
    /// What may hold the view's focus in the row: the current item's cell, and the row's own
    /// response where it has the focus. The focus ring of `list.row` goes round the row for it.
    focus: [Option<egui::Id>; 2],
    /// Where the hover is one cell's, the row not selected, the query of the cell's highlight
    /// and its rectangle.
    hovered_cell: Option<(ListQuery, egui::Rect)>,
    /// The query of a selected cell's highlight and the cells of the selected columns, but the
    /// hovered one, of a column-selecting table ([`Table::selection`]).
    chosen_cells: (ListQuery, Vec<egui::Rect>),
    striped: bool,
    selected: bool,
    hovered: bool,
}

impl Pending {
    /// Moves the row's fills `dy` down: its rectangle, and its current and its hovered cell's.
    fn lift(&mut self, dy: f32) {
        let down = egui::vec2(0.0, dy);
        self.rect = self.rect.translate(down);
        if let Some((_, cell)) = &mut self.current {
            *cell = cell.translate(down);
        }
        if let Some((_, cell)) = &mut self.hovered_cell {
            *cell = cell.translate(down);
        }
        for cell in &mut self.chosen_cells.1 {
            *cell = cell.translate(down);
        }
    }

    /// Fills the row's device rows `rows`: its rectangle's, and its current and its hovered
    /// cell's, which span the row.
    fn set_rows(&mut self, rows: egui::Rangef) {
        let across = |rect: egui::Rect| egui::Rect::from_x_y_ranges(rect.x_range(), rows);
        self.rect = across(self.rect);
        if let Some((_, cell)) = &mut self.current {
            *cell = across(*cell);
        }
        if let Some((_, cell)) = &mut self.hovered_cell {
            *cell = across(*cell);
        }
        for cell in &mut self.chosen_cells.1 {
            *cell = across(*cell);
        }
    }
}

impl Look {
    /// A press's or a release's choice `act` on the selection kept in `mode`, reading `lines`
    /// lines, made by the step at `place` among the pass's ([`PointerStep`]): the rows are laid in
    /// their order, not the steps', so the selection is made again from the one the first such
    /// choice of the pass found, each choice so far applied in the steps' order.
    fn act(&self, mode: Selection, place: usize, act: select::Act, lines: usize) {
        let (dead_rows, _) = &self.rows_held;
        let enabled = |line: usize| mode.columns() || !dead_rows.contains(&line);
        let mut acts = self.pressing.acts.borrow_mut();
        let mut picked = self.picked.borrow_mut();
        let (found, made) = &mut *acts;
        let found = found.get_or_insert_with(|| picked.clone());
        let after = made.partition_point(|&(seen, _, _)| seen <= place);
        made.insert(after, (place, act, lines));
        let mut kept = found.clone();
        for &(_, act, lines) in made.iter() {
            let _ = kept.apply(mode, act, lines, enabled);
        }
        *picked = kept;
    }

    /// Whether a key of this pass asks the focused view for its context menu, as the model has it,
    /// taken from egui's input; not one of an open menu over the view.
    fn menu_asked(&self, ctx: &egui::Context) -> bool {
        if popups::any_open(ctx) {
            false
        } else if self.qt {
            views::menu_key_taken(ctx)
        } else {
            self.walk == Some(Walk::WinUi) && views::menu_keys_taken(ctx)
        }
    }

    /// Whether `held` at a click turns the row's selection over under [`Walk`]'s models: Ctrl
    /// under WinUI's (E40) and GTK's view (GN-89.8), Command.
    fn adds(&self, held: egui::Modifiers) -> bool {
        held.command || matches!(self.walk, Some(Walk::WinUi | Walk::GtkView)) && held.ctrl
    }

    ///A cell's index in the application's order from its place, from the left, among a row's
    /// `count` cells.
    fn column_of(&self, place: usize, count: usize) -> usize {
        if self.rtl {
            count.saturating_sub(1).saturating_sub(place)
        } else {
            place
        }
    }

    /// Whether this pass's press landed on egui_extras' handle to resize a column, laid over the
    /// titles' edges (egui_extras-0.38.0 `src/table.rs`, `column_resize_id`: the table's state
    /// id with `"resize_column"` and the column's index), egui's own hit test choosing it: the
    /// handle of the title laid `column`th or of one before it, or of the next.
    fn on_resize_handle(&self, ctx: &egui::Context, column: usize) -> bool {
        let Some(state) = self.extras_state.get() else {
            return false;
        };
        let handle = |id: egui::Id| {
            (0..=column.saturating_add(1))
                .any(|column| state.with("resize_column").with(column) == id)
        };
        ctx.viewport(|v| {
            [v.hits.click.as_ref(), v.hits.drag.as_ref()]
                .into_iter()
                .flatten()
                .any(|hit| handle(hit.id))
        })
    }

    /// The query of a row's part in `state`, an `alternate` one or not, of the view's variant.
    fn query(&self, state: WidgetState, alternate: bool) -> ListQuery {
        query_of(self.variant, state, alternate)
    }

    /// egui's own look in `ui`: egui_extras' own fills and rows `interact_size.y` tall.
    fn egui(ui: &egui::Ui, striped: Option<bool>) -> Self {
        let v = ui.visuals();
        let own = ui.spacing().interact_size.y;
        Self {
            measure: ui.painter().clone(),
            own_font: egui::FontSelection::Default.resolve(ui.style()),
            width: ui.available_rect_before_wrap().width(),
            inside: ui.available_rect_before_wrap(),
            open_right: true,
            corners: v.table.corner_radius,
            sticks_out: Cell::new(0.0),
            sticks_down: Cell::new((0.0, 0.0)),
            titles: RefCell::new(Vec::new()),
            pending: RefCell::new(Vec::new()),
            body_painter: RefCell::new(None),
            #[cfg(test)]
            title_strokes: RefCell::new(Vec::new()),
            themed: None,
            fade: None,
            variant: ListVariant::Table,
            row_height: own,
            header_height: own,
            header_overrun: 0.0,
            caller: (v.widgets.hovered.fg_stroke, v.widgets.active.fg_stroke),
            scroll: ui.spacing().scroll,
            own_fills: (v.table_hovered_row_fill(), v.table_selected_row_fill()),
            stripe: v.table_stripe_fill(),
            striped: striped.unwrap_or(v.table_striped()),
            gridded: !v.table.column_stroke.is_empty() || !v.table.row_stroke.is_empty(),
            focused: true,
            rows_focused: true,
            selected_before: false,
            selected: Cell::new(false),
            header: Cell::new(None),
            lines: RefCell::new(Vec::new()),
            bar: Cell::new(0.0),
            shift: Cell::new(egui::Vec2::ZERO),
            rise: Cell::new(Rise::default()),
            extras_salt: None,
            extras_state: Cell::new(None),
            column: v.table.column_stroke,
            rtl: false,
            shifted: false,
            current: Cell::new(None),
            fitted: RefCell::new(Vec::new()),
            sizes: RefCell::new(None),
            laid: RefCell::new(None),
            cursor: Cell::new(Cursor::default()),
            ring: None,
            row_pressed: Cell::new(false),
            current_cell: Cell::new(None),
            menu_key: Cell::new(None),
            menu_anchor: Cell::new(None),
            body_view: Cell::new(None),
            frame_before: None,
            dead_current: false,
            refocus: Cell::new(false),
            laid_rows: RefCell::new(Vec::new()),
            disabled_pressed: Cell::new(false),
            rows_click: Cell::new(None),
            landed_before: Vec::new(),
            landing: RefCell::new(Vec::new()),
            key_clicks: RefCell::new(Vec::new()),
            current_dead: Cell::new(false),
            double_clicked: Cell::new(None),
            qt: false,
            walk: None,
            takes_focus: None,
            at_release: false,
            held_at_rest: false,
            shown_row: Cell::new(None),
            reveal_wait: None,
            body_top: Cell::new(None),
            by_removal: None,
            by_press: Cell::new(None),
            by_release: Cell::new(None),
            activated: Cell::new(None),
            pressing: Pressing::default(),
            #[cfg(test)]
            drawn_pressed: RefCell::new(Vec::new()),
            reveal: Cell::new(None),
            reveal_again: false,
            reveal_at_once: false,
            reveal_offset: Cell::new(None),
            content_top: Cell::new(None),
            reveal_edge: Cell::new(None),
            mode: None,
            picked: RefCell::new(select::Kept::default()),
            rows_held: (Vec::new(), 0),
        }
    }

    /// Resets the columns' widths, in place of `TableBuilder::reset`, which resets only
    /// egui_extras' own: resets `builder`'s, and the widths the table keeps, from the next pass,
    /// each resizable column as the application gives it again.
    pub fn reset(&self, builder: &TableBuilder<'_>) {
        builder.reset();
        if let Some(sizes) = self.sizes.borrow_mut().as_mut() {
            sizes.reset();
        }
    }

    /// Whether the theme reads from right to left: [`Look::columns`] and [`Look::each_col`] then
    /// lay the last column first, at the left, and a cell's contents stand at its right.
    #[must_use]
    pub fn right_to_left(&self) -> bool {
        self.rtl
    }

    /// `layout` for `TableBuilder::cell_layout` in the order the theme reads: as given from left
    /// to right; from right to left mirrored, a cell's contents from its right edge where they
    /// stood at its left (kde-more.md K246). The builder [`Table::show`] hands over lays its
    /// cells so already; egui_extras keeps the layout given last, so an application that gives
    /// its own gives it through this.
    #[must_use]
    pub fn cell_layout(&self, layout: egui::Layout) -> egui::Layout {
        if self.rtl {
            mirrored_layout(layout)
        } else {
            layout
        }
    }

    /// `builder` with `columns`, given in the application's order, in the order the theme reads
    /// them: as given from left to right, each egui_extras' own; from right to left the last
    /// first, so that the first stands at the right (kde-more.md K246), a resizable column
    /// (`Column::resizable`, [`Table::resizable`]) resized by a handle at its left edge, its logical end, with
    /// its right edge fixed, within its range, double-clicked to size it by its contents, its
    /// width kept by the table; so too from left to right where the theme states Qt's header
    /// sections (`list.header_line_placement` `AliasedClipped`), the handle at the column's right
    /// edge and the room the others leave shared out in whole logical pixels, the remainder to
    /// the first columns (kde-more.md K1085). Lay each row's cells by [`Look::each_col`], so
    /// that each gets its column's width; `TableBody::widths` are in the laid order.
    #[must_use]
    pub fn columns<'b>(
        &self,
        builder: TableBuilder<'b>,
        columns: impl IntoIterator<Item = Column>,
    ) -> TableBuilder<'b> {
        let given: Vec<Column> = columns.into_iter().collect();
        let auto: Vec<bool> = given.iter().map(Column::fits_contents).collect();
        let (mut handed, fitted) = match self.sizes.borrow_mut().as_mut() {
            Some(sizes) => {
                let handed = sizes.hand(given);
                let fitted = auto
                    .iter()
                    .enumerate()
                    .map(|(index, &auto)| auto || sizes.fits(index))
                    .collect();
                (handed, fitted)
            }
            None => (given.iter().map(Column::extras).collect(), auto),
        };
        *self.fitted.borrow_mut() = fitted;
        if self.rtl {
            handed.reverse();
        }
        handed
            .into_iter()
            .fold(builder, |builder, column| builder.column(column))
    }

    /// Whether the application's column `column`, given to [`Look::columns`] this pass, is sized
    /// to its contents: given as [`Column::auto`] or [`Column::auto_with_initial_suggestion`], or
    /// fitted to them by a double click or `auto_size_this_frame` where the table keeps the
    /// widths itself. A column given to egui_extras' builder alone is not known so.
    pub(crate) fn fits_contents(&self, column: usize) -> bool {
        self.fitted.borrow().get(column).copied().unwrap_or(false)
    }

    /// The `count` cells of `row`, a header's or a body row's, each laid by `add` with the row
    /// and its column's index in the application's order (`TableRow::col`, [`Look::title`]): in
    /// the order of [`Look::columns`], from right to left the last first. A title laid here
    /// knows which is the first column, which has no line before it.
    pub fn each_col<'r, 'b>(
        &self,
        row: &mut TableRow<'r, 'b>,
        count: usize,
        mut add: impl FnMut(&mut TableRow<'r, 'b>, usize),
    ) {
        // a column-selecting table's selected columns' cells in the selected text's colour, as
        // egui_extras gives a selected row's
        let columns = self.mode.filter(|mode| mode.columns());
        for index in order(self.rtl, count) {
            self.current.set(Some(index));
            if columns.is_some() {
                row.set_selected(self.picked.borrow().set.contains(&index));
            }
            self.measured(index, || add(row, index));
        }
        self.current.set(None);
    }

    /// Runs `lay`, which lays the cell of the application's column `column`, and where the table
    /// keeps the widths itself (from right to left, and where the theme states Qt's sections)
    /// keeps how wide its contents are, as egui_extras measures a cell (`TableRow::col`, its used
    /// rectangle): the widgets laid in the cell's `Ui`, the first one `lay` adds on the table's
    /// layer, together. A cell that holds none adds nothing to what its column used.
    fn measured(&self, column: usize, lay: impl FnOnce()) {
        let owns = self
            .sizes
            .borrow()
            .as_ref()
            .is_some_and(resize::Sizes::owns);
        if !owns {
            lay();
            return;
        }
        let ctx = self.measure.ctx();
        let layer = self.measure.layer_id();
        let before = ctx.viewport(|v| widgets_on(&v.this_pass.widgets, layer).len());
        lay();
        let used = ctx.viewport(|v| {
            let mut added = widgets_on(&v.this_pass.widgets, layer)
                .get(before..)?
                .iter();
            let cell = added.next()?.id;
            added
                .filter(|widget| widget.parent_id == cell)
                .map(|widget| widget.rect)
                .reduce(egui::Rect::union)
        });
        if let (Some(used), Some(sizes)) = (used, self.sizes.borrow_mut().as_mut()) {
            sizes.measured(column, used.width());
        }
    }

    /// The width the table's columns share with their cell margins, the lines between them and
    /// the vertical scroll bar: the room inside the frame and its padding, which a
    /// `TableBuilder` lays its columns in (egui_extras' `available_width`); from right to left
    /// the view's as well, where the columns stand further right in it or overflow it at the
    /// left.
    #[must_use]
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Whether the table keeps its selection itself: given [`Table::selection`] where the theme
    /// states `list.interaction` `QtItemView`, and one of rows under `GtkListBox`, `NsTableView`
    /// and `WinUiListView`; where not, the application's `selected` stands.
    #[must_use]
    pub fn keeps_selection(&self) -> bool {
        self.mode.is_some()
    }

    /// The rows the table keeps selected ([`Table::selection`] `Row` or `Rows`), by their
    /// `TableRow::index`, as this pass leaves them, from the first: read once the body is laid,
    /// a press's choice included. None where the table selects columns or nothing or keeps no
    /// selection ([`Self::keeps_selection`]).
    #[must_use]
    pub fn selected_rows(&self) -> Vec<usize> {
        match self.mode {
            Some(mode) if mode.rows() => self.picked.borrow().set.iter().copied().collect(),
            _ => Vec::new(),
        }
    }

    /// The columns the table keeps selected ([`Table::selection`] `Column` or `Columns`), by
    /// their index in the application's order, as this pass leaves them, from the first: read
    /// once the body is laid, a press's choice included. None where the table selects rows or
    /// nothing, keeps no selection, or the theme states no Qt item view.
    #[must_use]
    pub fn selected_columns(&self) -> Vec<usize> {
        match self.mode {
            Some(mode) if mode.columns() => self.picked.borrow().set.iter().copied().collect(),
            _ => Vec::new(),
        }
    }

    /// The row made current in this pass where rows told removed ([`Table::rows_removed`]) took
    /// the current one, whether or not the body lays it, a body that lays the rows in view alone
    /// not laying one left above the view, and in a disabled view too (K288): where the
    /// application keeps the selection, it selects that row alone, as a `QTableWidget` that
    /// selects one row selects it at once (kde-more.md K285, K298); where the table keeps it
    /// ([`Table::selection`]), the table has selected it already one row at a time, and leaves
    /// its state as it was in every other mode (K1278: row 0 removed among several, the next
    /// row keeping its own; one column or several, or nothing, not measured). The row reports
    /// no click for it. `None` in every other pass, where one row removed in a table keeping
    /// several ([`Selection::Rows`]) made the row above current, chosen by none (K1262), and
    /// without an atlas.
    #[must_use]
    pub fn chosen_by_removal(&self) -> Option<usize> {
        self.by_removal
    }

    /// The enabled row the pointer went down on in this pass, read once the body is laid, and
    /// the button, of several presses in one pass the last: KDE's view sends its context menu event at a right press (kde-more.md
    /// K380), where egui's `Response::context_menu` opens at the right click's release; an
    /// application opens its menu here to open it as KDE's. `None` in every other pass, on a
    /// disabled row and without an atlas.
    #[must_use]
    pub fn pressed_row(&self) -> Option<(usize, egui::PointerButton)> {
        self.by_press.get().map(|(row, button, _)| (row, button))
    }

    /// The point, in points in the window, at which the Menu key pressed in this pass on the
    /// focused view asks for its context menu, read once the body is laid: the centre of the
    /// current item's cell as Qt's `QRect::center` gives it, `(left + right − 1) / 2` across
    /// and down in the body's viewport, rounded toward zero, so one further in above or left of
    /// it (K1219), whatever the pointer's place, as KDE's view sends its context menu event
    /// (kde-more.md K1185); an application opens its menu there
    /// ([`ContextMenu::by_key`](crate::menu::ContextMenu::by_key)). Where the current item's row
    /// is scrolled out of the rows laid, still its cell's centre, the cell placed from a laid
    /// row's by the rows' pitch, outside the view too (K1185: above the window, the menu opening
    /// there; K1219); with no current item, `(width / 2, (height − 1) / 2)` from the top left
    /// corner of the view's rectangle, its frame, header and scroll bar in it, as the last pass
    /// laid it (none in the table's first pass), rounded down (K1220, which K1185's table
    /// fits; [`views::menu_key_point`]), and once the popup the application opened there is
    /// closed (`egui::Popup::is_any_open`: one open in the next pass, none open later) the first
    /// row that is not disabled is current, its first cell, nothing selected, as KDE's view after
    /// its menu (K1220). Shift+F10 asks for none (K1185, K1221). Where the theme states
    /// `list.interaction` `QtItemView`, or `WinUiListView`: there Shift+F10 asks at its press and
    /// the Menu key at its release, at the focused row (E44; its cell's centre, the place not
    /// read), and neither with no current item. `None` in every other pass, where the current row is a
    /// disabled one (not measured, probe Q72 read none: egui's own, which asks for no menu by
    /// the key), where no row laid places the current item's column, where the current row is
    /// not laid and the rows laid differ in height (`TableBody::heterogeneous_rows`: no pitch
    /// places it), and without an atlas.
    #[must_use]
    pub fn menu_key_point(&self) -> Option<egui::Pos2> {
        let current = self.cursor.get().current;
        if self.menu_key.get().is_none()
            && self.focused
            && !self.current_dead.get()
            && !self.dead_current
            && (self.qt || current.is_some())
        {
            let point = match current {
                Some((row, _)) => self
                    .menu_anchor
                    .get()
                    .and_then(|anchor| anchor.place(row))
                    .zip(self.body_view.get())
                    .map(|(cell, body)| views::qt_centre(cell, body.min)),
                // the view with its frame round it, its scroll bar in it, as the last pass laid
                // it: not the body's clip, which a scroll area round the table cuts
                None => self
                    .frame_before
                    .map(|view| views::menu_key_point(view, None, view.min)),
            };
            if let Some(point) = point
                && self.menu_asked(self.measure.ctx())
            {
                self.menu_key.set(Some(point));
                if current.is_none() {
                    let mut cursor = self.cursor.get();
                    cursor.after_menu = Some(false);
                    self.cursor.set(cursor);
                }
            }
        }
        self.menu_key.get()
    }

    /// The row a press chose in this pass, read once the body is laid, for an application that
    /// selects at the press, as KDE's table does (kde-more.md K300), where the row's click
    /// ([`Response::clicked`](egui::Response::clicked)) comes at the release, as egui reads a
    /// click and a double click from one flag it sets there: a press of the left button, or of
    /// the right one without Ctrl or Shift on a row the application does not show selected
    /// (K380; K1263), or of the middle one without them, which acts as the left (K1261; in a
    /// table selecting columns neither the right nor the middle, not measured). A left or a
    /// middle press without Ctrl or Shift on a
    /// row the application shows selected, one of several too, chooses nothing here and keeps
    /// the selection; its release on the row chooses it ([`Look::chosen_by_release`]); the
    /// second press of a double click, a press of the same button on the same row less than the
    /// double-click interval after the last, chooses nothing, so a Ctrl double click turns the
    /// row over once (K446, K460), and leaves the current row where a key put it since the
    /// first press (probe Q13). A left press with Shift on a selected row chooses it here, as KDE's view
    /// selects the range at the press and its release changes nothing (K473); a press held
    /// long acts as a short one (K474). In a view that selects one row
    /// (SingleSelection) KDE takes a Ctrl press on the selected row away at its release, not
    /// at the press (K447): an application that selects one row deselects it at the row's
    /// click, not at a double click's second ([`Rows::clicked_by_double`]), and selects here
    /// only a row it does not show selected.
    /// Such an application selects the row here and at its release, with Ctrl held as for a
    /// Ctrl+click, and passes over the row's click only where it is the pointer's
    /// (`response.clicked_by(egui::PointerButton::Primary)`), so as not to choose twice: a
    /// key's click ([`Rows::clicked_by_key`]) and an assistive technology's (an AccessKit
    /// `Click`, which egui reports as a click by no button) still choose. All that where the theme
    /// states `list.interaction` `QtItemView`; where it states none, the row a left press went
    /// down on, whatever its selection and the press before, but none where it states
    /// `list.selects_at_press` `false`, nor under a model that chooses at the release
    /// ([`Look::chosen_by_release`]). Of several presses in one pass
    /// (a slow frame), the last; where the pass holds [`Look::chosen_by_release`] too, the
    /// release came before this press. `None` in every other pass, on a disabled row and
    /// without an atlas.
    #[must_use]
    pub fn chosen_by_press(&self) -> Option<usize> {
        self.by_press
            .get()
            .filter(|&(_, _, chose)| chose)
            .map(|(row, _, _)| row)
    }

    /// The row a left or a middle press (K1261) without Ctrl or Shift on a row the
    /// application showed selected left to its release ([`Look::chosen_by_press`]), in the pass
    /// of a release over it, read once the body is laid: an application that selects at the
    /// press selects it alone here, as a row-selecting `QTableWidget` in `ExtendedSelection` does
    /// (K446, K447). Any release over the row, which egui's click (`Response::clicked`) does not
    /// take past its click distance (the theme's `timings.drag_threshold_px`, which the install
    /// plugin sets, K544) nor, where the theme states no `timings.long_press_clicks`, past its
    /// 0.8 s: a press held long as a short one (K474, held 1 s); one moved on the row or dragged
    /// off it and back (the row here) and a release off the row (`None` here) not measured. Not
    /// measured either, and `None` here: a touch held past egui's click duration
    /// (`InputOptions::max_click_duration`, which the install plugin keeps for a touch); a
    /// press during which the user scrolled the body (a wheel, a touch's drag; not a scroll
    /// still moving at the press, nor the table's own scroll to its current row, a key's, a
    /// removal's or the one at the end of the wait a press starts; K362 is about that other
    /// wait, the one for the scroll, which a scroll ends); a release after another
    /// button's release, in an earlier pass or earlier in the same one, or after a later press
    /// no row left to its release (on a title, under the rows, off the table, a right press on
    /// the row), which end the wait; a release after the pointer left the window or a touch
    /// was cancelled (`Event::PointerGone`; egui still counts a click of a release after it in
    /// the same pass, the table, stricter, none; not measured); a release after
    /// the row was removed, the rows replaced ([`Table::rows_key`]) or a pass the table was not
    /// shown in, while rows inserted or reordered move the wait with its row. The table reads
    /// a pass's presses and releases one by one in the order they came ([`Rows::row`]): one
    /// slow frame holding the release and then the next press (on a title, on another row,
    /// the second of a fast double click) chooses the row at the release, as K446, and the
    /// press then acts as it would in a pass of its own, its row current, chosen, left to its
    /// release or told as a double click (not measured in one frame); where a pass holds this
    /// and [`Look::chosen_by_press`] both, the release came first. The pressed row is drawn
    /// pressed at its new place where rows were inserted or reordered during the hold, and a
    /// release over it there chooses it, its row's response reporting the click (not
    /// measured). Where the theme runs no Qt view, the row a left click ended on, under a model
    /// that chooses at the release or `list.selects_at_press` `false`. `None` in every other pass
    /// and without an atlas.
    #[must_use]
    pub fn chosen_by_release(&self) -> Option<usize> {
        self.by_release.get()
    }

    /// The row activated in this pass, read once the body is laid: what an application opens,
    /// beside what it selects. Under `list.interaction` `GtkListBox` alone: in a
    /// [`List`](crate::list::List) of one selectable row, by Space, Enter or a click, each of
    /// which selects it too (GN-89.4, GN-89.5, GN-89.8); in a list of several and in a table by
    /// Enter, which leaves the selection as it was (GN-89.5), a click activating none there
    /// (GN-89.8). A key held down activates it once. `None` in every other pass and under every
    /// other model, whose double click is [`Look::double_clicked`].
    #[must_use]
    pub fn activated(&self) -> Option<usize> {
        self.activated.get()
    }

    /// The current item as the body left it this pass, its row and its column.
    #[cfg(test)]
    pub(crate) fn current_item(&self) -> Option<(usize, usize)> {
        self.cursor.get().current
    }

    /// The rows the body drew `PRESSED` this pass, in the order it laid them.
    #[cfg(test)]
    pub(crate) fn drawn_pressed(&self) -> Vec<usize> {
        self.drawn_pressed.borrow().clone()
    }

    /// The enabled row a double click's second press went down on this pass, and its button,
    /// read once the body is laid, as a `QTableWidget` tells `doubleClicked` (K552): the
    /// second press of the same button on the same row, less than the theme's double-click
    /// interval (`timings.double_click_ms`, egui's own where it states none) after the first
    /// and within its double-click distance of it on each axis (`timings.double_click_distance_px`,
    /// kde-breeze's 5 points, K505, K541, K542; where it states none, or one that is negative or
    /// not finite, less than egui's `InputOptions::max_click_dist` as a straight line, as egui
    /// pairs clicks), with no press of another
    /// button between (K537) and the first no double click's second itself; a right or a
    /// middle one too, which leaves the wait the first press started running. A press on a
    /// disabled row is paired as any other, spending the pair, but makes nothing current or
    /// selected and tells nothing; the click a `QTableWidget` tells at its release the table
    /// does not tell either, as egui reports no click of a widget in a disabled `Ui` (probe
    /// Q11). egui's own `Response::double_clicked` keeps egui's rule. All that where the theme
    /// states `list.interaction` `QtItemView`; where it states none, the enabled row egui tells a
    /// double click of (`Response::double_clicked_by`, at the release), of the left, the right or
    /// the middle button. `None` in every other pass and without an atlas.
    #[must_use]
    pub fn double_clicked(&self) -> Option<(usize, egui::PointerButton)> {
        self.double_clicked.get()
    }

    /// The inner height of a body row, for `TableBody::row` and `rows`: `list.row`'s least
    /// height in a table less the cell margin above and below and the row line (K152: 30, of
    /// which the line is 1), else the item's line box with the row's padding less the margin;
    /// grown above a text scale of 1 to hold its line. Without an atlas, `interact_size.y`.
    #[must_use]
    pub fn row_height(&self) -> f32 {
        self.row_height
    }

    /// The inner height of the header, for `TableBuilder::header`: `list.header`'s stated
    /// height, or `list.row`'s where the header states neither a height nor a padding above and
    /// below, less the cell margin and the line under the header; else its label's line box
    /// with its own padding less the margin. Without an atlas, `interact_size.y`.
    #[must_use]
    pub fn header_height(&self) -> f32 {
        self.header_height
    }

    /// How much taller than the theme states the header is drawn: where `list.header`'s stated
    /// height is less than the cell margin above and below and the line under the header, or
    /// its line box with its padding less than that margin, egui_extras' one margin for every
    /// cell (egui_extras-0.38.0 `src/table.rs`, `new_table_ui`) makes it taller by the
    /// difference, [`Look::header_height`] then 0. Otherwise, and without an atlas, 0.
    #[must_use]
    pub fn header_overrun(&self) -> f32 {
        self.header_overrun
    }

    /// The inner width [`Look::title`] takes for `text` in its column, for `Column::at_least`:
    /// the label in the face of a section that holds a selected cell
    /// (`list.header_label(SELECTED)`, kde-more.md K248), the arrow's room where `sorted` draws
    /// one, and what
    /// `list.header`'s left and right padding exceed the cell margin by (less where they fall
    /// short of it), at least 0. Where the theme states Qt's header sections
    /// (`list.header_line_placement` `AliasedClipped`), the width of a column sized to its
    /// contents: the title's section is its size hint and the inner width that less the cell
    /// margins, at least 0: 12 plus the label's width in that face, Qt's
    /// `QFontMetrics::size(0, text).width()` of its widest line, logical
    /// (`native_theme_egui::fonts::natural_width` at scale 1, a line with Hebrew letters by the
    /// advances of its glyphs, each letter's in the face that draws it, kde-more.md K1280, where
    /// the theme states `typography.text_metrics` `QtFontMetrics` and the rule reaches the face;
    /// egui's own width rounded up else), plus 14 while the header shows the sort indicator
    /// ([`Table::sort_indicator`], or a title of the table sorted, `sorted` here or another in
    /// the last pass), as `AliasedClipped` states them (kde-more.md K1117). A column sized to its
    /// contents is never narrower than `list.header_min_section_size` with the cell margins
    /// (kde-more.md K1117, K1146), where the theme states it; no floor where it does not.
    /// Without an atlas, egui's own label's width.
    #[must_use]
    pub fn title_width(&self, text: &str, sorted: Option<Sort>) -> f32 {
        self.title_room(text, sorted, true)
    }

    /// [`Look::title_width`], Qt's section hint only where `fitted`, the column sized to its
    /// contents ([`Look::fits_contents`]); elsewhere the label's width with its padding.
    pub(crate) fn title_room(&self, text: &str, sorted: Option<Sort>, fitted: bool) -> f32 {
        let font = self.themed.as_ref().map_or_else(
            || self.own_font.clone(),
            |themed| themed.selected_font.clone(),
        );
        let size = self
            .measure
            .layout_no_wrap(text.to_string(), font.clone(), egui::Color32::PLACEHOLDER)
            .size();
        let Some((themed, r)) = self
            .themed
            .as_ref()
            .and_then(|themed| themed.theme().map(|r| (themed, r)))
        else {
            return size.x;
        };
        let m = themed.margin;
        let margins = f32::from(m.left) + f32::from(m.right);
        let least = r.list.header_min_section_size.filter(|_| fitted);
        let floored = |width: f32| least.map_or(width, |least| width.max(least - margins));
        if fitted && aliased_clipped(r) {
            let label = text::qt_width(&themed.ctx, &font, text, text::QtWidth::Section)
                .unwrap_or(size.x.ceil());
            let mut hint = QT_SECTION_SIDES + label;
            if themed.sort_indicator || sorted.is_some() || themed.sorted_lately() {
                hint += QT_SECTION_SORT_INDICATOR;
            }
            return floored(hint - margins).max(0.0);
        }
        let [_, right, _, left] =
            native_theme_egui::padding_of(&r.list.header(query(WidgetState::NONE, false)));
        let side = |v: Option<f32>, own: i8| {
            v.and_then(scope::length).unwrap_or(f32::from(own)) - f32::from(own)
        };
        let width = side(left, m.left) + size.x + arrow_room(themed, sorted) + side(right, m.right);
        floored(width).max(0.0)
    }

    /// A title in its own cell of the header `row`: `list.header_label`'s font and colour (in a
    /// disabled view `native_theme_egui::disabled_label`'s), in
    /// `list.header_label(SELECTED)`'s face while the table's last pass showed a selected row,
    /// laid by `list.header`'s padding from the cell's outer edge on all four sides and aligned
    /// by `list.header_align` between them (at the leading side where unstated); a hovered,
    /// pressed or selected section's `list.header` fill (selected while the table's last pass
    /// showed a selected row); on a title that is not the first, the line between it and the
    /// title before in `list.header_separator`'s fill, its `min_size[0]` wide, ending at its
    /// cell's leading edge, from the header's top to the line under it; with `sorted`,
    /// `marks.arrow` flush with the trailing padding, `list.sort_arrow_gap` from the title's
    /// room, in `list.sort_arrow`'s size, pen and colour (where unstated the crate's own
    /// chevron, as large as the title's text, in its colour, `layout.widget_gap` from it): up for
    /// an ascending sort, down where `list.ascending_arrow_up` is `Some(false)`, the descending
    /// one the other way. The cell takes the room its content and padding need.
    /// The response is clicked by a pointer on the title itself, not by one beside it, which egui
    /// gives to the nearest widget within its `interact_radius`.
    /// Reported to AccessKit as a column header with its sort.
    pub fn title(
        &self,
        row: &mut TableRow<'_, '_>,
        text: &str,
        sorted: Option<Sort>,
    ) -> egui::Response {
        let Some(themed) = &self.themed else {
            let (_, response) = row.col(|ui| {
                ui.label(text);
            });
            speak_title(&response, text, sorted);
            return response;
        };
        let column = row.col_index();
        let leftmost = column == 0;
        // the application's first column: laid by `each_col`, its index 0; else the first laid
        let first = self.current.get().map_or(leftmost, |index| index == 0);
        let caller = self.caller;
        let theme = themed.theme();
        if sorted.is_some() {
            themed.sorted_now();
        }
        let fitted = self.fits_contents(self.current.get().unwrap_or(column));
        let width = self.title_room(text, sorted, fitted);
        let mut outer = egui::Rect::NOTHING;
        let mut margin = egui::Margin::ZERO;
        let (_, mut response) = row.col(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            (widgets.hovered.fg_stroke, widgets.active.fg_stroke) = caller;
            #[cfg(test)]
            self.title_strokes
                .borrow_mut()
                .push((widgets.hovered.fg_stroke, widgets.active.fg_stroke));
            margin = ui.visuals().table.cell_margin;
            let inner = ui.max_rect();
            let room = egui::Rect::from_min_max(
                egui::pos2(
                    inner.left() - f32::from(margin.left),
                    inner.top() - f32::from(margin.top),
                ),
                egui::pos2(
                    inner.right() + f32::from(margin.right),
                    inner.bottom() + f32::from(margin.bottom),
                ),
            );
            let height = ui.available_height();
            let _ = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
            outer = room.union(ui.min_rect());
        });
        // the first cell laid begins at the table's room, which with `TableBuilder::edge_margin`
        // off egui_extras widens by the edge cells' margins (`new_table_ui`)
        if leftmost && outer.left() < self.inside.left() - 0.5 {
            self.sticks_out.set(f32::from(margin.right));
        }
        let parent = response.ctx.viewport(|v| {
            v.this_pass
                .widgets
                .get(response.id)
                .map(|widget| widget.parent_id)
        });
        if parent.is_some() {
            let mut cursor = self.cursor.get();
            cursor.header = parent;
            self.cursor.set(cursor);
        }
        // a left press on a title of a table that selects columns or nothing makes (0, column)
        // current, row 0 disabled too, the column chosen with the press's Shift or Ctrl where
        // the table selects columns (kde-more.md K1182 to K1184, K1264, K1265; the other
        // buttons not measured); one on a column's resize handle, which egui_extras lays over
        // the titles' edges, changes nothing (K276)
        let (pressed, ctrl, shift) = response.ctx.input(|i| {
            let pressed = i.pointer.button_pressed(egui::PointerButton::Primary);
            (pressed, i.modifiers.ctrl, i.modifiers.shift)
        });
        if let Some(mode) = self.mode.filter(|mode| !mode.rows())
            && pressed
            && response.contains_pointer()
            // on the title itself, as the focus the press gives, not within egui's
            // `interact_radius` of it
            && response
                .ctx
                .rect_contains_pointer(response.layer_id, outer)
            && !self.on_resize_handle(&response.ctx, column)
            && self.rows_held.1 > 0
        {
            let index = self.current.get().unwrap_or(column);
            let mut cursor = self.cursor.get();
            let before = cursor.current;
            cursor.current = Some((0, index));
            cursor.chosen = None;
            self.cursor.set(cursor);
            let title = select::Act::Title {
                column: index,
                ctrl,
                shift,
                from: before.map(|(_, column)| column),
            };
            let lines = cursor.columns.max(index.saturating_add(1));
            self.picked.borrow_mut().apply(mode, title, lines, |_| true);
        }
        if let Some(r) = theme {
            self.paint_title(r, themed, (&response, outer), (column, first), text, sorted);
        }
        speak_title(&response, text, sorted);
        // a click is the title's where it is on the title itself, not within egui's
        // `interact_radius` of it, as its look and the press that chooses a column; `Flags` and
        // `Response::flags` are `#[doc(hidden)]` in egui (`egui-0.38.0/src/response.rs`), which
        // has no documented way to take a click back
        let (ctx, layer) = (&response.ctx, response.layer_id);
        if !ctx.rect_contains_pointer(layer, outer) {
            response.flags.remove(Flags::CLICKED);
        }
        response
    }

    /// The title's section, label and arrow, painted once its cell answered with `response`, in
    /// the cell's `outer` rectangle as this pass laid it (the response's is the last pass's, a
    /// pass behind while the table moves), over the header's fill egui_extras paints as it adds
    /// the cell, in shapes reserved now and set once the table is laid
    /// ([`Look::finish_titles`]); and the line between it and the title before, but for the
    /// `first` column, in the state of the title before, over whose section it lies
    /// ([`Separator`]). Its cell is the
    /// `column`th laid; the leftmost's section, the 0th's, takes the table's top left corner. From
    /// right to left its label and arrow are the mirror image of their places from left to right,
    /// its line at its right.
    fn paint_title(
        &self,
        r: &ResolvedTheme,
        themed: &Themed,
        (response, outer): (&egui::Response, egui::Rect),
        (column, first): (usize, bool),
        text: &str,
        sorted: Option<Sort>,
    ) {
        self.header
            .set(Some(self.header.get().map_or(outer, |h| h.union(outer))));
        // under the pointer and pressed on the title itself, not within egui's `interact_radius`
        // of it, as a press chooses a column
        let (ctx, layer) = (&response.ctx, response.layer_id);
        let mut state = WidgetState::NONE;
        let hovered = if response.enabled() {
            response.hovered()
        } else {
            state = WidgetState::DISABLED;
            self.qt && response.contains_pointer()
        };
        if hovered && ctx.rect_contains_pointer(layer, outer) {
            state = state.union(WidgetState::HOVER);
        }
        let origin = ctx.input(|i| i.pointer.press_origin());
        if response.is_pointer_button_down_on()
            && origin.is_some_and(|pos| contains_at(ctx, layer, outer, pos))
        {
            state = state.union(WidgetState::PRESSED);
        }
        // a column-selecting table's selected column's own title (kde-more.md K1182)
        let index = self.current.get().unwrap_or(column);
        let title_selected = match self.mode {
            Some(mode) if mode.columns() => self.picked.borrow().set.contains(&index),
            _ => self.selected_before,
        };
        if title_selected {
            state = state.union(WidgetState::SELECTED);
        }
        let q = query(state, false);
        let part = r.list.header(q);
        let label = native_theme_egui::disabled_label(
            r,
            state,
            themed.disabled_alpha,
            themed.header_fill,
            |q| r.list.header(query(q.state, false).asking(q.asked)),
            |q| r.list.header_label(query(q.state, false).asking(q.asked)),
        );
        let colour = reads::text_color_of(&label).unwrap_or(themed.text);
        // a section without a fill of its own state shows the header's under it
        let section = |state| {
            let part = r.list.header(query(state, false));
            let fill = reads::fill_of(&part, "list.header(HOVER).fill")
                .ok()
                .flatten()
                .filter(|_| part.from_state.contains(PartStated::FILL));
            (
                fill.unwrap_or(egui::Color32::TRANSPARENT),
                egui::Stroke::NONE,
            )
        };
        let parts = (&r.list.header(query(WidgetState::NONE, false)), &part);
        let key = (response.id, Some(themed.id));
        let ((fill, _), _) = motion::shown(&themed.ctx, key, r, parts, state, section);
        // the title before, laid just before this one, whose section the line between the two
        // lies over: Breeze draws it in that section, in its state, over its fill (K152, K458)
        let before = self.titles.borrow().last().map(|t| (t.query, t.fill));
        // the section's box holds the line under the header, which egui_extras draws after the
        // titles: the fill goes under it as far as the part's line says (kde-more.md K218:
        // kde-breeze's lies over the section's own fill); drawn once the table is laid
        // ([`Look::finish_titles`]), in shapes reserved here, over the header's fill
        self.titles.borrow_mut().push(Titled {
            // the section where it has a fill, the arrow where it is sorted, the label
            slots: [fill != egui::Color32::TRANSPARENT, sorted.is_some(), true]
                .into_iter()
                .filter(|&drawn| drawn)
                .map(|_| themed.painter.add(egui::Shape::Noop))
                .collect(),
            outer,
            fill,
            under: under_side_line(&part) * themed.header_line,
            column,
            leftmost: column == 0,
            query: q,
            colour,
            text: text.to_owned(),
            sorted,
        });
        let between = r.list.header_separator(before.map_or(q, |(q, _)| q));
        if !first
            && let Some(width) = themed.separator
            && let Some(fill) = reads::fill_of(&between, "list.header_separator(NONE).fill")
                .ok()
                .flatten()
        {
            let over = before
                .map(|(_, shown)| shown)
                .filter(|shown| *shown != egui::Color32::TRANSPARENT)
                .map(|shown| themed.header_fill.blend(shown))
                .zip(solid(&between.fill))
                .map(|(ground, stated)| (stated, ground));
            // the title before stands at its left, from right to left at its right
            let (x, within) = if self.rtl {
                (
                    outer.right()..=outer.right() + width,
                    egui::Rangef::new(outer.right(), f32::INFINITY),
                )
            } else {
                (
                    outer.left() - width..=outer.left(),
                    egui::Rangef::new(f32::NEG_INFINITY, outer.left()),
                )
            };
            let line = egui::Rect::from_x_y_ranges(x, outer.y_range());
            self.lines.borrow_mut().push(Separator {
                rect: line,
                colour: fill,
                within,
                over,
            });
        }
    }

    /// The sections, labels and arrows of this pass's titles ([`Look::paint_title`]), in the
    /// shapes they reserved, once the table is laid, `table` its own rectangle. The rightmost
    /// title, in the last of the body's `columns` (where the body was not laid through
    /// [`Look::body`], the last title laid), ends less what its cell sticks out of the table at
    /// the right, and the leftmost begins no further left than the room inside the frame, as
    /// egui_extras trims the edge columns' fills (`StripLayout::add`), their labels and arrows
    /// laid from there; the rightmost's section takes the table's top right corner where its cell
    /// reaches the table's right edge. Each is cut to its
    /// cell and the line under it, as a cell's own painter would cut it to the cell
    /// (`StripLayout::cell`), and to the room inside the frame at the left and above, and at the
    /// right where the table cannot overflow there: the section over the header's fill, the label
    /// and the arrow over it.
    fn finish_titles(&self, table: egui::Rect, columns: Option<usize>) {
        let titles = self.titles.take();
        let Some((themed, r)) = self
            .themed
            .as_ref()
            .and_then(|themed| themed.theme().map(|r| (themed, r)))
        else {
            return;
        };
        let count = titles.len();
        let line = themed.header_line;
        let right = if self.open_right {
            f32::INFINITY
        } else {
            self.inside.right()
        };
        let inside = egui::Rect::from_x_y_ranges(
            self.inside.left()..=right,
            self.inside.top()..=f32::INFINITY,
        );
        let from = titles
            .first()
            .and_then(|title| title.slots.first().copied());
        let mut sections = Vec::with_capacity(count);
        let mut bottom = f32::NEG_INFINITY;
        for (index, title) in titles.into_iter().enumerate() {
            let last = match columns {
                Some(columns) => columns.checked_sub(1) == Some(title.column),
                None => count.checked_sub(1) == Some(index),
            };
            let mut outer = title.outer;
            // the leftmost cell sticks out of the room at the left as the last at the right
            if title.leftmost {
                outer.min.x = outer.min.x.max(self.inside.left());
            }
            let end = if last {
                outer.right() - self.sticks_out.get()
            } else {
                outer.right()
            };
            let boxed = egui::Rect::from_min_max(outer.min, egui::pos2(end, outer.bottom() + line));
            let mut shapes = Vec::new();
            if title.fill != egui::Color32::TRANSPARENT {
                let filled = egui::Rect::from_min_max(
                    boxed.min,
                    egui::pos2(boxed.right(), boxed.bottom() - title.under),
                );
                // the table's own corners where the section meets them (egui_extras rounds the
                // header's fill so, `StripLayout::add`)
                let corners = egui::CornerRadius {
                    nw: if title.leftmost && !self.shifted {
                        self.corners.nw
                    } else {
                        0
                    },
                    ne: if last && outer.right() >= table.right() - 0.5 {
                        self.corners.ne
                    } else {
                        0
                    },
                    sw: 0,
                    se: 0,
                };
                let section = egui::Shape::rect_filled(filled, corners, title.fill);
                shapes.push((themed.painter.opacity(), section));
            }
            // the label and the arrow laid inside the section as it shows
            let shown = egui::Rect::from_min_max(outer.min, egui::pos2(end, outer.bottom()));
            shapes.extend(self.title_shapes(r, themed, shown, &title));
            let clip = boxed
                .intersect(themed.painter.clip_rect())
                .intersect(inside);
            bottom = bottom.max(outer.bottom());
            sections.push((clip.x_range(), title.fill, title.query));
            let mut painter = themed.painter.with_clip_rect(clip);
            // each its own shape, as a cell's painter adds them
            for (slot, (opacity, shape)) in title.slots.into_iter().zip(shapes) {
                painter.set_opacity(opacity);
                painter.set(slot, shape);
            }
        }
        if let Some(from) = from {
            self.relay_header_line(r, themed, (from, bottom), &sections);
        }
    }

    /// The line under the titles, which egui_extras draws across the header's row in
    /// `header_stroke` as a line segment (`StripLayout::add_row_line`), found among the shapes
    /// laid from `from` to the body's first row, laid again where the theme lays the header's
    /// lines as `QHeaderView` does (`list.header_line_placement` `AliasedClipped`, kde-more.md
    /// K721): on the device rows [`line_across`] gives the logical row under the titles,
    /// `bottom`, as long as egui laid it, in its colour at the pen's share; and, where the theme
    /// states Qt's raster (`layout.raster_rule` `QtRaster`), under each of `sections` (the
    /// columns it shows, its shown fill and the query of its parts) that shows a fill of its own,
    /// `list.header`'s bottom line of the section's state, opaque by Qt's 8-bit composite over
    /// that fill over the header's ([`laid_colour`]): Breeze lays the header's line over the
    /// section's own fill (K152). Along, at 1 and above, the device columns whose middle lies in
    /// (s a, s (b + 1/2)], a and b the first and last logical columns (K721: each section's
    /// bottom segment); below 1 the ones a widget there covers (CHILD, K409).
    fn relay_header_line(
        &self,
        r: &ResolvedTheme,
        themed: &Themed,
        (from, bottom): (egui::layers::ShapeIdx, f32),
        sections: &[(egui::Rangef, egui::Color32, ListQuery)],
    ) {
        if !aliased_clipped(r) {
            return;
        }
        let ppp = themed.ctx.pixels_per_point();
        let width = themed.header_line;
        let Some((rows, coverage)) = line_across(bottom, width, ppp, true) else {
            return;
        };
        let raster = qt_raster(r);
        let middle = bottom + 0.5 * width;
        let s = native_theme_egui::pixels::device_scale(ppp);
        let lay = |x: egui::Rangef, colour: egui::Color32| {
            let columns = if s >= 1.0 {
                // a section's edges on whole logical columns, as Qt lays them, where egui lays
                // the last column a part of a point short
                let (min, max) = (f64::from(x.min.round()), f64::from(x.max.round()));
                let first = (s * min - 0.5).floor() + 1.0;
                let end = (s * (max - 0.5) - 0.5).floor() + 1.0;
                (first, end)
            } else {
                native_theme_egui::pixels::device_span(x.min, x.span(), ppp)?
            };
            DeviceBox::new(columns, rows, ppp)
                .to_rect()
                .map(|rect| egui::Shape::rect_filled(rect, egui::CornerRadius::ZERO, colour))
        };
        let end = self.pending.borrow().iter().map(|row| row.slot.0).min();
        let layer = themed.painter.layer_id();
        themed.ctx.graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            let end = end.unwrap_or(list.next_idx().0);
            for at in from.0..end {
                list.mutate_shape(egui::layers::ShapeIdx(at), |drawn| {
                    let egui::Shape::LineSegment { points, stroke } = &drawn.shape else {
                        return;
                    };
                    let ([a, b], stroke) = (*points, *stroke);
                    if a.y != b.y || (a.y - middle).abs() > 0.5 || stroke.width != width {
                        return;
                    }
                    let along = egui::Rangef::new(a.x.min(b.x), a.x.max(b.x));
                    let colour = laid_colour(stroke.color, None, coverage);
                    let mut shapes: Vec<egui::Shape> = lay(along, colour).into_iter().collect();
                    for &(x, shown, q) in sections {
                        if !raster || shown == egui::Color32::TRANSPARENT {
                            continue;
                        }
                        let part = r.list.header(q);
                        let [_, _, line, _] = native_theme_egui::edge_strokes_of(&part);
                        let (Some(line), Some(stated)) = (line, bottom_colour(&part)) else {
                            continue;
                        };
                        let ground = themed.header_fill.blend(shown);
                        let colour = laid_colour(line.color, Some((stated, ground)), coverage);
                        shapes.extend(lay(x.intersection(along), colour));
                    }
                    drawn.shape = egui::Shape::Vec(shapes);
                });
            }
        });
    }

    /// `title`'s label and arrow, laid in `outer` by `list.header`'s padding from its edges on
    /// all four sides ([`Look::title`]); from right to left the mirror image of their places
    /// from left to right. Each with the opacity it is painted at: in a disabled view the one
    /// before the fade where it is dimmed with the header's opaque fill, faded with it as one
    /// ([`fade::on_fill`]).
    fn title_shapes(
        &self,
        r: &ResolvedTheme,
        themed: &Themed,
        outer: egui::Rect,
        title: &Titled,
    ) -> Vec<(f32, egui::Shape)> {
        let q = title.query;
        let filled = |state| {
            reads::fill_of(
                &r.list.header(query(state, false)),
                "list.header(HOVER).fill",
            )
            .ok()
            .flatten()
        };
        let own_fill = fade::own_disabled(q.state, filled).is_some();
        let faded = |mark, own: bool| {
            let fill = themed.header_fill.blend(title.fill);
            self.fade
                .filter(|_| !own && !own_fill)
                .and_then(|(alpha, before)| {
                    let (_, shown) = fade::on_fill(themed.ground, fill, mark, alpha)?;
                    Some((before, shown))
                })
                .unwrap_or((themed.painter.opacity(), mark))
        };
        let of_label = |state| r.list.header_label(query(state, false));
        let own_label = fade::own_disabled_label(q.state, of_label).is_some();
        let (label_opacity, colour) = faded(title.colour, own_label);
        let part = r.list.header(q);
        let [top, right, bottom, left] = native_theme_egui::padding_of(&part);
        // from right to left the theme states the sides for the mirror image, which is laid
        // from the left here with them swapped, then mirrored
        let (left, right) = if self.rtl {
            (right, left)
        } else {
            (left, right)
        };
        let m = themed.margin;
        let side = |v: Option<f32>, own: i8| v.and_then(scope::length).unwrap_or(f32::from(own));
        let content = egui::Rect::from_min_max(
            egui::pos2(
                outer.left() + side(left, m.left),
                outer.top() + side(top, m.top),
            ),
            egui::pos2(
                outer.right() - side(right, m.right),
                outer.bottom() - side(bottom, m.bottom),
            ),
        );
        let font = if q.state.contains(WidgetState::SELECTED) {
            themed.selected_font.clone()
        } else {
            themed.font.clone()
        };
        let galley = themed
            .painter
            .layout_no_wrap(title.text.clone(), font, colour);
        let size = galley.size();
        let mut room = content.x_range();
        let mut over = Vec::new();
        if let Some(turn) = title.sorted.map(|s| turn_of(r, s)) {
            let side = themed.arrow_size;
            let arrow = egui::Rect::from_center_size(
                egui::pos2(content.right() - 0.5 * side, content.center().y),
                egui::Vec2::splat(side),
            );
            room.max = arrow.left() - themed.arrow_gap;
            let sort = |state| r.list.sort_arrow(query(state, false));
            let asked = |q: StyleQuery| r.list.sort_arrow(query(q.state, false).asking(q.asked));
            let alpha = themed.disabled_alpha;
            let pen = fade::beside_label(r, q.state, alpha, title.colour, asked)
                .or_else(|| reads::icon(&sort(q.state)))
                .unwrap_or(title.colour);
            let (opacity, pen) = faded(pen, fade::own_disabled_icon(q.state, sort));
            let stroke = egui::Stroke::new(themed.pen, pen);
            over.push((
                opacity,
                themed.arrow.shape(&themed.ctx, arrow, turn, stroke),
            ));
        }
        let x = match r.list.header_align {
            Some(TitleAlign::Center) => room.center() - 0.5 * size.x,
            Some(TitleAlign::End) => room.max - size.x,
            // `TitleAlign` is non-exhaustive: an alignment this version does not know is the
            // unstated one
            _ => room.min,
        };
        let label = r.list.header_label(q);
        let top = text::centred(&themed.ctx, &galley, content.center().y, Some(&label));
        let at = egui::pos2(x.max(room.min), top);
        over.push((label_opacity, egui::Shape::galley(at, galley, colour)));
        if self.rtl {
            let ppp = themed.ctx.pixels_per_point();
            for (_, shape) in &mut over {
                let place = match &*shape {
                    egui::Shape::Text(text) => text.galley.rect.translate(text.pos.to_vec2()),
                    shape => shape.visual_bounding_rect(),
                };
                if place.is_finite() {
                    let by = crate::parts::across(place, outer, ppp);
                    shape.translate(egui::vec2(by, 0.0));
                }
            }
        }
        over
    }

    /// The body's [`Rows`], called once, before the first row: gives the rows the scope's line
    /// between two columns back, in a themed table set in the table's frame, the header's, across
    /// each row of [`Rows::row`] as the rows' fills (`Look::finish_rows`), and the cells the
    /// scope's hovered and active strokes, and in a
    /// disabled view or one without the focus letters a selected row in `list.item_label`'s colour
    /// of `SELECTED` with `DISABLED` and `UNFOCUSED_VIEW`.
    pub fn body<'l>(&'l self, body: &mut TableBody<'_>) -> Rows<'l> {
        let columns = body.widths().len();
        let laid = self
            .sizes
            .borrow()
            .is_some()
            .then(|| (body.widths().to_vec(), body.max_rect().left()));
        let ui = body.ui_mut();
        self.body_top
            .set(Some(ui.cursor().top() - self.inside.top()));
        // the table's frame, the header's, which every number the table takes of the body is
        // worked in ([`Shift`]), and the table `Ui` egui_extras lays it in, as made
        let header = self
            .themed
            .as_ref()
            .map(|themed| self.header.get().map(|h| (h, themed.header_line)));
        let (shift, table, rise) = body_shift(ui, header, self.extras_salt);
        self.shift.set(shift);
        self.rise.set(rise);
        let mut stack = ui.stack().iter();
        let area = stack.find(|frame| frame.kind() == Some(egui::UiKind::ScrollArea));
        self.content_top.set(area.map(|area| area.max_rect.top()));
        // with `TableBuilder::edge_margin` off the edge cells' margins stick out of the room
        let sticks_out = table.left() < self.inside.left() - 0.5;
        self.sticks_down
            .set(if table.top() < self.inside.top() - 0.5 {
                let margin = ui.visuals().table.cell_margin;
                (margin.topf(), margin.bottomf())
            } else {
                (0.0, 0.0)
            });
        // the vertical bar's room: what egui's scroll area cuts from the body's clip at the
        // right for it (`ScrollArea::begin`, `current_bar_use`), the table `Ui`'s clip less the
        // body's, neither rounded
        let bar = (self.measure.clip_rect().right() - ui.clip_rect().right()).max(0.0);
        self.bar.set(bar);
        if let Some((widths, left)) = laid {
            let cell_margin = ui.visuals().table.cell_margin;
            let margin = cell_margin.sum().x;
            self.laid.replace(Some(resize::Laid {
                widths,
                left: left - shift.x,
                top: ui.cursor().top() - shift.y,
                clip: ui.clip_rect(),
                margin,
                out: if sticks_out { margin } else { 0.0 },
                end_out: if sticks_out {
                    cell_margin.rightf()
                } else {
                    0.0
                },
                bar,
                allocated: ui.spacing().scroll.allocated_width(),
                sizing: ui.is_sizing_pass(),
            }));
        }
        ui.visuals_mut().table.column_stroke = self.column;
        let widgets = &mut ui.visuals_mut().widgets;
        (widgets.hovered.fg_stroke, widgets.active.fg_stroke) = self.caller;
        // a scroll area in a cell, its own bar as the scope has it
        let scroll = &mut ui.spacing_mut().scroll;
        *scroll = egui::style::ScrollStyle {
            fade: scroll.fade,
            ..self.scroll
        };
        let r = self.themed.as_ref().and_then(Themed::theme);
        let mut view = WidgetState::NONE;
        if !ui.is_enabled() {
            view = view.union(WidgetState::DISABLED);
        }
        if !self.rows_focused {
            view = view.union(WidgetState::UNFOCUSED_VIEW);
        }
        // the scope's is a table's focused view's
        if (!view.is_empty() || self.variant == ListVariant::Plain)
            && let Some(r) = r
            && let Some(colour) = reads::text_color_of(
                &r.list
                    .item_label(self.query(WidgetState::SELECTED.union(view), false)),
            )
        {
            ui.visuals_mut().selection.stroke.color = colour;
        }
        self.body_painter.replace(Some(ui.painter().clone()));
        self.body_view.set(Some(ui.clip_rect()));
        // egui_extras scrolls a row beyond those laid to the view's edge but the spacing egui
        // keeps there ([`Reveal::Beyond`]), which the body is scrolled back by: from the top
        // edge further down, from the bottom edge further up
        let spacing = ui.spacing().item_spacing.y;
        match self.reveal_edge.take() {
            Some(egui::Align::TOP) => ui.scroll_with_delta(egui::vec2(0.0, -spacing)),
            Some(egui::Align::BOTTOM) => ui.scroll_with_delta(egui::vec2(0.0, spacing)),
            _ => {}
        }
        let at = egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::ZERO);
        let layer = ui.layer_id();
        let start = ui
            .ctx()
            .graphics_mut(|graphics| graphics.entry(layer).next_idx());
        // a disabled cell's opacity and the one it would have enabled
        let opacity = ui.opacity();
        let faded = match self.fade {
            Some((_, before)) => (opacity, before),
            None if ui.is_enabled() => (opacity * ui.visuals().disabled_alpha(), opacity),
            None => (opacity, opacity),
        };
        Rows {
            start,
            faded,
            row_lines: !ui.visuals().table.row_stroke.is_empty(),
            scroll: (spacing, ui.style().scroll_animation),
            above: Cell::new(None),
            look: self,
            painter: ui.painter().clone(),
            disabled: !ui.is_enabled(),
            columns,
            no_cell: ui.interact(
                at,
                ui.scope_id().with("native_theme_no_cell"),
                egui::Sense::hover(),
            ),
        }
    }

    /// The fills of the rows drawn this pass, in the slots they reserved, each row's cells cut
    /// to `table`, the table's own rectangle, as egui_extras trims the edge cells' fills with
    /// `TableBuilder::edge_margin` off (`StripLayout::add`), a row the view cuts drawn as the
    /// whole row's part in view ([`within_table`]); where given, each across `view` too;
    /// the lines egui_extras draws between two columns in the row's cells and those in the gaps
    /// above and below the row (`TableStyle::row_stroke`, `StripLayout::add_row_line`), told by
    /// where they lie, set again in the table's frame ([`grid_line`]), where given across `view`,
    /// each one's clip widened to it: a row it lays without [`Rows::row`] keeps its own after
    /// another, as a plain table in a cell does. All in the table's frame ([`body_shift`]).
    fn finish_rows(&self, r: &ResolvedTheme, table: egui::Rect, view: Option<egui::Rangef>) {
        let Some(painter) = self.body_painter.take() else {
            return;
        };
        let layer = painter.layer_id();
        let unfaded = small_parts::Unfaded::of(&painter, self.fade);
        // the line between two columns as the body's painter draws it, faded in a disabled `Ui`
        let column = egui::Stroke::new(
            self.column.width,
            self.column.color.gamma_multiply(painter.opacity()),
        );
        let shift = self.shift.get();
        let rise = self.rise.get();
        let ppp = (painter.pixels_per_point(), qt_raster(r));
        // below 1, where the theme states Qt's raster and the body's scroll offset v is read
        // ([`Rise`]), a row is filled at its place at rest less v, not moved by the whole device
        // pixels egui moved the content by: Qt fills a scrolled view's row whose top is B from
        // r(s × B) by the centre rule (kde-more.md K1088; K386, K508), as it lays the lines
        // (K720, [`grid_line`]); the rounding is egui's, the cut rows' tints from that place
        // ([`Look::edge_rows`])
        let lift = rise
            .scrolled
            .filter(|_| ppp.1 && ppp.0 < 1.0)
            .map(|v| (rise.whole / f64::from(ppp.0) - v) as f32);
        let scale = native_theme_egui::pixels::device_scale(ppp.0);
        // the lines between two rows set, by their shapes, each with the device row the thin pen
        // lays it on where it does ([`pen_row`])
        let mut done: Vec<(usize, Option<f64>)> = Vec::new();
        let ring = ViewRing::of(|state| r.list.row(state), |state| r.list.container(state));
        for mut row in self.pending.take() {
            // the gap above the row ends at its top; the one below begins at its bottom, which a
            // clipped cell taller than the row lays further down: as egui laid them
            let top = row.rect.top() + shift.y;
            let bottom = row.rect.bottom() + shift.y;
            let laid_rows = row.rect.y_range();
            let (above, below) = row.around;
            let lines = [above.map(|at| (at, true)), below.map(|at| (at, false))];
            // the device row of the thin pen's line above the row
            let mut over = None;
            painter.ctx().graphics_mut(|graphics| {
                let list = graphics.entry(layer);
                // a line between two rows is the one's below and the other's above: set once
                for (at, is_above) in lines.into_iter().flatten() {
                    if let Some(&(_, pen)) = done.iter().find(|(set, _)| *set == at.0) {
                        if is_above {
                            over = pen;
                        }
                        continue;
                    }
                    list.mutate_shape(at, |drawn| {
                        let egui::Shape::LineSegment { points, stroke } = &drawn.shape else {
                            return;
                        };
                        let ([from, to], stroke) = (*points, *stroke);
                        let y = from.y;
                        let in_gap = if is_above {
                            y >= top - stroke.width - 0.5 && y <= top + 0.5
                        } else {
                            y > top + 0.5 && y <= bottom + stroke.width + 0.5
                        };
                        if from.y == to.y && from.x != to.x && in_gap {
                            let across = view.unwrap_or_else(|| {
                                egui::Rangef::new(from.x - shift.x, to.x - shift.x)
                            });
                            let c = y - rise.off;
                            let pen = ThinPen::at(c, stroke.width, ppp.0)
                                .filter(|_| ppp.1 && ppp.0 < 1.0)
                                .map(|_| pen_row(c, rise, scale));
                            drawn.shape = grid_line((c, rise), across, stroke, false, ppp);
                            if let Some(view) = view {
                                widen(&mut drawn.clip_rect, view);
                            }
                            done.push((at.0, pen));
                            if is_above {
                                over = pen;
                            }
                        }
                    });
                }
            });
            if let Some(lift) = lift {
                row.lift(lift);
            }
            // with the grid, below 1, where the theme states Qt's raster, a row is filled from
            // the device row after the thin pen's line above it, the selected row's highlight
            // too, not from the centre rule's row (kde-more.md K1089, K720), at rest and
            // scrolled; its bottom keeps the centre rule, under the line below where that
            // reaches it, which the line's colour over the row above shows (K508); the first row
            // has no line above it
            if let Some(line) = over {
                let ys = row.rect.y_range();
                let min = ((line + 1.0) / scale) as f32;
                if min < ys.max {
                    row.set_rows(egui::Rangef::new(min, ys.max));
                }
            }
            let mut rect = row.rect;
            if let Some(view) = view {
                rect.min.x = rect.min.x.min(view.min);
                rect.max.x = rect.max.x.max(view.max);
            }
            let (rect, seen) = within_table(rect, table, self.sticks_down.get());
            for (ring, id) in row.focus.into_iter().filter_map(|id| ring.zip(id)) {
                let mut shown = painter.clip_rect();
                if let Some(view) = view {
                    widen(&mut shown, view);
                }
                if let Some(seen) = seen {
                    shown = shown.intersect(seen);
                }
                let place = inset(rect, &r.list.row(row.query));
                ring.tell(painter.ctx(), id, Some((place, shown)));
            }
            let pieces = self.row_shapes(r, &row, rect, &unfaded);
            let mut clips = Vec::with_capacity(ROW_PIECES);
            for (i, (at, (shapes, clip))) in (row.slot.0..row.end.0).zip(pieces).enumerate() {
                let at = egui::layers::ShapeIdx(at);
                let painter = if i == BAR { &unfaded.painter } else { &painter };
                painter.set(at, egui::Shape::Vec(shapes));
                clips.push((at, clip));
            }
            painter.ctx().graphics_mut(|graphics| {
                let list = graphics.entry(layer);
                for (at, clip) in clips {
                    list.mutate_shape(at, |drawn| {
                        if let Some(view) = view {
                            widen(&mut drawn.clip_rect, view);
                        }
                        for clip in [clip, seen].into_iter().flatten() {
                            drawn.clip_rect = drawn.clip_rect.intersect(clip);
                        }
                    });
                }
                // the lines between two columns egui_extras draws in the row's cells, before
                // their contents, where the column before is not resizable to them
                // (`StripLayout::add`): upright, in the scope's line, across the row
                for at in row.slot.0.saturating_add(1)..row.end.0 {
                    list.mutate_shape(egui::layers::ShapeIdx(at), |drawn| {
                        let egui::Shape::LineSegment { points, stroke } = &drawn.shape else {
                            return;
                        };
                        let ([from, to], stroke) = (*points, *stroke);
                        let across_row = (from.y - top).abs() < 0.5 && (to.y - bottom).abs() < 0.5;
                        if from.x == to.x && stroke == column && across_row {
                            let rows = laid_rows;
                            let x = (from.x - shift.x, Rise::default());
                            drawn.shape = grid_line(x, rows, stroke, true, ppp);
                        }
                    });
                }
            });
        }
    }

    /// The fill under the label of a disabled row at `state`, `selected` and `striped` or not, its
    /// highlight's over its own ([`Look::row_shapes`]); `None` where it has neither, or one of
    /// them is a disabled fill of its own, which the opacity does not dim.
    fn row_fill(
        &self,
        r: &ResolvedTheme,
        state: WidgetState,
        (selected, striped): (bool, bool),
    ) -> Option<egui::Color32> {
        let row = |q| {
            reads::fill_of(&r.list.row(self.query(q, striped)), "list.row(NONE).fill")
                .ok()
                .flatten()
        };
        let lit = |q| {
            let part = r.list.highlight(self.query(q, striped));
            reads::fill_of(&part, "list.highlight(HOVER).fill")
                .ok()
                .flatten()
        };
        if fade::own_disabled(state, row).is_some() || fade::own_disabled(state, lit).is_some() {
            return None;
        }
        let row = row(state).or(striped.then_some(self.stripe));
        let lit = lit(state).or(selected.then_some(self.own_fills.1));
        match (row, lit) {
            (Some(row), Some(lit)) => Some(row.blend(lit)),
            (row, lit) => row.or(lit),
        }
    }

    /// The fills of the body row `row` across `rect`, each piece in its own reserved shape
    /// ([`ROW_PIECES`]) with where it is cut ([`clip_box`]; `None`: the row's own clip):
    /// `list.row`'s fill of its state where stated, else the stripe; then `list.highlight` of its
    /// state with its margin, corners and line, else egui's own hovered or selected row fill,
    /// and the hovered cell's; over them, on the current item of a focused view,
    /// `list.item_focus`'s.
    fn row_shapes(
        &self,
        r: &ResolvedTheme,
        row: &Pending,
        rect: egui::Rect,
        unfaded: &small_parts::Unfaded,
    ) -> [Piece; ROW_PIECES] {
        let square = egui::CornerRadius::ZERO;
        let mut fills = Vec::new();
        match reads::fill_of(&r.list.row(row.query), "list.row(NONE).fill")
            .ok()
            .flatten()
        {
            Some(fill) => fills.push(egui::Shape::rect_filled(rect, square, fill)),
            None if row.striped => {
                fills.push(egui::Shape::rect_filled(rect, square, self.stripe));
            }
            None => {}
        }
        let (hover, select) = self.own_fills;
        let own = if row.selected {
            Some(select)
        } else if row.hovered && row.hovered_cell.is_none() {
            Some(hover)
        } else {
            None
        };
        let mut lit = self.highlight_shapes(r, row.query, rect, own);
        let mut fills_clip = None;
        if let Some((held, edges)) = self.edge_rows(r, row, rect, own) {
            fills_clip = Some(held);
            lit.0.extend(edges);
            let across = lit.1.map_or(held.x_range(), |clip| clip.x_range());
            lit.1 = Some(egui::Rect::from_x_y_ranges(across, held.y_range()));
        }
        // the bar at a selected row's start, over its highlight and at its edges
        let at = inset(rect, &self.highlight(r, row.query));
        let of = (row.query.state, r.context.direction == Direction::Rtl);
        let bar = small_parts::bar(unfaded, at, of, |state| {
            let mut query = row.query;
            query.state = state;
            r.list.selection_indicator(query)
        });
        let bar = (bar, lit.1);
        // a column-selecting table's selected cells, each filled whole as a selected row's
        // cell (kde-more.md K1182)
        let (chosen, cells) = &row.chosen_cells;
        for cell in cells {
            let (shapes, _) = self.highlight_shapes(r, *chosen, cell.intersect(rect), Some(select));
            lit.0.extend(shapes);
        }
        let cell = row.hovered_cell.map_or_else(Piece::default, |(q, cell)| {
            let own = row.hovered.then_some(hover);
            self.highlight_shapes(r, q, cell.intersect(rect), own)
        });
        let focus = row.current.map_or_else(Piece::default, |(q, cell)| {
            let part = r.list.item_focus(q);
            let cell = cell.intersect(rect);
            let clip = clip_box(&part, inset(cell, &part), self.measure.pixels_per_point());
            let home = "list.item_focus(FOCUSED).fill";
            (item_focus_shapes(&self.measure, &part, cell, home), clip)
        });
        [(fills, fills_clip), lit, bar, cell, focus]
    }

    /// Where the theme states a selected row's edge fills (`list.selected_edge_fills`,
    /// kde-more.md K747 to K752), the device rows the selected `row` holds, from its top edge's
    /// end to its bottom edge's ([`edge_cut`]), as the box its fills and highlight are cut to;
    /// and over each device row an edge cuts that the row holds, across the highlight's box in
    /// `rect`, `list.selected_edge_fill`'s colour for its scale, edge and share, else the
    /// highlight's fill (stated, or `own`). `None` for a row not selected, or where the theme
    /// states no edge fills.
    fn edge_rows(
        &self,
        r: &ResolvedTheme,
        row: &Pending,
        rect: egui::Rect,
        own: Option<egui::Color32>,
    ) -> Option<(egui::Rect, Vec<egui::Shape>)> {
        if !row.selected || r.list.selected_edge_fills.is_none() {
            return None;
        }
        let highlight = self.highlight(r, row.query);
        let plain = reads::fill_of(&highlight, "list.highlight(SELECTED).fill")
            .ok()
            .flatten()
            .or(own);
        let across = inset(rect, &highlight).x_range();
        let ppp = self.measure.pixels_per_point();
        let scale = native_theme_egui::pixels::device_scale(ppp);
        let points = |device: f64| (device / scale) as f32;
        let mut shapes = Vec::new();
        let mut end_of = |edge: RowEdge, y: f32| {
            let cut = edge_cut(y, scale, edge);
            if let Some((top, cover)) = cut.held {
                let tint = r.list.selected_edge_fill(row.query, ppp, edge, cover);
                if let Some(colour) = tint.map(reads::to_color32).or(plain) {
                    let rows = egui::Rangef::new(points(top), points(top + 1.0));
                    // a mesh, not a feathered rectangle: its edges lie on the device row's, which
                    // it fills whole
                    let mut mesh = egui::Mesh::default();
                    mesh.add_colored_rect(egui::Rect::from_x_y_ranges(across, rows), colour);
                    shapes.push(egui::Shape::mesh(mesh));
                }
            }
            points(cut.end)
        };
        let top = end_of(RowEdge::Top, row.rect.top());
        let bottom = end_of(RowEdge::Bottom, row.rect.bottom());
        let held = egui::Rect::from_x_y_ranges(egui::Rangef::EVERYTHING, top..=bottom);
        Some((held, shapes))
    }

    /// `list.highlight` asked with `q`; without its margin and its corners, so the row's whole box
    /// with square ones, in a view that shows alternate rows or grid lines where the theme states
    /// `list.striped_highlight_fills_row` (MAC-60.58).
    fn highlight(&self, r: &ResolvedTheme, q: ListQuery) -> PartStyle {
        let mut part = r.list.highlight(q);
        let ruled = self.striped || self.gridded;
        if ruled && r.list.striped_highlight_fills_row == Some(true) {
            let box_ = PartStated::CORNERS
                | PartStated::MARGIN_TOP
                | PartStated::MARGIN_RIGHT
                | PartStated::MARGIN_BOTTOM
                | PartStated::MARGIN_LEFT;
            part.stated = part.stated.difference(box_);
            part.corners = PartStyle::default().corners;
        }
        part
    }

    /// `list.highlight`'s fill and line asked with `q` in `rect` with its margin and corners,
    /// where it states no fill `own`, and where they are cut ([`clip_box`]).
    fn highlight_shapes(
        &self,
        r: &ResolvedTheme,
        q: ListQuery,
        rect: egui::Rect,
        own: Option<egui::Color32>,
    ) -> Piece {
        let square = egui::CornerRadius::ZERO;
        let highlight = self.highlight(r, q);
        let fill = reads::fill_of(&highlight, "list.highlight(HOVER).fill")
            .ok()
            .flatten()
            .or(own);
        let lit = inset(rect, &highlight);
        let corners =
            reads::radius_of(&highlight).map_or(square, |radius| to_corner_radius(square, radius));
        let line = match (
            reads::stroke_width_of(&highlight),
            reads::stroke_color_of(&highlight),
        ) {
            (Some(width), Some(colour)) => egui::Stroke::new(width, colour),
            _ => egui::Stroke::NONE,
        };
        let ppp = self.measure.pixels_per_point();
        let clip = clip_box(&highlight, lit, ppp);
        // a row's fill on whole device rows, each to the row holding its centre, never a blend
        // (kde-more.md K508), where a box is otherwise laid at its logical place
        let lit = if Outline::at_logical_place(&self.measure) {
            use egui::emath::GuiRounding as _;
            lit.round_to_pixels(ppp)
        } else {
            lit
        };
        let lit = Outline::Box(lit, corners);
        let bed = (under_line(&highlight), line_inset(&highlight));
        let shapes = match lit.part_shape(&self.measure, &highlight, fill, line) {
            Some(shape) => vec![shape],
            None => lit.shapes_at(&self.measure, fill, line, bed),
        };
        (shapes, clip)
    }
}

/// Where a selected row's `edge`, `y` points below the window's top, cuts a device row at
/// `scale`, which Breeze gives whole to the row holding its centre (kde-more.md K747, K749,
/// K751).
#[derive(Clone, Copy, Debug, PartialEq)]
struct EdgeCut {
    /// Where the selected row's device rows end at the edge, in device pixels: the cut row's far
    /// side where the selected row holds it, its near side where the neighbour does, the edge's
    /// own place where it lies on a device edge.
    end: f64,
    /// The cut device row's top, in device pixels, and the selected row's share of it, where the
    /// selected row holds it.
    held: Option<(f64, f32)>,
}

/// The device row `edge` cuts ([`EdgeCut`]), from the edge's place in the window, s × y, `y`
/// counted from the window's top, not the view's or the content's: the selected row's share
/// of that device row is fract(s × y) at its bottom edge and 1 − fract(s × y) at its top. A
/// share of 1/2 to the hundredth is a tie, which goes to the upper row (K748, K751): at the top
/// edge to the neighbour, at the bottom to the selected row. A share of 0 or 1 to the hundredth
/// leaves no row cut. At 0.7, where core's `ListWidget::selected_edge_fills` says a tie may go to
/// either row and no row states which, the tie goes to the upper row too, the rule every
/// measured scale shows (K748 below 1, K751 above it): the row is plain either way, as no theme
/// states a tint for a share of 1/2 there.
fn edge_cut(y: f32, scale: f64, edge: RowEdge) -> EdgeCut {
    let at = scale * f64::from(y);
    let row = at.floor();
    let fract = at - row;
    let top = edge == RowEdge::Top;
    let cover = if top { 1.0 - fract } else { fract };
    let hundredths = (cover * HUNDREDTHS).round();
    if hundredths < 1.0 || hundredths > HUNDREDTHS - 1.0 {
        return EdgeCut {
            end: at.round(),
            held: None,
        };
    }
    let half = HUNDREDTHS * 0.5;
    let held = hundredths > half || (hundredths >= half && !top);
    let end = if top == held { row } else { row + 1.0 };
    EdgeCut {
        end,
        held: held.then_some((row, cover as f32)),
    }
}

/// The hundredths a selected row's share of the device row its edge cuts is matched to
/// (`ListWidget::selected_edge_fill`, K747 to K752).
const HUNDREDTHS: f64 = 100.0;

/// How many shapes a body row reserves for its fills ([`Look::row_shapes`]).
const ROW_PIECES: usize = 5;

/// Which of them a selected row's bar is, painted by a painter of its own
/// ([`small_parts::Unfaded`]).
const BAR: usize = 2;

/// The shapes of one piece of a body row's fills, and where they are cut ([`clip_box`]).
type Piece = (Vec<egui::Shape>, Option<egui::Rect>);

/// The room a sorted title's arrow takes before the trailing padding: its box and the gap before
/// it; none for a title not sorted.
fn arrow_room(themed: &Themed, sorted: Option<Sort>) -> f32 {
    if sorted.is_none() {
        return 0.0;
    }
    themed.arrow_size + themed.arrow_gap
}

/// Which way a sorted title's arrow turns, in radians clockwise from pointing down:
/// `list.ascending_arrow_up`'s, else the crate's own, up for an ascending sort.
fn turn_of(r: &ResolvedTheme, sort: Sort) -> f32 {
    let ascending = sort == Sort::Ascending;
    let up = r
        .list
        .ascending_arrow_up
        .map_or(ascending, |up| up == ascending);
    if up { std::f32::consts::PI } else { 0.0 }
}

/// A title's AccessKit node: a column header with its sort, disabled where its cell is.
fn speak_title(response: &egui::Response, text: &str, sorted: Option<Sort>) {
    use egui::accesskit::{Role as Ak, SortDirection};
    let disabled = !response.enabled();
    let _ = response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_role(Ak::ColumnHeader);
        node.set_label(text);
        if disabled {
            node.set_disabled();
        }
        match sorted {
            Some(Sort::Ascending) => node.set_sort_direction(SortDirection::Ascending),
            Some(Sort::Descending) => node.set_sort_direction(SortDirection::Descending),
            None => node.clear_sort_direction(),
        }
    });
}

/// The body of a [`Table`]: its rows, each filled as the theme states ([`Rows::row`]).
pub struct Rows<'l> {
    look: &'l Look,
    /// The body's painter, under the scroll area's clip.
    painter: egui::Painter,
    disabled: bool,
    /// The opacity a disabled row's cells are painted at, and the one they would be enabled.
    faded: (f32, f32),
    /// The table's columns (`TableBody::widths`).
    columns: usize,
    /// What a row of a table without columns answers: an empty place at the body's start.
    no_cell: egui::Response,
    /// The first shape drawn in the body: the line under the header lies before it.
    start: egui::layers::ShapeIdx,
    /// Whether egui_extras draws a line in the gap between two rows: not where the body's
    /// `TableStyle::row_stroke` is empty (`StripLayout::add_row_line`).
    row_lines: bool,
    /// The body's `item_spacing.y`, which egui keeps between a row it scrolls to and the view's
    /// edge, and its `Style::scroll_animation`, as egui_extras scrolls.
    scroll: (f32, egui::style::ScrollAnimation),
    /// The row laid last, its `TableRow::index` and its response's `interact_rect`
    /// ([`Rows::step_row`]).
    above: Cell<Option<(usize, egui::Rect)>>,
}

impl Rows<'_> {
    /// A body row: `add` lays its cells (`TableRow::col`); under them the row's fills, set once
    /// its cells answered: `list.row`'s fill of its state where stated (an alternate row's
    /// `list.row(NONE; alternate)`), else in a striped table the scope's stripe
    /// (`table_stripe_fill`) on the body's second, fourth and following rows (an odd
    /// `TableRow::index`, as Qt's views alternate, with a header or without); then
    /// `list.highlight` of its state, `PRESSED`, `SELECTED` where `selected`, `UNFOCUSED_VIEW` in
    /// a view without the focus ([`Table::focused`]) and `DISABLED` in a disabled one, with its
    /// margin, corners and line; `HOVER` under the pointer in a table that senses clicks, on the
    /// row, which a click selects whole; where the theme states Qt's item view, in a disabled
    /// table too, `HOVER` and `PRESSED` on the cell under the pointer alone,
    /// the rest of the row as at rest, as a table's in Breeze (kde-more.md K275 (1)), on a
    /// selected row too (K478: the cell asked `SELECTED` and `HOVER`; read in a focused view
    /// alone, a view without the focus asks `UNFOCUSED_VIEW` too, not measured); where the
    /// theme states no highlight fill, egui's own hovered or selected row fill; over them, where
    /// the row holds the view's current item and the view holds the focus in an active window,
    /// `list.item_focus` asked with the highlight's flags and `FOCUSED`, `FOCUS_VISIBLE` too where
    /// a key gave the focus, its fill and line round the current cell less its margin, rounded by
    /// its corners (kde-more.md K267: under kde-breeze dark a 1 px #23262a line 2 inside the
    /// cell's sides and 1 inside its top and bottom, on an unselected row alone); no row or cell
    /// of the table carries a leading icon of its own (a cell's contents are the application's),
    /// so the box is the whole cell; the fills cut to the table's rectangle, as egui_extras cuts
    /// its own. Where the theme states Qt's item view, a press on the row focuses it.
    ///
    /// Where the theme states `list.interaction` `QtItemView` (kde-breeze), the current item
    /// (kde-more.md K271, K273), a cell, is the table's, kept from pass to pass whatever the
    /// selection; where it states none, the table has no current item, binds no key, and a
    /// left press chooses its row, egui's own double click reported as one. Under Qt's view: a
    /// press on a cell makes it current, the one the press began on, or the nearest across where
    /// it began between two, with any button, and a right or a middle click without Shift or
    /// Ctrl on an enabled row the application does not show selected reports a click as a left
    /// one, the application selecting the row alone; a right one on a selected row, one of
    /// several too, none, the selection kept (K300, K380), and with Shift or Ctrl none, the
    /// selection kept, the current item moved alone (K1263, which ran views selecting several
    /// rows; one row at a time not measured, alike); a middle press acts as a left
    /// one (K1261), on a selected row among several leaving its release to choose it
    /// ([`Look::chosen_by_release`]), with Shift or Ctrl (not measured) choosing nothing; in a
    /// table that selects columns ([`Table::selection`]) the right and the middle presses choose
    /// nothing (not measured); its own right click kept for a context menu; the view taking
    /// the focus otherwise (a Tab or Shift+Tab into it, a widget of it focused by the program,
    /// the window activated) with none current makes the
    /// first row that is not disabled current, its first cell, unselected (kde-more.md K274 (1),
    /// K275 (2); where the first row is disabled KDE's table makes none current, a defect not
    /// copied: the README's Limits); a press on the view's empty room under its rows, on its
    /// scroll bar, on a header section or the handle between two, or on a disabled row
    /// ([`Rows::disabled_row`]) gives the view the focus and leaves the current item and the
    /// selection as they were, none current where none was, as a row-selecting `QTableWidget`'s
    /// (kde-more.md K271 (1), K273 (2), K274 (3), (6), K276); the keys then act from the current
    /// item, scrolling it into view. Rows replaced ([`Table::rows_key`]) leave none; rows
    /// inserted or removed move it with its row ([`Table::rows_inserted`],
    /// [`Table::rows_removed`]); a press makes its cell current as it goes down, and a key during
    /// the hold moves the current item on, the hold not putting it back, its release still the
    /// pressed row's (not measured). A press on a row scrolls nothing; the double-click interval
    /// (`timings.double_click_ms`) and 100 ms after the press (K503) the body scrolls the least
    /// that shows the
    /// item current then whole, as KDE's views do (kde-more.md K303, K348), so a
    /// pressed row shown in part is shown whole then, and rows inserted in between are followed
    /// to the item's new place, also one wholly out of view. The interval counts from the press,
    /// and a press of any button on a row starts it, with Ctrl or Shift too, on the current row
    /// too, a second press anew (kde-more.md K362, K363). Any key the view receives while it
    /// holds the focus ends it with no scroll at its end, one that changes nothing too (F5, a
    /// lone Shift, a letter), Tab among them, and Escape, which leaves the view the focus, the
    /// current item and the selection, as KDE's view in a window (K381), where egui would
    /// take the focus away; a key's release ends nothing, a modifier let go while another stays
    /// held neither (K444); so does a
    /// scroll of the body in between
    /// that moves it, by a wheel, the scroll bar's handle or groove, the application or a removal's own
    /// scroll, even one put back. The focus leaving the view, a press on the handle that moves
    /// nothing and rows inserted or removed do not end it (K362, K363), nor does a scroll
    /// still moving at the press, egui's smoothing of a wheel's notch or an animated scroll,
    /// until the body stands still or the user scrolls it again by the wheel, a press or a drag
    /// (an application's scroll in that time not told apart); a scroll put back
    /// within one pass is not seen. A press on a disabled row, under the rows or on no row
    /// starts no wait (K362, K363), nor does any press where the theme states no interval;
    /// other intervals than 200, 250, 400, 900 and 1000 ms are not measured (K503, K780). A
    /// key's own scroll comes at once.
    /// While a cell of the body or the view itself holds egui's focus, the table takes these keys
    /// from it, in the order they were pressed, none with Alt held: Down and Up move to the
    /// next row below and above that is not disabled; PageDown and PageUp a page further, as many
    /// rows as the view's height holds whole, floor(viewport / row), from a view scrolled part of
    /// a row too (K472), Ctrl+Home to the first row's first cell and Ctrl+End to the last row's last, each
    /// where that row is disabled to the nearest one short of it that is not (kde-more.md K274
    /// (1), K275 (2)); Home and End to the row's first and last cell, Right and Left to the cell
    /// beside it as the view shows it (from right to left Left to the next column), none of these
    /// four from a disabled current row (K277); Tab and Shift+Tab to the next and the last cell
    /// along the rows, from a row's last cell to the next row's first that is not disabled, and
    /// from the last cell to the first and back, where the view lets the key go on to the next
    /// widget, the current item and the selection kept, if that cell's row is disabled (K271
    /// (5), K275 (2), K277; past two or more disabled rows side by side and at a wrap onto a
    /// disabled last or first row alike, K291); a table
    /// of no rows that holds the focus lets Tab and Shift+Tab go on to the next and the last
    /// widget, as a `QTableWidget` of no rows does (K295; with Ctrl, not measured, alike); and
    /// Space keeps it where it is, each choosing its row. With Ctrl a key
    /// makes the cell it reaches current as without, and its row is turned over: the row
    /// chooses with Ctrl held, which the application deselects where it is the selected row and
    /// selects alone where not, as for a Ctrl+click: Ctrl+Right, Ctrl+Tab, Ctrl+Shift+Tab or
    /// Ctrl+Home inside the selected row deselects it, Ctrl+Down, Ctrl+Up or Ctrl+End onto
    /// another row selects that row, and Ctrl+Left at the row's start changes nothing
    /// (kde-more.md K274 (1), K275 (6), K277), Ctrl with PageDown or PageUp by the same rule
    /// (K290). Shift with another key than Tab acts as the key alone (K282). At an edge a key changes
    /// nothing; with none current every moving key makes the first row that is not disabled
    /// current, its first cell, choosing its row (K271 (6), K277), and Space and Ctrl+Space do
    /// nothing; with every row disabled no row is made current (K275 (4)). A row so chosen
    /// reports a click (`Response::clicked`), as egui's own widgets report Space, a disabled one
    /// none, and the application selects it alone as it selects a clicked row (a row selected
    /// already too, K276 (6)), and turns its selection over where Ctrl is held
    /// ([`Rows::clicked_with_ctrl`]); the body scrolls to the current row only as far as shows it,
    /// the row's edge at the view's as KDE's view stands (kde-more.md K298), where egui would keep
    /// the cells' `item_spacing` between them, and egui's focus goes to the current cell. In a
    /// body that lays the rows in view alone, the row reports the click and its cell takes the
    /// focus in the first pass that lays it, the view holding the focus until then, as it does
    /// where the cell that held it is scrolled out of the rows laid or its rows are replaced. The
    /// last row is [`Table::row_count`]'s, else the last the last pass laid.
    ///
    /// A row given no cell gets one empty cell, as egui_extras answers for a row only
    /// through its cells; in a table without columns it is no row, and answers with an empty
    /// place at the body's start. Reported to AccessKit as a row with its
    /// selection, on the first cell's node, the only one egui_extras lets it reach.
    ///
    /// Under Qt's model the table reads the pass's presses and releases one by one in the
    /// order they came, against each row where it is laid, the gap above a row to the row
    /// before its own, a line two rows share to the lower (not measured): a press on an
    /// enabled row holds that row, which alone is drawn
    /// `PRESSED` until a release of any button or the pointer gone, at its new place where
    /// rows were inserted or reordered (not measured); a release counts as the held row's
    /// click where egui counts a click (its click distance and duration) and it comes over the
    /// row, or off it on no other row where the press left nothing to its release (not
    /// measured). The response answered here reports that click (`Response::clicked`), egui's
    /// long touch on the held row alone, which counts as a right click (`Response::long_touched`,
    /// not measured), the held row taking it where rows changed during the hold, but none where
    /// no row holds the number the touch went down on any more; read it, not a cell's
    /// (`TableRow::col`), whose click
    /// egui tells by the row's number, which rows changed during a hold give to another row.
    /// A press lands on a row only where egui's hit test would give it to the
    /// row: where its rows sense a click (`TableBuilder::sense`; egui_extras' own, the hover,
    /// leaves every press to egui, as before, and no press, on a disabled row, the header, the
    /// scroll bar or under the rows either, gives the view the focus, in a pass that lays no row
    /// too, as the rows it laid last sense; a table that has laid no row yet is taken as
    /// sensing a click, egui_extras keeping its sense to itself) and no widget `add` lays
    /// in its cells that senses a click or a drag lies under it, a text edit or a button keeping
    /// its own press, click and focus; egui's own label (`Ui::label`) senses a click and a drag
    /// where `Style::interaction.selectable_labels` holds, its default, so a press on a label's
    /// text is the label's, not the row's. A release is over the held row anywhere in its room,
    /// on a widget of its cells too, as egui gives a release to the widget pressed. Of several
    /// clicks in one pass whose presses landed on the table's rows, as the pass before laid
    /// them (egui's hit test reads the widgets of the pass before), egui gives the pass's click
    /// to one widget, the last released on, and reads its buttons from the pass as a whole
    /// (`Response::clicked_by`): the row of the last of them alone reports a click, which a left
    /// or a right one choosing it as the left (K300) gives, so that the row the table chose is
    /// the row the application selects; a click whose press landed elsewhere (a widget beside
    /// the table or in a cell, a disabled row, the scroll bar, the room under the rows) is
    /// another widget's and takes nothing from the row's; a right click on a row not selected,
    /// the last on the rows, reports egui's own click, its menu (`Response::secondary_clicked`)
    /// kept, with any other button clicked in the pass besides; a right click before the last
    /// loses its menu; a right click on a
    /// selected row after a click that chose another row in the same pass, and two Ctrl clicks
    /// on two rows, which the application can read only as the last (the first row's
    /// turning over lost), leave the application's selection and the table's choice apart (one
    /// pass of several clicks not measured). A table that keeps its selection itself
    /// ([`Table::selection`]) chooses every click in its order.
    pub fn row(
        &self,
        row: TableRow<'_, '_>,
        selected: bool,
        add: impl FnOnce(&mut TableRow<'_, '_>),
    ) -> egui::Response {
        self.lay(row, selected, self.disabled, add)
    }

    /// A row that cannot be chosen in a view whose others can: [`Rows::row`] with its `list.row`
    /// and `list.highlight` `DISABLED`, `HOVER` too on the cell under the pointer (a press
    /// counting as the hover) where the theme states Qt's item view, elsewhere unchanged under
    /// it as egui's own disabled widgets, never selected, whatever the application holds selected
    /// (kde-more.md K275 (1)); what `add` lays in its cells ([`DisabledRow::col`]) is disabled.
    /// Its response is not enabled and reports no click; a press on it gives an enabled view the
    /// focus and leaves the current item and the selection as they were (K274 (6), K276 (3)).
    /// No key and no taking of the focus makes it current: Down, Up, Tab and Shift+Tab pass over
    /// it, PageDown, PageUp, Ctrl+Home and Ctrl+End stop short of it ([`Rows::row`]), and the
    /// view taking the focus makes the first row that is not disabled current, once a pass has
    /// laid it: a
    /// body that lays the rows in view alone tells the table of no row it has not laid. A
    /// current row disabled later stays current, its cell ringed while the view has the focus
    /// by `list.item_focus` asked with `DISABLED` too (under kde-breeze #222528 dark, #fafcfe
    /// light), and its cell gives the focus to the view's own stop; Space and Ctrl+Space on it
    /// choose nothing, Home, End, Left and Right change nothing, and Down, Up, Tab and the page
    /// keys go on from its place (K275 (5), K277).
    pub fn disabled_row(
        &self,
        row: TableRow<'_, '_>,
        add: impl FnOnce(&mut DisabledRow<'_, '_, '_>),
    ) -> egui::Response {
        let look = self.look;
        let r = look.themed.as_ref().and_then(Themed::theme);
        let text = r.and_then(|r| {
            reads::text_color_of(&r.list.item_label(look.query(WidgetState::DISABLED, false)))
        });
        let mut response = self.lay(row, false, true, |row| {
            add(&mut DisabledRow { row, text, look });
        });
        for flag in [
            Flags::ENABLED,
            Flags::HOVERED,
            Flags::CLICKED,
            Flags::FAKE_PRIMARY_CLICKED,
            Flags::LONG_TOUCHED,
            Flags::DRAG_STARTED,
            Flags::DRAGGED,
            Flags::DRAG_STOPPED,
            Flags::IS_POINTER_BUTTON_DOWN_ON,
        ] {
            response.flags.set(flag, false);
        }
        response
    }

    /// Takes the fade back from the label of a disabled row, `selected` or not, its shapes those
    /// from `first` on: the text in the colour the theme states for the disabled label, where
    /// that is its own ([`fade::own_disabled_label`]), and in a disabled view, whose rows' fills
    /// are dimmed, where it stands on an opaque fill of the row and fades with it as one
    /// ([`fade::on_fill`]). The rest of the row, an image or a text in
    /// another colour, and in a disabled view its fills and the grid's lines, keeps it.
    fn lift_label(&self, first: egui::layers::ShapeIdx, (selected, striped): (bool, bool)) {
        let Some(r) = self.look.themed.as_ref().and_then(Themed::theme) else {
            return;
        };
        let mut state = WidgetState::DISABLED;
        if selected {
            state |= WidgetState::SELECTED;
            if !self.look.rows_focused {
                state |= WidgetState::UNFOCUSED_VIEW;
            }
        }
        let look = self.look;
        let text = |q| r.list.item_label(look.query(q, false));
        let label = fade::own_disabled_label(state, text)
            .map(fade::own)
            .or_else(|| {
                let (alpha, _) = look.fade?;
                let ink = reads::text_color_of(&text(state))?;
                let fill = look.row_fill(r, state, (selected, striped))?;
                fade::on_fill(look.themed.as_ref()?.ground, fill, ink, alpha)
            });
        fade::lift(&self.painter, first, self.faded, label, &[]);
    }

    /// [`Rows::row`], of a disabled view or a `disabled` row of an enabled one.
    fn lay(
        &self,
        mut row: TableRow<'_, '_>,
        selected: bool,
        disabled: bool,
        add: impl FnOnce(&mut TableRow<'_, '_>),
    ) -> egui::Response {
        let slot = self.painter.add(egui::Shape::Noop);
        for _ in 1..ROW_PIECES {
            let _ = self.painter.add(egui::Shape::Noop);
        }
        // drawn in the body, not under the header; none where no line is drawn between rows,
        // where the shape before is the row before's own
        let above = slot
            .0
            .checked_sub(1)
            .filter(|&at| self.row_lines && at >= self.start.0)
            .map(egui::layers::ShapeIdx);
        // the odd rows: the second, the fourth and so on
        let striped = self.look.striped && row.index() & 1 == 1;
        let ctx = self.painter.ctx();
        let layer = self.painter.layer_id();
        let before = ctx.viewport(|v| widgets_on(&v.this_pass.widgets, layer).len());
        // where the table keeps its selection, its own, a disabled row of an enabled view never
        // selected (kde-more.md K275 (1))
        let selected = match self.look.mode {
            Some(mode) => {
                let dead = disabled && !self.disabled;
                let kept = self.look.picked.borrow().set.contains(&row.index());
                mode.rows() && kept && !dead
            }
            None => selected,
        };
        row.set_selected(selected);
        add(&mut row);
        if row.col_index() == 0 {
            // a table of no column has no cell to answer for its rows
            if self.columns == 0 {
                return self.no_cell.clone();
            }
            let _ = row.col(|_| {});
        }
        if disabled {
            self.lift_label(slot, (selected, striped));
        }
        let index = row.index();
        let mut response = row.response();
        let laid = laid_cells(ctx, layer, before, response.id).unwrap_or(response.rect);
        if selected {
            self.look.selected.set(true);
            let first = self.look.shown_row.get().unwrap_or(index);
            self.look.shown_row.set(Some(first));
        }
        speak_row(&response, selected, disabled);
        if self.look.themed.as_ref().and_then(Themed::theme).is_none() {
            return response;
        }
        use egui::PointerButton::{Middle, Primary, Secondary};
        let qt = self.look.qt;
        // under Qt's model the pass's presses, releases and the pointer gone, each read in its
        // order against the row ([`PointerStep`]), egui's flags read only for its long touch; under
        // egui's own, egui's flags: a left press chooses its row, the others nothing, and a
        // press and its release in one pass (a tap, a click on a slow frame), which egui sees
        // as a click with no button held on the row, are a press as well, where the press came
        // first
        let on = if qt {
            self.step_row((index, before), &response, selected, disabled)
        } else {
            let held = !disabled && response.is_pointer_button_down_on();
            let tapped = !disabled
                && press_first(ctx)
                && (response.clicked_by(Primary)
                    || response.clicked_by(Secondary)
                    || response.middle_clicked());
            let button = ctx.input(|i| {
                use egui::PointerButton::{Extra1, Extra2};
                [Primary, Secondary, Middle, Extra1, Extra2]
                    .into_iter()
                    .find(|&button| i.pointer.button_pressed(button))
            });
            let button = button.filter(|_| held || tapped);
            if let Some(button) = button {
                let chose = button == Primary && !self.look.at_release;
                self.look.by_press.set(Some((index, button, chose)));
            }
            if !disabled {
                self.walked_press(index, &mut response, button);
            }
            OnRow {
                held,
                ..OnRow::default()
            }
        };
        let held = on.held;
        let pressed = !on.presses.is_empty();
        // egui tracks a press by the row's number (egui_extras' cell ids), which rows inserted,
        // removed, reordered or replaced during the hold give to another row, and reads a pass's
        // steps as one: under Qt's model a row reports a click only where the table's model
        // counts one on it ([`PointerStep::Release`]), the pressed row at its place after such a change
        // too (not measured), egui's long touch only on the row held
        // a pass of several clicks on the rows (a slow frame) is told the application by the row
        // that holds the last, as egui gives a pass's click to one widget, the last released
        // on, and reads its buttons from the pass as a whole (`Response::clicked_by`): the
        // application and the table end on the same row where the last click chooses (not
        // measured); a click whose press landed on none of the table's rows as the pass before
        // laid them, which egui's hit test reads (another table, a widget beside it or in a
        // cell, a disabled row, the scroll bar, the room under the rows), is another widget's
        let steps = &self.look.pressing.steps;
        let landed = |pos: egui::Pos2| {
            self.look.landed_before.iter().any(|(room, own)| {
                contains_at(ctx, layer, *room, pos)
                    && pos.y < global(ctx, layer, *room).bottom()
                    && !own.iter().any(|&rect| contains_at(ctx, layer, rect, pos))
            })
        };
        let mut on_row = self.look.pressing.pressed_row.is_some();
        let ours = steps
            .iter()
            .enumerate()
            .filter_map(|(place, step)| match *step {
                PointerStep::Press { pos, .. } => {
                    on_row = landed(pos);
                    None
                }
                PointerStep::Release { click: true, .. } => on_row.then_some(place),
                PointerStep::Release { .. } | PointerStep::Gone => None,
            })
            .collect::<Vec<_>>();
        let several = ours.len() > 1;
        let last_click = ours.last().copied();
        let speaks = !several
            || on
                .clicks
                .iter()
                .any(|click| Some(click.place) == last_click);
        if qt && !disabled {
            // egui reads a click's button from the pass (`Response::clicked_by`): none where the
            // pass holds a click of a button the row's clicks are not of, as of another press
            let alone = ctx.input(|i| {
                use egui::PointerButton::{Extra1, Extra2};
                [Primary, Secondary, Middle, Extra1, Extra2]
                    .into_iter()
                    .filter(|&button| i.pointer.button_clicked(button))
                    .all(|button| on.clicks.iter().any(|click| click.button == button))
            });
            response
                .flags
                .set(Flags::CLICKED, speaks && !on.clicks.is_empty() && alone);
            if !held && self.look.pressing.pressed_row != Some(index) {
                response.flags.set(Flags::LONG_TOUCHED, false);
            }
            // egui's long touch of this pass goes to the widget the touch went down on, by its
            // id (`interaction::interact`), the row's number, which rows changed during the
            // hold give to another row: the row held takes it, where egui gave it to a widget
            // of the table's layer; none where no row holds that number any more (not
            // measured)
            let layer = response.layer_id;
            let touched = ctx
                .interaction_snapshot(|s| s.long_touched)
                .is_some_and(|id| {
                    ctx.viewport(|v| {
                        v.prev_pass
                            .widgets
                            .get(id)
                            .is_some_and(|widget| widget.layer_id == layer)
                    })
                });
            if held && touched {
                response.flags.set(Flags::LONG_TOUCHED, true);
            }
            if on
                .clicks
                .iter()
                .any(|click| click.button == Primary && click.second)
            {
                self.look.pressing.doubles.borrow_mut().push(response.id);
            }
        }
        // a right or a middle click on an enabled row the application does not show selected
        // chooses it as a left one, the press having made its cell current, as a table's in KDE
        // (kde-more.md K300, K293's rule; not with Shift or Ctrl, K1263); a right one on a
        // selected row, one of several too, chooses nothing, the selection kept and the row
        // current (K380), a middle one leaves it to its release (K1261); its own click
        // stays, for the application's context menu; not the release of a double click's second
        // press, which chooses nothing (K560); egui's long touch on the row held, its secondary
        // click (`Response::secondary_clicked`), as a plain right one; of several clicks in the
        // pass, the last alone
        let long = qt && !disabled && response.long_touched();
        let other = long
            || on
                .clicks
                .iter()
                .any(|click| matches!(click.button, Secondary | Middle));
        let other_plain = long
            || on.clicks.iter().any(|click| {
                matches!(click.button, Secondary | Middle)
                    && !click.kept
                    && (!several || Some(click.place) == last_click)
            });
        // egui's own double click, of any of the three buttons, where the view runs no Qt model
        if !qt && !disabled {
            let doubled = [Primary, Secondary, Middle]
                .into_iter()
                .find(|&button| response.double_clicked_by(button));
            if let Some(button) = doubled {
                self.look.double_clicked.set(Some((index, button)));
            }
        }
        // not with Shift or Ctrl held (K1263), nor in a column-selecting table, which chooses
        // no row (its right press selects columns, K1276)
        let (ctrl, shift) = ctx.input(|i| (i.modifiers.ctrl, i.modifiers.shift));
        let columns = self.look.mode.is_some_and(Selection::columns);
        let plain = !ctrl && !shift && !columns;
        // the last click on the rows, or the one, a right one on a row not selected, whatever
        // else the pass clicked (a button beside the table): egui's own flag, so
        // that the row's menu stays (`Response::secondary_clicked`), `Response::clicked` holding
        // where the pass holds a left click too, else the stand-in below; any other button
        // clicked in the pass reads as clicked on the row as well (`Response::clicked_by`)
        let last_right = on.clicks.iter().any(|click| {
            Some(click.place) == last_click && click.button == Secondary && !click.kept
        });
        if qt && !disabled && last_right && !selected && plain {
            response.flags.set(Flags::CLICKED, true);
        }
        if qt && !disabled && !selected && other_plain && plain && !response.clicked() {
            response.flags.set(Flags::FAKE_PRIMARY_CLICKED, true);
        }
        // the last of several clicks a left one, of a button the pass holds a click of on another
        // row too or besides, which egui's flag, read from the pass, would tell as another
        // button's as well: told as a left click alone; not a double click's second's (K560)
        let last_left = on.clicks.iter().any(|click| {
            Some(click.place) == last_click
                && click.button == Primary
                && !click.second
                && !click.kept
        });
        if qt && !disabled && several && last_left && !response.clicked() {
            response.flags.set(Flags::FAKE_PRIMARY_CLICKED, true);
        }
        if on.releases.iter().any(|&(_, turns)| !turns) {
            self.look.by_release.set(Some(index));
        }
        // asked only where the cell has it not: egui's `request_focus` puts back the default
        // event filter, which would drop the one that keeps the focus at Escape (K381); a double
        // click's second press and its release leave it on the current item's cell, where a key
        // moved it since the first too (K560), once the body is laid ([`Look::refocus`])
        // a row's latest step in the pass asks only where it is the latest that asks, of the
        // rows of every table, the steps read in their order ([`latest_focus`]); a row with no
        // step of its own (held from an earlier pass, clicked by a key or by egui's long touch)
        // only in a pass of no step
        let own = on
            .presses
            .iter()
            .map(|press| (press.place, press.did.second || press.did.kept))
            .chain(
                on.clicks
                    .iter()
                    .map(|click| (click.place, click.second || click.kept)),
            )
            .max_by_key(|&(place, _)| place);
        if qt
            && (pressed || held || !disabled && (response.clicked() || other))
            && let Some(asked) = own.map_or(steps.is_empty().then_some(false), |(place, _)| {
                latest_focus(ctx, place)
            })
            && (!response.has_focus() || asked)
        {
            let pressing = &self.look.pressing;
            let doubled = own.map_or(pressing.second || pressing.kept, |(_, doubled)| doubled);
            if doubled {
                self.look.refocus.set(true);
            } else {
                response.request_focus();
            }
        }
        if qt && (pressed || held) {
            self.look.row_pressed.set(true);
        }
        // under Qt's model the room a press is tested against (`Rows::step_row`), a disabled row's
        // too, the one measured (kde-more.md K275 (1)); under egui's own egui's hit test, which
        // tells a click too and takes a widget within its `interact_radius` of the pointer
        let hovered = response.sense.interactive()
            && if qt {
                on.over
            } else {
                !disabled && response.contains_pointer()
            };
        let mut state = WidgetState::NONE;
        if disabled {
            state = WidgetState::DISABLED;
        }
        if hovered {
            state = state.union(WidgetState::HOVER);
        }
        if held && !self.look.held_at_rest {
            state = state.union(WidgetState::PRESSED);
            #[cfg(test)]
            self.look.drawn_pressed.borrow_mut().push(index);
        }
        if selected {
            state = state.union(WidgetState::SELECTED);
        }
        // a view without the focus draws its rows from the Inactive group, a hovered one too
        // (kde-more.md K310)
        if !self.look.rows_focused {
            state = state.union(WidgetState::UNFOCUSED_VIEW);
        }
        let dead = disabled && !self.disabled;
        let current_before = self.look.cursor.get().current;
        let top_before = self
            .look
            .cursor
            .get()
            .laid
            .map_or(index, |(first, _)| first);
        let (current, cells) = self.track(index, &response, (before, laid), (&on.presses, dead));
        // each press's and release's choice, in their order, in the cell the press made
        // current, where the table keeps its selection (a middle press as a left one, K1261;
        // one with Shift or Ctrl not measured, egui's own model, where it chooses nothing); a
        // right press without them on a selected row makes it the anchor (K1267)
        let at = self.look.cursor.get().current;
        let at = at.filter(|&(row, _)| row == index).unwrap_or((index, 0));
        // the line a range starts at where none is kept: the current item's before the press,
        // else the one at the view's top left corner (K1266)
        let from = |mode: Selection| {
            let corner = corner_place(&cells, self.painter.clip_rect(), self.look.rtl)
                .map(|place| self.look.column_of(place, cells.len()));
            current_before
                .or_else(|| corner.map(|column| (top_before, column)))
                .map(|cell| mode.line(cell))
        };
        if let Some(mode) = self.look.mode {
            let lines = if mode.columns() {
                cells.len()
            } else {
                self.look.rows_held.1
            };
            for press in &on.presses {
                let held = press.modifiers;
                // the cell this press went down on, nearest it across, as it made it current
                // ([`Rows::track`]): two presses on one row in a pass each at its own
                let off =
                    |rect: &egui::Rect| (rect.x_range().clamp(press.pos.x) - press.pos.x).abs();
                let at = cells
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| off(a).total_cmp(&off(b)))
                    .map_or(at, |(place, _)| {
                        (index, self.look.column_of(place, cells.len()))
                    });
                let act = if press.did.chose && !disabled {
                    Some(select::Act::Chose {
                        at,
                        ctrl: held.ctrl,
                        shift: held.shift,
                        from: from(mode),
                    })
                } else if press.button != Secondary {
                    None
                } else if !held.ctrl && !held.shift && !columns && selected {
                    Some(select::Act::Anchor { at })
                } else if columns {
                    // a right press in a column-selecting table (K1276): one column at a time
                    // the pressed column alone, whatever is held; several, without Shift or
                    // Ctrl, an unselected column alone and a selected one keeping the
                    // selection, with them nothing
                    let alone = select::Act::Chose {
                        at,
                        ctrl: false,
                        shift: false,
                        from: None,
                    };
                    let unselected = !self.look.picked.borrow().set.contains(&at.1);
                    match mode {
                        Selection::Column => Some(alone),
                        Selection::Columns if !held.ctrl && !held.shift && unselected => {
                            Some(alone)
                        }
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some(act) = act {
                    self.look.act(mode, press.place, act, lines);
                }
            }
            for &(place, turns) in &on.releases {
                let act = select::Act::Chose {
                    at,
                    ctrl: turns,
                    shift: false,
                    from: from(mode),
                };
                self.look.act(mode, place, act, lines);
            }
        }
        // the cells of the columns a column-selecting table keeps selected
        let chosen_cells: Vec<egui::Rect> = match self.look.mode {
            Some(mode) if mode.columns() && !dead => {
                let picked = self.look.picked.borrow();
                let count = cells.len();
                (0..count)
                    .filter(|&place| {
                        let column = if self.look.rtl {
                            count.saturating_sub(1).saturating_sub(place)
                        } else {
                            place
                        };
                        picked.set.contains(&column)
                    })
                    .filter_map(|place| cells.get(place).copied())
                    .collect()
            }
            _ => Vec::new(),
        };
        if self.look.reveal.get() == Some(index) {
            self.look.reveal.set(None);
            let view = self.painter.clip_rect();
            // egui's area lays its content at a scroll asked in a pass two passes on
            // ([`UNMADE_PASSES`]); a row taller than the view that egui_extras laid off the
            // view's top is shown from its top in the pass laid again at once, at the offset
            // down that puts its top at the view's top: its place below the content's top
            let half = 0.5 / self.painter.pixels_per_point();
            let off_top = laid.height() > view.height() && (laid.top() - view.top()).abs() >= half;
            let content = self.look.content_top.get().filter(|_| off_top);
            if let Some(content) = content.filter(|_| self.look.reveal_again) {
                self.look.reveal_offset.set(Some(laid.top() - content));
                let ctx = self.painter.ctx();
                ctx.request_discard("a table's row taller than its view, shown from its top");
            }
            let asked = views::scroll_to_row(&response, laid, view, self.scroll);
            if asked && self.look.reveal_at_once {
                let ctx = self.painter.ctx();
                ctx.request_discard("a table's key scrolls to a row it lays");
            }
        }
        // a press on a disabled row of an enabled view gives the view the focus and leaves the
        // current item and the selection as they were, none current where none was (kde-more.md
        // K274 (6), K276 (3))
        self.look.laid_rows.borrow_mut().push((index, dead));
        let dead_pressed = if qt {
            on.dead_pressed
        } else {
            // a disabled cell senses nothing, so egui finds none between two of them
            dead && ctx.rect_contains_pointer(layer, response.interact_rect)
                && ctx.input(|i| i.pointer.any_pressed())
        };
        if dead_pressed {
            self.look.disabled_pressed.set(true);
        }
        // a row a key chose reports a click, as egui's own widgets report Space (kde-more.md
        // K271), a disabled one none, and with Ctrl held where Ctrl was held for the key
        // ([`Rows::clicked_with_ctrl`]): the application selects the row alone, a row selected
        // already too (K276 (6)), and with Ctrl turns its selection over (K274 (1), K275 (6),
        // K277)
        let mut cursor = self.look.cursor.get();
        if let Some((_, ctrl)) = cursor.chosen.filter(|&(row, _)| row == index) {
            cursor.chosen = None;
            self.look.cursor.set(cursor);
            if !disabled {
                response.flags.set(Flags::FAKE_PRIMARY_CLICKED, true);
                self.look.key_clicks.borrow_mut().push((response.id, ctrl));
            }
        }
        // under Qt's model the hover and the press on a row are its cell's under the pointer, the
        // rest of the row as at rest, as a table's in Breeze, in a disabled row too (kde-more.md
        // K217, K275 (1)) and on a selected row (K478: the hovered cell in
        // `Highlight.lighter(110)`, the row's other cells selected); under egui's own the row's,
        // which a click selects whole, as a plain list's row is one item
        let query = |state, alternate| self.look.query(state, alternate);
        let by_cell = qt && self.look.variant == ListVariant::Table;
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let hovered_cell = pointer
            .filter(|_| hovered && by_cell)
            .and_then(|at| nearest_cell(&cells, at.x));
        let row_state = if by_cell {
            state.difference(WidgetState::HOVER | WidgetState::PRESSED)
        } else {
            state
        };
        // the current item of a focused view in an active window, its cell ringed by
        // `list.item_focus` asked with the highlight's flags and `FOCUSED`, and `FOCUS_VISIBLE`
        // where a key gave the focus (kde-more.md K267); with `DISABLED` on a disabled row, never
        // drawn selected (K275 (1), (5)); under [`Walk`]'s models the whole row, which is
        // the item there
        let cell = current.and_then(|_| self.look.current_cell.get());
        let focus = [
            cell.filter(|_| !dead),
            response.has_focus().then_some(response.id),
        ];
        let current = current.map(|cell| if self.look.walk.is_some() { laid } else { cell });
        let current = current.zip(self.look.ring).map(|(cell, by_key)| {
            let mut flags = WidgetState::FOCUSED;
            if by_key {
                flags = flags.union(WidgetState::FOCUS_VISIBLE);
            }
            let under = hovered_cell == Some(cell);
            let mut cell_state = if under { state } else { row_state };
            if chosen_cells.contains(&cell) {
                cell_state = cell_state.union(WidgetState::SELECTED);
            }
            (query(cell_state.union(flags), striped), cell)
        });
        let cell_query = |cell: egui::Rect, state: WidgetState| {
            if chosen_cells.contains(&cell) {
                query(state.union(WidgetState::SELECTED), striped)
            } else {
                query(state, striped)
            }
        };
        let end = ctx.graphics_mut(|graphics| graphics.entry(layer).next_idx());
        let below = self.row_lines.then_some(end);
        // drawn in the table's frame ([`body_shift`]), where the pointer is tested against the
        // cells as egui laid them
        let shift = self.look.shift.get();
        let back = egui::vec2(-shift.x, -shift.y);
        self.look.pending.borrow_mut().push(Pending {
            slot,
            around: (above, below),
            end,
            rect: laid.translate(back),
            query: query(row_state, striped),
            current: current.map(|(q, cell)| (q, cell.translate(back))),
            focus,
            hovered_cell: hovered_cell.map(|cell| (cell_query(cell, state), cell.translate(back))),
            chosen_cells: (
                query(row_state.union(WidgetState::SELECTED), striped),
                chosen_cells
                    .iter()
                    .filter(|&&cell| hovered_cell != Some(cell))
                    .map(|cell| cell.translate(back))
                    .collect(),
            ),
            striped,
            selected,
            // egui's own fill under the pointer is an enabled row's
            hovered: hovered && !disabled,
        });
        response
    }

    /// Whether `response`'s click this pass was made with Ctrl held, which the application turns
    /// the row's selection over by: a key's choice as the key was pressed, which a body that lays
    /// the rows in view alone reports in a later pass, where it lays the row; a press's as the
    /// pass holds it (`Modifiers::ctrl`; WinUI's too, E40), under AppKit's model with Command,
    /// which adds the row (F2I-3.4; `Modifiers::command`). Under GTK's (`GtkListBox`) at
    /// Ctrl+Space in a [`List`](crate::list::List) alone (GN-89.4): Ctrl turns no row over at a
    /// click where one is selected at a time (GN-89.8), and several are the table's to keep
    /// ([`Table::selection`]). Where the theme states none of these models
    /// (`list.interaction`), `false`: egui's own widgets turn nothing over at Ctrl.
    pub fn clicked_with_ctrl(&self, response: &egui::Response) -> bool {
        self.key_click(response).unwrap_or_else(|| {
            let held = response.ctx.input(|i| i.modifiers);
            let walked = self.look.walk.is_some_and(|walk| !walk.gtk());
            self.look.qt && held.ctrl || walked && self.look.adds(held)
        })
    }

    /// Whether `response`'s click this pass is a key's choice ([`Rows::row`]), not a press: an
    /// application that selects several rows, as a `QTableWidget` in `ExtendedSelection`, selects
    /// the row alone on a key's click without Ctrl and leaves the selection as it is on one with
    /// Ctrl (kde-more.md K276 (6)), where a Ctrl+click turns the row's selection over.
    pub fn clicked_by_key(&self, response: &egui::Response) -> bool {
        self.key_click(response).is_some()
    }

    /// Whether `response`'s click this pass is the release of a left double click's second
    /// press, which chooses nothing and turns nothing over (K446, K447, K504; K554): egui
    /// reports it as a click as any other, and an application that
    /// selects at the click passes over it, so that a Ctrl double click on the selected row of a
    /// view that selects one row leaves it deselected, as the first click left it. The first
    /// click's release in the pass of the second press (a slow frame) is not it.
    pub fn clicked_by_double(&self, response: &egui::Response) -> bool {
        response.clicked_by(egui::PointerButton::Primary)
            && self.look.pressing.doubles.borrow().contains(&response.id)
    }

    /// Whether a press of `button` on the enabled row `index`, which the application shows
    /// `selected` or not, chooses it at the press, as a row-selecting `QTableWidget` in
    /// `ExtendedSelection` answers (kde-more.md K300, K380, K446, K447): a right press without
    /// Ctrl or Shift on a row not selected (K1263), none in a table selecting columns (not
    /// measured); a left press, or a middle one without Ctrl or Shift, which acts as the left
    /// (K1261), but one without Ctrl or Shift on a selected row, which
    /// keeps the selection and leaves the row to its release ([`Look::chosen_by_release`]), and,
    /// one row at a time kept by the table ([`Selection::Row`]), a left press with Ctrl alone on
    /// the selected row, which leaves it selected and its release over the row deselects it
    /// (K447); not
    /// a double click's second press of any button on the row, which changes nothing more, a
    /// key's move since the first press kept (K460, K502, K504, K560;
    /// [`views::Presses::double_on`]: the same button, on the same row, less than the
    /// double-click interval after the first and within its double-click distance of it on each
    /// axis, the theme's `timings.double_click_ms` and `double_click_distance_px`, egui's own
    /// rule where it states them not). A double click's second of
    /// any button is told ([`Look::double_clicked`]); a right or a middle one leaves the wait the
    /// first press started running (K552). `held`: the modifiers held for the press; `double`:
    /// whether it is a double click's second, paired with the press before it, which went down
    /// on this row too.
    fn press(
        &self,
        index: usize,
        (button, held): (egui::PointerButton, egui::Modifiers),
        selected: bool,
        double: bool,
    ) -> Pressed {
        use egui::PointerButton::{Middle, Primary, Secondary};
        if double {
            self.look.double_clicked.set(Some((index, button)));
        }
        let plain = !held.ctrl && !held.shift;
        // a column-selecting table's right press chooses no row, its columns chosen where its
        // row is laid (K1276); its middle press is not measured
        let columns = self.look.mode.is_some_and(Selection::columns);
        // the middle button without Shift or Ctrl as the left (K1261); its double click's
        // second as before (K564)
        let as_left = button == Middle && plain && !columns && !double;
        if button != Primary && !as_left {
            // a right press with Shift or Ctrl moves the current item alone (K1263); a middle
            // one with them is not measured, egui's own model choosing nothing
            let chooses = button == Secondary && plain;
            return Pressed {
                chose: !double && !selected && chooses && !columns,
                second: false,
                kept: double,
                waits: None,
            };
        }
        let second = double;
        // one row at a time, kept by the table, a Ctrl press on the selected row deselects it
        // at its release, not at the press (K447)
        let turns =
            button == Primary && held.ctrl && !held.shift && self.look.mode == Some(Selection::Row);
        let to_release = selected && (plain || turns) && !second;
        let (at, touch) = self.painter.ctx().input(|i| {
            let touch = i.any_touches()
                || i.events
                    .iter()
                    .any(|event| matches!(event, egui::Event::Touch { .. }));
            (i.time, touch)
        });
        Pressed {
            chose: !second && !to_release,
            second,
            kept: false,
            waits: to_release.then_some(Waiting {
                row: index,
                turns,
                at,
                touch,
            }),
        }
    }

    /// The pass's steps ([`PointerStep`]) read in their order against the enabled row `index`, or the
    /// `disabled` one, laid with `response`, which the application shows `selected` or not
    /// ([`Cursor`]'s rule), its cells laid from the `before`th widget of the body's layer on,
    /// what was held and left waiting as the pass began read for the row: a step lands on the
    /// row where the row senses a click and the step comes in its rectangle, from its top to
    /// short of its bottom, the gap above it to the row before laid there too (the line between
    /// two rows and the spacing egui_extras keeps, `StripLayout::add`, are the lower row's, so
    /// that the rows' rectangles meet and each point is one row's; not measured), on the row's
    /// layer and with no layer over it there, as `Context::rect_contains_pointer` tests the
    /// pointer, and on no enabled widget the application laid in its cells that senses a click
    /// or a drag, which egui's hit test gives the press to (`hit_test`, the topmost such
    /// widget, a cell's own sense registered under its widgets, `UiBuilder::sense`). Where the
    /// pass's last press lands here, the row tells it to the pairing ([`views::Presses::on`])
    /// and the model's state as that press leaves it; where it is the pass's last step, the
    /// press held and the wait.
    fn step_row(
        &self,
        (index, before): (usize, usize),
        response: &egui::Response,
        selected: bool,
        disabled: bool,
    ) -> OnRow {
        use egui::PointerButton::{Middle, Primary};
        let ctx = &response.ctx;
        let layer = response.layer_id;
        let pressing = &self.look.pressing;
        let mut room = response.interact_rect;
        if let Some((before, rect)) = self.above.replace(Some((index, room)))
            && before.checked_add(1) == Some(index)
            && rect.is_positive()
            && rect.bottom() < room.top()
        {
            room.min.y = rect.bottom();
        }
        let own = ctx.viewport(|v| {
            let added = widgets_on(&v.this_pass.widgets, layer)
                .get(before..)
                .unwrap_or_default();
            let cells = added
                .iter()
                .find(|widget| widget.id == response.id)
                .map(|widget| widget.parent_id);
            added
                .iter()
                .filter(|widget| Some(widget.parent_id) != cells && widget.enabled)
                .filter(|widget| widget.sense.senses_click() || widget.sense.senses_drag())
                .map(|widget| widget.interact_rect)
                .collect::<Vec<_>>()
        });
        // the room, short of its bottom line, which is the next row's
        let in_room = |pos: egui::Pos2| {
            contains_at(ctx, layer, room, pos) && pos.y < global(ctx, layer, room).bottom()
        };
        // a press, where egui's hit test would give it to the row; a disabled row's read only to
        // keep the current item, in a table whose rows sense a click
        let senses = response.sense.senses_click();
        self.look.rows_click.set(Some(senses));
        if senses && !disabled {
            self.look.landing.borrow_mut().push((room, own.clone()));
        }
        let lands = |pos: egui::Pos2| {
            senses && in_room(pos) && !own.iter().any(|&rect| contains_at(ctx, layer, rect, pos))
        };
        let now = ctx.input(|i| i.time);
        let longest = ctx.options(|o| o.input_options.max_click_duration);
        let mut on = OnRow::default();
        let mut held = pressing.pressed_row == Some(index);
        let mut waiting = pressing.release.filter(|waiting| waiting.row == index);
        let (mut second, mut kept) = (pressing.second, pressing.kept);
        let mut selected = selected;
        // whether the last press so far went down on this row: the one before the pass's first
        // as the pass began
        let mut last_here = pressing.prior == Some(index);
        let steps = &pressing.steps;
        let last_press = steps
            .iter()
            .rposition(|step| matches!(step, PointerStep::Press { .. }));
        for (place, step) in steps.iter().enumerate() {
            match *step {
                PointerStep::Press {
                    pos,
                    button,
                    modifiers,
                    paired,
                } => {
                    let here = lands(pos);
                    let double = paired && last_here;
                    last_here = here && !disabled;
                    if !last_here {
                        on.dead_pressed |= here && !self.disabled;
                        held = false;
                        waiting = None;
                        continue;
                    }
                    let did = self.press(index, (button, modifiers), selected, double);
                    held = true;
                    waiting = did.waits;
                    second = did.second;
                    kept = did.kept;
                    if Some(place) == last_press {
                        let mut cursor = self.look.cursor.get();
                        cursor.presses.on(index);
                        cursor.second = did.second;
                        cursor.kept = did.kept;
                        if place.checked_add(1) == Some(steps.len()) {
                            cursor.release = did.waits;
                            cursor.pressed_row = Some(index);
                        }
                        self.look.cursor.set(cursor);
                    }
                    if latest(&pressing.press_by, place) {
                        self.look.by_press.set(Some((index, button, did.chose)));
                    }
                    on.presses.push(RowPress {
                        place,
                        pos,
                        button,
                        modifiers,
                        did,
                    });
                }
                PointerStep::Release { pos, button, click } => {
                    // a left release, or a middle one, the middle press acting as the left
                    // (K1261), over the row, as [`Look::chosen_by_release`] states it; a
                    // touch held past egui's click duration is none; over the row wherever in
                    // its room, a widget of its cells there too, as egui gives the release to
                    // the widget pressed (`interaction::interact`, `PointerEvent::Released`)
                    let over = in_room(pos);
                    let chooses = waiting.filter(|waiting| {
                        let late = waiting.touch && now - waiting.at > longest;
                        !disabled && matches!(button, Primary | Middle) && over && !late
                    });
                    if let Some(waiting) = chooses {
                        on.releases.push((place, waiting.turns));
                        selected = !waiting.turns || !selected;
                    }
                    // the row's click where egui counts one: over the row, or, where the press
                    // left nothing to its release, off it but on no other row, the row above or
                    // below in the body's view across the row's cells (not measured)
                    let room = global(ctx, response.layer_id, room);
                    let view = global(ctx, response.layer_id, self.painter.clip_rect());
                    let rows = self.look.rows_held.1;
                    let up = pos.y < room.top() && index > 0;
                    let down = pos.y >= room.bottom() && index.saturating_add(1) < rows;
                    let other =
                        view.contains(pos) && room.x_range().contains(pos.x) && (up || down);
                    if held && click && (over || waiting.is_none() && !other) {
                        on.clicks.push(RowClick {
                            place,
                            button,
                            second,
                            kept,
                        });
                    }
                    held = false;
                    waiting = None;
                }
                PointerStep::Gone => {
                    held = false;
                    waiting = None;
                }
            }
        }
        on.held = held && !disabled;
        on.over = ctx.input(|i| i.pointer.interact_pos()).is_some_and(in_room);
        on
    }

    /// Where `response`'s click this pass is a key's choice, whether Ctrl was held for the key.
    fn key_click(&self, response: &egui::Response) -> Option<bool> {
        let key_clicks = self.look.key_clicks.borrow();
        key_clicks
            .iter()
            .find(|(id, _)| *id == response.id)
            .map(|&(_, ctrl)| ctrl)
    }

    /// The current item's part of the row `index`, laid with `response` from the `before`th
    /// widget of the body's layer on, its cells' rectangle `laid`: counts the row in what the
    /// body laid ([`Cursor`]); where the pointer went down on it this pass (`presses`), the cell
    /// it went down on becomes current; where the current item lies in the row, egui's focus
    /// goes to its cell where [`Cursor::follow`] asks for it, but in a `dead` row, a disabled
    /// row of an enabled view, and its cell's rectangle is answered; and the rectangles of the
    /// row's cells in their order.
    fn track(
        &self,
        index: usize,
        response: &egui::Response,
        (before, laid): (usize, egui::Rect),
        (presses, dead): (&[RowPress], bool),
    ) -> (Option<egui::Rect>, Vec<egui::Rect>) {
        let ctx = self.painter.ctx();
        let layer = self.painter.layer_id();
        let (cells, parent) = row_cells(ctx, layer, before, response.id);
        let rects = cells.iter().map(|&(_, rect)| rect).collect();
        let mut cursor = self.look.cursor.get();
        cursor.rows = cursor.rows.max(index.saturating_add(1));
        cursor.laid = Some(cursor.laid.map_or((index, index), |(first, last)| {
            (first.min(index), last.max(index))
        }));
        cursor.columns = cursor.columns.max(cells.len());
        // a page is as many rows as the view's height holds whole, floor(viewport / row), from a
        // view scrolled part of a row too (K472: 5 of 166 / 30), whatever of a row the view
        // shows across (kde-more.md K274 (1)): a table wider than its view pages as one that
        // fits it
        let view = self.painter.clip_rect();
        let rounding = egui::emath::GUI_ROUNDING;
        if laid.top() > view.top() - rounding && laid.bottom() < view.bottom() + rounding {
            cursor.whole = Some(cursor.whole.map_or((index, index), |(first, last)| {
                (first.min(index), last.max(index))
            }));
        }
        if laid.height() > 0.0 {
            let fits = ((view.height() + egui::emath::GUI_ROUNDING) / laid.height()).floor();
            cursor.page = cursor.page.max(fits as usize);
        }
        if parent.is_some() {
            cursor.body = parent;
        }
        let count = cells.len();
        // a cell's index in the application's order from its place in the row
        let column = |place: usize| {
            if self.look.rtl {
                count.saturating_sub(1).saturating_sub(place)
            } else {
                place
            }
        };
        let pressing = &self.look.pressing;
        let now = ctx.input(|i| i.time);
        for press in presses {
            let Pressed { second, kept, .. } = press.did;
            // the cell the press began on, or nearest it across, where it began between two
            // cells
            let at = press.pos;
            let off = |rect: &egui::Rect| (rect.x_range().clamp(at.x) - at.x).abs();
            let place = cells
                .iter()
                .enumerate()
                .min_by(|(_, (_, a)), (_, (_, b))| off(a).total_cmp(&off(b)))
                .map(|(place, _)| place);
            // the press makes its cell current in the pass it went down in, not again while it
            // is held: a key during the hold moves the current item on, the hold not putting it
            // back (not measured); a double click's second press of any button leaves the
            // current item where it is, where a key moved it off the row since the first too
            // (K504; K560); of several presses in one pass the last that makes one current
            if let Some(place) = place.filter(|_| !second && !kept)
                && latest(&pressing.current_by, press.place)
            {
                cursor.current = Some((index, column(place)));
                cursor.chosen = None;
                cursor.follow = false;
            }
            // the press starts the wait anew ([`Cursor::wait`]), interval + 100 ms long (K503);
            // a double click's second ends it with no scroll (K465, K501); a right or a middle
            // double click's second leaves the first's running (K552)
            if !kept && latest(&pressing.wait_by, press.place) {
                cursor.wait = self
                    .look
                    .reveal_wait
                    .filter(|_| !second)
                    .map(|wait| views::reveal_at(now, wait));
            }
        }
        let follow = cursor.follow;
        // the current column's cell in every row laid, which places the current item's cell
        // where its row is not laid ([`Look::menu_key_point`])
        if let Some((_, at)) = cursor.current
            && let Some(&(_, cell)) = (0..count)
                .find(|&place| column(place) == at)
                .and_then(|place| cells.get(place))
        {
            let here = (index, laid, cell);
            let anchor = match self.look.menu_anchor.get() {
                Some(anchor) => MenuAnchor {
                    last: here,
                    even: anchor.even
                        && (laid.height() - anchor.first.1.height()).abs()
                            < egui::emath::GUI_ROUNDING,
                    ..anchor
                },
                None => MenuAnchor {
                    first: here,
                    last: here,
                    even: true,
                },
            };
            self.look.menu_anchor.set(Some(anchor));
        }
        let found = cursor.current.and_then(|(row, at)| {
            let place = (0..count).find(|&place| column(place) == at)?;
            cells.get(place).copied().filter(|_| row == index)
        });
        if found.is_some() {
            cursor.follow = false;
        }
        self.look.cursor.set(cursor);
        let Some((cell, rect)) = found else {
            return (None, rects);
        };
        if !dead {
            self.look.current_cell.set(Some(cell));
            // the Menu key on the focused view: its context menu event at the current item's
            // centre, `QRect::center` (K1185, K1218)
            if self.look.focused && self.look.menu_asked(ctx) {
                self.look
                    .menu_key
                    .set(Some(views::qt_centre(rect, view.min)));
            }
        }
        // a disabled row's cell takes no focus: the view's own stop holds it
        // ([`show_themed`]), the keys acting from the row
        if dead {
            self.look.current_dead.set(true);
        } else if follow && !ctx.memory(|m| m.has_focus(cell)) {
            ctx.memory_mut(|m| m.request_focus(cell));
        }
        (Some(rect), rects)
    }
}

/// The place among a row's `cells` of the cell at the left edge of the `view`, where a range
/// with no anchor starts (kde-more.md K1266): the one whose room, widened at its left by the
/// room the row's leading cell keeps from the view's leading edge (the leftmost cell's from
/// the left edge, from right to left (`rtl`) the rightmost's from the right edge), holds that
/// edge; none where no cell does, as where right to left the cells do not reach the view's
/// left edge, which KDE's view leaves no anchor at (K1266).
fn corner_place(cells: &[egui::Rect], view: egui::Rect, rtl: bool) -> Option<usize> {
    let inset = if rtl {
        let right = cells.iter().map(|cell| cell.right()).reduce(f32::max)?;
        view.right() - right
    } else {
        let left = cells.iter().map(|cell| cell.left()).reduce(f32::min)?;
        left - view.left()
    };
    let (inset, edge) = (inset.max(0.0), view.left());
    cells
        .iter()
        .position(|cell| cell.left() - inset - 0.5 <= edge && edge <= cell.right() + 0.5)
}

/// The cell of `cells` across from `x`, or the nearest one across where `x` lies between two.
fn nearest_cell(cells: &[egui::Rect], x: f32) -> Option<egui::Rect> {
    let off = |rect: &egui::Rect| (rect.x_range().clamp(x) - x).abs();
    cells
        .iter()
        .copied()
        .min_by(|a, b| off(a).total_cmp(&off(b)))
}

/// The cells of a row as this pass laid them, in their order: the widgets added on `layer` from
/// the `before`th on that share the parent of `first`, the row's first cell, each its id and
/// rectangle; and that parent, none where `first` is not among them.
fn row_cells(
    ctx: &egui::Context,
    layer: egui::LayerId,
    before: usize,
    first: egui::Id,
) -> (Vec<(egui::Id, egui::Rect)>, Option<egui::Id>) {
    ctx.viewport(|v| {
        let Some(added) = widgets_on(&v.this_pass.widgets, layer).get(before..) else {
            return (Vec::new(), None);
        };
        let Some(parent) = added
            .iter()
            .find(|widget| widget.id == first)
            .map(|widget| widget.parent_id)
        else {
            return (Vec::new(), None);
        };
        let cells = added
            .iter()
            .filter(|widget| widget.parent_id == parent)
            .map(|widget| (widget.id, widget.rect))
            .collect();
        (cells, Some(parent))
    })
}

/// A row [`Rows::disabled_row`] lays the cells of.
pub struct DisabledRow<'r, 'a, 'b> {
    row: &'r mut TableRow<'a, 'b>,
    /// `list.item_label(DISABLED)`'s colour, where stated.
    text: Option<egui::Color32>,
    /// The table's look, which reads from right to left or not and measures the cells.
    look: &'r Look,
}

impl DisabledRow<'_, '_, '_> {
    /// The row's `count` cells, each laid by `add` with its column's index in the application's
    /// order, as [`Look::each_col`] lays them.
    pub fn each_col(&mut self, count: usize, mut add: impl FnMut(&mut Self, usize)) {
        let look = self.look;
        for index in order(look.rtl, count) {
            look.measured(index, || add(self, index));
        }
    }

    /// The next cell, as `TableRow::col`, `add`'s widgets disabled and its text in
    /// `list.item_label(DISABLED)`'s colour, dimmed once: the text in that colour by it alone
    /// where it is not the resting label's; everything else, an image or a text in another
    /// colour, by egui's fade (`Visuals::disabled_alpha`), the cell's own or, in a table in a
    /// disabled `Ui`, that `Ui`'s.
    pub fn col(&mut self, add: impl FnOnce(&mut egui::Ui)) -> (egui::Rect, egui::Response) {
        let text = self.text;
        self.row.col(|ui| {
            if let Some(text) = text {
                let entry = &mut ui.visuals_mut().widgets.noninteractive;
                entry.fg_stroke.color = text;
            }
            if ui.is_enabled() {
                ui.disable();
            }
            add(ui);
        })
    }
}

/// A row's AccessKit node, on the first cell's: a row, selected or not, disabled where the
/// body is.
fn speak_row(response: &egui::Response, selected: bool, disabled: bool) {
    let _ = response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::Row);
        node.set_selected(selected);
        if disabled {
            node.set_disabled();
        }
    });
}
