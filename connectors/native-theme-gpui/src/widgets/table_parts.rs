//! A table's parts (0.8.3 spec, the gpui part, G7): [`TableParts`], what a
//! `TableDelegate` hands component's `DataTable` for its header cells, rows
//! and cells, drawn from `list.header`, `list.header_separator`,
//! `list.sort_arrow`, `list.highlight` and `list.item_label`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClickEvent, ContentMask, Div, Edges, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, MouseDownEvent, ParentElement as _, Pixels, RenderOnce,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use gpui_base::{LayoutDirection, Placement};
use gpui_component::table::ColumnSort;
use gpui_component::{ActiveTheme as _, Icon, IconName, Size};
use native_theme::{
    Color, HeaderLinePlacement, IconStated, IconStyle, ListInteraction, ListKind, ListQuery,
    ListVariant, MarkShape, PartStated, PartStyle, RasterRule, ResolvedTheme, TextStated,
    TitleAlign, WidgetState,
};

use super::dim::Dim;
use super::frame::{
    Fading, FramePointer, Group, Spot, Within, device_scale, pixel_share, pointer_area, thin_pen,
    under_pointer,
};
use super::interaction::Toolkit;
use super::list_row::row_bar;
use super::table::{Layered, paint_over};
use super::{
    FrameLook, FrameParts, Mark, PartFrame, ThemeSource, colour_at, item_icon_opacity, item_opacity,
};
use crate::Mapped;

thread_local! {
    /// The radius of the outer top corners of the header being rendered,
    /// in a bordered [`super::TablePlace`] ([`with_header_corner`]).
    static HEADER_CORNER: Cell<Option<Pixels>> = const { Cell::new(None) };
    /// What its [`super::TableMirror`] tells of the cell being rendered
    /// ([`with_current_cell`]).
    static CURRENT_CELL: RefCell<CurrentCell> = RefCell::new(CurrentCell::default());
    /// Whether the header cell being rendered is drawn selected, where its
    /// [`super::TableMirror`] keeps the selection itself ([`with_head`]).
    static HEAD: Cell<Option<bool>> = const { Cell::new(None) };
    /// Whether the row being rendered is disabled, whether its table draws
    /// it selected, and its window's scale ([`with_row`]).
    static ROW: RefCell<RowState> = const {
        RefCell::new(RowState {
            disabled: false,
            chosen: false,
            cells: false,
            owned: None,
            scale: None,
            place: None,
        })
    };
}

/// What a [`super::TableMirror`] tells of the row it renders.
#[derive(Clone, Default)]
pub(super) struct RowState {
    /// Whether it is disabled ([`super::TableSource::row_disabled`]).
    pub(super) disabled: bool,
    /// Whether its table selects it, which then draws no hover on it.
    pub(super) chosen: bool,
    /// Whether its table selects cells (`TableState::cell_selectable`).
    pub(super) cells: bool,
    /// Whether it is drawn selected, where its mirror keeps the selection
    /// itself ([`super::TableSource::selection_mode`]): it stands over what
    /// the application tells [`TableParts::row`].
    pub(super) owned: Option<bool>,
    /// The scale of the window it is drawn in, where known.
    pub(super) scale: Option<f32>,
    /// Where it lies in its table's body, where known.
    pub(super) place: Option<RowPlace>,
}

/// Where a row lies in its table's body: the body's scroll, whose
/// viewport's top is the first row's top at rest, its index and the rows'
/// stated height, from which its edges' logical places in the window are
/// read unrounded ([`RowPlace::edges`]).
#[derive(Clone)]
pub(super) struct RowPlace {
    pub(super) scroll: gpui::UniformListScrollHandle,
    pub(super) ix: usize,
    pub(super) height: Pixels,
}

impl RowPlace {
    /// The row's top and bottom edges' logical y in the window, unrounded:
    /// the body's top, plus the index times the rows' height, less the
    /// scroll; `None` while the body's scroll is borrowed.
    fn edges(&self) -> Option<[f32; 2]> {
        let scroll = self.scroll.0.try_borrow().ok()?;
        let body = f32::from(scroll.base_handle.bounds().top());
        let offset = f32::from(scroll.base_handle.offset().y);
        let height = f32::from(self.height);
        let top = body + self.ix as f32 * height + offset;
        Some([top, top + height])
    }
}

/// What a press on a table's cell tells its [`super::TableMirror`], before
/// component's own press: the cell then takes the press where it stops it.
pub(super) type CellPress = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// What a release over a table's cell tells its [`super::TableMirror`],
/// before component hears it.
pub(super) type CellRelease = Rc<dyn Fn(&gpui::MouseUpEvent, &mut Window, &mut App)>;

/// What a [`super::TableMirror`] tells of the cell it renders.
#[derive(Clone, Default)]
pub(super) struct CurrentCell {
    /// Whether it is its focused view's current one, unselected.
    pub(super) current: bool,
    /// Whether its row is disabled ([`super::TableSource::row_disabled`]).
    pub(super) disabled: bool,
    /// Whether its column is the one its table selects.
    pub(super) column: bool,
    /// Whether its table selects it, or its row in a table that selects
    /// rows, which then draws no hover on it.
    pub(super) chosen: bool,
    /// Whether its table selects cells (`TableState::cell_selectable`).
    pub(super) cells: bool,
    /// Whether it is drawn selected, where its mirror keeps the selection
    /// itself ([`super::TableSource::selection_mode`]), and whether it
    /// fills itself then, as a cell or a column selected, which component
    /// does not fill: it stands over what the application tells
    /// [`TableParts::cell`].
    pub(super) owned: Option<OwnedCell>,
    /// What a press on it tells its table.
    pub(super) press: Option<CellPress>,
    /// What a press on it tells its table before its content hears it, the
    /// content then keeping it or not.
    pub(super) reach: Option<CellPress>,
    /// What a release over it tells its table.
    pub(super) release: Option<CellRelease>,
}

/// A cell whose [`super::TableMirror`] keeps the selection itself
/// ([`CurrentCell::owned`]).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct OwnedCell {
    /// Whether it is selected: itself, its row or its column.
    pub(super) selected: bool,
    /// Whether it draws the selected fill itself: a selected cell or column,
    /// where no row's fill lies under it.
    pub(super) fills: bool,
}

/// `render`, the rendering of a table's cell, of which `cell` tells: the
/// [`TableCell`] made in it then rings itself, draws its disabled row's
/// look and tells its press.
pub(super) fn with_current_cell<T>(cell: CurrentCell, render: impl FnOnce() -> T) -> T {
    let outer = CURRENT_CELL.replace(cell);
    let rendered = render();
    CURRENT_CELL.set(outer);
    rendered
}

/// `render`, the rendering of a table's row, of which `row` tells: the row
/// [`TableParts::row`] makes in it is then drawn as a disabled row where it
/// is disabled, and with no hover where its table selects it.
pub(super) fn with_row<T>(row: RowState, render: impl FnOnce() -> T) -> T {
    let outer = ROW.replace(row);
    let rendered = render();
    ROW.set(outer);
    rendered
}

/// `render`, the rendering of a table's header cell (`render_th`), where its
/// [`super::TableMirror`] keeps the selection itself, `selected` whether its
/// column holds a selected item: the [`HeadCell`] made in it is then drawn
/// so, whatever the application tells [`HeadCell::selected`] (kde-more.md
/// K1172, K1182).
pub(super) fn with_head<T>(selected: Option<bool>, render: impl FnOnce() -> T) -> T {
    let outer = HEAD.replace(selected);
    let rendered = render();
    HEAD.set(outer);
    rendered
}

/// `render`, the rendering of a table's header, with its outer top corners
/// `corner` round: component's (`TableState::header_corner_radius`), its
/// border's less 1 px, in a bordered [`super::TablePlace`], which the
/// header's [`TableParts`] round their parts at those corners by. A table
/// in one of its cells is rendered after `render` returns, and so keeps its
/// own.
pub(super) fn with_header_corner<T>(corner: Option<Pixels>, render: impl FnOnce() -> T) -> T {
    let outer = HEADER_CORNER.replace(corner);
    let header = render();
    HEADER_CORNER.set(outer);
    header
}

/// The group a table row names itself by, whose hover its outline follows.
const ROW_GROUP: &str = "native-table-row";

/// The width component draws a row's line along its lower edge at, 1 px
/// (`border_b_1`, `table/state.rs`, `TableState::render_table_row`): the
/// grid's width where the theme states no `list.grid_width`
/// ([`TableLook::grid_width`]), and the line a header row of
/// [`TableParts::header`] stands on.
const GRID_LINE: f32 = 1.0;

/// How wide the lines of the theme's grid are, which a table's cells hold
/// along their lower edge and down their far one ([`TableLook::grid_width`]);
/// `None` where it states no grid shown (`list.grid_shown`).
pub(super) fn grid_line_width(cx: &App) -> Option<f32> {
    let ThemeSource::Next(r) = ThemeSource::of(cx)?;
    (r.list.grid_shown == Some(true)).then(|| r.list.grid_width.unwrap_or(GRID_LINE))
}

/// How far right of its column a reversed `QHeaderView` draws a section,
/// in pixels (kde-more.md K246 measured it: the separator in a section's
/// second column; K454: one column right of its mirrored place), its title
/// and its sort arrow too, where the theme states `QHeaderView`'s line
/// placement (`list.header_line_placement` `AliasedClipped`); else they stand
/// at their mirrored place, as gpui-component's header cells do.
const RTL_SECTION_SHIFT: f32 = 1.0;

/// `length` back from an edge: a child placed that far outside its parent,
/// over the padding component's cell gives it.
fn back(length: Pixels) -> Pixels {
    px(-f32::from(length))
}

/// A table's query at `state`: `list.*` asked for a table
/// (`ListVariant::Table`), whose highlight kde-breeze lays over the whole
/// cell with square corners.
pub(super) fn table(state: WidgetState) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant: ListVariant::Table,
        alternate: false,
    })
}

/// The sort arrow a header cell draws: `marks.arrow` at its size and
/// stroke, in its colour where stated, and which way an ascending sort
/// points it.
#[derive(Clone, Debug)]
struct SortArrow {
    shape: MarkShape,
    size: f32,
    stroke: f32,
    colour: Option<Hsla>,
    ascending_up: bool,
}

/// What a selected row paints at one focus of its view: `list.highlight`'s
/// fill at rest and under the pointer, its outline under the pointer, and
/// `list.item_label`'s colour, each where stated.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct RowLook {
    fill: Option<Hsla>,
    hover_fill: Option<Hsla>,
    hover_edge: Option<(Hsla, Pixels)>,
    pub(super) text: Option<Hsla>,
    /// What dims its cells' content ([`item_opacity`]).
    opacity: Option<f32>,
}

/// What a disabled view's rows paint over component's, which has no such
/// state: the ground, an alternate row's, and an unselected row's text and
/// what dims its cells' content ([`item_opacity`]).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DisabledRows {
    ground: Option<Hsla>,
    alternate: Option<Hsla>,
    pub(super) text: Option<Hsla>,
    opacity: Option<f32>,
}

/// What a cell under the pointer draws over its whole box, the hovered
/// cell alone (kde-more.md K217, K275 (1)): `list.highlight`'s fill and its
/// line, each where stated.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct CellHover {
    fill: Option<Hsla>,
    edge: Option<(Hsla, Pixels)>,
}

/// A row's own ground, which an enabled view's unselected row draws under
/// the pointer over component's whole-row hover: `list.row`'s fill, else
/// `list.container`'s, and an alternate row's.
#[derive(Clone, Copy, Debug, Default)]
struct Ground {
    ground: Option<Hsla>,
    alternate: Option<Hsla>,
}

/// What a disabled row of an enabled view draws (kde-more.md K275 (1)):
/// its ground, the view's, over component's hover and selected fills;
/// under the pointer the hovered cell alone filled and outlined, as an
/// enabled view's cell hover (K217); its text. Each where stated.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct OffRows {
    /// `list.row(DISABLED)`'s fill, else `list.container`'s, and an
    /// alternate row's: `list.row(DISABLED)`'s alternate fill.
    ground: Ground,
    /// `list.item_label(DISABLED)`'s colour.
    text: Option<Hsla>,
    /// What dims its cells' content ([`item_opacity`]).
    opacity: Option<f32>,
    /// In a view with and without the focus: `list.item_label` with
    /// `DISABLED` and `HOVER`, `list.highlight`'s fill and line there.
    hover_text: [Option<Hsla>; 2],
    hover: [CellHover; 2],
    /// Its cell in the view's selected column, in a view with and without
    /// the focus.
    column: [OffColumn; 2],
}

/// What a disabled row's cell draws in its view's selected column, whose
/// fill, an enabled one's, runs through it: `list.item_label` with
/// `DISABLED` and `SELECTED` on that fill, and under the pointer with
/// `HOVER` too, `list.highlight`'s fill and line there.
#[derive(Clone, Copy, Debug, Default)]
struct OffColumn {
    text: Option<Hsla>,
    hover_text: Option<Hsla>,
    hover: CellHover,
}

/// A header section's title: `list.header_label`'s colour and weight,
/// each where the theme states it, the colour at the title's opacity
/// ([`item_opacity`]).
#[derive(Clone, Copy, Default)]
struct HeadTitle {
    colour: Option<Hsla>,
    weight: Option<FontWeight>,
}

/// What dims what stands on `list.header` at `state`, which covers `under`,
/// the view's ground.
fn on_header(r: &ResolvedTheme, state: WidgetState, under: Option<Color>) -> Dim {
    Dim::of(r).on(state, under, |s| r.list.header(table(s)))
}

impl HeadTitle {
    /// The title at `state` over a view whose ground is `under`.
    fn of(r: &ResolvedTheme, state: WidgetState, under: Option<Color>) -> Self {
        let label = |state| r.list.header_label(table(state));
        let opacity = item_opacity(r, state, label);
        let dim = on_header(r, state, under);
        let text = dim.label(state, label);
        Self {
            colour: crate::text_color_of(&text)
                .map(|colour| opacity.map_or(colour, |opacity| dim.faded(opacity, colour))),
            weight: text
                .stated
                .contains(TextStated::WEIGHT)
                .then(|| FontWeight(f32::from(text.weight))),
        }
    }
}

/// The look of the strip of row headers a [`super::TablePlace`]'s table
/// draws ([`TableParts::strip`]), each where the theme states it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct StripLook {
    /// `list.header`'s fill at rest and in a section whose row holds a
    /// selected cell (`SELECTED`).
    pub(super) fill: [Option<Hsla>; 2],
    /// `list.header_separator`'s fill at rest and in such a section, each
    /// laid over that section's own fill (K152: KDE's #b2c5ce and #566a76
    /// over the selected fill).
    pub(super) line: [Option<Hsla>; 2],
    /// `separator.thickness`, where `list.header_separator` states a fill.
    pub(super) width: Option<Pixels>,
    /// `layout.raster_rule` ([`thin_pen`]).
    pub(super) raster_rule: Option<RasterRule>,
}

/// What a table's parts paint under a 0.8.0 theme, in an enabled view or a
/// disabled one.
pub(super) struct TableLook {
    /// `DISABLED` for a disabled view, whose parts are all asked with it.
    view: WidgetState,
    /// A disabled view's rows.
    pub(super) disabled: Option<DisabledRows>,
    /// An enabled view's disabled rows.
    off: OffRows,
    /// The header beyond its last section: `list.header_rest`, with
    /// `list.header`'s fill or line where it states none.
    rest: PartStyle,
    /// `list.header` at rest, hovered and pressed, and its section of a
    /// selected column (`SELECTED`).
    header: FrameParts,
    header_selected: FrameParts,
    pub(super) header_text: Option<Hsla>,
    /// `list.header_label`'s colour and weight where stated, at rest and in
    /// a section that holds a selected cell (K248).
    header_titles: [HeadTitle; 2],
    header_align: Option<TitleAlign>,
    /// `list.header_separator`'s fill and `separator.thickness`.
    separator: Option<(Hsla, Pixels)>,
    /// A section's `list.header_separator`, at rest and in a section of a
    /// selected column (`SELECTED`), each at rest, hovered and pressed as
    /// the section's `list.header`: drawn over that section's own fill, as
    /// KDE lays the header's line (K152: #b2c5ce and #566a76 over the
    /// hovered and the selected fill).
    section_lines: [SectionLines; 2],
    /// The line along the header's foot, component's, where the theme states
    /// neither `list.header_separator` nor a line of `list.header`.
    foot: Option<(Hsla, Pixels)>,
    arrow: Option<SortArrow>,
    arrow_gap: Option<Pixels>,
    /// An unselected cell under the pointer, in a view with and without
    /// the focus; a disabled view's row.
    hover: [CellHover; 2],
    /// An enabled view's row's own ground.
    ground: Ground,
    /// A selected row in a view with and without the focus.
    pub(super) selected: [RowLook; 2],
    /// The bar at such a row's start, `list.selection_indicator`.
    bars: [Option<Spot>; 2],
    grid: Option<bool>,
    grid_colour: Hsla,
    /// The grid's lines' width: `list.grid_width` (kde-breeze 1, kde-more.md
    /// K818), component's own ([`GRID_LINE`]) where the theme states none.
    grid_width: f32,
    stripes: bool,
    /// `list.rows_end_at_last_column` stated `true`.
    rows_end: bool,
    /// The strip of row headers' fills and line.
    strip: StripLook,
    /// `layout.raster_rule`: whether a line narrower than a device pixel is
    /// Qt's thin pen below scale 1 ([`thin_pen`]).
    pub(super) raster_rule: Option<RasterRule>,
    /// `list.header_line_placement` stated `AliasedClipped`: the header's
    /// lines laid as `QHeaderView`'s (K454, K458, K721), the last section
    /// drawing none and the empty rest its own, right to left each section
    /// one column right.
    pub(super) qt_header_lines: bool,
    /// `list.header_label`'s family, size and slant where the header is laid
    /// as `QHeaderView`'s ([`TableParts::contents_width`]).
    header_face: Option<(std::sync::Arc<str>, f32, native_theme::FontStyle)>,
    /// `list.header_min_section_size` where the header is laid as
    /// `QHeaderView`'s: a section's least width.
    least_section: Option<Pixels>,
    /// `list.interaction` stated `QtItemView`: the table's current cell and
    /// its keys as a Qt item view's ([`super::CurrentItem`], K267).
    pub(super) qt_item_view: bool,
    /// `list.interaction` stated `GtkListBox`: the table's keys and presses
    /// as a `GtkColumnView`'s.
    gtk_view: bool,
    /// `list.interaction` stated `NsTableView`: those of a table of rows as
    /// that one's.
    appkit_view: bool,
    /// The list's datums, where it states a selected row's edge tints
    /// (`list.selected_edge_fills`), which [`EdgeTints`] looks up.
    edges: Option<Rc<native_theme::ListWidget>>,
}

impl TableLook {
    /// Whether the pointer lights the cell under it rather than its row, in
    /// a table that selects `cells` or not: as a Qt item view where the
    /// theme states one (kde-more.md K217), else what a click selects.
    fn lights_cells(&self, cells: bool) -> bool {
        self.qt_item_view || cells
    }

    /// What the pointer draws over a `selected` row or cell, or another, in
    /// a view without the focus where `unfocused`.
    fn hover(&self, unfocused: bool, selected: bool) -> Option<CellHover> {
        let focus = usize::from(unfocused);
        if selected {
            self.selected.get(focus).map(|at| CellHover {
                fill: at.hover_fill,
                edge: at.hover_edge,
            })
        } else {
            self.hover.get(focus).copied()
        }
    }

    /// The look `r` gives a table's view, a disabled one's where `disabled`.
    pub(super) fn of(r: &ResolvedTheme, disabled: bool) -> Mapped<Self> {
        let l = &r.list;
        let view = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let dim = Dim::of(r);
        let answers = Toolkit::list(r) == Some(Toolkit::Qt);
        let hovered = |state| under_pointer(state, answers);
        // As the view's own ground shows over the window's, which component's
        // opaque one covers.
        let container = dim.part_over(view, r.colors.window.background, |s| l.container(s));
        let under = container.fill.fallback_color();
        let head = |state| dim.part_over(state, under, |s| l.header(table(s)));
        let highlight = |state| dim.part(state, |s| l.highlight(table(s)));
        let sections = |state: WidgetState| {
            let part = head;
            let parts = if disabled {
                FrameParts::inert(state, answers, part)
            } else {
                FrameParts::of(state, part)
            };
            PartFrame::answering("table-parts", &parts, "list.header")
                .and_then(|frame| frame.rounds_its_top())
                .map(|()| parts)
        };
        let header = sections(view)?;
        let header_selected = sections(view | WidgetState::SELECTED)?;
        // Where the theme states no line there, component's: 1 px of
        // `table_row_border` at a section's end and of `border` along the
        // header's foot (`table/state.rs`, `render_resize_handle` and
        // `render_table_header`), and none where it shows no grid.
        let silent = !l
            .header_separator(table(WidgetState::NONE))
            .stated
            .contains(PartStated::FILL)
            && l.grid_shown != Some(false);
        let grid_colour = match l.grid_color_disabled.filter(|_| disabled) {
            Some(off) if off != l.grid_color => crate::hsla(off),
            _ => colour_at(crate::hsla(l.grid_color), dim.at(view)),
        };
        let foot = r
            .colors
            .window
            .border
            .filter(|_| silent && !header.rest.stated.contains(PartStated::STROKE))
            .map(|border| (colour_at(crate::hsla(border), dim.at(view)), px(1.0)));
        let separator_at = |state: WidgetState| {
            if silent {
                return Ok(Some((grid_colour, px(1.0))));
            }
            let line = dim.part(state, |s| l.header_separator(table(s)));
            Ok::<_, crate::Unmapped>(
                crate::fill_of(&line, "list.header_separator")?
                    .zip(super::length(r.separator.thickness)),
            )
        };
        let separator = separator_at(view)?;
        let section_lines = |state: WidgetState| {
            let pressed = if disabled {
                hovered(state)
            } else {
                state | WidgetState::PRESSED
            };
            Ok::<_, crate::Unmapped>([
                separator_at(state)?,
                separator_at(hovered(state))?,
                separator_at(pressed)?,
            ])
        };
        let section_lines = [
            section_lines(view)?,
            section_lines(view | WidgetState::SELECTED)?,
        ];
        // The line the cell's overlay draws from its edge in, what the
        // part's clip leaves of it (kde-more.md K217, K449: Breeze's pen of
        // 1 on the cell's edge, its inner half left where the edge lies on
        // a whole device pixel, as gpui lays it); not mapped where that
        // starts inside the edge or reaches outside, which a border cannot
        // draw.
        let edge = |state: WidgetState| {
            let home = "list.highlight";
            let part = highlight(state);
            let width = crate::stroke_width_of(&part).filter(|w| w.is_finite() && *w > 0.0);
            let colour = crate::state_stroke_color_of(&part);
            let (Some(width), Some(colour)) = (width, colour) else {
                return Ok(None);
            };
            let inset = match part.stroke_inset {
                Some(inset) if !inset.is_finite() => return Err(crate::Unmapped(home)),
                inset => inset,
            };
            match super::frame::clipped_band(width, inset, part.clip, home)? {
                None => Ok(None),
                Some((0.0, wide)) => Ok(Some((colour, px(wide)))),
                Some(_) => Err(crate::Unmapped(home)),
            }
        };
        // Laid over what the cell shows at rest: nothing where a disabled one
        // does not answer the pointer.
        let cell_hover = |state: WidgetState| {
            if hovered(state) == state {
                return Ok(CellHover::default());
            }
            Ok::<_, crate::Unmapped>(CellHover {
                fill: crate::fill_of(&highlight(hovered(state)), "list.highlight")?,
                edge: edge(hovered(state))?,
            })
        };
        let opacity = |state| item_opacity(r, state, |s| l.item_label(table(s)));
        let text = |state| {
            let text = |s| l.item_label(table(s));
            // A disabled row of an enabled view keeps its fill.
            let row = match disabled {
                true => dim.part(state, |s| l.row(table(s))),
                false => l.row(table(state)),
            };
            let row = super::dim::ground_of(r, [container.clone(), row]);
            let dim = dim.on(state, row, |s| l.highlight(table(s)));
            crate::text_color_of(&dim.label(state, text))
                .map(|colour| dim.inside(opacity(state), colour))
        };
        let selected = |focus: WidgetState| {
            let state = view | WidgetState::SELECTED | focus;
            let hover = cell_hover(state)?;
            Ok::<_, crate::Unmapped>(RowLook {
                fill: crate::fill_of(&highlight(state), "list.highlight")?,
                hover_fill: hover.fill,
                hover_edge: hover.edge,
                text: text(state),
                opacity: opacity(state),
            })
        };
        let unfocused = WidgetState::UNFOCUSED_VIEW;
        let off_state = WidgetState::DISABLED;
        let off_hover = [hovered(off_state), hovered(off_state | unfocused)];
        let ground = |state: WidgetState| {
            Ok::<_, crate::Unmapped>(Ground {
                ground: crate::fill_of(&l.row(table(state)), "list.row")?
                    .or(crate::fill_of(&container, "list.container")?),
                alternate: crate::fill_of(&l.row(table(state).alternate(true)), "list.row")?,
            })
        };
        let off_column = |focus: WidgetState| {
            let state = off_state | WidgetState::SELECTED | focus;
            let row = super::dim::ground_of(r, [container.clone(), l.row(table(off_state))]);
            let text = |state| {
                let dim = dim.on_enabled(state, row, |s| l.highlight(table(s)));
                crate::text_color_of(&dim.label(state, |s| l.item_label(table(s))))
            };
            Ok::<_, crate::Unmapped>(OffColumn {
                text: text(state),
                hover_text: text(hovered(state)),
                hover: cell_hover(state)?,
            })
        };
        let off = OffRows {
            column: [off_column(WidgetState::NONE)?, off_column(unfocused)?],
            ground: ground(off_state)?,
            text: text(off_state),
            opacity: opacity(off_state),
            hover_text: off_hover.map(text),
            hover: [cell_hover(off_state)?, cell_hover(off_state | unfocused)?],
        };
        let rows = disabled.then(|| {
            let alternate = dim.part_over(view, under, |s| l.row(table(s).alternate(true)));
            Ok::<_, crate::Unmapped>(DisabledRows {
                ground: crate::fill_of(&container, "list.container")?,
                alternate: crate::fill_of(&alternate, "list.row")?,
                text: text(view),
                opacity: opacity(view),
            })
        });
        let title = |state| HeadTitle::of(r, state, under);
        let mut rest = dim.part_over(view, under, |s| l.header_rest(table(s)));
        if !rest.stated.contains(PartStated::FILL) {
            rest.fill = header.rest.fill.clone();
            rest.stated |= header.rest.stated & PartStated::FILL;
        }
        if !rest.stated.contains(PartStated::STROKE) {
            rest.stroke = header.rest.stroke.clone();
            rest.stated |= header.rest.stated & PartStated::STROKE;
        }
        PartFrame::new(&rest, "list.header_rest")?.rounds_its_top()?;
        // Each cell draws the grid's line on its own far edge, the last
        // column's too: a grid of lines between two columns alone is not
        // drawn.
        if l.grid_shown == Some(true) && l.grid_line_after_last_column == Some(false) {
            return Err(crate::Unmapped("list.grid_line_after_last_column"));
        }
        Ok(Self {
            view,
            disabled: rows.transpose()?,
            off,
            rest,
            header,
            header_selected,
            header_text: title(view).colour,
            header_titles: [title(view), title(view | WidgetState::SELECTED)],
            header_align: l.header_align,
            separator,
            section_lines,
            foot,
            arrow: sort_arrow(r, view, under),
            arrow_gap: l.sort_arrow_gap.and_then(super::length),
            hover: [cell_hover(view)?, cell_hover(view | unfocused)?],
            ground: ground(view)?,
            selected: [selected(WidgetState::NONE)?, selected(unfocused)?],
            bars: [
                row_bar(r, table(view | WidgetState::SELECTED))?,
                row_bar(r, table(view | WidgetState::SELECTED | unfocused))?,
            ],
            grid: l.grid_shown,
            grid_colour,
            grid_width: match l.grid_width {
                Some(width) if !width.is_finite() || width <= 0.0 => {
                    return Err(crate::Unmapped("list.grid_width"));
                }
                width => width.unwrap_or(GRID_LINE),
            },
            stripes: l.alternate_rows == Some(true),
            rows_end: l.rows_end_at_last_column == Some(true),
            strip: StripLook {
                fill: [
                    crate::fill_of(&head(view), "list.header")?,
                    crate::fill_of(&head(view | WidgetState::SELECTED), "list.header")?,
                ],
                line: section_lines.map(|[rest, ..]| rest.map(|(fill, _)| fill)),
                width: separator.map(|(_, width)| width),
                raster_rule: r.layout.raster_rule,
            },
            raster_rule: r.layout.raster_rule,
            qt_header_lines: l.header_line_placement == Some(HeaderLinePlacement::AliasedClipped),
            header_face: (l.header_line_placement == Some(HeaderLinePlacement::AliasedClipped))
                .then(|| {
                    let label = l.header_label(table(view));
                    (label.family, label.size_px, label.style)
                }),
            least_section: match l.header_min_section_size {
                _ if l.header_line_placement != Some(HeaderLinePlacement::AliasedClipped) => None,
                Some(least) if !least.is_finite() || least < 0.0 => {
                    return Err(crate::Unmapped("list.header_min_section_size"));
                }
                least => least.map(px),
            },
            qt_item_view: l.interaction == Some(ListInteraction::QtItemView),
            gtk_view: l.interaction == Some(ListInteraction::GtkListBox),
            appkit_view: l.interaction == Some(ListInteraction::NsTableView),
            edges: l.selected_edge_fills.is_some().then(|| Rc::new(l.clone())),
        })
    }
}

/// A section's line ([`TableParts::head_cell`]), `list.header_separator`'s
/// fill and `separator.thickness` at rest, hovered and pressed, the order
/// of [`FrameLook`].
type SectionLines = [Option<(Hsla, Pixels)>; 3];

/// What a table's header draws beyond its last section
/// ([`TableParts::empty_area`]).
pub(super) struct EmptyArea {
    /// `list.header_rest`, with `list.header`'s fill or line where it states
    /// none.
    pub(super) rest: PartStyle,
    /// `list.header_separator`'s fill and `separator.thickness`, where the
    /// theme lays the header's lines as `QHeaderView` does
    /// (`list.header_line_placement`), whose empty area draws its own.
    pub(super) separator: Option<(Hsla, Pixels)>,
    /// A disabled view's ground.
    pub(super) ground: Option<Hsla>,
    /// Whether the rows end at the last column's far edge,
    /// `list.rows_end_at_last_column` stated `true`.
    pub(super) rows_end: bool,
    /// `layout.raster_rule` ([`thin_pen`]).
    pub(super) raster_rule: Option<RasterRule>,
}

/// Where a table's header lies, and where its last section ends, both known
/// before either is painted.
#[derive(Clone, Copy, Debug, Default)]
struct HeaderSpan {
    header: Bounds<Pixels>,
    sections_end: Pixels,
    /// The radius of its outer top corners in a bordered
    /// [`super::TablePlace`] ([`with_header_corner`]).
    corner: Option<Pixels>,
}

/// The span of the header [`TableParts::header`] draws, `None` without it.
type HeaderPlace = Rc<Cell<Option<HeaderSpan>>>;

/// The lowest row a disabled view's table laid out in the frame being drawn
/// ([`TableParts::row`]), known before anything of it is painted.
#[derive(Clone, Copy, Debug)]
struct RowEnd {
    ix: usize,
    /// Its top edge.
    top: Pixels,
    /// Its height as laid out.
    height: Pixels,
    /// The room the rows are shown in: the body's clip.
    view: Bounds<Pixels>,
}

/// What a disabled view's striped table paints below its last row
/// ([`TableParts::filler_look`]).
#[derive(Clone, Copy, Debug)]
struct FillerLook {
    rows: DisabledRows,
    /// The grid's colour, where the theme shows the grid.
    line: Option<Hsla>,
    /// The grid's width ([`TableLook::grid_width`]).
    width: f32,
}

/// The room below `end`, the lowest row of a disabled view's striped table,
/// painted as gpui-component 1.1.0 fills it (`table/stripe_fill.rs`,
/// `StripeFill::compute`) but in the disabled view's colours: the rule
/// along the last row's lower edge and that row's height as laid out (as
/// component steps by the rows' measured height) at a time below it,
/// each row in the view's ground, an alternate one's on every other row
/// counted on from the last, and its line along its lower edge, down to
/// the bottom of the room the rows are shown in. Painted in a layer of its
/// own inside a [`super::TableLayer`], over that fill.
fn paint_filler(look: FillerLook, end: RowEnd, window: &mut Window, cx: &App) {
    let step = f32::from(end.height);
    let view = end.view;
    let (left, width) = (f32::from(view.left()), f32::from(view.size.width));
    let bottom = f32::from(view.bottom());
    let below = f32::from(end.top) + step;
    if step <= 0.0 || below >= bottom || width <= 0.0 {
        return;
    }
    let band = |top: f32, height: f32| {
        Bounds::new(
            gpui::point(px(left), px(top)),
            gpui::size(px(width), px(height)),
        )
    };
    let grid = look.width;
    let room = band(below - grid, bottom - below + grid);
    window.with_content_mask(Some(ContentMask { bounds: view }), |window| {
        paint_over(room, window, cx, |window| {
            if let Some(line) = look.line {
                window.paint_quad(gpui::fill(band(below - grid, grid), line));
            }
            let mut ix = end.ix;
            let mut top = below;
            while top < bottom {
                ix = ix.saturating_add(1);
                let alternate = !ix.is_multiple_of(2);
                let ground = look
                    .rows
                    .alternate
                    .filter(|_| alternate)
                    .or(look.rows.ground);
                if let Some(ground) = ground {
                    window.paint_quad(gpui::fill(band(top, step), ground));
                }
                if let Some(line) = look.line {
                    window.paint_quad(gpui::fill(band(top + step - grid, grid), line));
                }
                top += step;
            }
        });
    });
}

/// The [`RowEnd`] of a table's frame, taken when its header paints.
type RowEnds = Rc<Cell<Option<RowEnd>>>;

/// The header of `place` as the box with round top corners its parts are
/// drawn inside ([`PartFrame::within`]), where its corners are round.
fn header_corners(place: &HeaderPlace) -> Within {
    let place = place.clone();
    Rc::new(move || {
        let span = place.get()?;
        Some((span.header, span.corner?))
    })
}

/// What a `TableDelegate` hands component's `DataTable` for its header
/// cells ([`TableParts::head_cell`]), its rows ([`TableParts::row`]) and its
/// cells ([`TableParts::cell`]), and whether the table is striped
/// ([`TableParts::stripes`]), under the installed 0.8.0 theme. Without one,
/// or where it states a home the parts need in a form gpui cannot draw,
/// the parts are component's own: the content as given, and component's
/// sort icon on a sorted column.
///
/// In a disabled view ([`TableParts::disabled`]) every part is asked with
/// `DISABLED`, and one the theme states no disabled look for is dimmed by
/// `colors.disabled_opacity`; those that cover component's own are opaque,
/// as the dimmed ones show over the window's background.
///
/// In a [`super::TableMirror`] the current cell, kept apart from the
/// selection ([`super::CurrentItem`]), takes `list.item_focus` while the
/// view has the focus and the cell is unselected ([`TableParts::cell`]);
/// gpui-component's `DataTable` alone draws its one current item as the
/// selected one.
///
/// A clone is the parts of another table: it knows its own header's place,
/// so that two tables laid out before either paints do not take each
/// other's. The header and the cells of one table come from one value.
pub struct TableParts {
    /// The looks in an enabled view and in a disabled one.
    looks: Option<[Rc<TableLook>; 2]>,
    padding: Edges<Pixels>,
    header_row_height: Option<Pixels>,
    unfocused: bool,
    disabled: bool,
    /// Whether the table stripes its rows, where the application says so.
    striped: Option<bool>,
    place: HeaderPlace,
    ends: RowEnds,
}

impl Clone for TableParts {
    fn clone(&self) -> Self {
        Self {
            looks: self.looks.clone(),
            padding: self.padding,
            header_row_height: self.header_row_height,
            unfocused: self.unfocused,
            disabled: self.disabled,
            striped: self.striped,
            place: HeaderPlace::default(),
            ends: RowEnds::default(),
        }
    }
}

impl TableParts {
    /// The parts `r` gives a table of component's `size`, whose cells
    /// component pads by `size`'s `table_cell_padding`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at the home `r` states in a form gpui cannot
    /// draw: `list.header`, `list.header_rest` and `list.header_separator`;
    /// a header or its rest with a line along its top, left or right side,
    /// which a bordered [`super::TablePlace`]'s round corners would cut
    /// ([`TableParts::header`]), among them.
    pub fn new(r: &ResolvedTheme, size: Size) -> Mapped<Self> {
        let enabled = Rc::new(TableLook::of(r, false)?);
        let disabled = Rc::new(TableLook::of(r, true)?);
        Ok(Self {
            looks: Some([enabled, disabled]),
            ..Self::upstream(size)
        })
    }

    /// component's own parts.
    fn upstream(size: Size) -> Self {
        Self {
            looks: None,
            padding: size.table_cell_padding(),
            header_row_height: None,
            unfocused: false,
            disabled: false,
            striped: None,
            place: HeaderPlace::default(),
            ends: RowEnds::default(),
        }
    }

    fn look(&self) -> Option<&Rc<TableLook>> {
        let [enabled, disabled] = self.looks.as_ref()?;
        Some(if self.disabled { disabled } else { enabled })
    }

    /// The parts of the theme installed for the current mode, for a table
    /// of component's `size`; component's own where none is installed or
    /// [`TableParts::new`] does not map it.
    pub fn of(cx: &App, size: Size) -> Self {
        ThemeSource::of(cx)
            .and_then(|source| source.look(|r| Self::new(r, size)))
            .unwrap_or_else(|| Self::upstream(size))
    }

    /// Whether the table's view is disabled
    /// ([`ViewFrame::disabled`](super::ViewFrame::disabled)): every part is
    /// then asked with `DISABLED`, and no header cell sorts. A cell under
    /// the pointer still answers it, as a disabled view's does in Qt, only
    /// where the theme states `list.interaction` (kde-breeze).
    ///
    /// component has no such table: the parts paint over its own fills and
    /// lines, the ground below the last row from [`TableParts::header`], and
    /// in a striped table the rows that fill its height below the data from
    /// it too, over component's fill there, which lies under them only in a
    /// [`super::TableLayer`]. So the table needs all of them, the header
    /// included, in a `TableLayer`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the table stripes its rows, where that is the application's
    /// choice (`DataTable::stripe`) and not the theme's
    /// ([`TableParts::stripes`]).
    #[must_use]
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = Some(striped);
        self
    }

    /// The header row's height the table is given
    /// (`DataTable::header_row_height`): with one, component lays a header
    /// cell whose column states no paddings of its own without its padding
    /// above and below (`table/state.rs`, `TableState::render_th`), so the
    /// header's fill reaches out by none there.
    #[must_use]
    pub fn header_row_height(mut self, height: Option<Pixels>) -> Self {
        self.header_row_height = height;
        self
    }

    /// Whether the theme states the table's keys and current cell as a Qt
    /// item view's (`list.interaction` `QtItemView`); where it states
    /// neither these nor GNOME's ([`TableParts::gtk_view`]) nor macOS'
    /// ([`TableParts::appkit_view`]), component's `DataTable` takes the keys.
    pub(super) fn qt_item_view(&self) -> bool {
        self.look().is_some_and(|look| look.qt_item_view)
    }

    /// Whether the theme states GNOME's lists (`list.interaction`
    /// `GtkListBox`), as whose `GtkColumnView` a table of rows answers.
    pub(super) fn gtk_view(&self) -> bool {
        self.look().is_some_and(|look| look.gtk_view)
    }

    /// Whether the theme states macOS' lists (`list.interaction`
    /// `NsTableView`), as which a table of rows answers.
    pub(super) fn appkit_view(&self) -> bool {
        self.look().is_some_and(|look| look.appkit_view)
    }

    /// The header row's height given ([`TableParts::header_row_height`]).
    pub(super) fn given_header_row_height(&self) -> Option<Pixels> {
        self.header_row_height
    }

    /// What the header draws beyond its last section, for a
    /// [`super::TablePlace`]: `list.header_rest`, `list.header_separator`
    /// and a disabled view's ground; `None` without a 0.8.0 theme.
    pub(super) fn empty_area(&self) -> Option<EmptyArea> {
        let look = self.look()?;
        Some(EmptyArea {
            rest: look.rest.clone(),
            separator: look.separator.filter(|_| look.qt_header_lines),
            ground: look.disabled.and_then(|rows| rows.ground),
            rows_end: look.rows_end,
            raster_rule: look.raster_rule,
        })
    }

    /// The fills and the line of the strip of row headers a
    /// [`super::TablePlace`]'s table draws ([`super::TableSource::row_headers`]):
    /// `list.header`'s fill, at `SELECTED` in a section whose row holds a
    /// selected cell, and `list.header_separator`'s, as KDE's vertical
    /// header (kde-more.md K152), each where the theme states it.
    pub(super) fn strip(&self) -> StripLook {
        self.look().map_or(StripLook::default(), |look| look.strip)
    }

    /// The width of a column sized to its header section's contents, as a
    /// `QHeaderView` sizes a `ResizeToContents` section, for a column whose
    /// width the application sets so (`Column::width`), where the theme lays
    /// the header as `QHeaderView` does (`list.header_line_placement`
    /// `AliasedClipped`, kde-more.md K1117: 3,774 of 3,774 readings): the
    /// greater of `list.header_min_section_size`, the header's least section
    /// size where the theme states it (K1117, K1146), and `12 + w`, plus 14
    /// where `sort_shown`, the header showing its sort indicator, on every
    /// section alike, sorted or not (K1145), and where `icon` the section shows an
    /// icon 26, or 22 where `label` is empty. `w` is the widest line of
    /// `label` in the bold copy of `list.header_label`'s font (weight 700,
    /// Qt's `QFont::Bold`), though the header draws it at its own weight:
    /// the ceiling of its advance there (the core's `qt_advance`, which K1117
    /// matches for 32 of 34 labels; not the two whose `QFontMetrics::size`
    /// is wider, which no rule found explains).
    ///
    /// `None` where the theme states no such header, for a label that is
    /// not empty without the `system-fonts` feature or off Linux and
    /// FreeBSD, where the system has
    /// no bold face of the family, and where a line cannot be measured
    /// (`bounding::advance`'s cases).
    pub fn contents_width(&self, label: &str, sort_shown: bool, icon: bool) -> Option<Pixels> {
        let hint = self.section_hint(label, sort_shown, icon)?;
        Some(match self.look().and_then(|look| look.least_section) {
            Some(least) => hint.max(least),
            None => hint,
        })
    }

    /// [`TableParts::contents_width`] short of the header's least section
    /// size: `12 + w`, the sort indicator's 14 and the icon's room alone.
    pub(super) fn section_hint(&self, label: &str, sort_shown: bool, icon: bool) -> Option<Pixels> {
        let look = self.look()?;
        let face = look.header_face.as_ref()?;
        let text = Self::widest_bold_line(face, label)?;
        let sort = if sort_shown { 14.0 } else { 0.0 };
        let icon = match (icon, label.is_empty()) {
            (false, _) => 0.0,
            (true, false) => 26.0,
            (true, true) => 22.0,
        };
        Some(px(12.0 + text + sort + icon))
    }

    /// The widest line of `label` in the bold copy of `face`, in whole
    /// pixels, the ceiling of its advance; 0 for an empty label.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    fn widest_bold_line(
        (family, size, style): &(std::sync::Arc<str>, f32, native_theme::FontStyle),
        label: &str,
    ) -> Option<f32> {
        label.split('\n').try_fold(0.0_f32, |widest, line| {
            if line.is_empty() {
                return Some(widest);
            }
            let advance = super::bounding::advance((family, 700, *style), *size, line)?;
            // a line's width in pixels lies far inside f32's exact integers
            #[allow(clippy::cast_precision_loss)]
            let width = advance.div_ceil(64) as f32;
            Some(widest.max(width))
        })
    }

    /// Without the system's faces no label is measured but an empty one.
    #[cfg(not(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    )))]
    fn widest_bold_line(
        _: &(std::sync::Arc<str>, f32, native_theme::FontStyle),
        label: &str,
    ) -> Option<f32> {
        label.is_empty().then_some(0.0)
    }

    /// Whether the table's view has the focus: a selected row of a view
    /// without it is drawn at `list.highlight` and `list.item_label` with
    /// `UNFOCUSED_VIEW`, as KDE draws a view's selected rows without the
    /// focus in the Inactive group's highlight (kde-more.md K162).
    #[must_use]
    pub fn view_focused(mut self, focused: bool) -> Self {
        self.unfocused = !focused;
        self
    }

    /// Whether the table's rows alternate their fills, for
    /// `DataTable::stripe`: `list.alternate_rows` stated `true`.
    pub fn stripes(&self) -> bool {
        self.look().is_some_and(|look| look.stripes)
    }

    /// `header`, the row `render_header` hands the table (component's own is
    /// `div().id("header")`), with the part beyond its last section drawn as
    /// `list.header_rest` says, behind the cells
    /// ([`TableParts::head_cell`]), whose last one then keeps its separator
    /// where the header goes on after it. It covers the line component draws
    /// along the header, below cells it clips (`table/state.rs`,
    /// `TableState::render_table_header`), with `list.header`'s own up to
    /// the last section's end, so that the cells draw none. Its fill and
    /// line lie over component's inside a [`super::TableLayer`] alone. In a
    /// bordered [`super::TablePlace`] ([`super::TablePlace::bordered`]) it,
    /// and a header cell ([`TableParts::head_cell`]) that reaches one of
    /// the header's outer top corners where it shows, round that corner as
    /// component rounds its header (`TableState::header_corner_radius`), a
    /// cell scrolled partly out of view drawn up to the edge it shows at; a
    /// `DataTable` bordered outside a place keeps them square.
    ///
    /// In a disabled view it paints `list.container(DISABLED)`'s fill below
    /// the header too, over component's own; in a striped one, inside a
    /// [`super::TableLayer`], the room below the last row as component
    /// fills it, a row's height at a time, in that view's ground, an
    /// alternate row's on every other row, and its grid's line
    /// ([`TableParts::row`] tells where the last row lies).
    pub fn header(&self, header: Stateful<Div>) -> Stateful<Div> {
        let Some(look) = self.look() else {
            return header;
        };
        let place = self.place.clone();
        // Known before the cells are built, its bounds before they paint.
        place.set(place.get().or(Some(HeaderSpan::default())));
        let ground = look.disabled.and_then(|rows| rows.ground);
        let corner = HEADER_CORNER.get();
        let filler = self.filler_look(look).map(|look| (look, self.ends.clone()));
        let behind = canvas(
            move |bounds, _, _| {
                place.set(Some(HeaderSpan {
                    header: bounds,
                    sections_end: bounds.left(),
                    corner,
                }));
            },
            move |bounds, (), window, cx| {
                if let Some((look, ends)) = filler
                    && let Some(end) = ends.take()
                {
                    paint_filler(look, end, window, cx);
                }
                let Some(ground) = ground else {
                    return;
                };
                let view = window.content_mask().bounds;
                let below = Bounds::from_corners(
                    gpui::point(view.left(), bounds.bottom()),
                    view.bottom_right(),
                );
                if !below.is_empty() {
                    window.paint_quad(gpui::fill(below, ground));
                }
            },
        )
        .size_full();
        let rounded = |frame: Mapped<PartFrame>| {
            frame
                .and_then(|frame| frame.within(header_corners(&self.place)))
                .ok()
        };
        let rest = rounded(PartFrame::new(&look.rest, "list.header_rest"));
        let sections = rounded(PartFrame::new(&look.header.rest, "list.header"));
        // Left to right the part beyond the last section draws its
        // separator at its own left edge, unclipped, which the last section
        // draws none for (probe H, K458: `QHeaderView`'s empty area, its
        // line at x 199 where the sections end, floor(s × (H + 199)) below
        // 1); right to left a [`super::TablePlace`]'s empty area draws it.
        let rule = look.raster_rule;
        let rest_line = look
            .separator
            .filter(|_| look.qt_header_lines)
            .map(|(fill, width)| {
                let place = self.place.clone();
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, cx| {
                        let Some(span) = place.get() else {
                            return;
                        };
                        let end = span.sections_end;
                        let scale = window.scale_factor();
                        // As a place's empty area: none in the device pixel the
                        // box's width is rounded up by.
                        let device = |x: Pixels| (f32::from(x) * scale).round();
                        if LayoutDirection::global(cx).is_rtl()
                            || device(bounds.right()) - device(end) <= 1.0
                        {
                            return;
                        }
                        let wide = width.max(px(1.0 / scale));
                        let line = Bounds::new(
                            gpui::point(end, bounds.top()),
                            gpui::size(wide, bounds.size.height),
                        );
                        window.paint_quad(gpui::fill(
                            line,
                            thin_share(rule, fill, f32::from(width), scale),
                        ));
                    },
                )
                .absolute()
                .inset_0()
            });
        let place = self.place.clone();
        let sections = sections.map(|sections| {
            canvas(
                move |bounds, window, cx| {
                    let mut sections = sections.size_full().into_any_element();
                    sections.layout_as_root(bounds.size.map(AvailableSpace::Definite), window, cx);
                    sections.prepaint_at(bounds.origin, window, cx);
                    sections
                },
                move |bounds, mut sections, window, cx| {
                    let Some(span) = place.get() else {
                        return;
                    };
                    let mask = ContentMask {
                        bounds: Bounds::from_corners(
                            bounds.origin,
                            gpui::point(span.sections_end, bounds.bottom()),
                        ),
                    };
                    if !mask.bounds.is_empty() {
                        window.with_content_mask(Some(mask), |window| sections.paint(window, cx));
                    }
                },
            )
            .absolute()
            .inset_0()
        });
        let foot = look.foot.map(|(colour, width)| {
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(width)
                .bg(colour)
        });
        header
            .relative()
            .child(div().absolute().inset_0().child(behind))
            .children(rest.map(|rest| {
                Layered::new(
                    div()
                        .absolute()
                        .inset_0()
                        .debug_selector(|| "native-header-rest".into())
                        .child(rest.size_full())
                        .children(rest_line),
                )
            }))
            .children(sections.map(Layered::new))
            .children(foot.map(Layered::new))
    }

    /// The header cell of column `col_ix`, for `render_th`, holding
    /// `content`.
    pub fn head_cell(&self, col_ix: usize, content: impl IntoElement) -> HeadCell {
        let owned = HEAD.with(Cell::get);
        HeadCell {
            look: self.look().cloned(),
            place: self.place.clone(),
            col_ix,
            content: content.into_any_element(),
            sorted: None,
            on_sort: None,
            table_padding: self.padding,
            paddings: None,
            header_row_height: self.header_row_height.is_some(),
            last: false,
            selected: owned.unwrap_or(false),
            owned,
        }
    }

    /// `row`, the row `row_ix` that `render_tr` hands the table (component's
    /// own is `div().id(("row", row_ix))`), `selected` or not. A selected
    /// row is filled with `list.highlight` at its state, over component's
    /// `table_active` and under the cells; in a view without the focus
    /// ([`TableParts::view_focused`]) at the state with `UNFOCUSED_VIEW`;
    /// where the theme states `list.selection_indicator`'s fill there, its
    /// bar lies over that fill at the row's start.
    /// Under the pointer an unselected row draws its own ground,
    /// `list.row`'s fill, else `list.container`'s, an alternate row's where
    /// the table is striped, over component's whole-row hover
    /// (`table_hover`). Where the theme states `list.interaction` the hover
    /// is the hovered cell's alone
    /// ([`TableParts::cell`]), as KDE's table draws it in either kind of
    /// table (kde-more.md K217, K275 (1)), on a selected row too (probe Q2,
    /// K478); elsewhere the pointer lights what a click selects: the whole
    /// row, past the last column too, filled and outlined by
    /// `list.highlight` at its state with `HOVER`, and the cell in a
    /// [`super::TableMirror`] whose table selects cells. With
    /// `list.grid_shown` stated `false` the row draws no line along its
    /// lower edge, else one `list.grid_width` wide, component's 1 px where
    /// the theme states none; of a width unlike component's the last row of
    /// a striped table draws its own too, over the line component draws
    /// there below its rows (`table/stripe_fill.rs`).
    ///
    /// In a disabled view the row draws its ground itself, an alternate
    /// one's where the table is striped, and its lower line in
    /// `list.grid_color_disabled`, else `list.grid_color`; the hover is the
    /// hovered cell's, as in an enabled view, at `DISABLED` (K479).
    ///
    /// A row a [`super::TableMirror`]'s source names disabled
    /// ([`super::TableSource::row_disabled`]) in an enabled view is never
    /// drawn selected: it draws `list.row` with `DISABLED` over component's
    /// fills, `list.container`'s where the row states none, an alternate
    /// one's where the table is striped, and its cells
    /// ([`TableParts::cell`]) draw its text and, under the pointer, its
    /// hover (kde-more.md K275 (1)).
    ///
    /// Below scale 1 in a [`super::TableMirror`], and wherever it is made by
    /// [`TableParts::row_in`], the line along its lower edge is a pen
    /// narrower than a device pixel, as KDE's Qt draws one: its colour at
    /// the scale's share, on the row's last device row (K508: #d3d6d9 at
    /// 0.75 for kde-breeze light's #c4c8cc); elsewhere it is component's
    /// whole line.
    ///
    /// In a [`super::TableMirror`] a selected alternate row of a striped
    /// table tints the device row its edge cuts by
    /// `list.selected_edge_fill` (K747 to K752) where Qt and gpui both give
    /// that device row to it, its first at the top edge and its last at the
    /// bottom; at a tie, and where gpui lays the row off its unrounded
    /// place, it draws none (`EdgeTints`).
    ///
    /// Where the [`super::TableMirror`] keeps the selection itself
    /// ([`super::TableSource::selection_mode`]), whether it selects the row
    /// stands over `selected`.
    pub fn row(&self, row_ix: usize, row: Stateful<Div>, selected: bool) -> Stateful<Div> {
        let Some(look) = self.look() else {
            return row;
        };
        let striped = self.striped.unwrap_or(look.stripes) && !row_ix.is_multiple_of(2);
        let own = |ground: Ground| ground.alternate.filter(|_| striped).or(ground.ground);
        let state = ROW.with_borrow(RowState::clone);
        // component's row line, `border_b_1`, at the grid's width where that
        // is another, is one device row below 1.
        let grid = look.grid_width;
        let thin = state
            .scale
            .and_then(|scale| super::frame::thin_pen(look.raster_rule, 0.0, 0.0, grid, scale))
            .map(|pen| pen.colour(look.grid_colour));
        let other = (grid - GRID_LINE).abs() > f32::EPSILON;
        let row = row
            .when(other && look.grid != Some(false), |row| {
                row.border_b(px(grid)).border_color(look.grid_colour)
            })
            .when_some(thin, |row, line| row.border_color(line));
        if state.disabled && look.disabled.is_none() {
            return row
                .relative()
                .when(look.grid == Some(false), |row| row.border_b_0())
                .when_some(own(look.off.ground), |row, ground| {
                    row.child(RowOver {
                        ground: Some(ground),
                        fill: None,
                        hover_fill: None,
                        hover: None,
                        edges: None,
                    })
                });
        }
        let selected = state.owned.unwrap_or(selected);
        let focus = usize::from(self.unfocused || self.disabled);
        // Where the theme states `list.interaction` the cells draw their
        // hover, the hovered cell alone (kde-more.md K217; probe Q2, K478,
        // K479).
        let hover = look
            .hover(self.unfocused || self.disabled, selected || state.chosen)
            .filter(|hover| hover.is_drawn() && !look.lights_cells(state.cells));
        let (fill, hover_fill) = match look.disabled {
            _ if selected => (look.selected.get(focus).and_then(|at| at.fill), None),
            // component's whole-row hover covered by the row's own ground.
            None if !state.chosen => (None, own(look.ground)),
            _ => (None, None),
        };
        let ground = self.ground(look, row_ix);
        let bar = look
            .bars
            .get(focus)
            .filter(|_| selected)
            .and_then(Option::clone);
        let lit = !look.lights_cells(state.cells);
        // A selected alternate row's edge device rows, where the theme
        // states their tint (`list.selected_edge_fill`, K747 to K752).
        let edges = state
            .place
            .zip(look.edges.clone())
            .filter(|_| selected && striped && !self.disabled)
            .map(|(place, list)| EdgeTints {
                place,
                list,
                unfocused: self.unfocused,
            });
        row.group(ROW_GROUP)
            .relative()
            .children(self.row_end(look, row_ix))
            .when(look.grid == Some(false), |row| row.border_b_0())
            .when(look.disabled.is_some() && thin.is_none(), |row| {
                row.border_color(look.grid_colour)
            })
            .when(
                ground.is_some()
                    || fill.is_some()
                    || hover_fill.is_some()
                    || hover.is_some()
                    || edges.is_some(),
                |row| {
                    row.child(RowOver {
                        ground,
                        fill,
                        hover_fill,
                        hover,
                        edges,
                    })
                },
            )
            .when_some(bar, |row, bar| {
                if lit {
                    let pointer = FramePointer::default();
                    row.child(pointer_area(&pointer))
                        .child(bar.sharing(&pointer).over())
                } else {
                    row.child(bar.over())
                }
            })
    }

    /// [`TableParts::row`] in `window`, for a table's own `render_tr`, its
    /// line below scale 1 at the scale's share of its colour.
    pub fn row_in(
        &self,
        row_ix: usize,
        row: Stateful<Div>,
        selected: bool,
        window: &Window,
    ) -> Stateful<Div> {
        let state = RowState {
            scale: Some(window.scale_factor()),
            ..ROW.with_borrow(RowState::clone)
        };
        with_row(state, || self.row(row_ix, row, selected))
    }

    /// What a disabled view's striped table paints below its last row,
    /// where it paints it ([`paint_filler`]).
    fn filler_look(&self, look: &TableLook) -> Option<FillerLook> {
        let rows = look.disabled?;
        self.striped.unwrap_or(look.stripes).then_some(FillerLook {
            rows,
            line: (look.grid != Some(false)).then_some(look.grid_colour),
            width: look.grid_width,
        })
    }

    /// A child of the row `row_ix` that tells, as it is laid out, where the
    /// lowest row of a disabled view's striped table lies
    /// ([`TableParts::header`] paints the room below it).
    fn row_end(&self, look: &TableLook, row_ix: usize) -> Option<impl IntoElement + use<>> {
        self.filler_look(look)?;
        let ends = self.ends.clone();
        Some(
            canvas(
                move |bounds, window, _| {
                    if ends.get().is_none_or(|end| end.ix <= row_ix) {
                        ends.set(Some(RowEnd {
                            ix: row_ix,
                            top: bounds.top(),
                            height: bounds.size.height,
                            view: window.content_mask().bounds,
                        }));
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }

    /// The ground a disabled view's row `row_ix` draws.
    fn ground(&self, look: &TableLook, row_ix: usize) -> Option<Hsla> {
        let rows = look.disabled?;
        let alternate = self.striped.unwrap_or(look.stripes) && !row_ix.is_multiple_of(2);
        rows.alternate.filter(|_| alternate).or(rows.ground)
    }

    /// The cell of a row, for `render_td`, holding `content`: lettered
    /// `list.item_label(SELECTED)` where `selected` (the caller tracks the
    /// selected row or cell; component's fill over a selected cell lies
    /// under the text in a [`super::TableLayer`]), at the state with
    /// `UNFOCUSED_VIEW` in a view without the focus; with `list.grid_shown`
    /// stated `true`, a line down its right edge in `list.grid_color`, or a
    /// disabled view's, component's row line being its lower one; right to
    /// left down its left edge, as a reversed `QTableView` draws its grid
    /// (kde-more.md K256). In a
    /// disabled view the other rows are lettered `list.item_label(DISABLED)`
    /// too.
    ///
    /// In a [`super::TableMirror`] whose view has the focus, the current
    /// cell ([`super::CurrentItem`]), where unselected and the view enabled,
    /// is ringed by `list.item_focus` with `FOCUSED` over the whole cell,
    /// inset by its margin, as KDE rings a focused table's current,
    /// unselected cell (kde-more.md K267, K271); with `DISABLED` too where
    /// its row is disabled, which is never drawn selected (K275 (1), (5)).
    /// Where the theme states `list.interaction`, and in a
    /// [`super::TableMirror`] whose table selects cells, the cell under the
    /// pointer, the hovered cell alone, is filled and
    /// outlined over its whole box by `list.highlight` at its state with
    /// `HOVER` (elsewhere its row is, [`TableParts::row`]), `SELECTED` too
    /// where `selected` or its
    /// [`super::TableMirror`] draws it selected, `DISABLED` too in a
    /// disabled view, the line as wide as the theme states it (kde-more.md
    /// K217, K275 (1); probe Q2, K478: on a selected row opaque #44bfff
    /// under kde-breeze; K479: a disabled view draws it). A disabled row's cell
    /// in an enabled view is lettered `list.item_label(DISABLED)`, and under
    /// the pointer filled and outlined by `list.highlight` and lettered
    /// `list.item_label`, each at `DISABLED` with `HOVER` (K275 (1)); in its
    /// [`super::TableMirror`]'s selected column, where `selected`, each with
    /// `SELECTED` too, for the column's fill it lies on. Where
    /// the theme states no `list.interaction`, no cell of a disabled view or
    /// row answers the pointer, as no row of component's does there. Where
    /// that colour is another than the resting one it is all that dims the
    /// cell: a picture in colours of its own in `content` is the
    /// application's to dim, by [`crate::disabled_opacity`].
    ///
    /// Where its [`super::TableMirror`] keeps the selection itself
    /// ([`super::TableSource::selection_mode`]), the mirror's selection
    /// stands over `selected`, and a cell selected by itself or by its
    /// column, which component fills not, is filled by `list.highlight`'s
    /// selected fill at its state, as a selected row is
    /// ([`TableParts::row`]; kde-more.md K1172, K1182).
    ///
    /// `content` stands in the middle of a cell higher than it, where
    /// component's cell lays it at the top; as wide as the cell, and as high
    /// where it asks the whole height.
    pub fn cell(&self, content: impl IntoElement, selected: bool) -> TableCell {
        let cell = CURRENT_CELL.with_borrow(Clone::clone);
        let off = cell.disabled && !self.disabled;
        let selected = cell.owned.map_or(selected, |owned| owned.selected);
        TableCell {
            look: self.look().cloned(),
            unfocused: self.unfocused || self.disabled,
            content: content.into_any_element(),
            selected: selected && !off,
            fills: selected && !off && cell.owned.is_some_and(|owned| owned.fills),
            off,
            off_column: selected && off && cell.column,
            chosen: cell.chosen,
            cells: cell.cells,
            current: cell.current && !self.unfocused && !self.disabled,
            paddings: self.padding,
            press: cell.press,
            reach: cell.reach,
            release: cell.release,
        }
    }
}

/// What a row draws over component's fills and under its cells: a disabled
/// view's ground, its selected fill and its edges' tints, and under the
/// pointer an enabled view's own ground over component's whole-row hover,
/// and over that the row's `hover`, where the row is lit rather than a
/// cell ([`TableLook::lights_cells`]).
#[derive(IntoElement)]
struct RowOver {
    ground: Option<Hsla>,
    fill: Option<Hsla>,
    hover_fill: Option<Hsla>,
    hover: Option<CellHover>,
    edges: Option<EdgeTints>,
}

impl RenderOnce for RowOver {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            ground,
            fill,
            hover_fill,
            hover,
            edges,
        } = self;
        let scale = window.scale_factor();
        let tints = edges.map(|edges| {
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    let scale = window.scale_factor();
                    let row = px(1.0 / scale);
                    let [top, bottom] = edges.tints(bounds, scale);
                    let width = bounds.size.width;
                    if let Some(tint) = top {
                        let first = Bounds::new(bounds.origin, gpui::size(width, row));
                        window.paint_quad(gpui::fill(first, tint));
                    }
                    if let Some(tint) = bottom {
                        let at = gpui::point(
                            bounds.left(),
                            px(f32::from(bounds.bottom()) - 1.0 / scale),
                        );
                        window
                            .paint_quad(gpui::fill(Bounds::new(at, gpui::size(width, row)), tint));
                    }
                },
            )
            .absolute()
            .size_full()
        });
        let over = div()
            .absolute()
            .inset_0()
            .when_some(fill, |over, fill| over.bg(fill))
            .group_hover(ROW_GROUP, move |style| match hover_fill {
                Some(fill) => style.bg(fill),
                None => style,
            })
            .children(tints)
            .children(hover.map(|hover| hovered_row(hover, scale)));
        match ground {
            Some(ground) => div().absolute().inset_0().bg(ground).child(over),
            None => over,
        }
    }
}

/// What a selected alternate row of a table tints its edge device rows by:
/// the colour the theme states for the device row an edge cuts
/// (`list.selected_edge_fill`, K747 to K752), from the edge's logical y in
/// the window unrounded ([`RowPlace::edges`]). Qt gives a cut device row to
/// the row holding its centre, the upper one at a tie (K715); gpui gives
/// it to the row its layout snaps over it. A device row is tinted where
/// the two give it to the selected row: its first device row at its top
/// edge, its last at its bottom edge. A tie, which gpui's snap (halves
/// toward zero) gives the other row, and a row gpui lays off its unrounded
/// place where the rows' height is no whole number of device pixels, are
/// drawn in the selection's fill (limits.md).
struct EdgeTints {
    place: RowPlace,
    list: Rc<native_theme::ListWidget>,
    unfocused: bool,
}

impl EdgeTints {
    /// The tints of the row's first and last device rows at `scale`, the
    /// row laid at `laid`: at the top edge the selected row's cover of the
    /// device row it cuts is `1 - fract(s × y)`, at the bottom
    /// `fract(s × y)`; an edge on a device edge cuts none, a tie is tinted
    /// at neither edge, and a device row is tinted only where gpui's first
    /// (last) device row of the row is the one the edge cuts.
    fn tints(&self, laid: Bounds<Pixels>, scale: f32) -> [Option<Hsla>; 2] {
        use native_theme::{ListKind, ListQuery, ListVariant, RowEdge};
        let Some([top, bottom]) = self.place.edges() else {
            return [None, None];
        };
        let state = if self.unfocused {
            WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW
        } else {
            WidgetState::SELECTED
        };
        let query = ListQuery::new(state).variant(ListKind {
            variant: ListVariant::Table,
            alternate: true,
        });
        let share = |y: f32| {
            let device = scale * y;
            device - device.floor()
        };
        let cut = |y: f32| (scale * y).floor();
        let look = |edge, cover: f32| {
            self.list
                .selected_edge_fill(query, scale, edge, cover)
                .map(crate::hsla)
        };
        let tie = |cover: f32| (cover - 0.5).abs() <= 1e-4;
        let first = (f32::from(laid.top()) * scale).round();
        let last = (f32::from(laid.bottom()) * scale).round() - 1.0;
        let top_cover = 1.0 - share(top);
        let at_top = (share(top) > 0.0 && !tie(top_cover) && first == cut(top))
            .then(|| look(RowEdge::Top, top_cover))
            .flatten();
        let at_bottom = (share(bottom) > 0.0 && !tie(share(bottom)) && last == cut(bottom))
            .then(|| look(RowEdge::Bottom, share(bottom)))
            .flatten();
        [at_top, at_bottom]
    }
}

/// A table's body cell ([`TableParts::cell`]), the content of component's
/// cell.
pub struct TableCell {
    look: Option<Rc<TableLook>>,
    unfocused: bool,
    content: AnyElement,
    selected: bool,
    /// Whether it draws `list.highlight`'s selected fill itself, as a cell
    /// or a column its [`super::TableMirror`] keeps selected.
    fills: bool,
    /// Whether its row is disabled in an enabled view.
    off: bool,
    /// Whether that row's cell lies in the view's selected column.
    off_column: bool,
    /// Whether its [`super::TableMirror`] draws it selected.
    chosen: bool,
    /// Whether its table selects cells.
    cells: bool,
    /// Whether it is its focused view's current cell.
    current: bool,
    paddings: Edges<Pixels>,
    /// What a press on it tells its table.
    press: Option<CellPress>,
    /// What a press on it tells its table before its content hears it.
    reach: Option<CellPress>,
    /// What a release over it tells its table.
    release: Option<CellRelease>,
}

impl TableCell {
    /// The padding component gives the cell, for a column that states its
    /// own (`Column::paddings`): the grid's line reaches out by it.
    #[must_use]
    pub fn paddings(mut self, paddings: Edges<Pixels>) -> Self {
        self.paddings = paddings;
        self
    }
}

impl RenderOnce for TableCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pad = self.paddings;
        let rtl = LayoutDirection::global(cx).is_rtl();
        // Over component's whole cell, which the content's box reaches out
        // to by its padding: a press anywhere in the cell is the cell's.
        let whole = div()
            .absolute()
            .top(back(pad.top))
            .right(back(pad.right))
            .bottom(back(pad.bottom))
            .left(back(pad.left))
            .when_some(self.reach, |whole, reach| {
                whole.capture_any_mouse_down(move |event, window, cx| reach(event, window, cx))
            })
            .when_some(self.press, |whole, press| {
                whole.on_any_mouse_down(move |event, window, cx| press(event, window, cx))
            })
            .when_some(self.release, |whole, release| {
                whole.capture_any_mouse_up(move |event, window, cx| release(event, window, cx))
            });
        let cell = div().relative().size_full();
        let Some(look) = &self.look else {
            return cell.child(whole).child(self.content);
        };
        let focus = usize::from(self.unfocused);
        let selected = look
            .selected
            .get(focus)
            .filter(|at| self.selected && at.text.is_some());
        let off_column = look.off.column.get(focus).filter(|_| self.off_column);
        let (text, opacity) = match (selected, look.disabled) {
            _ if self.off => (
                off_column.map_or(look.off.text, |at| at.text),
                look.off.opacity,
            ),
            (Some(at), _) => (at.text, at.opacity),
            (None, Some(rows)) => (rows.text, rows.opacity),
            (None, None) => (None, None),
        };
        // In the middle of a row taller than the content, where component's
        // cell lays it at the top (gpui-component `table/state.rs`,
        // `TableState::render_cell`); content as high as the cell fills it.
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .when_some(opacity, |content, opacity| content.opacity(opacity))
            .child(self.content);
        let ring = if self.current && !self.selected {
            let line = (look.grid == Some(true)).then_some((rtl, look.grid_width));
            current_ring(pad, line, self.off, cx)
        } else {
            None
        };
        let scale = window.scale_factor();
        let cell = if self.off {
            let (hover, hover_text) = match off_column {
                Some(at) => (at.hover, at.hover_text),
                None => (
                    look.off.hover.get(focus).copied().unwrap_or_default(),
                    look.off.hover_text.get(focus).copied().flatten(),
                ),
            };
            cell.child(
                whole
                    .pt(pad.top)
                    .pr(pad.right)
                    .pb(pad.bottom)
                    .pl(pad.left)
                    .when_some(text, |whole, text| whole.text_color(text))
                    .when_some(hover_text, |whole, text| {
                        whole.hover(move |style| style.text_color(text))
                    })
                    .child(hovered(hover, scale))
                    .child(content),
            )
        } else {
            let hover = look
                .hover(self.unfocused, self.selected || self.chosen)
                .filter(|_| look.lights_cells(self.cells));
            let fill = look
                .selected
                .get(focus)
                .and_then(|at| at.fill)
                .filter(|_| self.fills);
            cell.when_some(text, |cell, text| cell.text_color(text))
                .child(
                    whole
                        .when_some(fill, |whole, fill| whole.bg(fill))
                        .children(hover.map(|hover| hovered(hover, scale))),
                )
                .child(content)
        };
        let colour = look.grid_colour;
        let rule = look.raster_rule;
        let width = look.grid_width;
        cell.children(ring).when(look.grid == Some(true), |cell| {
            cell.child(
                canvas(
                    |_, _, _| {},
                    move |whole, (), window, _| {
                        let scale = window.scale_factor();
                        let (line, share) = grid_line(width, rule, whole, rtl, scale);
                        let colour = Hsla {
                            a: colour.a * share,
                            ..colour
                        };
                        window.paint_quad(gpui::fill(line, colour));
                    },
                )
                .absolute()
                .top(back(pad.top))
                .right(back(pad.right))
                .bottom(back(pad.bottom))
                .left(back(pad.left)),
            )
        })
    }
}

/// `colour` as a line `width` wide draws it at `scale`: below scale 1, where
/// it is narrower than a device pixel, at the share of it the pen covers,
/// one device pixel on the column gpui lays its box on, as KDE's Qt draws a
/// header's separator (`QHeaderView`: a section's on floor(s × x), x its
/// last logical column, the empty area's beyond the last section on floor(s
/// × x), x its first, the last section drawing none, 28 of 28; kde-more.md
/// K163; probe F5, the ruling on scales below 1, its third amendment, item
/// 5; probe H, K458) and a `Separator` (K239), where the theme's `rule` is
/// Qt's ([`thin_pen`]); else `colour`.
pub(super) fn thin_share(rule: Option<RasterRule>, colour: Hsla, width: f32, scale: f32) -> Hsla {
    thin_pen(rule, 0.0, 0.0, width, scale).map_or(colour, |pen| pen.colour(colour))
}

/// Where its pen is thinner than a device pixel, right to left, the device
/// column a section's separator lies on in its whole box `whole`, as
/// `QHeaderView` draws it under Breeze: at the section's rect, one logical
/// pixel right of its place, a pen on floor(s × c), c that rect's left
/// edge (probe G10, K454; the ruling on scales below 1, its fourth
/// amendment). KDE clips the pen to the rect snapped to device pixels, so
/// draws it only where the fraction of s × c is below one half, the
/// section's logical place deciding: 8 of K454's 12 readings below 1
/// (none at 0.5 and 0.75 with the table at window x 10, at 0.8 and 0.9 at
/// 13). gpui rounds every length to device pixels before it lays the box
/// out (gpui 0.3.0 `taffy.rs`, "Pre-layout metric snapping"), so that place
/// is not known to it: the line is drawn at every scale, on floor(s × c)
/// from gpui's whole device pixel, the section's first device column,
/// which in the 8 of K454's readings where KDE draws the line lies on KDE's
/// column in 5 and one device column left of it in 3 (limits, 'gpui's
/// tables right to left below 1, a section's separator';
/// `right_to_left_the_header_lines_are_k454s`).
pub(super) fn rtl_section_line(whole: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let s = device_scale(scale);
    let left = (s * f64::from(f32::from(whole.left()))).round();
    let at = (left + s * f64::from(RTL_SECTION_SHIFT)).floor();
    let x = |device: f64| px((device / s) as f32);
    Bounds::from_corners(
        gpui::point(x(at), whole.top()),
        gpui::point(x(at + 1.0), whole.bottom()),
    )
}

/// Where its pen `width` wide is a device pixel or wider, right to left,
/// the device columns a section's separator covers in its whole box
/// `whole`: Breeze's aliased pen centred on c, the left edge of the
/// section's rect one logical pixel right of its place, and clipped to that
/// rect, so from s × c to s × c + s × w − floor(s × w / 2), as the empty
/// area's line is centred on its edge (`TablePlace`): one device column at
/// 1 and at 2 (probe G10, K454: "cut to 1 (338)" at 2).
pub(super) fn rtl_section_pen(whole: Bounds<Pixels>, width: f32, scale: f32) -> Bounds<Pixels> {
    let s = device_scale(scale);
    let at = (s * f64::from(f32::from(whole.left()) + RTL_SECTION_SHIFT)).round();
    // As gpui lays a length (its `round_stroke_to_device_pixel`).
    let device = (f64::from(width) * s - 0.5).ceil().max(1.0);
    let half = (s * f64::from(width) / 2.0).floor();
    let x = |device: f64| px((device / s) as f32);
    Bounds::from_corners(
        gpui::point(x(at), whole.top()),
        gpui::point(x(at + (device - half).max(1.0)), whole.bottom()),
    )
}

/// The grid's line, `width` wide ([`TableLook::grid_width`]), down a cell's
/// whole box `whole`, along its right edge, right to left its left one, at
/// `scale`, and the colour's share it takes. Below scale 1 it is, 1 wide, a
/// pen narrower than a device pixel, as KDE's Qt draws one: one device
/// column on floor(s × (X + 0.5)), X the line's logical column, at the share
/// s of its colour, in both directions (kde-more.md K152, K256; the ruling
/// on scales below 1, rule A, and its second amendment, items 1 and 2), cut
/// to the cell's device rows, where the theme's `rule` is Qt's
/// ([`thin_pen`]).
pub(super) fn grid_line(
    width: f32,
    rule: Option<RasterRule>,
    whole: Bounds<Pixels>,
    rtl: bool,
    scale: f32,
) -> (Bounds<Pixels>, f32) {
    let column = if rtl {
        f32::from(whole.left())
    } else {
        f32::from(whole.right()) - width
    };
    match thin_pen(rule, 0.0, column + width / 2.0, width, scale) {
        Some(pen) => {
            let s = device_scale(scale);
            let at = (s * f64::from(column + width / 2.0)).floor();
            let x = |device: f64| px((device / s) as f32);
            (
                Bounds::from_corners(
                    gpui::point(x(at), whole.top()),
                    gpui::point(x(at + 1.0), whole.bottom()),
                ),
                pen.share,
            )
        }
        None => {
            // As gpui lays a length (its `round_stroke_to_device_pixel`): a
            // quad's edges snapped each, a half toward zero, would make the
            // line 2 device pixels at 1.5 (review 15, M4).
            let device = ((width * scale).abs() - 0.5).ceil().max(1.0);
            let wide = device / scale;
            let left = if rtl {
                f32::from(whole.left())
            } else {
                f32::from(whole.right()) - wide
            };
            (
                Bounds::new(
                    gpui::point(px(left), whole.top()),
                    gpui::size(px(wide), whole.size.height),
                ),
                1.0,
            )
        }
    }
}

/// The layer over a cell's whole box that `hover` fills and outlines while
/// the pointer is over it, the line's share of the device pixel it covers
/// at `scale` taken into its colour ([`pixel_share`]).
fn hovered(hover: CellHover, scale: f32) -> gpui::Div {
    unlit(hover).hover(move |style| hover.lit(style, scale))
}

/// [`hovered`] over a whole row, while the pointer is anywhere over it.
fn hovered_row(hover: CellHover, scale: f32) -> gpui::Div {
    unlit(hover).group_hover(ROW_GROUP, move |style| hover.lit(style, scale))
}

/// The layer of [`hovered`] and [`hovered_row`] away from the pointer: the
/// line's room and nothing drawn.
fn unlit(hover: CellHover) -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .when_some(hover.edge, |layer, (_, width)| {
            layer.border(width).border_color(gpui::transparent_black())
        })
}

impl CellHover {
    fn is_drawn(self) -> bool {
        self.fill.is_some() || self.edge.is_some()
    }

    fn lit(self, style: gpui::StyleRefinement, scale: f32) -> gpui::StyleRefinement {
        let style = match self.fill {
            Some(fill) => style.bg(fill),
            None => style,
        };
        match self.edge {
            Some((edge, width)) => style.border_color(pixel_share(edge, f32::from(width), scale)),
            None => style,
        }
    }
}

/// The ring of a focused table's current, unselected cell: `list.item_focus`
/// with `FOCUSED`, over the cell's box, inset by the ring's margin
/// (kde-more.md K267: 2 inside the cell's left and right, 1 inside its top
/// and bottom under kde-breeze), with `DISABLED` too where `off`, the
/// cell's row disabled (K275 (5)). The box is component's whole cell, which
/// the content's box reaches out to by its padding `pad`, less the grid's
/// line, as wide as `line` says where the cell draws one, at its left where
/// `line` says `true` (right to left) and at its right where `false`: a
/// mirror of the left-to-right cell, with no offset of its own. `None`
/// where the theme states neither a fill nor a line for it, or one a
/// [`PartFrame`] cannot draw, the cell then drawn without it.
fn current_ring(
    pad: Edges<Pixels>,
    line: Option<(bool, f32)>,
    off: bool,
    cx: &App,
) -> Option<AnyElement> {
    let state = if off {
        WidgetState::FOCUSED | WidgetState::DISABLED
    } else {
        WidgetState::FOCUSED
    };
    let part = ThemeSource::of(cx)?.look(|r| Ok(r.list.item_focus(table(state))))?;
    if !part
        .stated
        .intersects(PartStated::FILL | PartStated::STROKE)
    {
        return None;
    }
    let frame = PartFrame::new(&part, "list.item_focus").ok()?;
    let [top, right, bottom, left] = super::list_row::margin_of(&part);
    let (right, left) = match line {
        Some((true, grid)) => (right, left + grid),
        Some((false, grid)) => (right + grid, left),
        None => (right, left),
    };
    let at = |margin: f32, pad: Pixels| px(margin - f32::from(pad));
    Some(
        div()
            .debug_selector(|| "native-table-current".into())
            .absolute()
            .top(at(top, pad.top))
            .right(at(right, pad.right))
            .bottom(at(bottom, pad.bottom))
            .left(at(left, pad.left))
            .child(frame.size_full())
            .into_any_element(),
    )
}

/// The sort arrow `r` states: `marks.arrow` at `list.sort_arrow`'s size and
/// stroke, else `combo_box.chevron`'s, in `list.sort_arrow`'s colour where
/// stated, pointing up for an ascending sort or down by
/// `list.ascending_arrow_up`; `None` where any of the shape, the size, the
/// stroke and the way is unstated. `view` is `DISABLED` in a disabled view,
/// whose ground is `under`.
fn sort_arrow(r: &ResolvedTheme, view: WidgetState, under: Option<Color>) -> Option<SortArrow> {
    let own = on_header(r, view, under).mark(
        view,
        |s| r.list.sort_arrow(table(s)),
        |s| r.list.header_label(table(s)),
    );
    let title = item_opacity(r, view, |s| r.list.header_label(table(s)));
    let opacity = item_icon_opacity(title, |s| r.list.sort_arrow(table(s)));
    let chevron = r.combo_box.chevron(WidgetState::NONE);
    let size = |icon: &IconStyle| icon.stated.contains(IconStated::SIZE).then_some(icon.size);
    let stroke = |icon: &IconStyle| {
        icon.stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(icon.stroke_width)
            .flatten()
    };
    Some(SortArrow {
        shape: r.marks.arrow.clone()?,
        size: size(&own).or(size(&chevron)).filter(|s| s.is_finite())?,
        stroke: stroke(&own)
            .or(stroke(&chevron))
            .filter(|s| s.is_finite())?,
        colour: own
            .stated
            .contains(IconStated::COLOR)
            .then(|| crate::icon_color(&own))
            .map(|colour| {
                let dim = on_header(r, view, under);
                opacity.map_or(colour, |opacity| dim.faded(opacity, colour))
            }),
        ascending_up: r.list.ascending_arrow_up?,
    })
}

/// A sort handler: what a click on a header cell runs.
type OnSort = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A table's header cell ([`TableParts::head_cell`]), the content of
/// component's header cell. Behind its content, over the whole of
/// component's cell, which it reaches out to by the cell's padding and
/// which clips it, it paints `list.header`, at rest, and hovered and
/// pressed where the cell sorts ([`HeadCell::on_sort`]), as Qt shows those
/// states only on a clickable section (not measured; K248 records it of
/// the selected look); a section of a selected column
/// ([`HeadCell::selected`]) at `list.header(SELECTED)`; down its right edge,
/// but after the last section, `list.header_separator`'s fill,
/// `separator.thickness` wide and at least one device pixel. The content is
/// lettered `list.header_label` and aligned by `list.header_align`; a
/// sorted column ends with its sort arrow `list.sort_arrow_gap` after it:
/// `marks.arrow` ([`TableParts`]), or component's own sort icon where the
/// theme states no arrow, in `list.sort_arrow`'s colour, else the header's
/// text colour.
///
/// The columns stay unsortable for component, which then draws no sort
/// control of its own: the application sorts in its handler. Inside a
/// [`super::TableLayer`] the fill and the separator are painted in a layer
/// of their own, over component's 1 px line at a resizable column's edge;
/// on GPUI Fast 0.1.25 under it ([`super::TableLayer`]).
///
/// Right to left the cell is drawn as a reversed `QHeaderView` draws a
/// section under Breeze (kde-more.md K246): its separator and its content
/// one pixel right of the column; the separator down its left edge, and
/// none on the last section, laid at the left (K454, K458); the sort arrow
/// left of the
/// title, `list.sort_arrow_gap` before it; `list.header_align`'s start, a
/// title's place too where the theme states none, at the right. The columns stand in that order with a
/// [`super::TableMirror`].
pub struct HeadCell {
    look: Option<Rc<TableLook>>,
    place: HeaderPlace,
    col_ix: usize,
    content: AnyElement,
    sorted: Option<ColumnSort>,
    on_sort: Option<OnSort>,
    table_padding: Edges<Pixels>,
    paddings: Option<Edges<Pixels>>,
    header_row_height: bool,
    last: bool,
    selected: bool,
    /// Whether its [`super::TableMirror`], keeping the selection itself,
    /// draws it selected ([`with_head`]): it stands over
    /// [`HeadCell::selected`].
    owned: Option<bool>,
}

impl HeadCell {
    /// The column's sort, which puts the arrow on it; `None` or
    /// `ColumnSort::Default` for an unsorted column, which shows component's
    /// icon of a column that can be sorted, where the cell sorts
    /// ([`HeadCell::on_sort`]) and the theme states no arrow.
    #[must_use]
    pub fn sorted(mut self, sort: Option<ColumnSort>) -> Self {
        self.sorted = sort;
        self
    }

    /// Runs `handler` on a click anywhere on the cell. Where the theme
    /// states Qt's item view (`list.interaction` `QtItemView`) the cell then
    /// answers the pointer with the header's hovered and pressed fills, and
    /// the click goes no further: a sorting click does not select the
    /// column. In a `QTableView` that selects rows, with sorting on, a click
    /// on a section sorts, the current item following its item, and
    /// changes nothing else (kde-more.md K300, K276 (1)); in one that
    /// selects cells a sorting click is not measured (K273's click on a
    /// section, which selects its column, names no sorting). Elsewhere the
    /// cell keeps its resting fill and the click
    /// goes on to gpui-component's header cell.
    #[must_use]
    pub fn on_sort(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// The padding component gives the cell, for a column that states its
    /// own (`Column::paddings`): the header's fill reaches out by it.
    #[must_use]
    pub fn paddings(mut self, paddings: Edges<Pixels>) -> Self {
        self.paddings = Some(paddings);
        self
    }

    /// Whether the cell is the header's last section, which Breeze ends
    /// with no separator (`drawHeaderSectionControl`) but where the header
    /// goes on after it ([`TableParts::header`]).
    #[must_use]
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    /// Whether the column holds a selected cell, which draws its section at
    /// `list.header(SELECTED)`, as a `QTableView` highlights its sections
    /// (`highlightSections`); with rows selected, every section. In a
    /// [`super::TableMirror`] that keeps the selection itself
    /// ([`super::TableSource::selection_mode`]) the mirror's selection stands
    /// over `selected` (kde-more.md K248, K1172, K1182: a selected column's
    /// section in `list.header`'s selected fill, the others at rest; with a
    /// row selected every section).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = self.owned.unwrap_or(selected);
        self
    }

    /// Whether the cell is drawn selected ([`HeadCell::selected`]).
    #[cfg(test)]
    pub(super) fn is_selected(&self) -> bool {
        self.selected
    }

    /// Which way the theme's arrow points for the column's sort: `None` for
    /// none, and where the theme states no arrow.
    pub(super) fn way(&self) -> Option<Placement> {
        let ascending_up = self.look.as_ref()?.arrow.as_ref()?.ascending_up;
        match (self.sorted?, ascending_up) {
            (ColumnSort::Ascending, true) | (ColumnSort::Descending, false) => Some(Placement::Top),
            (ColumnSort::Ascending, false) | (ColumnSort::Descending, true) => {
                Some(Placement::Bottom)
            }
            (ColumnSort::Default, _) => None,
        }
    }

    /// How far the cell's fill reaches out of its content box on each side:
    /// the cell's padding, the column's own where it states one, with the
    /// room component leaves on the right for its sort icon
    /// (`table/state.rs`, `TableState::render_th`, `offset_pr`), and none
    /// above and below where the table's header row is given a height and
    /// the column states no paddings (component's `py_0` there). In a
    /// header of [`TableParts::header`], which draws the sections' line
    /// itself, the cell's own falls below what component shows of it.
    fn reach(&self) -> Edges<Pixels> {
        let table = self.table_padding;
        let line = match self.place.get() {
            Some(_) => GRID_LINE,
            None => 0.,
        };
        let cell = match self.paddings {
            Some(own) => Edges {
                right: own.right.max(table.right),
                ..own
            },
            None if self.header_row_height => Edges {
                top: px(0.),
                bottom: px(0.),
                ..table
            },
            None => table,
        };
        Edges {
            bottom: px(f32::from(cell.bottom) + line),
            ..cell
        }
    }

    /// The sort arrow's colour: `list.sort_arrow`'s, else the header's text
    /// colour, else component's own where the theme states neither
    /// (`table/state.rs`, `TableState::render_sort_icon`).
    pub(super) fn arrow_colour(&self, cx: &App) -> Hsla {
        let look = self.look.as_ref();
        look.and_then(|look| look.arrow.as_ref())
            .and_then(|arrow| arrow.colour)
            .or(look.and_then(|look| look.header_text))
            .unwrap_or(cx.theme().secondary_foreground)
    }

    /// The sort arrow, `None` on an unsorted column where the theme states
    /// one or the column does not sort: after the title, right to left
    /// (`rtl`) before it and shifted with it.
    fn arrow(&self, rtl: bool, cx: &App) -> Option<AnyElement> {
        let sort = self.sorted.unwrap_or(ColumnSort::Default);
        let look = self.look.as_ref();
        let own = look.and_then(|look| look.arrow.as_ref());
        let colour = self.arrow_colour(cx);
        let arrow = match own {
            // component's, of a column that sorts and is not sorted, faded
            // to half (`TableState::render_sort_icon`).
            None if sort == ColumnSort::Default => {
                self.on_sort.as_ref()?;
                Icon::new(IconName::ChevronsUpDown)
                    .size_3()
                    .text_color(colour.opacity(0.5))
                    .into_any_element()
            }
            Some(arrow) => Mark::new(&arrow.shape, px(arrow.size), px(arrow.stroke), colour)
                .pointing(self.way()?)
                .into_any_element(),
            // component's sort icon at its own size, `size_3`
            // (`TableState::render_sort_icon`).
            None => Icon::new(match sort {
                ColumnSort::Ascending => IconName::SortAscending,
                _ => IconName::SortDescending,
            })
            .size_3()
            .text_color(colour)
            .into_any_element(),
        };
        let gap = look.and_then(|look| look.arrow_gap);
        let shifted = rtl && look.is_some_and(|look| look.qt_header_lines);
        let selector = match sort {
            ColumnSort::Default => "native-sort-unsorted",
            _ => "native-sort-arrow",
        };
        Some(
            Layered::new(
                div()
                    .debug_selector(|| selector.into())
                    .flex()
                    .flex_none()
                    .items_center()
                    .when_some(
                        gap,
                        |arrow, gap| {
                            if rtl { arrow.mr(gap) } else { arrow.ml(gap) }
                        },
                    )
                    .when(shifted, |arrow| {
                        arrow.relative().left(px(RTL_SECTION_SHIFT))
                    })
                    .child(arrow),
            )
            .into_any_element(),
        )
    }
}

impl RenderOnce for HeadCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reach = self.reach();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let arrow = self.arrow(rtl, cx);
        let col_ix = self.col_ix;
        let look = self.look;
        let view = look.as_ref().map_or(WidgetState::NONE, |look| look.view);
        let disabled = view.contains(WidgetState::DISABLED);
        let state = if self.selected {
            view | WidgetState::SELECTED
        } else {
            view
        };
        let sections = Group::of_view(("native-head-cell-group", col_ix), window, cx);
        let fading = ThemeSource::of(cx)
            .and_then(|ThemeSource::Next(r)| {
                Fading::of(r, state, |r, state| r.list.header(table(state)))
            })
            .filter(|_| !disabled)
            .map(|fading| fading.among(&sections));
        // The section's line follows the look its frame shows. A sorting
        // section answers the pointer where the theme states Qt's item view;
        // elsewhere none does, as gpui-component's header cells.
        let qt_view = look.as_ref().is_some_and(|look| look.qt_item_view);
        let pointer = self
            .on_sort
            .as_ref()
            .filter(|_| qt_view)
            .map(|_| FramePointer::default());
        let frame = look.as_ref().and_then(|look| {
            let parts = if self.selected {
                &look.header_selected
            } else {
                &look.header
            };
            let frame = match &pointer {
                Some(pointer) => {
                    PartFrame::answering(("native-head-cell-frame", col_ix), parts, "list.header")
                        .ok()?
                        .sharing(pointer)
                        .fading(fading)
                }
                None => PartFrame::new(&parts.rest, "list.header").ok()?,
            };
            frame.within(header_corners(&self.place)).ok()
        });
        let scale = window.scale_factor();
        let device_pixel = px(1.0 / scale);
        // The last section draws none: the part of the header beyond it
        // draws its own at its edge against the sections (probe H, K458;
        // [`TableParts::header`], [`super::TablePlace`]).
        // That and right to left a section's place one column right are
        // `QHeaderView`'s, where the theme states its line placement; else
        // each section draws its line at its end edge, as gpui-component's
        // header cells do.
        let qt_lines = look.as_ref().is_some_and(|look| look.qt_header_lines);
        let rule = look.as_ref().and_then(|look| look.raster_rule);
        let lines = look
            .as_ref()
            .and_then(|look| look.section_lines.get(usize::from(self.selected)).copied())
            .filter(|_| !(self.last && qt_lines));
        let separator = lines.and_then(|lines| {
            let width = lines.iter().flatten().map(|&(_, width)| width).next()?;
            let line = move |window: &Window| {
                let look = pointer
                    .as_ref()
                    .map_or(FrameLook::Rest, |pointer| pointer.look(window));
                let at = match look {
                    FrameLook::Rest => 0,
                    FrameLook::Hovered => 1,
                    FrameLook::Pressed => 2,
                };
                let (fill, width) = lines.get(at).copied().flatten()?;
                Some((
                    thin_share(rule, fill, f32::from(width), window.scale_factor()),
                    width,
                ))
            };
            if rtl && qt_lines {
                return Some(
                    canvas(
                        |_, _, _| {},
                        move |bounds, (), window, _| {
                            let Some((fill, width)) = line(window) else {
                                return;
                            };
                            let scale = window.scale_factor();
                            let thin = thin_pen(rule, 0.0, 0.0, f32::from(width), scale).is_some();
                            let line = if thin {
                                rtl_section_line(bounds, scale)
                            } else {
                                rtl_section_pen(bounds, f32::from(width), scale)
                            };
                            window.paint_quad(gpui::fill(line, fill));
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
            }
            Some(
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, _| {
                        if let Some((fill, _)) = line(window) {
                            window.paint_quad(gpui::fill(bounds, fill));
                        }
                    },
                )
                .absolute()
                .top_0()
                .bottom_0()
                .when(rtl, |line| line.left_0())
                .when(!rtl, |line| line.right_0())
                .w(width.max(device_pixel)),
            )
        });
        let (title, align) = look.as_ref().map_or((HeadTitle::default(), None), |look| {
            let [rest, selected] = look.header_titles;
            (
                if self.selected { selected } else { rest },
                look.header_align,
            )
        });
        let content = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .when_some(title.colour, |c, text| c.text_color(text))
            .when_some(title.weight, |c, weight| c.font_weight(weight))
            .map(|c| match (align, rtl) {
                (Some(TitleAlign::Start), false) | (Some(TitleAlign::End), true) => {
                    c.justify_start()
                }
                (Some(TitleAlign::Center), _) => c.justify_center().text_center(),
                (Some(TitleAlign::End), false) | (Some(TitleAlign::Start) | None, true) => {
                    c.justify_end().text_right()
                }
                _ => c,
            })
            .when(rtl && qt_lines, |c| {
                c.relative().left(px(RTL_SECTION_SHIFT))
            })
            .child(self.content);
        let whole = |d: Div| {
            d.absolute()
                .top(back(reach.top))
                .bottom(back(reach.bottom))
                .left(back(reach.left))
                .right(back(reach.right))
        };
        let place = self.place;
        let ends = canvas(
            move |bounds, _, _| {
                if let Some(span) = place.get() {
                    place.set(Some(HeaderSpan {
                        sections_end: span.sections_end.max(bounds.right()),
                        ..span
                    }));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full();
        let back_parts = (frame.is_some() || separator.is_some()).then(|| {
            Layered::new(
                whole(div())
                    .child(ends)
                    .when_some(frame, |parts, frame| parts.child(frame.size_full()))
                    .children(separator),
            )
        });
        let on_sort = self.on_sort.filter(|_| !disabled);
        div()
            .id(("native-head-cell", col_ix))
            .debug_selector(move || format!("native-head-cell-{col_ix}"))
            .relative()
            .flex()
            .when(rtl, |cell| cell.flex_row_reverse())
            .items_center()
            .size_full()
            .children(back_parts)
            .child(Layered::new(content))
            .children(arrow)
            .when_some(on_sort, |cell, on_sort| {
                cell.child(whole(div()).id(("native-head-cell-sort", col_ix)).on_click(
                    move |event, window, cx| {
                        if qt_view {
                            cx.stop_propagation();
                        }
                        on_sort(event, window, cx);
                    },
                ))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two tables given clones of one `TableParts` each know their own
    /// header's place: both lay out before either paints, and the first
    /// would else draw its section line to the second's end.
    #[test]
    fn a_clone_knows_its_own_headers_place() {
        let parts = TableParts::upstream(Size::default());
        let other = parts.clone();
        assert!(!Rc::ptr_eq(&parts.place, &other.place));
        other.place.set(Some(HeaderSpan::default()));
        assert!(parts.place.get().is_none(), "the first's place unset");
    }
}
