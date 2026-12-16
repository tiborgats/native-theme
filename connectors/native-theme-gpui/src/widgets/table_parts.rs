//! A table's parts (0.8.3 spec, the gpui part, G7): [`TableParts`], what a
//! `TableDelegate` hands component's `DataTable` for its header cells, rows
//! and cells, drawn from `list.header`, `list.header_separator`,
//! `list.sort_arrow`, `list.highlight` and `list.item_label`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, Edges, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::Placement;
use gpui_component::table::ColumnSort;
use gpui_component::{ActiveTheme as _, Icon, IconName, Sizable as _, Size};
use native_theme::{IconStated, IconStyle, MarkShape, ResolvedTheme, TitleAlign, WidgetState};

use super::{FrameParts, Mark, PartFrame, ThemeSource};
use crate::Mapped;

/// The group a table row names itself by, whose hover its outline follows.
const ROW_GROUP: &str = "native-table-row";

/// The width of a cell's grid line down its right edge: 1 px, the width
/// component draws a row's line along its lower edge at (`border_b_1`,
/// `table/state.rs`, `TableState::render_table_row`); the model states no
/// width for the grid.
const GRID_LINE: f32 = 1.0;

/// `length` back from an edge: a child placed that far outside its parent,
/// over the padding component's cell gives it.
fn back(length: Pixels) -> Pixels {
    px(-f32::from(length))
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

/// What a table's parts paint under a 0.8.0 theme.
struct TableLook {
    /// `list.header` at rest, hovered and pressed.
    header: FrameParts,
    header_text: Option<Hsla>,
    header_align: Option<TitleAlign>,
    /// `list.header_separator`'s fill and `separator.thickness`.
    separator: Option<(Hsla, Pixels)>,
    arrow: Option<SortArrow>,
    arrow_gap: Option<Pixels>,
    /// `list.highlight(HOVER)`'s outline, and `list.highlight(SELECTED |
    /// HOVER)`'s, each where a rule states it for the state and its width is
    /// above 0.
    hover_edge: Option<(Hsla, Pixels)>,
    selected_hover_edge: Option<(Hsla, Pixels)>,
    grid: Option<bool>,
    grid_colour: Hsla,
    selected_text: Option<Hsla>,
    stripes: bool,
}

/// What a `TableDelegate` hands component's `DataTable` for its header
/// cells ([`TableParts::head_cell`]), its rows ([`TableParts::row`]) and its
/// cells ([`TableParts::cell`]), and whether the table is striped
/// ([`TableParts::stripes`]), under the installed 0.8.0 theme. Without one,
/// or where it states a home the parts need in a form gpui cannot draw,
/// the parts are component's own: the content as given, and component's
/// sort icon on a sorted column.
#[derive(Clone)]
pub struct TableParts {
    look: Option<Rc<TableLook>>,
    padding: Edges<Pixels>,
}

impl TableParts {
    /// The parts `r` gives a table of component's `size`, whose cells
    /// component pads by `size`'s `table_cell_padding`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at the home `r` states in a form gpui cannot
    /// draw: `list.header` and `list.header_separator`.
    pub fn new(r: &ResolvedTheme, size: Size) -> Mapped<Self> {
        let l = &r.list;
        let header = FrameParts::of(WidgetState::NONE, |s| l.header(s));
        PartFrame::answering("table-parts", &header, "list.header")?;
        let separator = crate::fill_of(
            &l.header_separator(WidgetState::NONE),
            "list.header_separator",
        )?
        .zip(super::length(r.separator.thickness));
        let edge = |state: WidgetState| {
            let part = l.highlight(state);
            let width = crate::stroke_width_of(&part).filter(|w| w.is_finite() && *w > 0.0)?;
            Some((crate::state_stroke_color_of(&part)?, px(width)))
        };
        Ok(Self {
            look: Some(Rc::new(TableLook {
                header,
                header_text: crate::text_color_of(&l.header_label(WidgetState::NONE)),
                header_align: l.header_align,
                separator,
                arrow: sort_arrow(r),
                arrow_gap: l.sort_arrow_gap.and_then(super::length),
                hover_edge: edge(WidgetState::HOVER),
                selected_hover_edge: edge(WidgetState::SELECTED | WidgetState::HOVER),
                grid: l.grid_shown,
                grid_colour: crate::hsla(l.grid_color),
                selected_text: crate::text_color_of(&l.item_label(WidgetState::SELECTED)),
                stripes: l.alternate_rows == Some(true),
            })),
            padding: size.table_cell_padding(),
        })
    }

    /// The parts of the theme installed for the current mode, for a table
    /// of component's `size`; component's own where none is installed or
    /// [`TableParts::new`] does not map it.
    pub fn of(cx: &App, size: Size) -> Self {
        ThemeSource::of(cx)
            .and_then(|source| source.look(|r| Self::new(r, size)))
            .unwrap_or(Self {
                look: None,
                padding: size.table_cell_padding(),
            })
    }

    /// Whether the table's rows alternate their fills, for
    /// `DataTable::stripe`: `list.alternate_rows` stated `true`.
    pub fn stripes(&self) -> bool {
        self.look.as_ref().is_some_and(|look| look.stripes)
    }

    /// The header cell of column `col_ix`, for `render_th`, holding
    /// `content`.
    pub fn head_cell(&self, col_ix: usize, content: impl IntoElement) -> HeadCell {
        HeadCell {
            look: self.look.clone(),
            col_ix,
            content: content.into_any_element(),
            sorted: None,
            on_sort: None,
            paddings: self.padding,
        }
    }

    /// `row`, the row `render_tr` hands the table (component's own is
    /// `div().id(("row", row_ix))`), `selected` or not: outlined in
    /// `list.highlight`'s stroke at the state with `HOVER` while the pointer
    /// is on it, where the theme states one; component fills it
    /// (`table_hover`, `table_active`). With `list.grid_shown` stated
    /// `false` the row draws no line along its lower edge.
    pub fn row(&self, row: Stateful<Div>, selected: bool) -> Stateful<Div> {
        let Some(look) = &self.look else {
            return row;
        };
        let edge = if selected {
            look.selected_hover_edge
        } else {
            look.hover_edge
        };
        row.group(ROW_GROUP)
            .relative()
            .when(look.grid == Some(false), |row| row.border_b_0())
            .when_some(edge, |row, (edge, width)| {
                row.child(
                    div()
                        .absolute()
                        .inset_0()
                        .border(width)
                        .border_color(gpui::transparent_black())
                        .group_hover(ROW_GROUP, move |style| style.border_color(edge)),
                )
            })
    }

    /// The cell of row `row_ix` and column `col_ix`, for `render_td`,
    /// holding `content`: lettered `list.item_label(SELECTED)` where
    /// `selected` (the caller tracks the selected cell; component's fill
    /// over it lies under the text in a [`super::TableLayer`]); with
    /// `list.grid_shown` stated `true`, a line down its right edge in
    /// `list.grid_color`, component's row line being its lower one.
    pub fn cell(
        &self,
        row_ix: usize,
        col_ix: usize,
        content: impl IntoElement,
        selected: bool,
    ) -> Stateful<Div> {
        let pad = self.padding;
        let cell = div()
            .id(SharedString::from(format!("native-cell-{row_ix}-{col_ix}")))
            .relative()
            .size_full();
        let Some(look) = &self.look else {
            return cell.child(content);
        };
        cell.when_some(look.selected_text.filter(|_| selected), |cell, text| {
            cell.text_color(text)
        })
        .child(content)
        .when(look.grid == Some(true), |cell| {
            cell.child(
                div()
                    .absolute()
                    .top(back(pad.top))
                    .bottom(back(pad.bottom))
                    .right(back(pad.right))
                    .w(px(GRID_LINE))
                    .bg(look.grid_colour),
            )
        })
    }
}

/// The sort arrow `r` states: `marks.arrow` at `list.sort_arrow`'s size and
/// stroke, else `combo_box.chevron`'s, in `list.sort_arrow`'s colour where
/// stated, pointing up for an ascending sort or down by
/// `list.ascending_arrow_up`; `None` where any of the shape, the size, the
/// stroke and the way is unstated.
fn sort_arrow(r: &ResolvedTheme) -> Option<SortArrow> {
    let own = r.list.sort_arrow(WidgetState::NONE);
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
            .then(|| crate::hsla(own.color)),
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
/// states only on a clickable section (`qheaderview.cpp`,
/// `initStyleOptionForIndex`); down its right edge `list.header_separator`'s
/// fill, `separator.thickness` wide and at least one device pixel. The
/// content is lettered `list.header_label` and aligned by
/// `list.header_align`; a sorted column ends with its sort arrow
/// `list.sort_arrow_gap` after it: `marks.arrow` ([`TableParts`]), or
/// component's own sort icon where the theme states no arrow.
///
/// The columns stay unsortable for component, which then draws no sort
/// control of its own: the application sorts in its handler.
pub struct HeadCell {
    look: Option<Rc<TableLook>>,
    col_ix: usize,
    content: AnyElement,
    sorted: Option<ColumnSort>,
    on_sort: Option<OnSort>,
    paddings: Edges<Pixels>,
}

impl HeadCell {
    /// The column's sort, which puts the arrow on it; `None` or
    /// `ColumnSort::Default` for an unsorted column.
    #[must_use]
    pub fn sorted(mut self, sort: Option<ColumnSort>) -> Self {
        self.sorted = sort;
        self
    }

    /// Runs `handler` on a click on the cell, which then answers the
    /// pointer with the header's hovered and pressed fills.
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
        self.paddings = paddings;
        self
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

    /// The sort arrow, `None` on an unsorted column.
    fn arrow(&self, cx: &App) -> Option<AnyElement> {
        let sort = self.sorted.filter(|s| *s != ColumnSort::Default)?;
        let own = self.look.as_ref().and_then(|look| look.arrow.as_ref());
        let arrow = match own {
            Some(arrow) => {
                let colour = arrow.colour.unwrap_or(cx.theme().secondary_foreground);
                Mark::new(&arrow.shape, px(arrow.size), px(arrow.stroke), colour)
                    .pointing(self.way()?)
                    .into_any_element()
            }
            None => Icon::new(match sort {
                ColumnSort::Ascending => IconName::SortAscending,
                _ => IconName::SortDescending,
            })
            .small()
            .text_color(cx.theme().secondary_foreground)
            .into_any_element(),
        };
        let gap = self.look.as_ref().and_then(|look| look.arrow_gap);
        Some(
            div()
                .debug_selector(|| "native-sort-arrow".into())
                .flex()
                .flex_none()
                .items_center()
                .when_some(gap, |arrow, gap| arrow.ml(gap))
                .child(arrow)
                .into_any_element(),
        )
    }
}

impl RenderOnce for HeadCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pad = self.paddings;
        let arrow = self.arrow(cx);
        let col_ix = self.col_ix;
        let look = self.look;
        let frame = look.as_ref().and_then(|look| {
            if self.on_sort.is_some() {
                PartFrame::answering(
                    ("native-head-cell-frame", col_ix),
                    &look.header,
                    "list.header",
                )
            } else {
                PartFrame::new(&look.header.rest, "list.header")
            }
            .ok()
        });
        let device_pixel = px(1.0 / window.scale_factor());
        let separator = look
            .as_ref()
            .and_then(|look| look.separator)
            .map(|(fill, width)| {
                div()
                    .absolute()
                    .top(back(pad.top))
                    .bottom(back(pad.bottom))
                    .right(back(pad.right))
                    .w(width.max(device_pixel))
                    .bg(fill)
            });
        let (text, align) = look
            .as_ref()
            .map_or((None, None), |look| (look.header_text, look.header_align));
        let content = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .when_some(text, |c, text| c.text_color(text))
            .map(|c| match align {
                Some(TitleAlign::Start) => c.justify_start(),
                Some(TitleAlign::Center) => c.justify_center().text_center(),
                Some(TitleAlign::End) => c.justify_end(),
                _ => c,
            })
            .child(self.content);
        let on_sort = self.on_sort;
        div()
            .id(("native-head-cell", col_ix))
            .debug_selector(move || format!("native-head-cell-{col_ix}"))
            .relative()
            .flex()
            .items_center()
            .size_full()
            .when_some(frame, |cell, frame| {
                cell.child(
                    frame
                        .absolute()
                        .top(back(pad.top))
                        .bottom(back(pad.bottom))
                        .left(back(pad.left))
                        .right(back(pad.right)),
                )
            })
            .child(content)
            .children(arrow)
            .children(separator)
            .when_some(on_sort, |cell, on_sort| {
                cell.on_click(move |event, window, cx| on_sort(event, window, cx))
            })
    }
}
