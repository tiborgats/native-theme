//! List rows and tables (0.8.3 spec, the gpui part, G7): [`TableLayer`]
//! paints a table in one layer, so a selected cell's text lies above the
//! fill component lays over the cell.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Edges, Element, ElementId, Entity, EntityId, FocusHandle,
    Focusable as _, Global, GlobalElementId, InspectorElementId, InteractiveElement as _,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, ParentElement as _, Pixels,
    RenderOnce, Styled as _, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_component::table::{
    DataTable, TableDelegate as _, TableEvent, TableSelection, TableState,
};
use gpui_component::{ActiveTheme as _, h_flex};

use super::frame::round_half_toward_zero;
use super::menu::PassedPress;
use super::reveal_wait::ended_by_keys;
use super::table_mirror::{AppKitRoom, GnomeRoom, Strip, TableMirror, TableSource, strip_width};
use super::table_parts::{EmptyArea, TableParts};
use super::{CurrentAct, CurrentKey, PartFrame, SelectMove};

/// How many [`TableLayer`]s are painting round the element being painted:
/// a [`Layered`] part paints in a layer of its own only inside one.
#[derive(Default)]
struct TableLayerDepth(usize);

impl Global for TableLayerDepth {}

/// Paints `child` in a layer of its own (gpui `Window::paint_layer`).
fn paint_in_layer(
    bounds: Bounds<Pixels>,
    child: &mut AnyElement,
    window: &mut Window,
    cx: &mut App,
) {
    #[cfg(feature = "gpui-fast")]
    window.paint_layer(bounds, |window| child.paint(window, cx));
    #[cfg(not(feature = "gpui-fast"))]
    {
        let _ = bounds;
        window.paint_layer(|window| child.paint(window, cx));
    }
}

/// What `paint` paints over `bounds`, in a layer of its own inside a
/// [`TableLayer`], as a [`Layered`] part is; outside one, in place.
pub(super) fn paint_over(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
    paint: impl FnOnce(&mut Window),
) {
    if !cx
        .try_global::<TableLayerDepth>()
        .is_some_and(|depth| depth.0 > 0)
    {
        paint(window);
        return;
    }
    #[cfg(feature = "gpui-fast")]
    window.paint_layer(bounds, paint);
    #[cfg(not(feature = "gpui-fast"))]
    {
        let _ = bounds;
        window.paint_layer(paint);
    }
}

/// `child`, a table, painted in one of gpui's layers (*Open* 13).
///
/// gpui draws a layer's own shapes at one place in the drawing order, by
/// their kind, and every layer painted inside it above them (gpui
/// `scene.rs`, `Scene::push_layer` and `insert_layer`; the same in GPUI
/// Fast). A line of text is a layer of its own (`text_system/line.rs`,
/// `paint_line`), so inside this one every text of the table lies above
/// every fill of it: the text of a selected cell above `table_active`, which
/// component lays over the cell after its content (`table/state.rs`,
/// `TableState::render_cell`), while what is painted after the table, a bar
/// floating over it or a sheet, lies above the whole of it. Within the
/// table the fills and lines keep the order they are painted in, and every
/// path and icon of the table (a mark, a sort arrow, an SVG or a picture)
/// lies above every fill of it too, as each kind is drawn after the quads;
/// a text is clipped where its cell is, at the header and at a fixed
/// column. A [`super::HeadCell`]'s fill and separator are painted in a
/// layer of their own inside it, above component's 1 px line at a resizable
/// column's edge, and its title and sort arrow in layers after that, above
/// the fill.
///
/// On GPUI Fast 0.1.25 the cell's layer and component's line come out at
/// one order, the line after it, so there component's line at a column's
/// edge lies above the separator in every table (limits.md, gpui's table
/// header on GPUI Fast).
pub struct TableLayer {
    child: AnyElement,
}

impl TableLayer {
    /// `child`, painted in one layer.
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl Element for TableLayer {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let depth = cx.default_global::<TableLayerDepth>();
        depth.0 = depth.0.saturating_add(1);
        paint_in_layer(bounds, &mut self.child, window, cx);
        let depth = cx.default_global::<TableLayerDepth>();
        depth.0 = depth.0.saturating_sub(1);
    }
}

/// `child`, a part of a table drawn over component's own lines, painted in
/// a layer of its own inside a [`TableLayer`], so it lies above every shape
/// the table paints in that layer; outside one, painted in place, as a
/// layer there would lie above what the window paints after the table too.
pub(crate) struct Layered {
    child: AnyElement,
}

impl Layered {
    /// `child`, painted in a layer of its own inside a [`TableLayer`].
    pub(crate) fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

impl Element for Layered {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if cx
            .try_global::<TableLayerDepth>()
            .is_some_and(|depth| depth.0 > 0)
        {
            paint_in_layer(bounds, &mut self.child, window, cx);
        } else {
            self.child.paint(window, cx);
        }
    }
}

/// A table's place in its room (kde-more.md K246, K256): a box as wide as
/// the table's columns at the room's left, right to left at its right, as
/// a reversed `QHeaderView` lays its sections from the right, so a row's
/// fill, the selected row's highlight and the grid end at the last
/// column's far edge. The room beside it is the header's empty area: a
/// strip as high as the header drawn as `list.header_rest`, with
/// `list.header_separator` at its edge against the columns where it is
/// wider than one device pixel, as Breeze draws a header's empty area
/// (K458: its line on the area's left column; right to left K454: on its
/// right column), over the table's ground. A press beside the box gives the
/// table the focus, as one below its rows does. Without a 0.8.0 theme the
/// strip is component's header: its fill and its line.
///
/// Left to right the box ends at the last column where the theme says the
/// rows end there (`list.rows_end_at_last_column` stated `true`, kde-breeze's);
/// elsewhere the table takes the room, its rows running across it after
/// the last column, as component lays them. Right to left the box ends at
/// the last column whatever the theme says (README Limits).
///
/// Where the columns are wider than the room the box is the room, and the
/// table scrolls. The box's width is the columns' as gpui lays each on
/// whole device pixels, with a cell-selecting table's strip of row headers
/// (`TableState::cell_selectable`, [`TableSource::row_headers`]), which
/// the mirror draws at the side the application's first column stands,
/// right to left at the right (kde-more.md K246), component's own kept off
/// (`TableState::row_header`), and the
/// table's box after its last column (`TableDelegate::render_last_empty_col`)
/// is none. The place sets the table's border itself, none unless asked
/// ([`TablePlace::bordered`]), whatever the table was given
/// (gpui-component's default is `true`): a bordered table keeps component's
/// rounded line round its own box, its header rounding its top corners
/// inside it (`TableState::header_corner_radius`, which rounds them only
/// in a bordered table), and so do the header's [`TableParts`] where they
/// reach those corners ([`TableParts::header`]); it lays its columns inside
/// that line, so the box
/// is wider by the line on each side, `border_1` as gpui lays a border
/// (`round_stroke_to_device_pixel`: at least one device pixel). The room
/// draws no border of its own, and its ground lies beside the box, not
/// under the table's rounded corners.
///
/// Under GNOME's lists (`list.interaction` `GtkListBox`) a table that selects
/// rows, by its source's mode or component's own flags, answers as a
/// `GtkColumnView` (gnome-rows.md GN-89.1 to GN-89.9). A left press gives it
/// the focus and makes its row current, and the release, wherever it is,
/// selects that row; where the source's mode selects several, Control turns
/// the row over, Shift selects the range from the anchor in place of the
/// rest, both beside it; the other buttons and a disabled row's press select
/// nothing and move no focus. Up, Down, Home, End and the page keys select
/// the row they reach, with Shift the range, with Control move the focus
/// alone; Space, with Control too, turns the current row over, and selects
/// it where one row is selected, with Shift selects it beside the others;
/// Ctrl+A selects every row and Ctrl+Shift+A
/// none; Enter tells `TableEvent::DoubleClickedRow`, the one way a table
/// tells that a row is activated; Tab moves the focus to the next row and
/// off the last one leaves the table, with Control at once. A column's
/// header selects nothing, and component's own `multiple` mode is not used.
///
/// Under macOS' lists (`list.interaction` `NsTableView`) such a table answers
/// as a [`super::SelectingList`] of its rows (macos-rows.md F2I-3, MAC-48.1),
/// with no row current by the focus alone: Up, Down and Home select the row
/// they reach, End scrolls to the end, the letters typed select the first
/// row whose text begins with them ([`super::TableSource::cell_text`] of the
/// first column, else [`super::TableSource::row_label`]), and a row pressed
/// while in view in part is scrolled whole after the theme's wait. Where the
/// source's mode selects several, Shift with Up, Down or a press selects the
/// range, a press with Command turns its row over and Command+A selects
/// every row; where it names no mode, component answers those. Left and
/// Right, which no row reads, are component's, and Page Up and Page Down
/// move by a page and select as component's, over the disabled rows.
///
/// Where the theme says when a left press chooses (`list.selects_at_press`),
/// at once or at the release over the same row, that goes before each of
/// these moments; component's table then chooses the row of a plain press at
/// once, a cell or a column still at the release.
///
/// The keys and presses below are a Qt item view's, taken where the theme
/// states it (`list.interaction` `QtItemView`, `kde-breeze`, K267); under
/// any other theme, and in a table of cells or columns under GNOME's and
/// macOS', which have no such view, the room claims no key, no cell is
/// current, and
/// component's `DataTable` answers the keys and presses itself, but for a
/// key that goes to a disabled row, which goes on to the next enabled one,
/// and a press on one, which gives the table the focus alone.
///
/// The keys move the mirror's current cell ([`TableMirror::current`]) as
/// Qt's table view moves its current index (kde-more.md K271, K273 to
/// K277), while the table itself has the focus, and select the cell they
/// move to, or its row, or its column in a table that selects columns alone
/// (K1182), or nothing in one that selects nothing (K1184), scrolled into
/// view as far as needed: Up and Down by rows, Page Up and Page Down
/// by the rows wholly in view, over the rows
/// [`super::TableSource::row_disabled`] names, Left and Right along the row
/// as they lie on the screen, Home and End to the application's first and
/// last column, right to left at the right and the left (K256), Tab and
/// Shift+Tab along the row and on to the next or the
/// last enabled row, selecting, the focus passing on where the wrap would
/// land on a disabled row (K277), Control with Home and End to the first
/// row's first cell and the last row's last; with Control the keys move and
/// select in a table that selects cells as without (K294), and in one
/// that selects rows or columns turn the one they reach over, unselected
/// where it was selected, else selected (K274, K277, K1182). Space selects
/// the current cell and
/// Control and Space toggles it. With no current cell each of them but
/// Space and Control with Space makes the first enabled row's first cell
/// current and selected. A press in the room on no enabled cell, on the
/// empty area, a scroll bar, a column's header or a disabled row, keeps the
/// current cell and the selection, and makes none current where none is,
/// while the table keeps the focus, or takes it where it had it not, and so
/// does a press on a column's header with Control or Shift (K274 (3), (6),
/// K276, K299, K300); in a table that
/// selects rows and not cells the place turns component's column selection
/// off at the first press (`TableState::col_selectable`), as a click on a
/// column's header there selects nothing. Shift+F10 opens no row's menu, as
/// component binds it, but goes on to the window (K1185).
pub struct TablePlace {
    rtl: bool,
    /// Whether the box ends at the last column.
    placed: bool,
    /// The columns' widths, in the application's order.
    columns: Vec<Pixels>,
    /// The cell padding of a cell-selecting table's row headers, where it
    /// shows them.
    row_header: Option<Edges<Pixels>>,
    /// Turns component's strip of row headers off, before the table renders.
    unstripped: Box<dyn FnOnce(&mut App)>,
    /// Hears the right presses the table answers ([`hear_menus`]).
    heard: HearMenus,
    /// The table's state.
    of: EntityId,
    header: Pixels,
    area: Option<EmptyArea>,
    /// The table, given its border.
    table: Box<dyn FnOnce(bool) -> AnyElement>,
    bordered: bool,
    /// The radius of the table's header's outer top corners, its mirror's
    /// ([`TableMirror::corner`]).
    corner: Rc<Cell<Option<Pixels>>>,
    /// The table's, which a press on the room beside it gives the focus.
    focus: FocusHandle,
    /// What a key and a press do to the current cell, where it is a Qt item
    /// view's.
    current: Option<OnCurrent>,
    /// What a key does before component's table takes it, where that takes
    /// the keys itself.
    stepped: Option<OnStep>,
    /// What a key and a press do where the table answers as GNOME's rows.
    gnome: Option<GnomeRoom>,
    /// What they do where the table answers as macOS' rows.
    appkit: Option<AppKitRoom>,
}

/// What a key ([`TableMirror::key`]) and a press in a [`TablePlace`]'s room
/// do to its table's current cell, while the table itself has the focus.
#[derive(Clone)]
struct OnCurrent {
    key: OnKey,
    /// Ctrl+A: whether the table took it ([`TableMirror::select_all`]).
    all: Rc<dyn Fn(&mut App) -> bool>,
    /// The Menu key: whether a menu opened ([`TableMirror::menu_pressed`]).
    menu: OnMenu,
    /// Whether the mirror keeps the selection itself, which then takes the
    /// keys with Shift.
    owned: bool,
    /// Where the table's box is recorded as it is painted
    /// ([`TableMirror::key_menu`]).
    view: Rc<Cell<Option<Bounds<Pixels>>>>,
    pressed: OnPress,
    /// The table drawn at a scale, its place painted
    /// ([`TableMirror::drawn_scrolled`]).
    drawn: OnDrawn,
    /// A key the table received ([`TableMirror::key_received`]).
    typed: Rc<dyn Fn(&mut App)>,
    /// Whether the table selects anything.
    chosen: Rc<dyn Fn(&App) -> bool>,
    focus: FocusHandle,
    /// A node of the room's beside the table, which Escape is passed on
    /// from to what holds the room, past component's table.
    beside: FocusHandle,
}

/// A [`TablePlace`]'s table drawn at a scale.
pub(super) type OnDrawn = Rc<dyn Fn(f32, &mut App)>;

/// What hears the right presses a [`TablePlace`]'s table answers.
type HearMenus = Box<dyn FnOnce(&mut Window, &mut App)>;

/// The Menu key in a [`TablePlace`]'s room: whether a menu opened.
type OnMenu = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// A key pressed in a [`TablePlace`]'s room, to its table, with Shift where
/// it says so: what the table made of it.
type OnKey = Rc<dyn Fn(CurrentKey, SelectMove, &mut App) -> CurrentAct>;

/// A press in a [`TablePlace`]'s room, to its table, before a cell takes
/// it.
pub(super) type OnPress = Rc<dyn Fn(&MouseDownEvent, &mut App)>;

/// A key component's table is to take, first to the mirror, which takes it
/// where it goes to a disabled row ([`TableMirror::stepped_over`]); whether
/// it did.
type OnStep = Rc<dyn Fn(CurrentKey, &mut App) -> bool>;

/// A key pressed in a [`TablePlace`]'s room, with Shift where it says so,
/// taken where its table has the focus.
type KeyIn = Rc<dyn Fn(CurrentKey, SelectMove, &mut Window, &mut App)>;

impl TablePlace {
    /// The place of `table`, the `DataTable` of `state`
    /// ([`TableMirror::data_table`]), whose parts are `parts`.
    pub fn new<S: TableSource>(
        state: &Entity<TableState<TableMirror<S>>>,
        parts: &TableParts,
        table: DataTable<TableMirror<S>>,
        cx: &App,
    ) -> Self {
        let table_state = state.read(cx);
        // Qt's table view's keys only where the theme states them
        // (`list.interaction`); elsewhere component's `DataTable` takes
        // every key itself.
        let qt = parts.qt_item_view();
        // GNOME's for a table of rows, as its column view.
        let named = table_state.delegate().source().selection_mode(cx);
        let gnome = parts.gtk_view() && TableMirror::of_rows(table_state, named);
        // macOS' for such a table, its lists being tables too.
        let appkit = parts.appkit_view() && TableMirror::of_rows(table_state, named);
        let held = qt || gnome || appkit;
        // The selection the mirror keeps itself, under those three alone
        // (`TableSource::selection_mode`).
        let owned = named.filter(|_| held);
        table_state.delegate().own(owned);
        table_state.delegate().hold_gnome(gnome);
        table_state.delegate().hold_appkit(appkit);
        // The current cell's keys stand in for component's, whatever the
        // table selects.
        let current = qt.then(|| {
            let (keyed, pressed) = (state.downgrade(), state.downgrade());
            let (drawn, typed, chosen) = (state.downgrade(), state.downgrade(), state.downgrade());
            let (all, menu) = (state.downgrade(), state.downgrade());
            OnCurrent {
                key: Rc::new(move |key, how, cx: &mut App| {
                    // A table that is gone takes no key.
                    keyed
                        .update(cx, |table, cx| TableMirror::key(table, key, how, cx))
                        .unwrap_or(CurrentAct::Nothing)
                }),
                all: Rc::new(move |cx: &mut App| {
                    all.update(cx, |table, cx| TableMirror::select_all(table, cx))
                        .unwrap_or(false)
                }),
                menu: Rc::new(move |window: &mut Window, cx: &mut App| {
                    menu.update(cx, |table, cx| TableMirror::menu_pressed(table, window, cx))
                        .unwrap_or(false)
                }),
                owned: owned.is_some(),
                view: table_state.delegate().view(),
                pressed: Rc::new(move |event: &MouseDownEvent, cx: &mut App| {
                    let _ = pressed.update(cx, |table, cx| {
                        table.delegate().pressed(event, cx);
                        // A press on a column's header in a table that
                        // selects rows alone gives the focus and nothing
                        // else (kde-more.md K274 (3), K276 (1)).
                        if table.row_selectable && !table.cell_selectable {
                            table.col_selectable = false;
                        }
                    });
                }),
                drawn: Rc::new(move |scale, cx: &mut App| {
                    let _ = drawn.update(cx, |table, _| TableMirror::drawn_scrolled(table, scale));
                }),
                typed: Rc::new(move |cx: &mut App| {
                    let _ = typed.update(cx, |table, _| TableMirror::key_received(table));
                }),
                chosen: Rc::new(move |cx: &App| {
                    chosen.upgrade().is_some_and(|table| {
                        let table = table.read(cx);
                        table.selection() != TableSelection::None
                            || !table.delegate().selection().is_empty()
                    })
                }),
                focus: table_state.focus_handle(cx),
                beside: cx.focus_handle(),
            }
        });
        if held {
            TableMirror::follow_selection(table_state, cx);
        } else {
            TableMirror::let_go(table_state);
        }
        let mirror = table_state.delegate();
        let size = mirror.source().size(cx);
        let cells = TableMirror::cells_drawn(table_state);
        let strip = (cells && mirror.source().row_headers(cx)).then(|| Strip {
            pad: size.table_cell_padding(),
            look: parts.strip(),
            selection: table_state.selection(),
        });
        mirror.show_strip(strip);
        mirror.select_cells(cells);
        TableMirror::hear_headers(table_state);
        let unstripped = state.downgrade();
        let rtl = mirror.right_to_left();
        let area = parts.empty_area();
        // Right to left the table stands at the room's right whatever the
        // theme says: component lays its box after the last column at its
        // own end, the left one.
        let placed = rtl || area.as_ref().is_some_and(|area| area.rows_end);
        mirror.place(placed);
        let groups = match mirror.group_headers(cx) {
            Some(rows) => rows.len(),
            None => 0,
        };
        let row = parts
            .given_header_row_height()
            .unwrap_or_else(|| size.table_row_height());
        // The widths the table draws now (`TableState::col_width`), which
        // follow a drag of component's handle on every move and a fit as it
        // happens; the mirror's kept widths only where the table has not
        // laid every column yet.
        let count = mirror.source().columns_count(cx);
        let laid: Option<Vec<Pixels>> = (0..count).map(|col| table_state.col_width(col)).collect();
        let columns = laid.unwrap_or_else(|| (0..count).map(|col| mirror.width(col, cx)).collect());
        Self {
            rtl,
            placed,
            columns,
            row_header: strip.map(|strip| strip.pad),
            unstripped: Box::new(move |cx| {
                let _ = unstripped.update(cx, |table, cx| {
                    TableMirror::hide_strip(table);
                    TableMirror::owned_flags(table, cx);
                });
            }),
            heard: {
                let state = state.clone();
                Box::new(move |window, cx| {
                    hear_menus(&state, window, cx);
                    stand(&state, window, cx);
                })
            },
            of: state.entity_id(),
            header: px(f32::from(row) * groups.saturating_add(1) as f32),
            area,
            table: Box::new(move |bordered| table.bordered(bordered).into_any_element()),
            bordered: false,
            corner: mirror.corner(),
            focus: table_state.focus_handle(cx),
            current,
            gnome: gnome.then(|| GnomeRoom::of(state)),
            appkit: appkit
                .then(|| AppKitRoom::of(state, table_state.focus_handle(cx), owned.is_some())),
            stepped: (!held).then(|| {
                let keyed = state.downgrade();
                let stepped: OnStep = Rc::new(move |key, cx: &mut App| {
                    keyed
                        .update(cx, |table, cx| TableMirror::stepped_over(table, key, cx))
                        .is_ok_and(|took| took)
                });
                stepped
            }),
        }
    }

    /// The table's own border, `DataTable::bordered`, for a table no frame
    /// of the crate's holds: component's rounded line round the box, which
    /// is as much wider, the header's parts rounded inside it as
    /// component's header; the room beside it has none.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// The table laid in the box inside `wrap`, an element of the
    /// application's own round it (a refinement of its text, a record of
    /// its bounds), which the application sizes to the box (`size_full`).
    #[must_use]
    pub fn around(mut self, wrap: impl FnOnce(AnyElement) -> AnyElement + 'static) -> Self {
        let table = self.table;
        self.table = Box::new(move |bordered| wrap(table(bordered)));
        self
    }
}

/// `room` taking, while its table itself has the focus, the keys that move
/// the table's current cell ([`TablePlace`]): component's actions for the
/// arrows, Home, End, Page Up and Page Down before its table takes them,
/// Space, Tab and the keys with Control in its own context, the focus
/// passed on along the window's order where the table does not take Tab
/// ([`CurrentAct::Leave`]); and noting a press in it before the press gives
/// the table the focus. Escape changes neither the current cell nor the
/// selection, and the table keeps the focus, as KDE's views do
/// (kde-more.md K381), where component's table clears its selection
/// (`TableState::action_cancel`) and keeps the key: it is passed on to what
/// holds the room from a node beside the table, so a dialog round it
/// closes (probe G5, K445: 27 of 27); with nothing selected it goes on as
/// component lets it.
///
/// The Menu key opens the source's menu where the
/// mirror says ([`TableMirror::menu_pressed`]). Where the mirror keeps the
/// selection itself ([`TableSource::selection_mode`]), the room also takes
/// the moving keys with Shift (component's `ExtendSelection` actions, and
/// Shift with Left and Right), Ctrl+Shift+Home and Ctrl+Shift+End as
/// Control's, and Ctrl+A, before component's table.
/// The modifiers `held` as the table is drawn are those a press in it was
/// made with.
fn current_keys(room: gpui::Div, current: OnCurrent, held: gpui::Modifiers) -> gpui::Div {
    use gpui_base::actions::{
        Cancel, ExtendSelectionDown, ExtendSelectionPageDown, ExtendSelectionPageUp,
        ExtendSelectionToFirst, ExtendSelectionToLast, ExtendSelectionUp, SelectDown, SelectFirst,
        SelectLast, SelectNextColumn, SelectPageDown, SelectPageUp, SelectPrevColumn, SelectUp,
    };
    use gpui_component::input::SelectAll;
    let OnCurrent {
        key: keyed,
        all,
        menu,
        owned,
        pressed,
        focus,
        typed,
        chosen,
        beside,
        ..
    } = current;
    let pressed_focus = focus.clone();
    let cancel_focus = focus.clone();
    let (menu_focus, all_focus) = (focus.clone(), focus.clone());
    // Escape passed on from beside the table, which the room lets go.
    let (passing, pass_from) = (Rc::new(Cell::new(false)), beside.clone());
    let typed_focus = focus.clone();
    let act: KeyIn = Rc::new(move |key, how, window, cx| {
        if !focus.is_focused(window) {
            return;
        }
        match keyed(key, how, cx) {
            CurrentAct::Leave { back: true } => window.focus_prev(cx),
            CurrentAct::Leave { back: false } => window.focus_next(cx),
            _ => {}
        }
        cx.stop_propagation();
    });
    let on_with = |key: CurrentKey, how: SelectMove| {
        let act = act.clone();
        move |window: &mut Window, cx: &mut App| act(key, how, window, cx)
    };
    let on = |key: CurrentKey| on_with(key, SelectMove::Plain);
    let shifted = |key: CurrentKey| on_with(key, SelectMove::Shift);
    let (shift_up, shift_down, shift_first, shift_last) = (
        shifted(CurrentKey::Up),
        shifted(CurrentKey::Down),
        shifted(CurrentKey::Home),
        shifted(CurrentKey::End),
    );
    let (shift_page_up, shift_page_down) =
        (shifted(CurrentKey::PageUp), shifted(CurrentKey::PageDown));
    let (up, down, left, right) = (
        on(CurrentKey::Up),
        on(CurrentKey::Down),
        on(CurrentKey::Left),
        on(CurrentKey::Right),
    );
    let (home, end, page_up, page_down) = (
        on(CurrentKey::Home),
        on(CurrentKey::End),
        on(CurrentKey::PageUp),
        on(CurrentKey::PageDown),
    );
    let context = if owned {
        super::keys::TABLE_SELECTS
    } else {
        super::keys::TABLE_KEYS
    };
    room.key_context(context)
        .capture_action(move |_: &SelectUp, window, cx| up(window, cx))
        .capture_action(move |_: &SelectDown, window, cx| down(window, cx))
        .capture_action(move |_: &SelectPrevColumn, window, cx| left(window, cx))
        .capture_action(move |_: &SelectNextColumn, window, cx| right(window, cx))
        .capture_action(move |_: &SelectFirst, window, cx| home(window, cx))
        .capture_action(move |_: &SelectLast, window, cx| end(window, cx))
        .capture_action(move |_: &SelectPageUp, window, cx| page_up(window, cx))
        .capture_action(move |_: &SelectPageDown, window, cx| page_down(window, cx))
        .capture_action(move |_: &Cancel, window, cx| {
            if passing.get() || !cancel_focus.is_focused(window) || !chosen(cx) {
                return;
            }
            passing.set(true);
            pass_from.dispatch_action(&Cancel, window, cx);
            passing.set(false);
            // After the dispatch, which starts with the propagation on.
            cx.stop_propagation();
        })
        .when(owned, |room| {
            room.capture_action(move |_: &ExtendSelectionUp, window, cx| shift_up(window, cx))
                .capture_action(move |_: &ExtendSelectionDown, window, cx| shift_down(window, cx))
                .capture_action(move |_: &ExtendSelectionToFirst, window, cx| {
                    shift_first(window, cx);
                })
                .capture_action(move |_: &ExtendSelectionToLast, window, cx| {
                    shift_last(window, cx);
                })
                .capture_action(move |_: &ExtendSelectionPageUp, window, cx| {
                    shift_page_up(window, cx);
                })
                .capture_action(move |_: &ExtendSelectionPageDown, window, cx| {
                    shift_page_down(window, cx);
                })
                .capture_action(move |_: &SelectAll, window, cx| {
                    if all_focus.is_focused(window) && all(cx) {
                        cx.stop_propagation();
                    }
                })
        })
        // The keys that end the wait a press started; a Tab does where the
        // table keeps the focus (`TableMirror::key`).
        .map(|room| {
            let focused = move |window: &Window, _: &App| typed_focus.is_focused(window);
            ended_by_keys(room, held, focused, move |cx| typed(cx))
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if is_menu_key(event) {
                if menu_focus.is_focused(window) && menu(window, cx) {
                    cx.stop_propagation();
                }
                return;
            }
            if let Some((key, how)) = control_key(event, owned, cx) {
                act(key, how, window, cx);
            }
        })
        .capture_any_mouse_down(move |event: &MouseDownEvent, window, cx| {
            pressed(event, cx);
            // A right press gives the focus as a left one (K293):
            // component's context menu stops it before gpui passes the
            // focus (`menu/context_menu.rs`, its `MouseDownEvent` listener).
            if event.button == MouseButton::Right {
                pressed_focus.focus(window, cx);
            }
        })
        .child(div().absolute().size_0().track_focus(&beside))
}

/// `room` whose table's keys are component's own, but for those that go to
/// a disabled row, which `stepped` takes first.
fn stepping_keys(room: gpui::Div, stepped: OnStep) -> gpui::Div {
    use gpui_base::actions::{
        SelectDown, SelectFirst, SelectLast, SelectPageDown, SelectPageUp, SelectUp,
    };
    let on = |key: CurrentKey| {
        let stepped = stepped.clone();
        move |cx: &mut App| {
            if stepped(key, cx) {
                cx.stop_propagation();
            }
        }
    };
    let (up, down) = (on(CurrentKey::Up), on(CurrentKey::Down));
    let (page_up, page_down) = (on(CurrentKey::PageUp), on(CurrentKey::PageDown));
    let (home, end) = (on(CurrentKey::Home), on(CurrentKey::End));
    room.capture_action(move |_: &SelectUp, _, cx| up(cx))
        .capture_action(move |_: &SelectDown, _, cx| down(cx))
        .capture_action(move |_: &SelectPageUp, _, cx| page_up(cx))
        .capture_action(move |_: &SelectPageDown, _, cx| page_down(cx))
        .capture_action(move |_: &SelectFirst, _, cx| home(cx))
        .capture_action(move |_: &SelectLast, _, cx| end(cx))
}

/// Whether `event` is the Menu key alone, which gpui names by its keysym,
/// `menu`.
pub(super) fn is_menu_key(event: &KeyDownEvent) -> bool {
    is_menu_stroke(&event.keystroke)
}

/// [`is_menu_key`] of a key's stroke, pressed or released.
pub(super) fn is_menu_stroke(stroke: &gpui::Keystroke) -> bool {
    let m = stroke.modifiers;
    stroke.key == "menu" && !(m.shift || m.alt || m.control || m.platform)
}

/// The key of the current cell's that `event` is, beside component's
/// actions: Space, Tab, and the moving keys with Control; where the mirror
/// keeps the selection itself (`owned`), Left and Right with Shift, and Home
/// and End with Control and Shift, as with Control alone (kde-more.md
/// K1275).
fn control_key(event: &KeyDownEvent, owned: bool, cx: &App) -> Option<(CurrentKey, SelectMove)> {
    let stroke = &event.keystroke;
    let m = stroke.modifiers;
    let control = m.secondary(cx);
    let plain = !m.shift && !m.alt;
    if owned && m.shift && !m.alt {
        let key = match (stroke.key.as_str(), control) {
            ("left", false) => Some((CurrentKey::Left, SelectMove::Shift)),
            ("right", false) => Some((CurrentKey::Right, SelectMove::Shift)),
            ("home", true) => Some((CurrentKey::ControlHome, SelectMove::Control)),
            ("end", true) => Some((CurrentKey::ControlEnd, SelectMove::Control)),
            _ => None,
        };
        if key.is_some() {
            return key;
        }
    }
    let key = match stroke.key.as_str() {
        "space" if plain && control => CurrentKey::ControlSpace,
        "space" if plain => CurrentKey::Space,
        "tab" if !m.alt => CurrentKey::Tab {
            back: m.shift,
            select: !control,
        },
        _ if !(plain && control) => return None,
        "left" => CurrentKey::ControlLeft,
        "right" => CurrentKey::ControlRight,
        "up" => CurrentKey::ControlUp,
        "down" => CurrentKey::ControlDown,
        "home" => CurrentKey::ControlHome,
        "end" => CurrentKey::ControlEnd,
        "pageup" => CurrentKey::ControlPageUp,
        "pagedown" => CurrentKey::ControlPageDown,
        _ => return None,
    };
    Some((key, SelectMove::Plain))
}

/// Opens, by a right press the table `state` answers on a row without a menu
/// of its own or on none, the menu of the [`super::NativeContextMenu`] round
/// the table: component's table stops the press whether or not it has a menu
/// to open (`table/state.rs`, its root's `context_menu`), and tells each one
/// it answers. It builds its own menu before the last step here.
fn hear_menus<S: TableSource>(
    state: &Entity<TableState<TableMirror<S>>>,
    window: &mut Window,
    cx: &mut App,
) {
    let of = state.entity_id();
    window.use_keyed_state(("native-table-menus", of), cx, |window, cx| {
        window.subscribe(state, cx, move |state, event: &TableEvent, window, cx| {
            if !matches!(
                event,
                TableEvent::RightClickedRow(_) | TableEvent::RightClickedCell(..)
            ) {
                return;
            }
            let Some(press) = PassedPress::take_of(of, cx) else {
                return;
            };
            state.update(cx, |table, _| table.delegate_mut().menu_awaited());
            let asked = state.downgrade();
            window.defer(cx, move |window, cx| {
                let given = asked
                    .read_with(cx, |table, _| table.delegate().menu_given())
                    .is_ok_and(|given| given);
                if !given {
                    press.open(window, cx);
                }
            });
        })
    });
}

/// What the window keeps of a [`TablePlace`] as long as it is drawn.
struct Standing;

/// Marks the table `state` as standing in the [`TablePlace`] being drawn, and
/// as standing in none once the window draws that place no more
/// ([`TableMirror::place_left`]): the window then lets go of what it keeps
/// of it, whether or not the table itself is still drawn.
fn stand<S: TableSource>(
    state: &Entity<TableState<TableMirror<S>>>,
    window: &mut Window,
    cx: &mut App,
) {
    let of = state.entity_id();
    let standing = window.use_keyed_state(("native-table-standing", of), cx, |_, cx| {
        let (place, left) = (cx.entity_id(), state.downgrade());
        cx.on_release(move |_: &mut Standing, cx| {
            // An error is a table gone with its place.
            let _ = left.update(cx, |table, cx| TableMirror::place_left(table, place, cx));
        })
        .detach();
        Standing
    });
    state.read(cx).delegate().stands_in(standing.entity_id());
}

impl RenderOnce for TablePlace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rtl,
            placed,
            columns,
            row_header,
            unstripped,
            heard,
            of,
            header,
            area,
            table,
            bordered,
            corner,
            focus,
            current,
            stepped,
            gnome,
            appkit,
        } = self;
        super::keys::claim(cx);
        unstripped(cx);
        heard(window, cx);
        let scale = window.scale_factor();
        let strip = match row_header {
            Some(pad) => strip_width(pad, window),
            None => px(0.),
        };
        // The table's line on each side, component's `border_1`, where it
        // has one.
        let line = if bordered {
            super::frame::snapped_stroke(1.0, scale)
        } else {
            0.0
        };
        // gpui lays each column, and the strip, on whole device pixels,
        // halves toward zero (gpui 0.3.0 and GPUI Fast `util.rs`
        // `round_to_device_pixel`), so the box is as wide as those, and the
        // table has nothing to scroll where its columns fit.
        let device = |logical: Pixels| round_half_toward_zero(f32::from(logical) * scale);
        let laid = columns.iter().copied().map(device).sum::<f32>() + device(strip);
        let width = px((laid + 2.0 * line * scale) / scale);
        // Right to left the empty area's line stays where the columns'
        // unrounded sum, rounded up, puts the box's edge: KDE's column in 9
        // of K454's 12 readings (review 19 of the gpui lane, M1).
        let sum = columns.iter().copied().map(f32::from).sum::<f32>() + f32::from(strip);
        let shift = (sum * scale).ceil() - laid;
        corner.set(bordered.then(|| px((f32::from(cx.theme().radius) - 1.0).max(0.0))));
        let table = table(bordered);
        let theme = cx.theme();
        let ground = area.as_ref().and_then(|area| area.ground);
        let empty = match &area {
            Some(area) => {
                let rest = PartFrame::new(&area.rest, "list.header_rest").ok();
                let rule = area.raster_rule;
                let separator = area.separator.map(|(fill, width)| {
                    canvas(
                        |_, _, _| {},
                        move |bounds, (), window, _| {
                            let scale = window.scale_factor();
                            if f32::from(bounds.size.width) * scale <= 1.0 {
                                return;
                            }
                            let fill =
                                super::table_parts::thin_share(rule, fill, f32::from(width), scale);
                            // Right to left `QHeaderView` lays the empty
                            // area's rect one pixel wider, its sections one
                            // pixel right, and Breeze's aliased line lies at
                            // its last column, centred on the area's edge
                            // against the sections: column 71 of the probe's
                            // header at 1, device columns 141 and 142 at 2
                            // (probe G10, K454). Below 1 on the device
                            // column the columns' unrounded sum, rounded
                            // up, puts the area's edge at, `shift` left of
                            // the box's, where KDE draws floor(s × x): KDE's
                            // column in 9 of K454's 12 readings, one left of
                            // it in 3 (limits, 'gpui's tables right to left
                            // below 1, a section's separator').
                            let left = if rtl {
                                let s = super::frame::device_scale(scale);
                                let edge = s
                                    .mul_add(
                                        f64::from(f32::from(bounds.right())),
                                        -f64::from(shift),
                                    )
                                    .round();
                                let half = (s * f64::from(f32::from(width)) / 2.0).floor();
                                ((edge - half) / s) as f32
                            } else {
                                f32::from(bounds.left())
                            };
                            let width = width.max(px(1.0 / scale));
                            let line = Bounds::new(
                                gpui::point(px(left), bounds.top()),
                                gpui::size(width, bounds.size.height),
                            );
                            window.paint_quad(gpui::fill(line, fill));
                        },
                    )
                    .absolute()
                    .inset_0()
                });
                div()
                    .debug_selector(|| "native-table-place-rest".into())
                    .relative()
                    .size_full()
                    .children(rest.map(|rest| rest.size_full()))
                    .children(separator.map(|line| {
                        // Over the header's sections, which are painted in
                        // layers of their own.
                        Layered::new(div().absolute().inset_0().child(line))
                    }))
                    .into_any_element()
            }
            // component's header row: its fill and its line below
            // (`TableState::render_table_header`, `border_b_1`).
            None => div()
                .size_full()
                .bg(theme.tokens.table_head)
                .border_b_1()
                .border_color(theme.border)
                .into_any_element(),
        };
        // Beside the box the table's ground, the strip level with the
        // header inside the table's line. A press on it is the table's, as
        // one below the rows is, where gpui passes the focus itself.
        let empty = div()
            .on_any_mouse_down(move |_, window, cx| {
                focus.focus(window, cx);
                window.prevent_default();
            })
            .flex_1()
            .min_w_0()
            .h_full()
            .pt(px(line))
            .bg(theme.tokens.table)
            .when_some(ground, |empty, ground| empty.bg(ground))
            .child(div().w_full().h(header).child(empty));
        // What hears the table drawn, where a press may start a wait.
        let drawn = current
            .as_ref()
            .map(|current| current.drawn.clone())
            .or_else(|| appkit.as_ref().map(AppKitRoom::drawn));
        let boxed = div()
            .debug_selector(|| "native-table-place-box".into())
            .h_full()
            .map(|boxed| {
                if placed {
                    boxed.w(width).max_w_full().flex_shrink_0()
                } else {
                    boxed.flex_1().min_w_0()
                }
            })
            .child(table)
            .children(drawn.map(|drawn| {
                // Painted after the table, whose layout has then clamped
                // its scroll.
                canvas(
                    |_, _, _| {},
                    move |_, (), window, cx| drawn(window.scale_factor(), cx),
                )
                .absolute()
                .size_0()
            }))
            .children(current.as_ref().map(|current| {
                // The box, the view whose middle the Menu key opens at with
                // no current cell.
                let view = current.view.clone();
                canvas(move |bounds, _, _| view.set(Some(bounds)), |_, (), _, _| {})
                    .absolute()
                    .inset_0()
            }));
        h_flex()
            .debug_selector(|| "native-table-place".into())
            .capture_any_mouse_down(move |event: &MouseDownEvent, _, cx| {
                if event.button == MouseButton::Right {
                    PassedPress::in_table(of, cx);
                }
            })
            .when_some(current, |room, current| {
                current_keys(room, current, window.modifiers())
            })
            .when_some(stepped, stepping_keys)
            .when_some(gnome, |room, rows| rows.answering(room, window, cx))
            .when_some(appkit, |room, rows| rows.answering(room, window, cx))
            .size_full()
            .map(|room| {
                if !placed {
                    room.child(boxed)
                } else if rtl {
                    // Laid at the left but painted after the box: its line
                    // lies on the box's first column (K454).
                    room.flex_row_reverse().child(boxed).child(empty)
                } else {
                    room.child(boxed).child(empty)
                }
            })
            .into_any_element()
    }
}
