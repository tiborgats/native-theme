//! A table laid in the layout direction: [`TableSource`], what an
//! application's table answers by its own column indices, and
//! [`TableMirror`], the `TableDelegate` that hands gpui-component's
//! `DataTable` those columns. Right to left the application's first column
//! stands at the right and a column resizes by its left edge, its right edge
//! kept, as a reversed `QHeaderView` lays and resizes its sections
//! (kde-more.md K246).
//! component lays its columns from the left in both directions
//! (`table/state.rs`, `TableState::render_table_header`), so the mirror
//! hands it the application's column `i` as its column `n - 1 - i`, keeps
//! the widths, and draws the resize handles itself.
//!
//! Ported in part from gpui-component 1.0.0, Copyright 2024 - 2026
//! Longbridge <https://longbridge.com>, licensed under the Apache License,
//! Version 2.0 (<http://www.apache.org/licenses/LICENSE-2.0>): the defaults
//! of `TableDelegate` (`table/delegate.rs`), and the resize handles, the fit
//! and the resize of `TableState` (`table/state.rs`,
//! `TableState::resize_handle_band`, `TableState::fit_col` and
//! `TableState::resize_cols`). Changed: the methods are asked by the
//! application's column indices; a handle resizes the column at its right
//! from its left edge, the right edge kept by the scroll offset; a release
//! anywhere ends a resize. Not ported: `TableState::scroll_table_by_col_resizing`,
//! which scrolls by a pixel a move while a resize drags past the table's
//! left edge (its branch for the right edge follows a return on the same
//! test and never runs): a reversed `QHeaderView` scrolls nothing while a
//! section is resized (not measured), and the mirror keeps the resized
//! column's right edge under the scroll offset. Left to right component's
//! handles, with that scroll, stay.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Background, Bounds, Context, Div, DragMoveEvent, Edges,
    ElementId, Entity, EntityId, FocusHandle, Focusable as _, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, ParentElement as _, Pixels, Render, RenderOnce, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::LayoutDirection;
use gpui_component::menu::PopupMenu;
use gpui_component::table::{
    Column, ColumnFixed, ColumnGroup, ColumnSort, DataTable, TableDelegate, TableEvent,
    TableSelection, TableState,
};
use gpui_component::{ActiveTheme as _, Icon, IconName, Sizable as _, Size, h_flex};
use native_theme::WidgetState;

mod appkit;
mod gtk;

pub(super) use appkit::AppKitRoom;
pub(super) use gtk::GnomeRoom;

use super::interaction::Toolkit;
use super::list_select::{reveal_left, selects_at_press};
use super::part_rings::RowFocus;
use super::reveal_wait::RevealWait;
use super::table::{OnDrawn, OnPress};
use super::{
    CurrentAct, CurrentKey, CurrentView, HeaderSection, ItemSelection, KeyMenuPlace, SelectMove,
    SelectPress, SelectionMode, SelectionUnit,
};

/// The context a [`TableSource`] is called with: that of the table its
/// [`TableMirror`] delegates.
pub type TableCx<'a, S> = Context<'a, TableState<TableMirror<S>>>;

/// The width of each half of a column's resize handle, on either side of
/// its edge: component's (`table/state.rs`, `HANDLE_PADDING`).
const HANDLE: Pixels = px(4.);

/// `length` back from an edge: a child placed that far outside its parent.
fn back(length: Pixels) -> Pixels {
    px(-f32::from(length))
}

/// gpui-component's `TableDelegate` (1.0.0, `table/delegate.rs`), asked by
/// the application's own column indices in both layout directions. Every
/// method but the first four has component's default, and
/// [`TableSource::row_disabled`], the connector's own, says no row is
/// disabled.
///
/// `TableDelegate::render_loading` is not among them: its default draws a
/// type component does not export, so a loading table shows component's
/// skeleton.
#[allow(unused_variables)]
pub trait TableSource: Sized + 'static {
    /// The number of columns.
    fn columns_count(&self, cx: &App) -> usize;

    /// The number of rows.
    fn rows_count(&self, cx: &App) -> usize;

    /// Column `col_ix`.
    fn column(&self, col_ix: usize, cx: &App) -> Column;

    /// The content of the cell of row `row_ix` in column `col_ix`.
    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> impl IntoElement;

    /// Whether row `row_ix` is disabled: in a [`super::TablePlace`] the keys
    /// step over it or stop short of it, it is never made current nor
    /// selected by the mirror, and a press anywhere on it gives the table
    /// the focus and changes neither the current cell nor the selection
    /// (kde-more.md K274 (6), K275, K277), under every theme, as
    /// gpui-component's `List` never selects a disabled item; but where the
    /// mirror keeps the selection itself ([`TableSource::selection_mode`]) a
    /// left press on its header makes its first cell current and leaves
    /// nothing selected (K1265). A range or
    /// Select All in a table of several selected rows
    /// (`TableState::multiple`) spans it. Where the application draws its
    /// rows and cells with [`super::TableParts::row`] and
    /// [`super::TableParts::cell`], they draw it as a disabled row
    /// (K275 (1)). It is asked only for a row below
    /// [`TableSource::rows_count`], never for the rows that fill a striped
    /// table's room below the last one.
    fn row_disabled(&self, row_ix: usize, cx: &App) -> bool {
        false
    }

    /// Whether a table that selects cells (`TableState::cell_selectable`)
    /// shows its strip of row headers; component's default, `true`, where
    /// none is said. In a [`super::TablePlace`] the mirror draws the strip
    /// in each row at the side the application's first column stands, right
    /// to left at the right (kde-more.md K246), in the header's fill and
    /// with the header separator's line (K152), and keeps component's own
    /// off (`TableState::row_header`, turned off again where the application
    /// turned it on); outside one the strip is component's, at the left.
    fn row_headers(&self, cx: &App) -> bool {
        true
    }

    /// The size the table is drawn at (`DataTable::with_size`), whose cell
    /// padding a resize handle reaches out by.
    fn size(&self, cx: &App) -> Size {
        Size::default()
    }

    /// Sorts the rows by column `col_ix`.
    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) {
    }

    /// Sorts the rows by several columns, by their keys.
    fn perform_multi_sort(
        &mut self,
        columns: &[(SharedString, ColumnSort)],
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) {
    }

    /// The width of column `col_ix`'s content, for a fit; `None` for none.
    fn fit_column(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> Option<Pixels> {
        None
    }

    /// The header row.
    fn render_header(&mut self, window: &mut Window, cx: &mut TableCx<'_, Self>) -> Stateful<Div> {
        div().id("header")
    }

    /// The rows of column groups above the header, each from the first
    /// column.
    fn group_headers(&self, cx: &App) -> Option<Vec<Vec<ColumnGroup>>> {
        None
    }

    /// A column group's header cell.
    fn render_group_th(
        &mut self,
        label: &SharedString,
        col_span: usize,
        width: Pixels,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        div()
            .w(width)
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(label.clone())
    }

    /// Column `col_ix`'s header background.
    fn th_bg(&self, col_ix: usize, cx: &App) -> Option<Background> {
        None
    }

    /// The content of column `col_ix`'s header cell.
    fn render_th(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        div().w_full().child(self.column(col_ix, cx).name)
    }

    /// Row `row_ix`.
    fn render_tr(
        &mut self,
        row_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> Stateful<Div> {
        div().id(("row", row_ix))
    }

    /// Row `row_ix`'s context menu.
    fn context_menu(
        &mut self,
        row_ix: usize,
        menu: PopupMenu,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> PopupMenu {
        menu
    }

    /// The table's selection mode and what it selects, where a
    /// [`super::TablePlace`] under a theme stating Qt's item views
    /// (`list.interaction` `QtItemView`) is to keep the selection in the
    /// mirror ([`TableMirror::selection`]), as a Qt item view keeps it under
    /// that mode (kde-more.md K1172, K1173, K1182 to K1184, K1258 to K1279);
    /// `None`, the default, for component's own single selection
    /// (`TableState::selection`), which the place follows as it does for a
    /// view selecting one row or cell. There the mirror sets component's
    /// `row_selectable` and `col_selectable` off, and `cell_selectable` on
    /// for [`SelectionUnit::Items`] alone, so that component selects nothing
    /// itself; and draws rows and cells selected by its own selection
    /// through [`super::TableParts::row`] and [`super::TableParts::cell`],
    /// whatever the application passes them. So it does for a table of
    /// [`SelectionUnit::Rows`] under GNOME's lists (`GtkListBox`), by the
    /// rules of GTK's column view ([`super::TablePlace`]), which has one
    /// mode that selects several: `Extended` and `Multi` are both that one,
    /// and `Contiguous` holds one range; and under macOS' (`NsTableView`), by
    /// the rules of a [`super::SelectingList`] there. Elsewhere the table is
    /// component's, which selects as its flags say.
    fn selection_mode(&self, cx: &App) -> Option<(SelectionMode, SelectionUnit)> {
        None
    }

    /// The selection the mirror keeps ([`TableSource::selection_mode`])
    /// changed to `selection`, by a key, a press or the rows changing.
    fn selection_changed(&mut self, selection: &ItemSelection, cx: &mut TableCx<'_, Self>) {}

    /// The Menu key pressed in a [`super::TablePlace`] holding the table,
    /// under a theme stating Qt's item views, while the table has the
    /// focus: where and for which item the application opens its context
    /// menu ([`KeyMenuPlace`]; kde-more.md K1185, K1218 to K1223). Whether it
    /// opened one; else the key goes on to what holds the place. The
    /// default opens none.
    fn menu_key(
        &mut self,
        menu: KeyMenuPlace,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> bool {
        false
    }

    /// The label assistive technology reads for a cell.
    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        None
    }

    /// The label assistive technology reads for a row: its cells' labels
    /// from the first column, joined.
    fn row_label(&self, row_ix: usize, cx: &App) -> Option<SharedString> {
        let mut label = String::new();
        for text in (0..self.columns_count(cx))
            .filter_map(|col_ix| self.cell_label(row_ix, col_ix, cx))
            .filter(|text| !text.is_empty())
        {
            if !label.is_empty() {
                label.push_str(", ");
            }
            label.push_str(&text);
        }
        (!label.is_empty()).then(|| label.into())
    }

    /// Moves column `col_ix` to `to_ix`.
    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) {
    }

    /// What an empty table shows.
    fn render_empty(
        &mut self,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        h_flex()
            .size_full()
            .justify_center()
            .text_color(cx.theme().muted_foreground.opacity(0.6))
            .child(Icon::new(IconName::Inbox).size_12())
            .into_any_element()
    }

    /// Whether the table is loading.
    fn loading(&self, cx: &App) -> bool {
        false
    }

    /// Whether there are more rows to load.
    fn has_more(&self, cx: &App) -> bool {
        false
    }

    /// How many rows from the end loading more starts.
    fn load_more_threshold(&self) -> usize {
        20
    }

    /// Loads more rows.
    fn load_more(&mut self, window: &mut Window, cx: &mut TableCx<'_, Self>) {}

    /// The box after the last column, left to right where no
    /// [`super::TablePlace`] holds the table.
    fn render_last_empty_col(
        &mut self,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) -> impl IntoElement {
        h_flex().w_3().h_full().flex_shrink_0()
    }

    /// The rows in view changed.
    fn visible_rows_changed(
        &mut self,
        visible_range: Range<usize>,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) {
    }

    /// The columns in view changed: as component tells them, among the
    /// columns that scroll, the first of them `0`, in the application's
    /// order; right to left in the frame's effects, once the table is
    /// read.
    fn visible_columns_changed(
        &mut self,
        visible_range: Range<usize>,
        window: &mut Window,
        cx: &mut TableCx<'_, Self>,
    ) {
    }

    /// A cell's text, for copying. The first column's is also the row's for
    /// the letters typed in a table of rows under macOS' rules
    /// ([`super::TablePlace`]), where it is empty [`TableSource::row_label`]
    /// is.
    fn cell_text(&self, row_ix: usize, col_ix: usize, cx: &App) -> String {
        String::new()
    }
}

/// A resize of the mirror's own handles, from its press.
#[derive(Clone, Copy, Debug)]
struct Press {
    /// The application's column it resizes.
    col: usize,
    /// The pointer's x at the press.
    x: Pixels,
    /// The column's width at the press.
    width: Pixels,
    /// Whether a drag has moved it.
    moved: bool,
}

/// What a drag of the mirror's own handles carries: the table and the
/// application's column it resizes.
#[derive(Clone, Copy, Debug)]
struct MirrorResize {
    table: EntityId,
    col: usize,
}

impl Render for MirrorResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// One of the mirror's own resize handles, laid where the table's columns
/// resize (`TableState::col_resizable`), read when it is laid out: the
/// table is not read while it asks its delegate for a header cell. A
/// handle at a cell's right edge is not laid where component shows its sort
/// icon there (`TableState::sortable` and the column's sort,
/// `TableState::render_sort_icon`), which ends the cell: it would stand left
/// of the icon, off the boundary, and the boundary keeps the handle at its
/// right.
struct Band<S: TableSource> {
    table: Entity<TableState<TableMirror<S>>>,
    /// Whether the column shows a sort icon where the table sorts.
    beside_sort: bool,
    band: AnyElement,
}

impl<S: TableSource> RenderOnce for Band<S> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let table = self.table.read(cx);
        if table.col_resizable && !(self.beside_sort && table.sortable) {
            self.band
        } else {
            gpui::Empty.into_any_element()
        }
    }
}

// As the crate's `into_element!` writes it, for a generic widget.
impl<S: TableSource> IntoElement for Band<S> {
    type Element = gpui::ViewElement<Self>;

    #[track_caller]
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

/// The rows of a table's body wholly in its viewport
/// ([`TableMirror::in_view`]).
#[derive(Clone, Copy, Debug)]
struct InView {
    /// The first row wholly in view, by the table's row numbers.
    first: usize,
    /// The row after the last wholly in view.
    end: usize,
    /// How many rows of the body the viewport holds whole from a row's top.
    fit: usize,
    /// How many rows are frozen above the body, always in view.
    frozen: usize,
}

/// Which edge of a header cell a resize handle lies at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HandleEdge {
    /// The cell's left edge: its own column's handle.
    Left,
    /// The cell's right edge: the handle of the column at its right.
    Right,
}

/// The `TableDelegate` that hands component's `DataTable` a
/// [`TableSource`]'s columns in the layout direction
/// (`gpui_base::LayoutDirection::global`, read when the table is made and
/// when the direction changes, [`TableMirror::redirect`]).
///
/// Left to right it passes everything on unchanged, but for the box after
/// the last column, none in a [`super::TablePlace`]. Right to left it shows
/// the application's column `i` as component's column `n - 1 - i`: every
/// method the source answers is asked by the application's index, a column
/// pinned at the start (`ColumnFixed::Left`) stands at the right, and the
/// column groups run from the right. Each column then resizes by its own
/// handle at its left edge, its right edge kept, and a double click on it
/// fits the column as component fits it; component's handles are off.
///
/// component's own calls and events (`TableState::selected_col`,
/// `TableState::selection`, `TableEvent`) carry its laid indices:
/// [`TableMirror::column_at`] and [`TableMirror::follow`] give the
/// application's.
///
/// Held by a [`super::TablePlace`] under a theme stating Qt's item views
/// it keeps the table's current cell apart from its selection
/// ([`TableMirror::current`], [`super::CurrentItem`]), as a Qt table view
/// keeps its current index (kde-more.md K271, K273, K274): the view taking
/// the focus with none makes (0, 0) current, a changed selection makes the
/// chosen cell current, a press on a cell drawn by
/// [`super::TableParts::cell`] makes that cell current, the place's keys
/// move it, and Control with a press on a cell of the selected row, or on
/// the selected cell, unselects it and makes that cell current;
/// [`super::TableParts::cell`] rings it while the view has the focus and it,
/// or in a table that selects rows its row, is unselected. A press on a row
/// [`TableSource::row_disabled`] names gives the view the focus and changes
/// neither the current cell nor the selection. Where the application
/// replaces, inserts, removes or reorders rows, it tells the mirror
/// ([`TableMirror::rows_replaced`], [`TableMirror::rows_inserted`],
/// [`TableMirror::rows_removed`], [`TableMirror::rows_reordered`]).
///
/// Where the source names a selection mode ([`TableSource::selection_mode`])
/// and the place's theme states Qt's item views, the mirror keeps the
/// selection itself ([`TableMirror::selection`], an [`ItemSelection`]):
/// several rows, cells or columns, or none, as a Qt item view keeps them
/// under that mode (kde-more.md K1172, K1173, K1182 to K1184, K1258 to
/// K1279), its anchor and the items kept beside a Shift range moving with
/// their items as rows change; component's own selection, and its
/// `multiple` mode, whose ring round the lead row KDE does not draw
/// (K267), are not used. Presses on cells and on the headers' sections,
/// the keys with Shift and with Control, Space and Ctrl+A change it, and
/// the source hears each change ([`TableSource::selection_changed`]).
pub struct TableMirror<S: TableSource> {
    source: S,
    rtl: bool,
    /// The width of each of the application's columns a resize gave it.
    widths: Vec<Option<Pixels>>,
    /// The single sort last asked, by the application's column.
    sort: Option<(usize, ColumnSort)>,
    press: Option<Press>,
    /// The column a double click fitted, which the drag after it leaves.
    fitted: Option<usize>,
    redirecting: bool,
    /// Whether a [`super::TablePlace`] holds the table.
    placed: Cell<bool>,
    /// The radius of the header's outer top corners, which a bordered
    /// [`super::TablePlace`] holding the table sets.
    corner: Rc<Cell<Option<Pixels>>>,
    /// Whether the table's header was drawn, the scroll to the first
    /// column taken again then where the pinning changed
    /// ([`TableMirror::state`]).
    drawn: bool,
    /// The pinning (`TableState::col_fixed`) the first column was last
    /// chosen under.
    start_pinned: Option<bool>,
    /// The current cell, by the application's column.
    current: Cell<super::CurrentItem>,
    /// The selection the current cell last followed
    /// ([`TableMirror::follow_selection`]).
    followed: Cell<TableSelection>,
    /// The selection component's table has, as of the last time it told that
    /// it changed ([`TableMirror::selected`]) or the mirror moved it with its
    /// row.
    told: Cell<TableSelection>,
    /// Whether a [`super::TablePlace`], which moves the current cell, holds
    /// the table: without one no cell is current.
    held: Cell<bool>,
    /// The [`super::TablePlace`] that holds the table, while it is drawn
    /// ([`TableMirror::stands_in`]).
    standing: Cell<Option<EntityId>>,
    /// Whether component's own strip of row headers was shown
    /// (`TableState::row_header`) before a [`super::TablePlace`] hid it
    /// ([`TableMirror::hide_strip`]).
    row_header: Cell<Option<bool>>,
    /// The table's focus ([`TableMirror::state`]).
    focus: Option<FocusHandle>,
    /// The table's body's scroll ([`TableMirror::state`]), from which a
    /// row's place in the window is read ([`super::table_parts::RowPlace`]).
    body: Option<gpui::UniformListScrollHandle>,
    /// Whether the view had the focus in the active window when its header
    /// was last drawn.
    focused: bool,
    /// Whether the view's focus shows as a key's, for the ring round the row
    /// its keys are at.
    row_focus: RowFocus,
    /// Whether component's own table selected another item since its header
    /// was last drawn ([`TableMirror::selected`]).
    reselected: Cell<bool>,
    /// How many rows the table had when it was last drawn, those its body
    /// was laid out with ([`TableMirror::in_view`]).
    laid: Cell<usize>,
    /// The wait a press on a row started ([`TableMirror::cell_pressed`]).
    wait: RevealWait,
    /// The presses the [`super::TablePlace`] holding the table saw last
    /// ([`TableMirror::pressed`]).
    presses: Cell<Presses>,
    /// The strip of row headers the mirror draws, where a
    /// [`super::TablePlace`] holding a table that selects cells shows one.
    strip: Cell<Option<Strip>>,
    /// Whether the table selects cells ([`TableMirror::select_cells`]).
    cells: Cell<bool>,
    /// Whether a press on a column's header is the mirror's
    /// ([`TableMirror::hear_headers`]).
    headers: Cell<bool>,
    /// The selection mode and the unit of a selection the mirror keeps
    /// itself, set by the [`super::TablePlace`] holding the table
    /// ([`TableSource::selection_mode`]).
    owned: Cell<Option<(SelectionMode, SelectionUnit)>>,
    /// The selection the mirror keeps itself.
    selection: Cell<ItemSelection>,
    /// The application's own flags while the mirror keeps the selection
    /// itself ([`TableMirror::owned_flags`]).
    flags: Cell<Option<Flags>>,
    /// The table's box as its [`super::TablePlace`] last painted it, the
    /// view whose middle the Menu key opens at with no current cell.
    view: Rc<Cell<Option<gpui::Bounds<Pixels>>>>,
    /// Whether the source gave a menu with rows when a row's was last asked
    /// for since [`TableMirror::menu_awaited`].
    menu_given: bool,
    /// What GNOME's rules keep, where the table answers by them.
    rows: gtk::GnomeRows,
    /// What macOS' rules keep, where the table answers by them.
    list_rows: appkit::AppKitRows,
}

/// component's flags of what a table selects, as the application set them.
#[derive(Clone, Copy, Debug)]
struct Flags {
    /// `TableState::row_selectable`.
    rows: bool,
    /// `TableState::col_selectable`.
    columns: bool,
    /// `TableState::cell_selectable`.
    cells: bool,
}

/// The strip of row headers a [`TableMirror`] draws in a
/// [`super::TablePlace`] ([`TableSource::row_headers`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Strip {
    /// The cell padding of the table's size, which widens the strip as it
    /// widens component's.
    pub(super) pad: Edges<Pixels>,
    /// Its fills and its line, where the theme states them
    /// ([`super::TableParts::strip`]).
    pub(super) look: super::table_parts::StripLook,
    /// The table's selection, whose rows' sections are drawn selected.
    pub(super) selection: TableSelection,
}

/// The width of a strip of row headers whose cell padding is `pad`:
/// component's (`TableState::render_row_header_cell`), `w_3` but no
/// narrower than its cell padding and its line, `border_r_1`, which layout
/// keeps whole.
pub(super) fn strip_width(pad: Edges<Pixels>, window: &Window) -> Pixels {
    gpui::rems(0.75)
        .to_pixels(window.rem_size())
        .max(px(f32::from(pad.left) + f32::from(pad.right) + 1.))
}

/// Where a row's cell of the strip of row headers lies in the window, once
/// it was laid out.
type StripPlace = Rc<Cell<Option<Bounds<Pixels>>>>;

/// What a key does in a table's room; whether it took it.
type OnTyped = Rc<dyn Fn(&gpui::KeyDownEvent, &mut Window, &mut App) -> bool>;

/// Hears a key pressed in the window.
type OnStroke = Rc<dyn Fn(&gpui::Keystroke, &mut App)>;

/// What a button let go in a table's room does.
type OnReleased = Rc<dyn Fn(MouseButton, &mut App)>;

/// Which row a [`TableMirror`]'s strip of row headers is drawn in.
#[derive(Clone, Copy)]
enum StripRow {
    /// The header: the corner, filled and with no line.
    Header,
    /// A row of the table's.
    Row(usize),
    /// A row below the last one that fills a striped table's height: room
    /// and no cell, as component draws none there.
    Filler,
}

/// The last press in a [`super::TablePlace`]'s room, on a cell or anywhere
/// else in it, which tells a double click
/// ([`super::current_item::PressSeen`]).
#[derive(Clone, Copy, Default)]
struct Presses {
    /// The last press, on the cell that took it.
    last: Option<super::current_item::PressSeen>,
    /// Whether no cell took the last press yet.
    untaken: bool,
    /// The row a Control press on the chosen row or cell, or the column one
    /// on the chosen column, left to unselect at the release of its button
    /// over it, and the button.
    unselect: Option<(usize, MouseButton)>,
    /// The cell a press lies on that waits for its release to choose it
    /// ([`Toolkit::waits`]), and the press.
    waits: Option<((usize, usize), SelectPress)>,
    /// The cell the last press reached before its content heard it
    /// ([`TableMirror::kept`]).
    reached: Option<(usize, usize)>,
}

/// Whether `key` moves the current cell with Control.
fn moves_by_control(key: CurrentKey) -> bool {
    matches!(
        key,
        CurrentKey::Tab { select: false, .. }
            | CurrentKey::ControlUp
            | CurrentKey::ControlDown
            | CurrentKey::ControlLeft
            | CurrentKey::ControlRight
            | CurrentKey::ControlHome
            | CurrentKey::ControlEnd
            | CurrentKey::ControlPageUp
            | CurrentKey::ControlPageDown
    )
}

impl<S: TableSource> TableMirror<S> {
    /// The mirror of `source` in the current layout direction.
    fn new(source: S, cx: &App) -> Self {
        Self {
            source,
            rtl: LayoutDirection::global(cx).is_rtl(),
            widths: Vec::new(),
            sort: None,
            press: None,
            fitted: None,
            redirecting: false,
            placed: Cell::new(false),
            corner: Rc::default(),
            drawn: false,
            start_pinned: None,
            current: Cell::default(),
            followed: Cell::default(),
            told: Cell::default(),
            held: Cell::new(false),
            standing: Cell::new(None),
            row_header: Cell::new(None),
            focus: None,
            body: None,
            focused: false,
            row_focus: RowFocus::default(),
            reselected: Cell::new(false),
            laid: Cell::new(0),
            wait: RevealWait::default(),
            presses: Cell::new(Presses::default()),
            strip: Cell::new(None),
            cells: Cell::new(false),
            headers: Cell::new(false),
            owned: Cell::new(None),
            selection: Cell::default(),
            flags: Cell::new(None),
            view: Rc::default(),
            menu_given: false,
            rows: gtk::GnomeRows::default(),
            list_rows: appkit::AppKitRows::default(),
        }
    }

    /// The table's state: `TableState::new` over the mirror of `source`,
    /// whose Left and Right stop at the row's ends and Up and Down at the
    /// first and the last row, as Qt's do (kde-more.md K256), where
    /// component's wrap round (`TableState::loop_selection`);
    /// right to left scrolled to the application's first column that is not
    /// pinned. Where the application turns the pinning off once the state
    /// is made (`TableState::col_fixed`) and the source pins a column, the
    /// scroll is taken again after the table is first drawn, so the table
    /// opens at its first column from the frame after. A scroll the
    /// application sets itself before then is kept where it goes through
    /// [`TableMirror::scroll_to_column`]; one through
    /// `TableState::scroll_to_col` is kept where the pinning is the one the
    /// column was chosen under or the source pins no column, and replaced
    /// where the application turned the pinning off.
    pub fn state(source: S, window: &mut Window, cx: &mut TableCx<'_, S>) -> TableState<Self> {
        let mirror = Self::new(source, cx);
        let mut state = TableState::new(mirror, window, cx).loop_selection(false);
        Self::scroll_to_start(&mut state, cx);
        let focus = state.focus_handle(cx);
        state.delegate_mut().focus = Some(focus);
        state.delegate_mut().body = Some(state.vertical_scroll_handle.clone());
        cx.observe_window_activation(window, |table, window, cx| {
            if super::gives_back_by_no_key(window, cx) {
                Self::focus_cleared(table, cx);
            }
        })
        .detach();
        // The mirror cannot ask the table while it is drawn, and no
        // `TablePlace` need hold it to tell.
        cx.observe_self(|table, _| Self::selected(table)).detach();
        state
    }

    /// Records the selection of component's own `table`, which the rows and
    /// cells of a table whose current cell no [`super::TablePlace`] moves are
    /// drawn by ([`TableMirror::drawn_selection`]); another one than before is
    /// by a key or a press of component's, or by the application.
    fn selected(table: &TableState<Self>) {
        let selection = table.selection();
        let mirror = table.delegate();
        if mirror.told.replace(selection) != selection && !mirror.held.get() {
            mirror.reselected.set(true);
        }
    }

    /// The selection the rows and cells are drawn by: the one the current
    /// cell follows where a [`super::TablePlace`] moves one, else that of
    /// component's table.
    fn drawn_selection(&self) -> TableSelection {
        if self.held.get() {
            self.followed.get()
        } else {
            self.told.get()
        }
    }

    /// The focus of `table` shows as no key's from now on
    /// ([`RowFocus::cleared`]).
    fn focus_cleared(table: &mut TableState<Self>, cx: &mut TableCx<'_, S>) {
        if table.delegate_mut().row_focus.cleared() {
            cx.notify();
        }
    }

    /// A key has been answered, the current cell `before` it: where it moved
    /// that, the focus shows as a key's ([`RowFocus`]).
    fn key_moved(table: &mut TableState<Self>, before: Option<(usize, usize)>) {
        let mirror = table.delegate_mut();
        if mirror.current.get().get() != before {
            mirror.row_focus.moved(true);
        }
    }

    /// The table's current cell, by the application's column.
    pub fn current(&self) -> super::CurrentItem {
        self.current.get()
    }

    /// Tells `table`'s mirror the application replaced the rows: no cell is
    /// current and nothing is selected, and no cell is made current until a
    /// key or the focus coming back, which makes the first enabled row's
    /// first cell current, unselected, and scrolls nothing; the body keeps
    /// its scroll, as far as the rows left allow (kde-more.md K273 (5), K286,
    /// K355).
    pub fn rows_replaced(table: &mut TableState<Self>, cx: &mut TableCx<'_, S>) {
        Self::rows_changed(table);
        let mirror = table.delegate();
        mirror.with_current(super::CurrentItem::replaced);
        mirror.followed.set(TableSelection::None);
        mirror.told.set(TableSelection::None);
        let before = mirror.selection();
        mirror.change_selection(ItemSelection::replaced);
        Self::selection_told(table, &before, cx);
        if table.selection() != TableSelection::None {
            table.clear_selection(cx);
        }
    }

    /// The selection mode and the unit of the selection the mirror keeps
    /// itself, where the [`super::TablePlace`] holding the table keeps it
    /// there ([`TableSource::selection_mode`]).
    pub fn selection_mode(&self) -> Option<(SelectionMode, SelectionUnit)> {
        self.owned.get()
    }

    /// The selection the mirror keeps itself
    /// ([`TableSource::selection_mode`]); while a theme states no Qt item
    /// view, whose table selects as component's, the one it last kept.
    pub fn selection(&self) -> ItemSelection {
        self.change_selection(|selection| selection.clone())
    }

    /// Changes the selection the mirror keeps itself by `change`, as the
    /// application sets it ([`ItemSelection::select_alone`],
    /// [`ItemSelection::clear`]), in the source's mode, before the table is
    /// first drawn too: the source is told where it changed
    /// ([`TableSource::selection_changed`]) and the table redrawn. The
    /// current cell stays where it is.
    pub fn set_selection(
        table: &mut TableState<Self>,
        change: impl FnOnce(&mut ItemSelection),
        cx: &mut TableCx<'_, S>,
    ) {
        let mirror = table.delegate();
        if let Some((mode, unit)) = mirror.source.selection_mode(cx) {
            mirror.change_selection(|selection| selection.set_mode(mode, unit));
        }
        let before = mirror.selection();
        mirror.change_selection(change);
        Self::selection_told(table, &before, cx);
    }

    /// The mirror's own selection changed by `change`.
    fn change_selection<T>(&self, change: impl FnOnce(&mut ItemSelection) -> T) -> T {
        let mut selection = self.selection.take();
        let out = change(&mut selection);
        self.selection.set(selection);
        out
    }

    /// Where the mirror's own selection selects other items than `before`,
    /// tells the source ([`TableSource::selection_changed`]) and redraws the
    /// table.
    fn selection_told(
        table: &mut TableState<Self>,
        before: &ItemSelection,
        cx: &mut TableCx<'_, S>,
    ) {
        let now = table.delegate().selection();
        if !now.units().eq(before.units()) {
            table.delegate_mut().source.selection_changed(&now, cx);
            cx.notify();
        }
    }

    /// Whether the mirror keeps the selection itself, in `owned`'s mode and
    /// by its unit; a change of either drops the selection.
    pub(super) fn own(&self, owned: Option<(SelectionMode, SelectionUnit)>) {
        self.owned.set(owned);
        if let Some((mode, unit)) = owned {
            self.change_selection(|selection| selection.set_mode(mode, unit));
        }
    }

    /// Where the mirror keeps the selection itself, component's flags set so
    /// that it selects nothing itself, `cell_selectable` on for
    /// [`SelectionUnit::Items`] alone (its strip of row headers then shown,
    /// [`TableSource::row_headers`]), and a selection of its own cleared;
    /// where it keeps it no more, as once the theme states no Qt item view,
    /// the application's own flags back.
    pub(super) fn owned_flags(table: &mut TableState<Self>, cx: &mut TableCx<'_, S>) {
        let mirror = table.delegate();
        let flags = mirror.flags.get();
        let Some((_, unit)) = mirror.owned.get() else {
            if let Some(flags) = flags {
                mirror.flags.set(None);
                table.row_selectable = flags.rows;
                table.col_selectable = flags.columns;
                table.cell_selectable = flags.cells;
            }
            return;
        };
        if flags.is_none() {
            mirror.flags.set(Some(Flags {
                rows: table.row_selectable,
                columns: table.col_selectable,
                cells: table.cell_selectable,
            }));
        }
        table.row_selectable = false;
        table.col_selectable = false;
        table.cell_selectable = unit == SelectionUnit::Items;
        if table.selection() != TableSelection::None {
            table.clear_selection(cx);
        }
    }

    /// Whether `table` selects cells in the frame that is being drawn: the
    /// flag [`TableMirror::owned_flags`] is about to set.
    pub(super) fn cells_drawn(table: &TableState<Self>) -> bool {
        let mirror = table.delegate();
        match (mirror.owned.get(), mirror.flags.get()) {
            (Some((_, unit)), _) => unit == SelectionUnit::Items,
            (None, Some(flags)) => flags.cells,
            (None, None) => table.cell_selectable,
        }
    }

    /// Whether a press on a column's header of `table`, as its
    /// [`super::TablePlace`] is about to draw it, is the mirror's
    /// ([`TableMirror::header_pressed`]): where it keeps the selection
    /// itself, and in a table that selects nothing (kde-more.md K1184); in
    /// any other it is component's.
    pub(super) fn hear_headers(table: &TableState<Self>) {
        let mirror = table.delegate();
        let nothing = match mirror.flags.get() {
            Some(flags) => !(flags.rows || flags.columns || flags.cells),
            None => Self::selects(table).is_none(),
        };
        mirror.headers.set(mirror.owned.get().is_some() || nothing);
    }

    /// What `table` selects where component keeps its selection, by its
    /// flags: cells where it may, else rows, else columns; `None` for
    /// nothing.
    fn selects(table: &TableState<Self>) -> Option<SelectionUnit> {
        if table.cell_selectable {
            Some(SelectionUnit::Items)
        } else if table.row_selectable {
            Some(SelectionUnit::Rows)
        } else if table.col_selectable {
            Some(SelectionUnit::Columns)
        } else {
            None
        }
    }

    /// Where the [`super::TablePlace`] holding the table records the table's
    /// box as it paints it.
    pub(super) fn view(&self) -> Rc<Cell<Option<gpui::Bounds<Pixels>>>> {
        self.view.clone()
    }

    /// A right press is about to ask for a row's menu
    /// ([`TableMirror::menu_given`]).
    pub(super) fn menu_awaited(&mut self) {
        self.menu_given = false;
    }

    /// Whether the source gave a menu with rows since
    /// [`TableMirror::menu_awaited`].
    pub(super) fn menu_given(&self) -> bool {
        self.menu_given
    }

    /// Row `row`'s being disabled, for [`ItemSelection`]'s methods.
    fn disabled<'a>(&'a self, cx: &'a App) -> impl Fn(usize) -> bool + 'a {
        move |row| self.source.row_disabled(row, cx)
    }

    /// The current cell changed by `change`.
    fn with_current<T>(&self, change: impl FnOnce(&mut super::CurrentItem) -> T) -> T {
        let mut current = self.current.get();
        let out = change(&mut current);
        self.current.set(current);
        out
    }

    /// A press `event` in the [`super::TablePlace`] holding the table
    /// ([`super::CurrentItem::pressed`]), before a cell takes it: it pairs
    /// with the press before it anywhere in the table or not
    /// ([`super::current_item::PressSeen::new`]), which then tells whether
    /// a press on a cell makes a double click ([`TableMirror::cell_pressed`]).
    /// A press before it whose release lay over no cell is over.
    pub(super) fn pressed(&self, event: &gpui::MouseDownEvent, cx: &App) {
        self.with_current(super::CurrentItem::pressed);
        self.change_selection(ItemSelection::press_starts);
        let last = self.presses.get().last;
        self.presses.set(Presses {
            last: Some(super::current_item::PressSeen::new(
                cx.background_executor().now(),
                event.position,
                event.button,
                last,
                &Self::timings(cx),
            )),
            untaken: true,
            unselect: None,
            waits: None,
            reached: None,
        });
    }

    /// After a press reached a cell of an enabled row ([`Presses::reached`]):
    /// where no cell took it, its content kept it, and the cell becomes
    /// current and is selected, its row in a table that selects rows, the
    /// focus left as the content put it, no wait started and no double
    /// click told, as KDE's view makes a widget's cell current on a click
    /// on the widget while the view sees no press (K731).
    fn kept(table: &mut TableState<Self>, cx: &mut TableCx<'_, S>) {
        let mirror = table.delegate();
        let mut presses = mirror.presses.get();
        let reached = presses.reached.take();
        let kept = std::mem::replace(&mut presses.untaken, false);
        if kept {
            presses.last = None;
        }
        mirror.presses.set(presses);
        // GNOME's and macOS' row under a widget's press is not measured.
        let measured = !(mirror.gnome() || mirror.appkit());
        let Some((row, col)) = reached.filter(|_| kept && measured) else {
            return;
        };
        if mirror.source.row_disabled(row, cx)
            || (table.cell_selectable && !mirror.source.column(col, cx).selectable)
        {
            return;
        }
        if mirror.owned.get().is_some() {
            // As a plain press on the cell.
            let before_current = mirror.current.get().get();
            mirror.with_current(|current| current.chosen(row, col));
            let before = mirror.selection();
            let press = SelectPress {
                button: MouseButton::Left,
                shift: false,
                control: false,
            };
            mirror.change_selection(|selection| {
                let disabled = mirror.disabled(cx);
                selection.pressed((row, col), press, before_current, &|| None, &disabled);
            });
            Self::selection_told(table, &before, cx);
            return;
        }
        mirror.with_current(|current| current.chosen(row, col));
        Self::choose_unit(table, row, col, cx);
    }

    /// A release `event` over the cell at `row` and `col` (the
    /// application's): where it is the release of a Control press on the
    /// chosen row or cell of that row, or on the chosen column of that
    /// column, it unselects it, the cell left
    /// current ([`TableMirror::cell_pressed`]); where the mirror keeps the
    /// selection itself, it ends the press there
    /// ([`ItemSelection::released`]). A press that waited for it over the
    /// same row, or cell or column where the table selects those, chooses
    /// it first.
    fn cell_released(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        event: &gpui::MouseUpEvent,
        window: &Window,
        cx: &mut TableCx<'_, S>,
    ) {
        let mut presses = table.delegate().presses.get();
        let waited = presses.waits.take();
        table.delegate().presses.set(presses);
        let unit = Self::selects(table);
        let same = |at: (usize, usize)| match unit {
            Some(SelectionUnit::Items) => at == (row, col),
            Some(SelectionUnit::Columns) => at.1 == col,
            Some(SelectionUnit::Rows) | None => at.0 == row,
        };
        if let Some((at, press)) =
            waited.filter(|&(at, press)| press.button == event.button && same(at))
            && !table.delegate().source.row_disabled(row, cx)
        {
            Self::cell_chosen(table, at, press, window, cx);
        }
        let mirror = table.delegate();
        if mirror.owned.get().is_some() {
            let before = mirror.selection();
            mirror.change_selection(|selection| selection.released((row, col), event.button));
            Self::selection_told(table, &before, cx);
            return;
        }
        let mut presses = mirror.presses.get();
        let unselect = presses.unselect.take();
        mirror.presses.set(presses);
        let over = if Self::selects(table) == Some(SelectionUnit::Columns) {
            col
        } else {
            row
        };
        if unselect == Some((over, event.button)) {
            table.clear_selection(cx);
        }
    }

    /// Whether `at` lies on the strip component lays the body's vertical
    /// scroll bar in, over the rows' far end, `Scrollbar::width()` wide at
    /// the body's right (`TableState::render_vertical_scrollbar`), where the
    /// body has rows to scroll, or on the one it lays the sideways bar in,
    /// as high at the table's bottom, where the columns are wider than the
    /// table: a press there is the bar's.
    fn on_the_bar(table: &TableState<Self>, at: gpui::Point<Pixels>) -> bool {
        let Ok(scroll) = table.vertical_scroll_handle.0.try_borrow() else {
            return false;
        };
        let body = scroll.base_handle.bounds();
        let width = f32::from(gpui_base::Scrollbar::width());
        let right = f32::from(body.right());
        let down = scroll.base_handle.max_offset().y > px(0.)
            && (right - width..right).contains(&f32::from(at.x))
            && (body.top()..body.bottom()).contains(&at.y);
        // The sideways bar, laid over the table's bottom, the body's, as
        // wide as the columns that scroll sideways
        // (`TableState::render_horizontal_scrollbar`), where they are wider
        // than the table.
        let side = &table.horizontal_scroll_handle;
        let wide = side.bounds();
        let bottom = f32::from(body.bottom());
        let across = side.max_offset().x > px(0.)
            && (bottom - width..bottom).contains(&f32::from(at.y))
            && (wide.left()..wide.right()).contains(&at.x);
        down || across
    }

    /// The table's scroll offsets, sideways and its body's.
    fn offsets(table: &TableState<Self>) -> Option<gpui::Point<Pixels>> {
        let down = table
            .vertical_scroll_handle
            .0
            .try_borrow()
            .ok()?
            .base_handle
            .offset()
            .y;
        Some(gpui::point(table.horizontal_scroll_handle.offset().x, down))
    }

    /// Starts the wait after a press on a row, `held` ago, anew under
    /// `toolkit`'s rules ([`reveal_left`]), at whose end the current cell is
    /// scrolled into view ([`TableMirror::wait_ended`]); none where the theme
    /// states none.
    fn start_wait(
        table: &mut TableState<Self>,
        toolkit: Toolkit,
        held: Duration,
        cx: &mut TableCx<'_, S>,
    ) {
        let Some(length) = reveal_left(toolkit, held, cx) else {
            table.delegate_mut().wait.end();
            return;
        };
        let at = Self::offsets(table);
        let which = table.delegate_mut().wait.begin(toolkit, at);
        cx.spawn(async move |table, cx| {
            cx.background_executor().timer(length).await;
            // An error is a table gone, and its wait with it.
            let _ = table.update(cx, |table, cx| Self::wait_ended(table, which, cx));
        })
        .detach();
    }

    /// The theme's timings, none stated where no theme is set.
    fn timings(cx: &App) -> native_theme::UiTimings {
        use crate::ActiveNativeTheme as _;
        cx.native_theme()
            .and_then(|theme| theme.resolved(cx))
            .map(|r| r.timings)
            .unwrap_or_default()
    }

    /// The end of the wait `which` a press started: the least whole rows that
    /// show the cell then current, its column too, nothing where it is in view
    /// or none is current (kde-more.md K348, K303, K362); under macOS' rules
    /// its row alone (macos-rows.md MAC-48.1).
    fn wait_ended(table: &mut TableState<Self>, which: u64, cx: &mut TableCx<'_, S>) {
        if !table.delegate_mut().wait.over(which) {
            return;
        }
        let Some((row, col)) = table.delegate().current.get().get() else {
            return;
        };
        if !table.delegate().appkit() {
            let laid = table.delegate().column_at(col, cx);
            table.scroll_to_col(laid, cx);
        }
        Self::reveal(table, row, cx);
        cx.notify();
    }

    /// A key the table received with the focus, one that changes nothing
    /// too: it ends the wait a press started, with nothing scrolled at its
    /// end (kde-more.md K362, K363). A Tab or Shift+Tab that takes the
    /// focus out of the table is the window's, not the table's, and ends
    /// nothing; one the table keeps, Ctrl+Tab too, is the table's.
    pub(super) fn key_received(table: &mut TableState<Self>) {
        table.delegate_mut().wait.end();
    }

    /// A change of the rows: the wait a press started goes on, and the
    /// scroll the change makes (the removal's own, the rows' new end) is
    /// taken as where the next frame stands (kde-more.md K362: rows
    /// inserted or removed during the wait do not end it); macOS' ends
    /// ([`RevealWait::rows_changed`]), and the letters typed are over.
    fn rows_changed(table: &mut TableState<Self>) {
        table.delegate().gnome_rows_changed();
        table.delegate().forget_letters();
        // Nor does a press that waits for its release.
        let mut presses = table.delegate().presses.get();
        presses.waits = None;
        table.delegate().presses.set(presses);
        table.delegate_mut().wait.rows_changed();
    }

    /// The table drawn at `scale`, its [`super::TablePlace`] painted: a
    /// scroll since the wait last saw it drawn ends the wait with no scroll
    /// at its end ([`RevealWait::drawn`]).
    pub(super) fn drawn_scrolled(table: &mut TableState<Self>, scale: f32) {
        let now = Self::offsets(table);
        table.delegate_mut().wait.drawn(now, scale);
    }

    /// Tells `table`'s mirror the application inserted `count` rows at
    /// `row`, in the same update as it changed its rows: rows inserted not
    /// below the current cell's row move it, and the selected row or cell
    /// at or after `row`, with its item (kde-more.md K275 (7)). The moved
    /// selection is set by `TableState::set_selection`, which tells
    /// `TableEvent::SelectRow` or `TableEvent::SelectCell` with its new row.
    pub fn rows_inserted(
        table: &mut TableState<Self>,
        row: usize,
        count: usize,
        cx: &mut TableCx<'_, S>,
    ) {
        Self::rows_changed(table);
        let mirror = table.delegate();
        mirror.with_current(|current| current.inserted(row, count));
        let before = mirror.selection();
        mirror.change_selection(|selection| selection.inserted(row, count));
        Self::selection_told(table, &before, cx);
        Self::move_selection(
            table,
            |at| {
                Some(if at >= row {
                    at.saturating_add(count)
                } else {
                    at
                })
            },
            cx,
        );
    }

    /// Tells `table`'s mirror the application reordered its rows, by a sort
    /// or a move, in the same update as it changed them: `to` holds each
    /// row's new place at its old one, a row past its end keeping its
    /// place. The current cell moves with its item, the column kept, and
    /// the selected row or cell with its item too, selected or unselected
    /// as before; the body does not scroll (kde-more.md K289;
    /// [`super::CurrentItem::reordered`]). The moved selection is set as
    /// [`TableMirror::rows_inserted`] sets it.
    pub fn rows_reordered(table: &mut TableState<Self>, to: &[usize], cx: &mut TableCx<'_, S>) {
        Self::rows_changed(table);
        let mirror = table.delegate();
        mirror.with_current(|current| current.reordered(to));
        let before = mirror.selection();
        mirror.change_selection(|selection| selection.reordered(to));
        Self::selection_told(table, &before, cx);
        Self::move_selection(table, |at| Some(to.get(at).copied().unwrap_or(at)), cx);
    }

    /// Tells `table`'s mirror the application removed `count` rows from
    /// `row` on, in the same update as it changed its rows: rows removed
    /// before the current cell's row move it up with its item, and the
    /// selected row or cell after them too, as [`TableMirror::rows_inserted`]
    /// moves it; a selected row removed is selected no more. The current
    /// cell's own row removed, the row made current in its place is chosen
    /// ([`super::CurrentItem::removed_skipping`]), selected, in the same
    /// column, and the body scrolls the least whole rows that show wholly
    /// the place that row itself held before the removal (the first row
    /// after the removed rows, or the row before them where none follows),
    /// none where that place is wholly in view, then as far as the rows
    /// left allow, as KDE's views do (kde-more.md K275 (7), K285, K297,
    /// K298, K354). The new current row then stands as many rows above that
    /// place as were removed before it: it can lie out of view above, by
    /// one row for one removed above the view, by n for n, and also where
    /// the current row lay below the view and at least as many rows were
    /// removed before it as the view shows whole. Two differences, gpui's
    /// list's (limits.md): at the end it stands the last row at the view's
    /// bottom, where KDE's view stops at the rows left less the whole rows
    /// it shows; and in a view the wheel left at part of a row, a place
    /// below the view is brought to a whole row's top, where KDE's
    /// per-pixel view scrolls the least pixels (K354's table at rows 30
    /// high, from 124: 150 for KDE's 134).
    ///
    /// Where the mirror keeps the selection itself
    /// ([`TableSource::selection_mode`]), the removed items leave it, and
    /// under the modes that select several the current row's removal makes
    /// the row above the removed rows current instead, in the same column
    /// (the row after them where none is above, or it is disabled), the
    /// selection otherwise kept and the anchor moved to the new current row
    /// (kde-more.md K1278); the body then scrolls the least whole rows that
    /// show that row (not measured there).
    pub fn rows_removed(
        table: &mut TableState<Self>,
        row: usize,
        count: usize,
        cx: &mut TableCx<'_, S>,
    ) {
        Self::rows_changed(table);
        let mirror = table.delegate();
        let rows = mirror.source.rows_count(cx);
        let source = &mirror.source;
        let act = mirror.with_current(|current| {
            current.removed_skipping(row, count, rows, |row| source.row_disabled(row, cx))
        });
        if let Some((mode, unit)) = table.delegate().owned.get() {
            Self::owned_removed(table, (row, count), act, (mode, unit), cx);
            return;
        }
        let end = row.saturating_add(count);
        let moved = |at: usize| {
            if at < row {
                Some(at)
            } else {
                at.checked_sub(count).filter(|_| at >= end)
            }
        };
        match act {
            CurrentAct::Select(now, col) => {
                let mirror = table.delegate();
                mirror
                    .followed
                    .set(Self::moved(mirror.followed.get(), moved));
                let was = if now >= row {
                    now.saturating_add(count)
                } else {
                    now
                };
                // A column stays as it was, as in `TableMirror::owned_removed`.
                if Self::selects(table) != Some(SelectionUnit::Columns) {
                    Self::choose(table, now, col, cx);
                }
                // The body as last laid out: the place the row held, clamped
                // by gpui's list to the rows left.
                Self::reveal(table, was, cx);
            }
            _ => Self::move_selection(table, moved, cx),
        }
    }

    /// [`TableMirror::rows_removed`] where the mirror keeps the selection
    /// itself, in `mode` by `unit`, the current cell's act `act`: the
    /// removed items leave the selection, the anchor and the items kept
    /// beside a Shift range, the others move up with their items. The
    /// current cell's own row removed, under `Extended`, `Multi` and
    /// `Contiguous` the row above the removed rows becomes current, in the
    /// same column, the selection kept, that row unselected where it was,
    /// and the anchor at it, the items still selected kept beside a later
    /// Shift range (kde-more.md K1278); where no row is above, the row after
    /// them (K1278), and where the row above is disabled (not measured) the
    /// row [`super::CurrentItem::removed_skipping`] chooses; under `Single`
    /// the row
    /// [`super::CurrentItem::removed_skipping`] makes current is selected
    /// alone (K275 (7), K285), a column kept as it was in a table selecting
    /// columns (not measured); under `NoSelection` only the current cell
    /// moves. The body scrolls the least whole rows that show the new
    /// current row (not measured under the modes selecting several).
    fn owned_removed(
        table: &mut TableState<Self>,
        (row, count): (usize, usize),
        act: CurrentAct,
        (mode, unit): (SelectionMode, SelectionUnit),
        cx: &mut TableCx<'_, S>,
    ) {
        let mirror = table.delegate();
        let before = mirror.selection();
        mirror.change_selection(|selection| selection.removed(row, count));
        let CurrentAct::Select(next, col) = act else {
            Self::selection_told(table, &before, cx);
            return;
        };
        let now = match mode {
            SelectionMode::Extended | SelectionMode::Multi | SelectionMode::Contiguous => row
                .checked_sub(1)
                .filter(|&above| !mirror.source.row_disabled(above, cx))
                .unwrap_or(next),
            _ => next,
        };
        mirror.with_current(|current| current.chosen(now, col));
        match (mode, unit) {
            (SelectionMode::NoSelection, _) | (SelectionMode::Single, SelectionUnit::Columns) => {}
            (SelectionMode::Single, _) => {
                mirror.change_selection(|selection| selection.select_alone((now, col)));
            }
            _ => mirror.change_selection(|selection| selection.current_removed(Some((now, col)))),
        }
        Self::selection_told(table, &before, cx);
        let laid = table.delegate().column_at(col, cx);
        table.scroll_to_col(laid, cx);
        Self::reveal(table, now, cx);
        cx.notify();
    }

    /// `selection` with its row, a selected row's or cell's, where `moved`
    /// gives it; none where `moved` gives no row.
    fn moved(selection: TableSelection, moved: impl Fn(usize) -> Option<usize>) -> TableSelection {
        match selection {
            TableSelection::Row(r) => moved(r).map_or(TableSelection::None, TableSelection::Row),
            TableSelection::Cell(r, c) => {
                moved(r).map_or(TableSelection::None, |r| TableSelection::Cell(r, c))
            }
            other => other,
        }
    }

    /// Moves `table`'s selected row or cell, and the selection the current
    /// cell last followed, to the row `moved` gives, so that the current
    /// cell is not chosen again from it ([`TableMirror::follow_selection`]).
    fn move_selection(
        table: &mut TableState<Self>,
        moved: impl Fn(usize) -> Option<usize>,
        cx: &mut TableCx<'_, S>,
    ) {
        let before = table.selection();
        let after = Self::moved(before, &moved);
        let mirror = table.delegate();
        mirror
            .followed
            .set(Self::moved(mirror.followed.get(), &moved));
        mirror.told.set(after);
        if after != before {
            table.set_selection(after, cx);
        }
    }

    /// Selects the cell at `row` and `col` (the application's), or what the
    /// table selects of it ([`TableMirror::choose_unit`]), and scrolls it
    /// into view ([`TableMirror::reveal`]).
    fn select(table: &mut TableState<Self>, row: usize, col: usize, cx: &mut TableCx<'_, S>) {
        Self::choose(table, row, col, cx);
        Self::reveal(table, row, cx);
    }

    /// Selects the cell at `row` and `col` (the application's), or what the
    /// table selects of it ([`TableMirror::choose_unit`]), and scrolls its
    /// column into view.
    fn choose(table: &mut TableState<Self>, row: usize, col: usize, cx: &mut TableCx<'_, S>) {
        Self::choose_unit(table, row, col, cx);
        let laid = table.delegate().column_at(col, cx);
        table.scroll_to_col(laid, cx);
    }

    /// Selects what the table selects of the cell at `row` and `col` (the
    /// application's), which is current already: the cell, its row, its
    /// column where a column opts not out (`Column::selectable`), the cell
    /// left current in it (kde-more.md K1182, K1183), or nothing in a table
    /// that selects nothing (K1184).
    fn choose_unit(table: &mut TableState<Self>, row: usize, col: usize, cx: &mut TableCx<'_, S>) {
        let mirror = table.delegate();
        let laid = mirror.column_at(col, cx);
        match Self::selects(table) {
            Some(SelectionUnit::Items) => table.set_selected_cell(row, laid, cx),
            Some(SelectionUnit::Rows) => table.set_selected_row(row, cx),
            Some(SelectionUnit::Columns)
                if table.selection() != TableSelection::Column(laid)
                    && mirror.source.column(col, cx).selectable =>
            {
                // Followed already: the column's first cell is not made
                // current in the chosen one's place.
                mirror.followed.set(TableSelection::Column(laid));
                table.set_selected_col(laid, cx);
            }
            _ => cx.notify(),
        }
    }

    /// `press` on the cell at `row` and `col` (the application's) of
    /// `table`; whether it is taken, the table's own press of the left
    /// button then left out. A press of the right or the middle button acts
    /// as one of the left, with Control too (Control with another button
    /// not measured), and goes on to the table, which in a table that
    /// selects rows opens its context menu for the row at a right press
    /// (kde-more.md K293, K300). The press reaches the mirror as it
    /// bubbles, after what lies above the cell: component's scroll bar,
    /// which it lays over the rows' far end where Qt's stands beside the
    /// viewport, keeps its own press. A press on a
    /// disabled row gives the table the focus and changes neither the
    /// current cell nor the selection (kde-more.md K274 (6), K276 (3)), in
    /// a table that had not the focus too (K299). In a
    /// table that selects rows a press makes its cell current with the
    /// focus, as Qt's view does on the press, with Shift as without
    /// (K282): with Control it turns the cell's row over, unselected where
    /// it was selected (K274 (2)), at the release over that row as KDE's
    /// views that select one row (probe Q11, K554), else selected;
    /// without, it selects the
    /// row. In a
    /// table that selects cells, Control and a press on the selected cell
    /// unselect it and make it current (K271 (3)); any other press selects
    /// the cell and makes it current, with Shift as without (not measured
    /// in such a table), on the selected cell, where the table shows no row
    /// headers and selects rows too, its row;
    /// a column that opts out of selection (`Column::selectable`) keeps
    /// component's press, which selects nothing there.
    ///
    /// A press that makes a double click with the press before it
    /// ([`super::current_item::PressSeen::doubled`]: the same button on
    /// the same cell, less than the theme's double-click interval after the
    /// first press, within the theme's double-click distance of it along
    /// each axis (`timings.double_click_distance_px`), the press before it
    /// anywhere in the table, so left, right, left is no double click but
    /// three presses, each starting the wait anew (probe Q10, K537), and
    /// the press after a pair a first press, where the pair lay on two rows
    /// or its second on a disabled row too (probe Q11, K549, K550);
    /// gpui's own count where the theme states no interval or no distance)
    /// changes neither
    /// the current cell nor the selection and starts no wait, and tells
    /// `TableEvent::DoubleClickedRow`, or `TableEvent::DoubleClickedCell` in
    /// a table that selects cells, as KDE's views do (probe Q6, K501: the
    /// part-shown row stays so; K504: after a key moved the current row,
    /// the row the key left current); of the left button it ends the wait
    /// with nothing scrolled, of the right or the middle it leaves the wait
    /// the first press started (probe Q11, K552). A second press on
    /// another cell is a press on it (K502). A press on a disabled row
    /// tells the application nothing: KDE's views tell a click on it at its
    /// release (K551), and `TableEvent` has no click.
    ///
    /// The press scrolls nothing: it starts the wait of one double-click
    /// interval and 100 ms ([`TableMirror::start_wait`]), a press during it
    /// that makes no double click starting it
    /// anew, at whose end the least whole rows show the cell then current,
    /// as KDE's views scroll after a click (kde-more.md K348, K303, K362).
    /// Any key the table receives with the focus, one that changes nothing
    /// or a lone modifier too, or a scroll by the wheel, a scroll bar or the
    /// application, during the wait ends it with nothing scrolled at its
    /// end (K362, K363); the focus leaving the table, a key that reaches
    /// another widget, a Tab that takes the focus out included, a press on
    /// a scroll bar's handle that does not move it (by half a device pixel
    /// or more), and rows inserted, removed or
    /// reordered during it do not end it, the cell current at its end then
    /// shown whole wherever it went. Every button's press on an enabled row
    /// starts it, with Control or Shift too (K363); a press on a disabled
    /// row or below the rows starts none; a key's release, Control's after
    /// Control and a press too, ends nothing, a modifier pressed alone ends
    /// it (probe G4, K444: 5 of 5); the same at intervals of 250 and
    /// 900 ms (probe Q1, K464, K465). A press on an enabled row's header
    /// in a cell-selecting table ([`TableSource::row_headers`]) selects the
    /// row and scrolls it into view at once, with no wait, as component's
    /// strip does, the row's first cell current, Down then the cell below
    /// (K273 (1)); where the mirror keeps the selection itself the press is
    /// [`TableMirror::header_pressed`]'s, on a disabled row's header too. A
    /// press on a cell's content chooses the cell as well;
    /// where the content took the focus, or declined it, the focus is left
    /// as it put it, and where the content kept the press, the cell is
    /// chosen after it, with no wait and no double click
    /// ([`TableMirror::kept`]): KDE makes a widget's cell current and
    /// selects its row on a click on the widget, which takes the focus,
    /// the view seeing no press (K731).
    ///
    /// Control and a press turn the row over also where the application
    /// set `TableState::select_on_modifier_click(false)`, which the
    /// connector cannot read.
    fn cell_pressed(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        press: &gpui::MouseDownEvent,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let selects = Self::selects(table);
        let cells = selects == Some(SelectionUnit::Items);
        let modifiers = press.modifiers;
        let control = modifiers.secondary(cx);
        let left = press.button == MouseButton::Left;
        let mirror = table.delegate();
        // The press the room took, on this cell: the first cell to take
        // it, since a right press on a disabled row reaches the row and its
        // cell.
        let mut presses = mirror.presses.get();
        if std::mem::replace(&mut presses.untaken, false) {
            presses.last = presses.last.map(|seen| seen.on((row, col)));
        }
        mirror.presses.set(presses);
        let double = if super::current_item::PressSeen::stated(&Self::timings(cx)) {
            presses.last.is_some_and(|seen| seen.doubled())
        } else {
            press.click_count == 2
        };
        if mirror.gnome() {
            return Self::gnome_pressed(table, (row, col), (press, double), window, cx);
        }
        if mirror.appkit() {
            return Self::appkit_pressed(table, (row, col), (press, double), window, cx);
        }
        if mirror.source.row_disabled(row, cx) {
            table.focus_handle(cx).focus(window, cx);
            return true;
        }
        if cells && !mirror.source.column(col, cx).selectable {
            return false;
        }
        let laid = mirror.column_at(col, cx);
        // Content that took the focus, or declined it, prevented the
        // press's default, as gpui's focusable elements do: the focus is
        // then the content's (K731).
        if !window.default_prevented() {
            table.focus_handle(cx).focus(window, cx);
        }
        if double {
            // A double click changes neither the current cell nor the
            // selection and tells the application, of every button; of the
            // left it ends the wait (probe Q6, K501, K504), of the right
            // and the middle it leaves the wait the first press started
            // (probe Q11, K552).
            if left {
                table.delegate_mut().wait.end();
            }
            cx.emit(if cells {
                TableEvent::DoubleClickedCell(row, laid)
            } else {
                TableEvent::DoubleClickedRow(row)
            });
            return true;
        }
        let select = SelectPress {
            button: press.button,
            shift: modifiers.shift,
            control,
        };
        if Toolkit::Qt.waits(selects_at_press(cx), press.button) {
            let mirror = table.delegate();
            let mut presses = mirror.presses.get();
            presses.waits = Some(((row, col), select));
            mirror.presses.set(presses);
            return true;
        }
        Self::cell_chosen(table, (row, col), select, window, cx);
        true
    }

    /// `press` on the enabled cell at `row` and `col` (the application's),
    /// no double click, chooses it: at the press, or at its release where
    /// the theme says so (`list.selects_at_press`).
    fn cell_chosen(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        press: SelectPress,
        window: &Window,
        cx: &mut TableCx<'_, S>,
    ) {
        if table.delegate().appkit() {
            Self::appkit_chosen(table, (row, col), press, window, cx);
            return;
        }
        if table.delegate().owned.get().is_some() {
            Self::owned_pressed(table, (row, col), press, window, cx);
            Self::start_wait(table, Toolkit::Qt, Duration::ZERO, cx);
            return;
        }
        let selects = Self::selects(table);
        let cells = selects == Some(SelectionUnit::Items);
        let mirror = table.delegate();
        let count = mirror.source.columns_count(cx);
        let chosen = Self::is_chosen(table, (row, col), count);
        mirror.with_current(|current| current.chosen(row, col));
        // component's rule, a second press on the selected cell selecting
        // its row where the table shows no strip of row headers
        // (`TableState::on_cell_click`), by the source's wish, as the place
        // keeps component's strip off.
        let strip = mirror.source.row_headers(cx);
        let plain = !(press.control || press.shift);
        if press.control && chosen {
            // Unselected at the release over the row, as KDE's views that
            // select one row or cell (probe Q11, K554: SingleSelection
            // at the first release, a double click's release toggling
            // nothing).
            let mut presses = mirror.presses.get();
            let unit = if selects == Some(SelectionUnit::Columns) {
                col
            } else {
                row
            };
            presses.unselect = Some((unit, press.button));
            mirror.presses.set(presses);
        } else if cells && chosen && plain && !strip && table.row_selectable {
            table.set_selected_row(row, cx);
        } else {
            Self::choose_unit(table, row, col, cx);
        }
        Self::start_wait(table, Toolkit::Qt, Duration::ZERO, cx);
    }

    /// Whether component's selection in `table`, of `columns` columns, is
    /// what the table selects ([`TableMirror::selects`]) of the cell `at`
    /// (the application's).
    fn is_chosen(table: &TableState<Self>, at: (usize, usize), columns: usize) -> bool {
        let mirror = table.delegate();
        let (row, col) = at;
        match (Self::selects(table), table.selection()) {
            (Some(SelectionUnit::Rows), TableSelection::Row(r)) => r == row,
            (Some(SelectionUnit::Items), TableSelection::Cell(r, c)) => {
                r == row && mirror.mapped(c, columns) == col
            }
            (Some(SelectionUnit::Columns), TableSelection::Column(c)) => {
                mirror.mapped(c, columns) == col
            }
            _ => false,
        }
    }

    /// `press` on the enabled cell at `row` and `col` (the application's),
    /// no double click, where the mirror keeps the selection itself: the
    /// cell becomes current, with every button and modifier, and the
    /// selection changes as [`ItemSelection::pressed`] says, a Shift press
    /// with neither an anchor nor a current cell starting at the cell at
    /// the viewport's top leading corner ([`TableMirror::corner_item`];
    /// kde-more.md K1258 to K1279).
    fn owned_pressed(
        table: &mut TableState<Self>,
        (row, col): (usize, usize),
        press: SelectPress,
        window: &Window,
        cx: &mut TableCx<'_, S>,
    ) {
        let corner = Self::corner_item(table, window, cx);
        let mirror = table.delegate();
        let before_current = mirror.current.get().get();
        mirror.with_current(|current| current.chosen(row, col));
        let before = mirror.selection();
        mirror.change_selection(|selection| {
            let disabled = mirror.disabled(cx);
            selection.pressed((row, col), press, before_current, &|| corner, &disabled);
        });
        Self::selection_told(table, &before, cx);
    }

    /// A left press `event` on a header's `section` where it is the mirror's
    /// ([`TableMirror::hear_headers`]): where the table takes it
    /// ([`ItemSelection::header_pressed`]; a table selecting rows takes no
    /// column's section, one selecting columns no row's; one that selects
    /// nothing and names no mode takes each), the section's
    /// first cell becomes current, a disabled one too, and the selection
    /// changes as that says (kde-more.md K1183, K1184, K1264, K1265); the
    /// body scrolls the least whole rows that show a row's section's row
    /// (not measured), nothing for a column's. Under Qt a right-to-left
    /// press on the vertical header clears the selection (K1272), taken for
    /// a defect and not followed.
    fn header_pressed(
        table: &mut TableState<Self>,
        section: HeaderSection,
        event: &gpui::MouseDownEvent,
        cx: &mut TableCx<'_, S>,
    ) {
        let mirror = table.delegate();
        // GTK's column title selects nothing; what one of macOS' rows does
        // is not measured.
        if mirror.gnome() || mirror.appkit() {
            return;
        }
        let rows = mirror.source.rows_count(cx);
        let columns = mirror.source.columns_count(cx);
        let (shift, control) = (event.modifiers.shift, event.modifiers.secondary(cx));
        let before = mirror.selection();
        let taken = if mirror.owned.get().is_some() {
            mirror.change_selection(|selection| {
                let disabled = mirror.disabled(cx);
                selection.header_pressed(section, shift, control, (rows, columns), &disabled)
            })
        } else {
            Self::selects(table).is_none()
        };
        let first = match section {
            HeaderSection::Column(col) => (0, col),
            HeaderSection::Row(row) => (row, 0),
        };
        let current = taken && first.0 < rows && first.1 < columns;
        if current {
            mirror.with_current(|item| item.chosen(first.0, first.1));
        }
        Self::selection_told(table, &before, cx);
        if current {
            if let HeaderSection::Row(row) = section {
                Self::reveal(table, row, cx);
            }
            cx.notify();
        }
    }

    /// The width of the strip of row headers the mirror draws, none where
    /// it draws none.
    fn strip_in(&self, window: &Window) -> f32 {
        match self.strip.get() {
            Some(strip) => f32::from(strip_width(strip.pad, window)),
            None => 0.0,
        }
    }

    /// The widths of `table`'s columns as laid, in component's order: the
    /// table's own, the mirror's where the table has not laid a column.
    fn laid_widths(table: &TableState<Self>, cx: &App) -> Vec<f32> {
        let mirror = table.delegate();
        (0..mirror.source.columns_count(cx))
            .map(|laid| match table.col_width(laid) {
                Some(width) => f32::from(width),
                None => f32::from(mirror.width(mirror.column_at(laid, cx), cx)),
            })
            .collect()
    }

    /// Where the cells of component's column `laid` begin in a row of
    /// `table`, `room` wide beside the strip of row headers, its columns
    /// `widths` wide: one pinned at the row's start or end
    /// (`TableState::col_fixed`) at that end however the others are scrolled,
    /// as component lays them (`table/state.rs`,
    /// `TableState::render_table_row`), any other scrolled with the rest.
    fn laid_left(
        table: &TableState<Self>,
        laid: usize,
        widths: &[f32],
        room: f32,
        cx: &App,
    ) -> f32 {
        let mirror = table.delegate();
        let pinned = |side: ColumnFixed| {
            (0..widths.len())
                .filter(|&ix| table.col_fixed && mirror.column(ix, cx).fixed == Some(side))
                .count()
        };
        let end = widths.len().saturating_sub(pinned(ColumnFixed::Right));
        let before: f32 = widths.iter().take(laid).sum();
        if laid < pinned(ColumnFixed::Left) {
            before
        } else if laid < end {
            before + f32::from(table.horizontal_scroll_handle.offset().x)
        } else {
            // Past the others, which take what the pinned ones leave.
            let others: f32 = widths
                .iter()
                .take(end)
                .skip(pinned(ColumnFixed::Left))
                .sum();
            let all: f32 = widths.iter().sum();
            before - others + (room - (all - others)).max(0.0)
        }
    }

    /// The cell at the top leading corner of `table`'s viewport, the room
    /// below the header past the strip of row headers, where a Shift press
    /// with no current cell starts its range (kde-more.md K1266): the row
    /// any part of which lies at the viewport's top, the first where rows
    /// are frozen, and the column at its leading edge, the left, right to
    /// left the right; none where the table has no row, or no column
    /// reaches that edge.
    fn corner_item(table: &TableState<Self>, window: &Window, cx: &App) -> Option<(usize, usize)> {
        let mirror = table.delegate();
        let last = mirror.source.rows_count(cx).checked_sub(1)?;
        let row = if table.frozen_row_count(cx) > 0 {
            0
        } else {
            let scroll = table.vertical_scroll_handle.0.try_borrow().ok()?;
            let high = f32::from(mirror.source.size(cx).table_row_height());
            let top = -f32::from(scroll.base_handle.offset().y);
            if high > 0.0 && top.is_finite() {
                (top / high).floor().max(0.0) as usize
            } else {
                0
            }
        };
        let widths = Self::laid_widths(table, cx);
        let sum: f32 = widths.iter().sum();
        let strip = mirror.strip_in(window);
        let scrolled = -f32::from(table.horizontal_scroll_handle.offset().x);
        // The columns' own x of the viewport's leading pixel: the strip
        // scrolls with the row, at its start, right to left at its end.
        let x = if mirror.rtl {
            let view = f32::from(table.horizontal_scroll_handle.bounds().size.width);
            (scrolled + view).min(sum) - 1.0
        } else {
            (scrolled - strip).max(0.0)
        };
        let mut start = 0.0;
        let laid = widths.iter().position(|&width| {
            let end = start + width;
            let here = (start..end).contains(&x);
            start = end;
            here
        })?;
        Some((row.min(last), mirror.column_at(laid, cx)))
    }

    /// `table`'s selection as its [`super::TablePlace`] reads it as it is
    /// drawn: where it changed, the chosen cell is current, a selected
    /// cell, a selected column's first (kde-more.md K273 (1)), and a
    /// selected row's first, in a table that selects rows unless the
    /// current cell is in that row already (K271 (3), K276 (1)); a cleared
    /// selection leaves the current cell, and a row
    /// [`TableSource::row_disabled`] names is never made current
    /// (K275 (1)).
    pub(super) fn follow_selection(table: &TableState<Self>, cx: &App) {
        let mirror = table.delegate();
        let selection = table.selection();
        mirror.held.set(true);
        // The mirror's own selection chooses no current cell: its presses
        // and keys move it.
        if mirror.owned.get().is_some() {
            mirror.followed.set(TableSelection::None);
            return;
        }
        if mirror.followed.replace(selection) == selection {
            return;
        }
        let count = mirror.source.columns_count(cx);
        let chosen = match selection {
            TableSelection::Row(r) => match mirror.current.get().get() {
                Some((row, col)) if row == r && !table.cell_selectable => Some((row, col)),
                _ => Some((r, 0)),
            },
            TableSelection::Cell(r, c) => Some((r, mirror.mapped(c, count))),
            // A column chosen in a table of macOS' rows, by component's Left
            // and Right or its header, moves no row.
            TableSelection::Column(_) if mirror.appkit() => None,
            TableSelection::Column(c) => Some((0, mirror.mapped(c, count))),
            TableSelection::None => None,
        };
        if let Some((row, col)) = chosen
            && !mirror.source.row_disabled(row, cx)
        {
            mirror.with_current(|current| current.chosen(row, col));
        }
    }

    /// The rows of `table`'s body wholly in its viewport, by the table's
    /// row numbers, and how many rows of the body it holds whole from a
    /// row's top, as the body was last laid out: a row's height is the
    /// body's over the rows it was laid out with, which the application may
    /// have changed since ([`TableMirror::rows_removed`]); `None` before the
    /// body was laid out.
    fn in_view(table: &TableState<Self>, cx: &App) -> Option<InView> {
        let frozen = table.frozen_row_count(cx);
        let mirror = table.delegate();
        let body = mirror
            .laid
            .get()
            .checked_sub(frozen)
            .filter(|body| *body > 0)?;
        let state = table.vertical_scroll_handle.0.try_borrow().ok()?;
        // gpui's list records its viewport and its rows' whole height
        // (`uniform_list.rs`, `ItemSize`); component adds rows that fill a
        // striped table's room only where its rows leave room, all of them
        // then in view.
        let size = state.last_item_size?;
        let view = f64::from(f32::from(size.item.height));
        let contents = f64::from(f32::from(size.contents.height));
        let top = -f64::from(f32::from(state.base_handle.offset().y));
        if !(view > 0.0 && contents.is_finite() && top.is_finite()) {
            return None;
        }
        if contents <= view {
            return Some(InView {
                first: frozen,
                end: frozen.saturating_add(body),
                fit: body,
                frozen,
            });
        }
        let high = contents / body as f64;
        let row = |at: f64| (at.max(0.0) as usize).saturating_add(frozen);
        // A thousandth of a row: the offsets are `f32` pixels, so a row
        // scrolled to its top may lie a rounding off its place.
        let slack = 1e-3;
        Some(InView {
            first: row((top / high - slack).ceil()),
            end: row(((top + view) / high + slack).floor()),
            fit: (view / high + slack).floor().max(0.0) as usize,
            frozen,
        })
    }

    /// Scrolls `table`'s body the least whole rows that show `row` whole,
    /// as Qt's view scrolls by items (kde-more.md K274 (1): PageDown to row
    /// 5 of 5.72 rows in view scrolls by one row); before the body was
    /// laid out, to the row's top where it lies outside the rows the table
    /// counts in view.
    fn reveal(table: &mut TableState<Self>, row: usize, cx: &mut TableCx<'_, S>) {
        match Self::in_view(table, cx) {
            Some(view) if row < view.frozen => {}
            Some(view) if row < view.first => table.scroll_to_row(row, cx),
            Some(view) if row >= view.end => {
                // The row that is to stand at the top is in view already,
                // which component's scroll leaves where it is.
                let top = row.saturating_add(1).saturating_sub(view.fit.max(1));
                let body = top.saturating_sub(view.frozen);
                table
                    .vertical_scroll_handle
                    .scroll_to_item_strict(body, gpui::ScrollStrategy::Top);
                cx.notify();
            }
            Some(_) => {}
            None => {
                let visible = table.visible_range().rows().clone();
                if !visible.contains(&row) {
                    table.scroll_to_row(row, cx);
                }
            }
        }
    }

    /// `key` pressed in `table`, which selects cells, rows, columns or
    /// nothing, as component's flags say ([`TableMirror::selects`]): the
    /// current cell moves ([`super::CurrentItem::key_skipping`], over the
    /// rows [`TableSource::row_disabled`] names) and the table selects the
    /// cell it moves to, or its row or column, and scrolls it into view
    /// ([`TableMirror::reveal`]), a page being the rows of the body the
    /// viewport holds whole from a row's top, the frozen rows left out
    /// (kde-more.md K274 (1): 5 at 5.72 rows in view), the same count from a
    /// view scrolled part of a row, where Page Up on the cut top row moves
    /// nothing and scrolls nothing (probe Q1, K472). What the key asked:
    /// [`CurrentAct::Leave`] where the table does not take it.
    ///
    /// Where the mirror keeps the selection itself, `how` tells a key with
    /// Shift, and the selection follows the current cell's move as
    /// [`TableMirror::owned_key`] says.
    pub(super) fn key(
        table: &mut TableState<Self>,
        key: CurrentKey,
        how: SelectMove,
        cx: &mut TableCx<'_, S>,
    ) -> CurrentAct {
        if let Some((_, unit)) = table.delegate().owned.get() {
            return Self::owned_key(table, key, how, unit, cx);
        }
        let selects = Self::selects(table);
        Self::follow_selection(table, cx);
        let mirror = table.delegate();
        let columns = mirror.source.columns_count(cx);
        let before = mirror.current.get().get();
        let selected = before.is_some_and(|at| Self::is_chosen(table, at, columns));
        let page = match Self::in_view(table, cx) {
            Some(view) => view.fit,
            None => table.visible_range().rows().len(),
        };
        let view = CurrentView {
            rows: mirror.source.rows_count(cx),
            columns,
            table: true,
            page: page.max(1),
            right_to_left: mirror.rtl,
            selected,
            whole_rows: selects == Some(SelectionUnit::Rows),
        };
        let source = &mirror.source;
        let act = mirror.with_current(|current| {
            current.key_skipping(key, view, |row| source.row_disabled(row, cx))
        });
        // A row-selecting table's Control move inside the selected row
        // unselects it, and so does a column-selecting one's inside the
        // selected column, its rows and columns traded (K1182).
        let act = match act {
            CurrentAct::Select(row, col)
                if selected
                    && selects == Some(SelectionUnit::Columns)
                    && moves_by_control(key)
                    && before.is_some_and(|(_, from)| from == col) =>
            {
                CurrentAct::MovedUnselect(row, col)
            }
            act => act,
        };
        Self::key_moved(table, before);
        if !matches!(act, CurrentAct::Leave { .. }) {
            Self::key_received(table);
        }
        match act {
            CurrentAct::Select(row, col) => Self::select(table, row, col, cx),
            CurrentAct::MovedUnselect(row, col) => {
                table.clear_selection(cx);
                let laid = table.delegate().column_at(col, cx);
                table.scroll_to_col(laid, cx);
                Self::reveal(table, row, cx);
                cx.notify();
            }
            CurrentAct::Unselect => table.clear_selection(cx),
            CurrentAct::Nothing | CurrentAct::Leave { .. } => {}
        }
        act
    }

    /// `key` in a table whose keys are component's (`table/state.rs`,
    /// `TableState::action_select_next` and those beside it), which knows
    /// no disabled row: where the row it would select is one
    /// [`TableSource::row_disabled`] names, the next enabled one that way is
    /// selected in its place, round the end where the table loops
    /// (`TableState::loop_selection`), as component's `List` steps over a
    /// disabled item, from a page's or the table's end the nearest one back;
    /// the selection stays where there is none. Whether it took the key.
    pub(super) fn stepped_over(
        table: &mut TableState<Self>,
        key: CurrentKey,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let selection = table.selection();
        let (from, col) = match selection {
            TableSelection::Row(row) => (Some(row), None),
            TableSelection::Cell(row, col) => (Some(row), Some(col)),
            _ => (None, None),
        };
        let along = matches!(key, CurrentKey::Home | CurrentKey::End);
        let column = matches!(selection, TableSelection::Column(_));
        if (col.is_none() && !table.row_selectable) || (along && (col.is_some() || column)) {
            return false;
        }
        let page = match Self::in_view(table, cx) {
            Some(view) => view.fit,
            None => table.visible_range().rows().len(),
        }
        .max(1);
        let loops = table.loop_selection;
        let source = &table.delegate().source;
        let rows = source.rows_count(cx);
        let enabled = |row: &usize| !source.row_disabled(*row, cx);
        let mut way: Box<dyn Iterator<Item = usize>> = match (key, from) {
            (CurrentKey::Up, Some(at)) => {
                let round = (at..rows).rev().filter(move |_| loops);
                Box::new((0..at).rev().chain(round))
            }
            (CurrentKey::Down, Some(at)) => {
                let round = (0..=at).filter(move |_| loops);
                Box::new((at.saturating_add(1)..rows).chain(round))
            }
            (CurrentKey::PageUp, Some(at)) => Box::new(at.saturating_sub(page)..at),
            (CurrentKey::PageDown, Some(at)) => {
                let end = at.saturating_add(page).saturating_add(1).min(rows);
                Box::new((at.saturating_add(1)..end).rev())
            }
            (CurrentKey::End, _) => Box::new((0..rows).rev()),
            (CurrentKey::Up, None) if loops => Box::new((0..rows).rev()),
            (CurrentKey::PageDown, None) => {
                let end = page.saturating_add(1).min(rows);
                Box::new((0..end).rev().chain(end..rows))
            }
            (CurrentKey::Up | CurrentKey::Down | CurrentKey::PageUp | CurrentKey::Home, _) => {
                Box::new(0..rows)
            }
            _ => return false,
        };
        // With no row selected component may start from one it remembers,
        // which it tells no one.
        let first = way.next();
        let steps = match from {
            Some(_) => first.is_some_and(|row| !enabled(&row)),
            None => !(0..rows).all(|row| enabled(&row)),
        };
        if !steps {
            return false;
        }
        let to = first.into_iter().chain(way).find(enabled);
        if let Some(to) = to.filter(|to| Some(*to) != from) {
            match col {
                Some(col) => table.set_selected_cell(to, col, cx),
                None => table.set_selected_row(to, cx),
            }
            Self::reveal(table, to, cx);
        }
        true
    }

    /// `key` in `table` where the mirror keeps the selection itself, by
    /// `unit`, with Shift where `how` says so: the current cell moves as
    /// [`TableMirror::key`] moves it, stepping over disabled rows, and the
    /// selection follows the move as [`ItemSelection::moved`] says, a key
    /// with Control (the arrows, Home, End, the page keys, Ctrl+Tab and
    /// Ctrl+Shift+Tab, and with Shift too Home and End, K1275) as a Control
    /// move; Space and Control with Space change the selection on an
    /// enabled current cell as [`ItemSelection::space`] says, and nothing
    /// with no current cell or a disabled one (kde-more.md K1173, K1258 to
    /// K1260, K1268, K1269, K1273 to K1275). A key that moves nothing
    /// changes nothing. Control with the page keys under the modes that
    /// select several is not measured: as a Control move.
    fn owned_key(
        table: &mut TableState<Self>,
        key: CurrentKey,
        how: SelectMove,
        unit: SelectionUnit,
        cx: &mut TableCx<'_, S>,
    ) -> CurrentAct {
        let mirror = table.delegate();
        let rows = mirror.source.rows_count(cx);
        let columns = mirror.source.columns_count(cx);
        let before_current = mirror.current.get().get();
        let space = match key {
            CurrentKey::Space => Some(false),
            CurrentKey::ControlSpace => Some(true),
            _ => None,
        };
        if let Some(control) = space {
            Self::key_received(table);
            let mirror = table.delegate();
            let at = before_current.filter(|&(row, col)| {
                row < rows && col < columns && !mirror.source.row_disabled(row, cx)
            });
            if let Some(at) = at {
                let before = mirror.selection();
                mirror.change_selection(|selection| {
                    let disabled = mirror.disabled(cx);
                    selection.space(at, control, &disabled);
                });
                Self::selection_told(table, &before, cx);
            }
            return CurrentAct::Nothing;
        }
        let page = match Self::in_view(table, cx) {
            Some(view) => view.fit,
            None => table.visible_range().rows().len(),
        };
        let mirror = table.delegate();
        let view = CurrentView {
            rows,
            columns,
            table: true,
            page: page.max(1),
            right_to_left: mirror.rtl,
            selected: false,
            whole_rows: unit == SelectionUnit::Rows,
        };
        let source = &mirror.source;
        let act = mirror.with_current(|current| {
            current.key_skipping(key, view, |row| source.row_disabled(row, cx))
        });
        Self::key_moved(table, before_current);
        if !matches!(act, CurrentAct::Leave { .. }) {
            Self::key_received(table);
        }
        let (CurrentAct::Select(row, col) | CurrentAct::MovedUnselect(row, col)) = act else {
            return act;
        };
        let how = match key {
            key if moves_by_control(key) => SelectMove::Control,
            CurrentKey::Tab { .. } => SelectMove::Plain,
            _ => how,
        };
        let mirror = table.delegate();
        let before = mirror.selection();
        mirror.change_selection(|selection| {
            let disabled = mirror.disabled(cx);
            selection.moved(before_current, (row, col), how, &disabled);
        });
        Self::selection_told(table, &before, cx);
        let laid = table.delegate().column_at(col, cx);
        table.scroll_to_col(laid, cx);
        Self::reveal(table, row, cx);
        cx.notify();
        act
    }

    /// Ctrl+A in `table`: where the mirror keeps the selection itself,
    /// whether it took the key ([`ItemSelection::all`]); `false` elsewhere,
    /// component's own Ctrl+A then standing.
    pub(super) fn select_all(table: &mut TableState<Self>, cx: &mut TableCx<'_, S>) -> bool {
        if table.delegate().owned.get().is_none() {
            return false;
        }
        Self::key_received(table);
        let mirror = table.delegate();
        let rows = mirror.source.rows_count(cx);
        let columns = mirror.source.columns_count(cx);
        let before = mirror.selection();
        let taken = mirror.change_selection(|selection| {
            let disabled = mirror.disabled(cx);
            selection.all(rows, columns, &disabled)
        });
        Self::selection_told(table, &before, cx);
        taken
    }

    /// The Menu key in `table`, which has the focus in its
    /// [`super::TablePlace`]: the source opens its menu where
    /// [`TableMirror::key_menu`] says ([`TableSource::menu_key`]), and
    /// whether it did; the current cell, the selection and the scroll stay (kde-more.md K1185,
    /// K1218 to K1220).
    pub(super) fn menu_pressed(
        table: &mut TableState<Self>,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        Self::key_received(table);
        Self::key_menu(table, window, cx)
            .is_some_and(|menu| table.delegate_mut().source.menu_key(menu, window, cx))
    }

    /// Where the Menu key opens `table`'s context menu, in the window
    /// (kde-more.md K1185, K1218 to K1220, K1223): at the centre of the
    /// current cell's box by [`super::cell_centre`], in the body's viewport,
    /// below the header and past the strip of row headers, wherever the
    /// cell lies, in view or not, the body not scrolled; with no current
    /// cell at the middle of the table's box ([`super::view_middle`]); right
    /// to left the menu ends at that point where the pointer was last seen
    /// near it ([`super::pointer_near`]). The cell's box is reckoned from
    /// the columns as laid and the rows' stated height, as the rows' places
    /// are ([`super::table_parts::RowPlace`]), a pinned column where it stands
    /// ([`TableMirror::laid_left`]). `None` while the body's scroll is
    /// borrowed, or with no current cell before the place painted the table.
    pub(super) fn key_menu(
        table: &TableState<Self>,
        window: &Window,
        cx: &App,
    ) -> Option<KeyMenuPlace> {
        let mirror = table.delegate();
        let item = mirror.current.get().get();
        let at = match item {
            Some((row, col)) => {
                let (body, down) = {
                    let scroll = table.vertical_scroll_handle.0.try_borrow().ok()?;
                    (scroll.base_handle.bounds(), scroll.base_handle.offset().y)
                };
                let high = mirror.source.size(cx).table_row_height();
                let top = f32::from(body.top()) + f32::from(down) + row as f32 * f32::from(high);
                let widths = Self::laid_widths(table, cx);
                let laid = mirror.column_at(col, cx);
                let width = widths.get(laid).copied()?;
                let strip = mirror.strip_in(window);
                let lead = if mirror.rtl { 0.0 } else { strip };
                let origin = f32::from(body.left()) + lead;
                let room = f32::from(body.size.width) - strip;
                let left = origin + Self::laid_left(table, laid, &widths, room, cx);
                super::cell_centre(
                    gpui::point(px(origin), body.top()),
                    Bounds::new(gpui::point(px(left), px(top)), gpui::size(px(width), high)),
                    super::table_parts::grid_line_width(cx),
                    mirror.rtl,
                )
            }
            None => {
                let view = mirror.view.get()?;
                super::view_middle(view.origin, view.size)
            }
        };
        Some(KeyMenuPlace {
            at,
            item,
            ends_at: mirror.rtl && super::pointer_near(window.mouse_position(), at),
        })
    }

    /// `DataTable::new(state)` at the source's size ([`TableSource::size`]).
    pub fn data_table(state: &Entity<TableState<Self>>, cx: &App) -> DataTable<Self> {
        let size = state.read(cx).delegate().source.size(cx);
        DataTable::new(state).with_size(size)
    }

    /// The application's table.
    pub fn source(&self) -> &S {
        &self.source
    }

    /// The application's table, to change.
    pub fn source_mut(&mut self) -> &mut S {
        &mut self.source
    }

    /// Forgets the widths the mirror keeps from a resize and from
    /// [`TableMirror::follow`], and the sort last asked: in both directions
    /// they stand over the source's own widths and sorts
    /// ([`TableSource::column`]), also after the application refreshes the
    /// table (`TableState::refresh`). Call it, then refresh, where the
    /// application sets the widths or the sort itself.
    pub fn forget(&mut self) {
        self.widths.clear();
        self.sort = None;
    }

    /// Whether the columns are laid right to left.
    pub fn right_to_left(&self) -> bool {
        self.rtl
    }

    /// Scrolls `table` to the application's column `col`
    /// (`TableState::scroll_to_col` at [`TableMirror::column_at`]), and keeps
    /// that scroll where it is made before the table's first frame and after
    /// the pinning (`TableState::col_fixed`) is set: the mirror then does not
    /// take its first column again ([`TableMirror::state`]). Where the
    /// pinning is changed after the call and the source pins a column, the
    /// scroll is replaced.
    pub fn scroll_to_column(table: &mut TableState<Self>, col: usize, cx: &mut TableCx<'_, S>) {
        let laid = table.delegate().column_at(col, cx);
        table.scroll_to_col(laid, cx);
        let pinned = table.col_fixed;
        table.delegate_mut().start_pinned = Some(pinned);
    }

    /// Marks `table` as held by no [`super::TablePlace`] that moves its
    /// current cell, as under a theme that states no Qt item view: no cell
    /// is then current and component's table takes the presses. Its
    /// selection is still recorded, so the rows and cells the mirror draws
    /// know they are chosen (the review of round 27, S1), as in a table no
    /// place holds ([`TableMirror::selected`]).
    pub(super) fn let_go(table: &TableState<Self>) {
        table.delegate().held.set(false);
        Self::selected(table);
        let mirror = table.delegate();
        mirror.followed.set(mirror.told.get());
    }

    /// Marks the table as held by the [`super::TablePlace`] that `place`
    /// tells by, which is gone once that place is no longer drawn
    /// ([`TableMirror::place_left`]).
    pub(super) fn stands_in(&self, place: EntityId) {
        self.standing.set(Some(place));
    }

    /// component's own strip of row headers hidden, the mirror drawing its
    /// own in a [`super::TablePlace`] ([`TableMirror::show_strip`]).
    pub(super) fn hide_strip(table: &mut TableState<Self>) {
        let kept = &table.delegate().row_header;
        // One the application shows again while the place stands counts too.
        if table.row_header || kept.get().is_none() {
            kept.set(Some(table.row_header));
        }
        table.row_header = false;
    }

    /// The [`super::TablePlace`] `place` is no longer drawn: where no other
    /// holds `table` since, no cell is current, and the table is component's
    /// own again, with the strip and the flags the application gave it, as
    /// one no place ever held.
    pub(super) fn place_left(
        table: &mut TableState<Self>,
        place: EntityId,
        cx: &mut TableCx<'_, S>,
    ) {
        let mirror = table.delegate_mut();
        if mirror.standing.get() != Some(place) {
            return;
        }
        mirror.standing.set(None);
        mirror.wait.end();
        mirror.own(None);
        mirror.hold_gnome(false);
        mirror.hold_appkit(false);
        mirror.place(false);
        mirror.show_strip(None);
        mirror.select_cells(false);
        mirror.headers.set(false);
        mirror.corner.set(None);
        mirror.view.set(None);
        if let Some(shown) = mirror.row_header.take() {
            table.row_header = shown;
        }
        Self::owned_flags(table, cx);
        Self::let_go(table);
        cx.notify();
    }

    /// Marks the table as held by a [`super::TablePlace`] whose box ends at
    /// the last column, `placed`: the table then lays no box after it.
    pub(super) fn place(&self, placed: bool) {
        self.placed.set(placed);
    }

    /// The strip of row headers the mirror draws, the one the
    /// [`super::TablePlace`] holding the table shows, `None` for none.
    pub(super) fn show_strip(&self, strip: Option<Strip>) {
        self.strip.set(strip);
    }

    /// Whether the table a [`super::TablePlace`] holds selects cells
    /// (`TableState::cell_selectable`), which the pointer then lights
    /// ([`super::TableParts::cell`]).
    pub(super) fn select_cells(&self, cells: bool) {
        self.cells.set(cells);
    }

    /// `row`, the element the source handed for the header or a row, with
    /// the strip of row headers the mirror draws ([`TableMirror::show_strip`])
    /// at the side the application's first column stands: a padding as wide
    /// as the strip, the side's own replaced, and the strip's cell in it
    /// over the row's fills, from the element's top as high as the row, its
    /// line at its inner edge and over the row's lower one, as KDE's
    /// vertical header (kde-more.md K152), the section of a row that holds
    /// a selected cell in `list.header`'s `SELECTED` fill. A press on an
    /// enabled row's cell gives the table the focus and, in a table that
    /// selects rows, selects the row and scrolls it into view, as a press
    /// on component's strip and on KDE's (K273 (1): the row's first cell
    /// current, Down then the one below); where the mirror keeps the
    /// selection itself the press is the section's, a disabled row's too
    /// ([`TableMirror::header_pressed`]); elsewhere a disabled row's press
    /// is the row's ([`TableMirror::render_tr`]). `place`, where given, is
    /// told where the strip's cell lies in the window.
    fn with_strip(
        &self,
        row: Stateful<Div>,
        at: StripRow,
        place: Option<StripPlace>,
        window: &Window,
        cx: &mut TableCx<'_, S>,
    ) -> Stateful<Div> {
        let Some(strip) = self.strip.get() else {
            return row;
        };
        let rtl = self.rtl;
        let width = strip_width(strip.pad, window);
        let mut row = if rtl { row.pr(width) } else { row.pl(width) };
        let theme = cx.theme();
        let head = theme.tokens.table_head;
        let selected = match (at, strip.selection) {
            (StripRow::Row(row_ix), _) if self.owned.get().is_some() => {
                self.change_selection(|selection| selection.touches_row(row_ix))
            }
            (StripRow::Row(row_ix), TableSelection::Row(r) | TableSelection::Cell(r, _)) => {
                r == row_ix
            }
            (StripRow::Row(_), TableSelection::Column(_)) => true,
            _ => false,
        };
        let fill = strip.look.fill.get(usize::from(selected)).copied();
        // The section's line over its own fill (K152), below 1 one device
        // pixel at the scale's share of the theme's colour, as the column
        // headers' (`thin_share`).
        let line_width = strip.look.width.unwrap_or(px(1.));
        let line = match strip
            .look
            .line
            .get(usize::from(selected))
            .copied()
            .flatten()
        {
            Some(line) => super::table_parts::thin_share(
                strip.look.raster_rule,
                line,
                f32::from(line_width),
                window.scale_factor(),
            ),
            None => theme.table_row_border,
        };
        let cell = div()
            .absolute()
            .top_0()
            .w(width)
            .map(|cell| match fill.flatten() {
                Some(fill) => cell.bg(fill),
                None => cell.bg(head),
            })
            .map(|cell| if rtl { cell.right_0() } else { cell.left_0() });
        match at {
            StripRow::Filler => row,
            StripRow::Header => {
                let corner = self.corner.get();
                let cell = cell
                    .bottom_0()
                    .debug_selector(|| "native-row-header-corner".into())
                    .when_some(corner, |cell, radius| {
                        if rtl {
                            cell.rounded_tr(radius)
                        } else {
                            cell.rounded_tl(radius)
                        }
                    });
                row.child(super::table::Layered::new(cell))
            }
            StripRow::Row(row_ix) => {
                let table = cx.entity().downgrade();
                // As high as the row, its lower line too: component lays
                // the row at the size's height where its own states none.
                let height = row
                    .style()
                    .size
                    .height
                    .unwrap_or_else(|| self.source.size(cx).table_row_height().into());
                let cell = cell
                    .h(height)
                    .debug_selector(move || format!("native-row-header-{row_ix}"))
                    .border_color(line)
                    .border_b(line_width)
                    .map(|cell| {
                        if rtl {
                            cell.border_l(line_width)
                        } else {
                            cell.border_r(line_width)
                        }
                    })
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        let _ = table.update(cx, |table, cx| {
                            table.focus_handle(cx).focus(window, cx);
                            if table.delegate().owned.get().is_some() {
                                let section = HeaderSection::Row(row_ix);
                                Self::header_pressed(table, section, event, cx);
                            } else if table.row_selectable {
                                table.set_selected_row(row_ix, cx);
                                Self::reveal(table, row_ix, cx);
                            }
                        });
                        cx.stop_propagation();
                    })
                    .when_some(place, |cell, place| {
                        cell.child(
                            canvas(move |own, _, _| place.set(Some(own)), |_, (), _, _| {})
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full(),
                        )
                    });
                row.child(cell)
            }
        }
    }

    /// The row the keys of the focused table are at, disabled or not: the
    /// current cell's row where the mirror moves one, else the row
    /// component's table selected, or the selected cell's; with none
    /// selected, and with none current under macOS' rules, whose focus makes
    /// none so, the first enabled one, which its keys choose first.
    fn focus_row(&self, cx: &App) -> Option<usize> {
        let current = self.current.get().get().map(|(row, _)| row);
        if self.held.get() && (current.is_some() || !self.appkit()) {
            return current;
        }
        match self.drawn_selection() {
            TableSelection::Row(row) | TableSelection::Cell(row, _) => Some(row),
            TableSelection::Column(_) | TableSelection::None => {
                (0..self.source.rows_count(cx)).find(|&row| !self.source.row_disabled(row, cx))
            }
        }
    }

    /// `row`, the element the source handed for row `row_ix`, `disabled` and
    /// `chosen` as given, with the focus ring the theme states for
    /// `list.row` while the focused table's keys are at the row
    /// ([`TableMirror::focus_row`]): round the element as high as the
    /// row, its lower line too, over its cells in a [`super::TableLayer`];
    /// outside one it lies over the row's own fills and under what a cell
    /// fills, as component adds the cells after it. A press on the row, its
    /// header too, but not on a scroll bar over it, takes the ring away.
    fn with_ring(
        &self,
        mut row: Stateful<Div>,
        row_ix: usize,
        (disabled, chosen): (bool, bool),
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> Stateful<Div> {
        let mut state = WidgetState::NONE;
        for (set, flag) in [
            (disabled, WidgetState::DISABLED),
            (chosen, WidgetState::SELECTED),
            (!self.focused, WidgetState::UNFOCUSED_VIEW),
        ] {
            if set {
                state |= flag;
            }
        }
        let current = self.focused && self.focus_row(cx) == Some(row_ix);
        let id = ElementId::from((
            ElementId::from(("native-table", cx.entity_id())),
            format!("row-{row_ix}"),
        ));
        let query = super::table_parts::table(state);
        if !super::part_rings::row_has_ring(query, cx) {
            return row;
        }
        row = row.capture_any_mouse_down(cx.listener(
            |table, event: &gpui::MouseDownEvent, _, cx| {
                if !Self::on_the_bar(table, event.position) {
                    Self::focus_cleared(table, cx);
                }
            },
        ));
        let seen = current.then(|| self.row_focus.shows());
        let Some(ring) = super::part_rings::row_ring(&id, query, seen, window, cx) else {
            return row;
        };
        let height = row
            .style()
            .size
            .height
            .unwrap_or_else(|| self.source.size(cx).table_row_height().into());
        let whole = div().absolute().top_0().left_0().w_full().h(height);
        row.child(super::table::Layered::new(ring.draw(whole, window)))
    }

    /// Where the [`super::TablePlace`] holding the table sets the radius of
    /// the header's outer top corners, which the header's
    /// [`super::TableParts`] are rendered with.
    pub(super) fn corner(&self) -> Rc<Cell<Option<Pixels>>> {
        self.corner.clone()
    }

    /// The application's column component lays at `ix`, and component's
    /// place of the application's column `ix`: the mapping is its own
    /// inverse. An index past the last column is given back as it is.
    pub fn column_at(&self, ix: usize, cx: &App) -> usize {
        self.mapped(ix, self.source.columns_count(cx))
    }

    fn mapped(&self, ix: usize, count: usize) -> usize {
        if !self.rtl {
            return ix;
        }
        count
            .checked_sub(1)
            .and_then(|last| last.checked_sub(ix))
            .unwrap_or(ix)
    }

    /// `event` with the application's column indices, and the widths of
    /// `TableEvent::ColumnWidthsChanged` in the application's order. Keeps
    /// those widths, so that a refresh or a change of direction lays them
    /// again.
    pub fn follow(&mut self, event: &TableEvent, cx: &App) -> TableEvent {
        let count = self.source.columns_count(cx);
        let col = |ix| self.mapped(ix, count);
        match event {
            TableEvent::SelectColumn(c) => TableEvent::SelectColumn(col(*c)),
            TableEvent::SelectCell(r, c) => TableEvent::SelectCell(*r, col(*c)),
            TableEvent::DoubleClickedCell(r, c) => TableEvent::DoubleClickedCell(*r, col(*c)),
            TableEvent::RightClickedCell(r, c) => TableEvent::RightClickedCell(*r, col(*c)),
            TableEvent::MoveColumn(from, to) => TableEvent::MoveColumn(col(*from), col(*to)),
            TableEvent::ColumnWidthsChanged(laid) => {
                let mut widths = laid.clone();
                if self.rtl {
                    widths.reverse();
                }
                self.widths = widths.iter().copied().map(Some).collect();
                TableEvent::ColumnWidthsChanged(widths)
            }
            other => other.clone(),
        }
    }

    /// The width of all the columns as laid.
    pub fn columns_width(&self, cx: &App) -> Pixels {
        (0..self.source.columns_count(cx))
            .map(|col| self.width(col, cx))
            .fold(px(0.), |sum, width| px(f32::from(sum) + f32::from(width)))
    }

    /// The application's column `col`'s width: a resize's, else the
    /// source's.
    pub(super) fn width(&self, col: usize, cx: &App) -> Pixels {
        self.widths
            .get(col)
            .copied()
            .flatten()
            .unwrap_or_else(|| self.source.column(col, cx).width)
    }

    fn keep_width(&mut self, col: usize, width: Pixels, count: usize) {
        if self.widths.len() < count {
            self.widths.resize(count, None);
        }
        if let Some(kept) = self.widths.get_mut(col) {
            *kept = Some(width);
        }
    }

    /// Whether a handle may resize the application's column `col` where the
    /// table's columns resize (`TableState::col_resizable`): the column
    /// does, and right to left it is not pinned at the end, where it stands
    /// at the left and would grow away from the pointer.
    fn resizes(&self, col: usize, cx: &App) -> bool {
        let column = self.source.column(col, cx);
        column.resizable && column.fixed != Some(ColumnFixed::Right)
    }

    /// Fits the application's column `col_ix` as `TableState::fit_col`
    /// does, in both directions: its content's width from
    /// [`TableSource::fit_column`] and the cell's padding, each part rounded
    /// up to a whole device pixel, within the column's least and largest
    /// width. Right to left its right edge stays. Returns whether the source
    /// gave a width.
    pub fn fit_col(
        table: &mut TableState<Self>,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let mirror = table.delegate();
        if !mirror.rtl {
            let laid = mirror.column_at(col_ix, cx);
            return table.fit_col(laid, window, cx);
        }
        if col_ix >= mirror.source.columns_count(cx)
            || !table.col_resizable
            || !mirror.resizes(col_ix, cx)
        {
            return false;
        }
        let column = mirror.source.column(col_ix, cx);
        let size = mirror.source.size(cx);
        let Some(content) = table.delegate_mut().fitted_content(col_ix, window, cx) else {
            return false;
        };
        let padding = column.paddings.unwrap_or_else(|| size.table_cell_padding());
        let scale = window.scale_factor();
        let device = |length: Pixels| (f32::from(length) * scale).ceil();
        let mut content_pixels = device(content);
        if px(content_pixels / scale) < content {
            content_pixels += 1.;
        }
        let width = content_pixels + device(padding.left) + device(padding.right);
        if Self::resize(table, col_ix, px(width / scale), cx) {
            Self::widths_changed(table, cx);
        }
        true
    }

    /// The content width a fit lays the application's column `col` to:
    /// [`TableSource::fit_column`]'s, and where the theme lays the header as
    /// `QHeaderView` does, at least its section's size hint
    /// ([`super::TableParts::contents_width`], kde-more.md K1117, the
    /// header's least section size included) less the cell's padding, as a
    /// double click on a `QHeaderView` section's edge sizes it to the
    /// greater of the section's size hint and its column's contents
    /// (K1146). Where any column sorts ([`Column::sort`]) the table is
    /// sortable and every section counts the sort indicator's room (K1145);
    /// no column shows an icon.
    fn fitted_content(
        &mut self,
        col: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> Option<Pixels> {
        let content = self.source.fit_column(col, window, cx)?;
        let column = self.source.column(col, cx);
        let size = self.source.size(cx);
        let sortable =
            (0..self.source.columns_count(cx)).any(|at| self.source.column(at, cx).sort.is_some());
        let hint = super::TableParts::of(cx, size).contents_width(&column.name, sortable, false);
        let padding = column.paddings.unwrap_or_else(|| size.table_cell_padding());
        Some(match hint {
            Some(hint) => content.max(px(f32::from(hint)
                - f32::from(padding.left)
                - f32::from(padding.right))),
            None => content,
        })
    }

    /// Resizes the application's column `col` to `width` within its least
    /// and largest width, its right edge kept where it scrolls; whether the
    /// width changed.
    fn resize(
        table: &mut TableState<Self>,
        col: usize,
        width: Pixels,
        cx: &mut TableCx<'_, S>,
    ) -> bool {
        let mirror = table.delegate();
        let count = mirror.source.columns_count(cx);
        let column = mirror.source.column(col, cx);
        let laid = mirror.mapped(col, count);
        let new = width.max(column.min_width).min(column.max_width);
        let old = table.col_width(laid).unwrap_or(column.width);
        if new == old {
            return false;
        }
        table.delegate_mut().keep_width(col, new, count);
        table.refresh(cx);
        if column.fixed.is_none() {
            let mut offset = table.horizontal_scroll_handle.offset();
            offset.x = px(f32::from(offset.x) - (f32::from(new) - f32::from(old)));
            table.horizontal_scroll_handle.set_offset(offset);
        }
        cx.notify();
        true
    }

    /// Emits component's `TableEvent::ColumnWidthsChanged`, in its order.
    fn widths_changed(table: &TableState<Self>, cx: &mut TableCx<'_, S>) {
        let count = table.delegate().source.columns_count(cx);
        let widths = (0..count).map_while(|laid| table.col_width(laid)).collect();
        cx.emit(TableEvent::ColumnWidthsChanged(widths));
    }

    /// Reads the layout direction again and lays the columns in it, the
    /// selection, the widths and the sort kept; a direction changed scrolls
    /// to the application's first column that is not pinned. The mirror runs it itself in the
    /// frame after a change it was not told of.
    pub fn redirect(table: &mut TableState<Self>, window: &mut Window, cx: &mut TableCx<'_, S>) {
        let _ = window;
        table.delegate_mut().redirecting = false;
        let rtl = LayoutDirection::global(cx).is_rtl();
        if table.delegate().rtl == rtl {
            return;
        }
        let count = table.delegate().source.columns_count(cx);
        let laid_widths: Vec<_> = (0..count).map_while(|laid| table.col_width(laid)).collect();
        let mirror = table.delegate_mut();
        for (laid, width) in laid_widths.into_iter().enumerate() {
            let col = mirror.mapped(laid, count);
            if width != mirror.source.column(col, cx).width {
                mirror.keep_width(col, width, count);
            }
        }
        let selection = match table.selection() {
            TableSelection::Column(c) => TableSelection::Column(table.delegate().mapped(c, count)),
            TableSelection::Cell(r, c) => {
                TableSelection::Cell(r, table.delegate().mapped(c, count))
            }
            other => other,
        };
        let mirror = table.delegate_mut();
        mirror.rtl = rtl;
        mirror.press = None;
        table.refresh(cx);
        let selection = match selection {
            TableSelection::Column(c) => TableSelection::Column(table.delegate().mapped(c, count)),
            TableSelection::Cell(r, c) => {
                TableSelection::Cell(r, table.delegate().mapped(c, count))
            }
            other => other,
        };
        if selection != TableSelection::None {
            table.set_selection(selection, cx);
        }
        Self::scroll_to_start(table, cx);
        cx.notify();
    }

    /// Scrolls to the application's first column that scrolls: one pinned
    /// stays in view by itself (`TableState::scroll_to_col`), and the
    /// columns next to it would stay out of view.
    fn scroll_to_start(table: &mut TableState<Self>, cx: &mut TableCx<'_, S>) {
        let mirror = table.delegate();
        let count = mirror.source.columns_count(cx);
        let pinned = table.col_fixed;
        let first =
            (0..count).find(|&col| !pinned || mirror.source.column(col, cx).fixed.is_none());
        let laid = first.map(|first| mirror.mapped(first, count));
        table.delegate_mut().start_pinned = Some(pinned);
        if let Some(laid) = laid {
            table.scroll_to_col(laid, cx);
        }
    }

    /// The handle at `edge` of the application's column `col`'s header
    /// cell, whose padding is `pad`: at its left edge its own, at its right
    /// edge that of the column at its right (`col - 1`); `None` where it
    /// resizes nothing.
    fn handle(
        &self,
        col: usize,
        edge: HandleEdge,
        pad: Edges<Pixels>,
        cx: &mut TableCx<'_, S>,
    ) -> Option<AnyElement> {
        let resized = match edge {
            HandleEdge::Left => col,
            HandleEdge::Right => col.checked_sub(1)?,
        };
        if !self.resizes(resized, cx) {
            return None;
        }
        // The column at a pinned column's right grows under it: its edge
        // would not follow the pointer, as component leaves no handle there
        // (`TableState::render_leading_resize_handle`).
        if edge == HandleEdge::Right
            && self.source.column(col, cx).fixed.is_some()
            && self.source.column(resized, cx).fixed.is_none()
        {
            return None;
        }
        let table = cx.entity_id();
        let id = match edge {
            HandleEdge::Left => ("native-table-resize", col),
            HandleEdge::Right => ("native-table-resize-next", col),
        };
        let group = SharedString::from(format!("native-table-resize:{col}"));
        let line = cx.theme().table_row_border;
        let hovered = cx.theme().border;
        let finish = |table: &mut TableState<Self>,
                      _: &gpui::MouseUpEvent,
                      _: &mut Window,
                      cx: &mut TableCx<'_, S>| {
            let Some(press) = table.delegate_mut().press.take() else {
                return;
            };
            if press.moved {
                Self::widths_changed(table, cx);
                cx.notify();
            }
        };
        Some(
            div()
                .id(id)
                .debug_selector(move || match edge {
                    HandleEdge::Left => format!("native-table-resize-{col}"),
                    HandleEdge::Right => format!("native-table-resize-next-{col}"),
                })
                .occlude()
                .cursor_col_resize()
                .absolute()
                .top(back(pad.top))
                .bottom(back(pad.bottom))
                .w(HANDLE)
                .map(|band| match edge {
                    HandleEdge::Left => band.left(back(pad.left)).group(group.clone()).child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(px(1.))
                            .bg(line)
                            .group_hover(group.clone(), |line| line.bg(hovered)),
                    ),
                    HandleEdge::Right => band.right(back(pad.right)),
                })
                .on_drag_move(
                    cx.listener(move |table, e: &DragMoveEvent<MirrorResize>, _, cx| {
                        let drag = *e.drag(cx);
                        if drag.table != cx.entity_id() || drag.col != resized {
                            return;
                        }
                        Self::drag_to(table, resized, e.event.position.x, cx);
                    }),
                )
                .on_drag(
                    MirrorResize {
                        table,
                        col: resized,
                    },
                    |drag, _, _, cx| {
                        cx.stop_propagation();
                        cx.new(|_| *drag)
                    },
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |table, e: &MouseDownEvent, window, cx| {
                        let mirror = table.delegate();
                        let count = mirror.source.columns_count(cx);
                        let laid = mirror.mapped(resized, count);
                        let width = table
                            .col_width(laid)
                            .unwrap_or_else(|| table.delegate().width(resized, cx));
                        table.delegate_mut().press = Some(Press {
                            col: resized,
                            x: e.position.x,
                            width,
                            moved: false,
                        });
                        if e.click_count == 1 {
                            table.delegate_mut().fitted = None;
                        } else if e.click_count == 2 && Self::fit_col(table, resized, window, cx) {
                            table.delegate_mut().fitted = Some(resized);
                        }
                    }),
                )
                .on_mouse_up(MouseButton::Left, cx.listener(finish))
                .on_mouse_up_out(MouseButton::Left, cx.listener(finish))
                .into_any_element(),
        )
    }

    /// A drag of the handle of the application's column `col` to `x`: the
    /// width at the press grown by how far the pointer has moved left since,
    /// as a reversed `QHeaderView` resizes (`firstPos - pos`). Where the
    /// theme lays the header as `QHeaderView` does
    /// (`list.header_line_placement` `AliasedClipped`), by `r(x₀) − r(x)`,
    /// `x₀` and `x` the pointer's x at the press and now in the header's
    /// view, the columns' scroll area, not mirrored, `r(v)` = `floor(v +
    /// 0.5)` (kde-more.md K1118: 108 of 108 moves).
    fn drag_to(table: &mut TableState<Self>, col: usize, x: Pixels, cx: &mut TableCx<'_, S>) {
        let view = Self::qt_header(cx).then(|| table.horizontal_scroll_handle.bounds().left());
        let mirror = table.delegate_mut();
        if mirror.fitted == Some(col) {
            return;
        }
        let Some(press) = mirror.press.as_mut().filter(|press| press.col == col) else {
            return;
        };
        press.moved = true;
        let moved = match view {
            Some(left) => {
                let r = |at: Pixels| (f32::from(at) - f32::from(left) + 0.5).floor();
                r(press.x) - r(x)
            }
            None => f32::from(press.x) - f32::from(x),
        };
        let width = px(f32::from(press.width) + moved);
        Self::resize(table, col, width, cx);
    }

    /// Whether the theme installed lays the header as `QHeaderView` does,
    /// `list.header_line_placement` `AliasedClipped`.
    fn qt_header(cx: &App) -> bool {
        use crate::ActiveNativeTheme as _;
        cx.native_theme()
            .and_then(|theme| theme.resolved(cx))
            .is_some_and(|r| {
                r.list.header_line_placement
                    == Some(native_theme::HeaderLinePlacement::AliasedClipped)
            })
    }
}

impl<S: TableSource> TableDelegate for TableMirror<S> {
    fn columns_count(&self, cx: &App) -> usize {
        self.source.columns_count(cx)
    }

    fn rows_count(&self, cx: &App) -> usize {
        self.source.rows_count(cx)
    }

    fn column(&self, col_ix: usize, cx: &App) -> Column {
        let col = self.column_at(col_ix, cx);
        let mut column = self.source.column(col, cx);
        if let Some(width) = self.widths.get(col).copied().flatten() {
            column.width = width;
        }
        if let (Some((sorted, sort)), Some(_)) = (self.sort, column.sort) {
            column.sort = Some(if sorted == col {
                sort
            } else {
                ColumnSort::Default
            });
        }
        if self.rtl {
            column.resizable = false;
            column.fixed = column.fixed.map(|side| match side {
                ColumnFixed::Left => ColumnFixed::Right,
                ColumnFixed::Right => ColumnFixed::Left,
            });
        }
        column
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) {
        let col = self.column_at(col_ix, cx);
        self.sort = Some((col, sort));
        self.source.perform_sort(col, sort, window, cx);
    }

    fn perform_multi_sort(
        &mut self,
        columns: &[(SharedString, ColumnSort)],
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) {
        self.source.perform_multi_sort(columns, window, cx);
    }

    fn fit_column(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> Option<Pixels> {
        let col = self.column_at(col_ix, cx);
        self.fitted_content(col, window, cx)
    }

    fn render_header(&mut self, window: &mut Window, cx: &mut TableCx<'_, S>) -> Stateful<Div> {
        if !self.redirecting && LayoutDirection::global(cx).is_rtl() != self.rtl {
            self.redirecting = true;
            cx.defer_in(window, Self::redirect);
        }
        // `state` chose the first column before the application could turn
        // the pinning off (`TableState::col_fixed`): chosen again where the
        // table is drawn with another pinning and the source pins a column,
        // else a scroll the application set itself since is kept. With no
        // column pinned the first column is the same under either pinning.
        if !self.drawn {
            self.drawn = true;
            cx.defer_in(window, |table, _, cx| {
                let mirror = table.delegate();
                let pins = (0..mirror.source.columns_count(cx))
                    .any(|col| mirror.source.column(col, cx).fixed.is_some());
                if pins && mirror.start_pinned != Some(table.col_fixed) {
                    Self::scroll_to_start(table, cx);
                }
            });
        }
        let holds = self
            .focus
            .as_ref()
            .is_some_and(|focus| focus.contains_focused(window, cx));
        self.focused = window.is_window_active() && holds;
        let keyboard = window.last_input_was_keyboard();
        self.row_focus.seen(holds, keyboard);
        if self.reselected.take() && holds {
            self.row_focus.moved(keyboard);
        }
        let rows = self.source.rows_count(cx);
        self.laid.set(rows);
        if let Some(row) = self.gnome_tabbed_into(window, cx) {
            cx.defer_in(window, move |table, _, cx| Self::reveal(table, row, cx));
        }
        // macOS' focus makes no row current, as in a list.
        let held = self.held.get() && !self.appkit();
        if !self.focused {
            self.forget_letters();
        }
        let source = &self.source;
        self.with_current(|current| {
            current.seen_skipping(held && self.focused, rows, |row| {
                source.row_disabled(row, cx)
            })
        });
        let row = if self.focused {
            self.focus_row(cx)
        } else {
            None
        };
        self.row_focus.stands(row, cx.background_executor().now());
        let header = super::table_parts::with_header_corner(self.corner.get(), || {
            self.source.render_header(window, cx)
        });
        self.with_strip(header, StripRow::Header, None, window, cx)
    }

    fn group_headers(&self, cx: &App) -> Option<Vec<Vec<ColumnGroup>>> {
        let mut rows = self.source.group_headers(cx)?;
        if self.rtl {
            let count = self.source.columns_count(cx);
            for row in &mut rows {
                row.reverse();
                // Groups over the first columns alone stand at the right:
                // component lays a row's groups from its first laid column,
                // so the columns they leave are given a group with no label
                // before them.
                let covered = row
                    .iter()
                    .fold(0_usize, |sum, group| sum.saturating_add(group.span));
                let left = count.saturating_sub(covered);
                if left > 0 {
                    row.insert(0, ColumnGroup::new("", left));
                }
            }
        }
        Some(rows)
    }

    fn render_group_th(
        &mut self,
        label: &SharedString,
        col_span: usize,
        width: Pixels,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> impl IntoElement {
        self.source
            .render_group_th(label, col_span, width, window, cx)
    }

    fn th_bg(&self, col_ix: usize, cx: &App) -> Option<Background> {
        self.source.th_bg(self.column_at(col_ix, cx), cx)
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> impl IntoElement {
        let col = self.column_at(col_ix, cx);
        // Where the mirror keeps the selection itself, the section of a
        // column that holds a selected item is drawn selected, every one
        // with rows selected (kde-more.md K248, K1172, K1182); not GNOME's.
        let head = self
            .owned
            .get()
            .filter(|_| !self.gnome())
            .map(|_| self.change_selection(|selection| selection.touches_column(col)));
        let content = super::table_parts::with_head(head, || {
            self.source.render_th(col, window, cx).into_any_element()
        });
        let column = self.source.column(col, cx);
        let size = self.source.size(cx);
        let pad = column.paddings.unwrap_or_else(|| size.table_cell_padding());
        // Where a press on the section is the mirror's, it is heard over
        // the whole cell but the sort icon and the resize handles, which
        // lie above it; it goes on to component, which then selects nothing
        // (`TableMirror::hear_headers`) and still drags the column where it
        // moves.
        let content = if self.headers.get() && self.held.get() {
            let table = cx.entity().downgrade();
            let press = div()
                .absolute()
                .top(back(pad.top))
                .right(back(pad.right))
                .bottom(back(pad.bottom))
                .left(back(pad.left))
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    let _ = table.update(cx, |table, cx| {
                        Self::header_pressed(table, HeaderSection::Column(col), event, cx);
                    });
                });
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(content)
                .child(press)
                .into_any_element()
        } else {
            content
        };
        if !self.rtl {
            return content;
        }
        // component ends the content that much short of a column's own
        // paddings, for its sort icon (`TableState::render_th`, `offset_pr`).
        let short = column.paddings.map_or(px(0.), |own| {
            px((f32::from(size.table_cell_padding().right) - f32::from(own.right)).max(0.0))
        });
        let next_pad = Edges {
            right: px(f32::from(pad.right) + f32::from(short)),
            ..pad
        };
        let table = cx.entity();
        let own = self
            .handle(col, HandleEdge::Left, pad, cx)
            .map(|band| Band::<S> {
                table: table.clone(),
                beside_sort: false,
                band,
            });
        let next = self
            .handle(col, HandleEdge::Right, next_pad, cx)
            .map(|band| Band::<S> {
                table,
                beside_sort: column.sort.is_some(),
                band,
            });
        h_flex()
            .relative()
            .size_full()
            .child(content)
            .children(own)
            .children(next)
            .into_any_element()
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> Stateful<Div> {
        let laid = row_ix < self.source.rows_count(cx);
        let disabled = laid && self.source.row_disabled(row_ix, cx);
        let place = self
            .body
            .clone()
            .filter(|_| laid)
            .map(|scroll| super::table_parts::RowPlace {
                scroll,
                ix: row_ix,
                height: self.source.size(cx).table_row_height(),
            });
        // A row the mirror keeps selected itself is drawn selected where it
        // selects rows; its cells fill themselves where it selects cells or
        // columns.
        let owned = self.owned.get().map(|(_, unit)| {
            laid && !disabled
                && unit == SelectionUnit::Rows
                && self.change_selection(|selection| selection.is_selected(row_ix, 0))
        });
        let chosen = !disabled
            && (owned == Some(true) || self.drawn_selection() == TableSelection::Row(row_ix));
        let state = super::table_parts::RowState {
            disabled,
            chosen,
            cells: self.cells.get(),
            owned,
            scale: Some(window.scale_factor()),
            place,
        };
        let row = super::table_parts::with_row(state, || self.source.render_tr(row_ix, window, cx));
        let at = if laid {
            StripRow::Row(row_ix)
        } else {
            StripRow::Filler
        };
        let strip: Option<StripPlace> =
            (disabled && self.owned.get().is_some()).then(StripPlace::default);
        let row = self.with_strip(row, at, strip.clone(), window, cx);
        let row = if laid {
            self.with_ring(row, row_ix, (disabled, chosen), window, cx)
        } else {
            row
        };
        if !disabled {
            return row;
        }
        // A press anywhere on a disabled row, its header, its bottom line and
        // the room past its last cell too, is the mirror's, taken before
        // component's row and row header take it: all but one on a scroll
        // bar laid over the row, at its far end or along the table's
        // bottom, which is the bar's, and a left one on its header where the
        // mirror keeps the selection itself, which is the section's
        // (kde-more.md K1265). Where no place moves the current cell it
        // gives the table the focus alone.
        let held = self.held.get();
        let table = cx.entity().downgrade();
        row.capture_any_mouse_down(move |event, window, cx| {
            let header = strip
                .as_ref()
                .and_then(|strip| strip.get())
                .is_some_and(|strip| strip.contains(&event.position));
            if header && event.button == MouseButton::Left {
                return;
            }
            let taken = table.update(cx, |table, cx| {
                if Self::on_the_bar(table, event.position) {
                    return false;
                }
                if held {
                    return Self::cell_pressed(table, (row_ix, 0), event, window, cx);
                }
                if event.button == MouseButton::Left {
                    table.focus_handle(cx).focus(window, cx);
                }
                true
            });
            if taken.unwrap_or(false) && event.button == MouseButton::Left {
                cx.stop_propagation();
            }
        })
    }

    fn context_menu(
        &mut self,
        row_ix: usize,
        menu: PopupMenu,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> PopupMenu {
        let menu = self.source.context_menu(row_ix, menu, window, cx);
        self.menu_given = !menu.is_empty();
        menu
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> impl IntoElement {
        let col = self.column_at(col_ix, cx);
        let held = self.held.get();
        let disabled = self.source.row_disabled(row_ix, cx);
        // Ringed only while unselected: its row in a table that selects
        // rows (kde-more.md K274 (1)), the cell, or its column, in one that
        // selects cells (K273 (1)); a disabled row is never drawn selected
        // (K275 (1), (5)).
        let owned = self
            .owned
            .get()
            .map(|(_, unit)| super::table_parts::OwnedCell {
                selected: !disabled
                    && self.change_selection(|selection| selection.is_selected(row_ix, col)),
                fills: unit != SelectionUnit::Rows,
            });
        let selected = match owned {
            Some(owned) => owned.selected,
            None => {
                !disabled
                    && match self.drawn_selection() {
                        TableSelection::Row(row) => row == row_ix,
                        TableSelection::Cell(row, laid) => row == row_ix && laid == col_ix,
                        TableSelection::Column(laid) => laid == col_ix,
                        TableSelection::None => false,
                    }
            }
        };
        let current = held && self.focused && !selected && self.current.get().is(row_ix, col);
        let press = held.then(|| {
            let table = cx.entity().downgrade();
            let press: super::table_parts::CellPress =
                Rc::new(move |event: &gpui::MouseDownEvent, window, cx| {
                    let taken = table.update(cx, |table, cx| {
                        Self::cell_pressed(table, (row_ix, col), event, window, cx)
                    });
                    if taken.unwrap_or(false) && event.button == MouseButton::Left {
                        cx.stop_propagation();
                    }
                });
            press
        });
        let release = held.then(|| {
            let table = cx.entity().downgrade();
            let release: super::table_parts::CellRelease =
                Rc::new(move |event: &gpui::MouseUpEvent, window, cx| {
                    let _ = table.update(cx, |table, cx| {
                        Self::cell_released(table, (row_ix, col), event, window, cx)
                    });
                });
            release
        });
        // component's table, which chooses a row by its click: at the press
        // where the theme says so, its click then choosing it again.
        let at_once = !held && !disabled && selects_at_press(cx) == Some(true);
        let press = press.or_else(|| {
            let table = cx.entity().downgrade();
            at_once.then(|| {
                let press: super::table_parts::CellPress =
                    Rc::new(move |event: &gpui::MouseDownEvent, _, cx| {
                        let m = event.modifiers;
                        if event.button != MouseButton::Left || m.shift || m.secondary(cx) {
                            return;
                        }
                        let _ = table.update(cx, |table, cx| {
                            if table.row_selectable && !table.cell_selectable {
                                table.set_selected_row(row_ix, cx);
                            }
                        });
                    });
                press
            })
        });
        let reach = held.then(|| {
            let table = cx.entity().downgrade();
            let reach: super::table_parts::CellPress =
                Rc::new(move |event: &gpui::MouseDownEvent, _, cx| {
                    let reached = table.update(cx, |table, _| {
                        // A scroll bar laid over the row takes its press.
                        if Self::on_the_bar(table, event.position) {
                            return;
                        }
                        let mirror = table.delegate();
                        let mut presses = mirror.presses.get();
                        presses.reached = Some((row_ix, col));
                        mirror.presses.set(presses);
                    });
                    if reached.is_ok() {
                        let table = table.clone();
                        cx.defer(move |cx| {
                            let _ = table.update(cx, Self::kept);
                        });
                    }
                });
            reach
        });
        let cell = super::table_parts::CurrentCell {
            current,
            disabled,
            column: self.drawn_selection() == TableSelection::Column(col_ix),
            chosen: selected,
            cells: self.cells.get(),
            owned,
            press,
            reach,
            release,
        };
        super::table_parts::with_current_cell(cell, || {
            self.source.render_td(row_ix, col, window, cx)
        })
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, cx: &App) -> Option<SharedString> {
        self.source
            .cell_label(row_ix, self.column_at(col_ix, cx), cx)
    }

    fn row_label(&self, row_ix: usize, cx: &App) -> Option<SharedString> {
        self.source.row_label(row_ix, cx)
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) {
        let count = self.source.columns_count(cx);
        let (from, to) = (self.mapped(col_ix, count), self.mapped(to_ix, count));
        if self.widths.len() < count {
            self.widths.resize(count, None);
        }
        if from < self.widths.len() && to < self.widths.len() {
            let width = self.widths.remove(from);
            self.widths.insert(to, width);
        }
        self.sort = self.sort.map(|(sorted, sort)| {
            let moved = if sorted == from {
                to
            } else if from < sorted && sorted <= to {
                sorted.saturating_sub(1)
            } else if to <= sorted && sorted < from {
                sorted.saturating_add(1)
            } else {
                sorted
            };
            (moved, sort)
        });
        self.source.move_column(from, to, window, cx);
    }

    fn render_empty(&mut self, window: &mut Window, cx: &mut TableCx<'_, S>) -> impl IntoElement {
        self.source.render_empty(window, cx)
    }

    fn loading(&self, cx: &App) -> bool {
        self.source.loading(cx)
    }

    fn has_more(&self, cx: &App) -> bool {
        self.source.has_more(cx)
    }

    fn load_more_threshold(&self) -> usize {
        self.source.load_more_threshold()
    }

    fn load_more(&mut self, window: &mut Window, cx: &mut TableCx<'_, S>) {
        self.source.load_more(window, cx);
    }

    /// The source's left to right; none right to left, where it would stand
    /// after the application's first column, and none in a
    /// [`super::TablePlace`], whose box ends at the last column.
    fn render_last_empty_col(
        &mut self,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) -> impl IntoElement {
        if self.rtl || self.placed.get() {
            return div().flex_shrink_0().into_any_element();
        }
        self.source
            .render_last_empty_col(window, cx)
            .into_any_element()
    }

    fn visible_rows_changed(
        &mut self,
        visible_range: Range<usize>,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) {
        self.source.visible_rows_changed(visible_range, window, cx);
    }

    fn visible_columns_changed(
        &mut self,
        visible_range: Range<usize>,
        window: &mut Window,
        cx: &mut TableCx<'_, S>,
    ) {
        if !self.rtl {
            self.source
                .visible_columns_changed(visible_range, window, cx);
            return;
        }
        // component tells the range among the columns that scroll
        // (`TableState::prepare_visible_body_cols`), which its `col_fixed`
        // decides: the table is read once it is no longer asking.
        cx.defer_in(window, move |table, window, cx| {
            let pinned = table.col_fixed;
            let mirror = table.delegate_mut();
            let count = mirror.source.columns_count(cx);
            let scrolling = (0..count)
                .filter(|&col| !pinned || mirror.source.column(col, cx).fixed.is_none())
                .count();
            let range = scrolling.saturating_sub(visible_range.end)
                ..scrolling.saturating_sub(visible_range.start);
            mirror.source.visible_columns_changed(range, window, cx);
        });
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize, cx: &App) -> String {
        self.source
            .cell_text(row_ix, self.column_at(col_ix, cx), cx)
    }
}
