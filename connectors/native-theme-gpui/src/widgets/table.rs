//! List rows and tables (0.8.3 spec, the gpui part, G7): [`TableLayer`]
//! paints a table in one layer, so a selected cell's text lies above the
//! fill component lays over the cell.

use gpui::{
    AnyElement, App, Bounds, Edges, Element, ElementId, Entity, Global, GlobalElementId,
    InspectorElementId, InteractiveElement as _, IntoElement, LayoutId, ParentElement as _, Pixels,
    RenderOnce, Styled as _, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_base::FocusableExt as _;
use gpui_component::table::{DataTable, TableDelegate as _, TableSelection, TableState};
use gpui_component::{ActiveTheme as _, h_flex};

use super::PartFrame;
use super::table_mirror::{TableMirror, TableSource};
use super::table_parts::{EmptyArea, TableParts};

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
/// GPUI Fast draws what a rounded clip holds in a scene of its own, outside
/// the layers open round the clip (gpui-fast `fast/rounded_clip_scene.rs`,
/// `compile`): the header of a table with component's border, whose top
/// corners it rounds (`TableState::header_corner_radius`), is then drawn
/// part by part, component's line at a column's edge above the separator.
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

/// The table a [`TablePlace`] holds, as built where it is given nothing,
/// else with component's border or without it and with its focus ring or
/// without it.
type PlacedTable = Box<dyn FnOnce(Option<(bool, bool)>) -> AnyElement>;

/// A table's place in its room (kde-more.md K246). Left to right the whole
/// room. Right to left a box as wide as the table's columns at the room's
/// right, as a reversed `QHeaderView` lays its sections from the right
/// (qtbase v6.12.1 `qheaderview.cpp`, `QHeaderView::paintEvent`); the room
/// before it is the header's empty area: a strip as high as the header
/// drawn as `list.header_rest`, with `list.header_separator` at its right
/// end where it is wider than one device pixel, as Breeze draws a reversed
/// header's empty area (breeze `breezestyle.cpp`,
/// `Style::drawHeaderEmptyAreaControl`), over the table's ground. Without
/// a 0.8.0 theme the strip is component's header: its fill and its line.
///
/// Where the columns are wider than the room the box is the room, and the
/// table scrolls. The box's width is the columns' rounded up to a whole
/// device pixel, with a cell-selecting table's strip of row headers
/// ([`TableMirror::cell_selectable`]).
///
/// Right to left, with a column or a cell selected, Home moves to the
/// application's first column, at the right, and End to its last, at the
/// left (kde-more.md K256); component's Left and Right already move to the
/// column at that side on the screen.
pub struct TablePlace {
    rtl: bool,
    /// Whether Home and End move the current column or cell.
    ends: bool,
    columns: Pixels,
    /// The cell padding of a cell-selecting table's row headers, where it
    /// shows them.
    row_header: Option<Edges<Pixels>>,
    header: Pixels,
    area: Option<EmptyArea>,
    table: PlacedTable,
    bordered: Option<bool>,
}

impl TablePlace {
    /// The place of `table`, the `DataTable` of `state`, whose parts are
    /// `parts`.
    pub fn new<S: TableSource>(
        state: &Entity<TableState<TableMirror<S>>>,
        parts: &TableParts,
        table: DataTable<TableMirror<S>>,
        cx: &App,
    ) -> Self {
        let table_state = state.read(cx);
        // component's Home and End move a column or a cell where one is
        // selected, else a row (`TableState::action_select_first_column`).
        let ends = matches!(
            table_state.selection(),
            TableSelection::Column(_) | TableSelection::Cell(..)
        );
        let mirror = table_state.delegate();
        let size = mirror.source().size(cx);
        let groups = match mirror.group_headers(cx) {
            Some(rows) => rows.len(),
            None => 0,
        };
        let row = parts
            .given_header_row_height()
            .unwrap_or_else(|| size.table_row_height());
        Self {
            rtl: mirror.right_to_left(),
            ends,
            columns: mirror.columns_width(cx),
            row_header: mirror.row_header_shown().then(|| size.table_cell_padding()),
            header: row * (groups + 1) as f32,
            area: parts.empty_area(),
            table: Box::new(move |look| match look {
                Some((bordered, ring)) => {
                    table.bordered(bordered).focus_ring(ring).into_any_element()
                }
                None => table.into_any_element(),
            }),
            bordered: None,
        }
    }

    /// component's border round the room (`DataTable::bordered`), for a
    /// table no frame of the crate's holds; right to left the table inside
    /// is then drawn without its border and its focus ring. Without this
    /// call left to right the table keeps its own, and right to left the
    /// room has none.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = Some(bordered);
        self
    }
}

impl RenderOnce for TablePlace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rtl,
            ends,
            columns,
            row_header,
            header,
            area,
            table,
            bordered,
        } = self;
        if !rtl {
            return table(bordered.map(|bordered| (bordered, true)));
        }
        super::keys::claim(cx);
        let scale = window.scale_factor();
        // component's strip of row headers (`TableState::render_row_header_cell`):
        // `w_3`, but no narrower than its cell padding and its line on the
        // right, `border_r_1`, which layout keeps whole.
        let strip = match row_header {
            Some(pad) => gpui::rems(0.75)
                .to_pixels(window.rem_size())
                .max(pad.left + pad.right + px(1.)),
            None => px(0.),
        };
        let width = px((f32::from(columns + strip) * scale).ceil() / scale);
        let framed = bordered == Some(true);
        let theme = cx.theme();
        let ground = area.as_ref().and_then(|area| area.ground);
        let empty = match &area {
            Some(area) => {
                let rest = PartFrame::new(&area.rest, "list.header_rest").ok();
                let separator = area.separator.map(|(fill, width)| {
                    canvas(
                        |_, _, _| {},
                        move |bounds, (), window, _| {
                            let scale = window.scale_factor();
                            if f32::from(bounds.size.width) * scale <= 1.0 {
                                return;
                            }
                            let width = width.max(px(1.0 / scale));
                            let line = Bounds::from_corners(
                                gpui::point(bounds.right() - width, bounds.top()),
                                bounds.bottom_right(),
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
                    .children(separator)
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
        h_flex()
            .debug_selector(|| "native-table-place".into())
            .when(ends, |room| room.key_context(super::keys::TABLE_ENDS))
            .size_full()
            .bg(theme.tokens.table)
            .when_some(ground, |room, ground| room.bg(ground))
            .when(framed, |room| {
                room.rounded(theme.radius)
                    .border_1()
                    .border_color(theme.border)
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(div().w_full().h(header).child(empty)),
            )
            .child(
                div()
                    .debug_selector(|| "native-table-place-box".into())
                    .h_full()
                    .w(width)
                    .max_w_full()
                    .flex_shrink_0()
                    .child(table(Some((false, !framed)))),
            )
            .into_any_element()
    }
}
