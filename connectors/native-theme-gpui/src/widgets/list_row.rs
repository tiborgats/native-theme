//! A list's row (0.8.3 spec, the gpui part, G7): [`ListRow`], a
//! `ListDelegate`'s item drawn from `list.row`, `list.highlight` and
//! `list.item_label` at its state.

use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::LogicalStyledExt as _;
use gpui_component::list::ListItem;
use gpui_component::{Selectable, StyledExt as _};
use native_theme::{CornerRadius, ListQuery, PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::frame::{FramePointer, pointer_area};
use super::{FrameParts, PartFrame, ThemeSource};
use crate::Mapped;

/// The group a row's label takes its hovered colour from.
const ROW_GROUP: &str = "native-list-row";

/// What a [`ListRow`] paints under a 0.8.0 theme, read from its homes at
/// the row's state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ListRowLook {
    /// `list.highlight` at the row's state, hovered and pressed.
    highlight: FrameParts,
    /// The highlight's inset from the row's rectangle: its stated margin,
    /// top, right, bottom, left; 0 on a side it leaves unstated.
    margin: [f32; 4],
    /// `list.row`'s fill for an alternate row, where stated.
    stripe: Option<Hsla>,
    /// `list.item_label`'s colour at the row's state.
    text: Option<Hsla>,
    /// `list.item_label`'s colour at the row's state under the pointer.
    hover_text: Option<Hsla>,
    /// `geometry::list_item`: the row's height, padding and font, all
    /// from rest, so no state changes the row's size.
    row: StyleRefinement,
    /// Whether the theme alternates its rows' fills: `list.alternate_rows`
    /// stated `true`. Whether a view alternates is the application's, as in
    /// Qt (`alternatingRowColors`); the theme's answer
    /// ([`super::TableParts::stripes`]) tells it which rows to mark
    /// ([`ListRow::alternate`]).
    pub(crate) alternates: bool,
}

impl ListRowLook {
    /// The look `r` gives a row at `query`: its state, `SELECTED` for a
    /// selected row, and whether it is an alternate row.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] at the home `r` states in a form gpui cannot
    /// draw, or leaves without a value `geometry::list_item` needs.
    pub(crate) fn of(r: &ResolvedTheme, query: ListQuery) -> Mapped<Self> {
        let highlight = FrameParts::pointed(query.state, |s| {
            let mut asked = query;
            asked.state = s;
            r.list.highlight(asked)
        });
        PartFrame::answering("list-row-look", &highlight, "list.highlight")?;
        let stripe = query
            .variant
            .alternate
            .then(|| crate::fill_of(&r.list.row(query), "list.row"))
            .transpose()?
            .flatten();
        let label = |s: WidgetState| {
            let mut asked = query;
            asked.state = s;
            crate::text_color_of(&r.list.item_label(asked))
        };
        Ok(Self {
            margin: margin_of(&highlight.rest),
            highlight,
            stripe,
            text: label(query.state),
            hover_text: label(query.state | WidgetState::HOVER),
            row: crate::geometry::list_item(r)?,
            alternates: r.list.alternate_rows == Some(true),
        })
    }
}

/// `part`'s stated margin, top, right, bottom, left; 0 where unstated.
pub(super) fn margin_of(part: &PartStyle) -> [f32; 4] {
    let side = |bit: PartStated, v: f32| {
        if part.stated.contains(bit) && v.is_finite() {
            v.max(0.0)
        } else {
            0.0
        }
    };
    let m = &part.margin;
    [
        side(PartStated::MARGIN_TOP, m.top),
        side(PartStated::MARGIN_RIGHT, m.right),
        side(PartStated::MARGIN_BOTTOM, m.bottom),
        side(PartStated::MARGIN_LEFT, m.left),
    ]
}

/// A list's row, a `ListDelegate`'s item: its content laid in the row's
/// rectangle at `list.row`'s height and padding, in `list.item_label`'s
/// font. Under a 0.8.0 theme it paints, from the back:
///
/// - for a row marked [`alternate`](Self::alternate), `list.row`'s
///   alternate fill over the whole rectangle;
/// - `list.highlight` at the row's state, `SELECTED` for a selected row,
///   at rest, under the pointer and pressed (`PartFrame::answering`, which
///   the whole rectangle answers), inset by its margin, with its corners
///   and line: KDE's hovered row's outline. A corner the caller rounds the
///   row by (`Styled`, where the row meets a rounded frame) the highlight
///   takes where it reaches it, so its fill keeps inside the frame on either
///   engine;
/// - the content, lettered `list.item_label` at the state, and at the state
///   with `HOVER` while the pointer is on the row.
///
/// In a view without the focus ([`ListRow::view_focused`]) the row is drawn
/// at its state with `UNFOCUSED_VIEW`, as Qt draws a view's rows from the
/// Inactive group. Right to left, the content runs from the right.
///
/// Every size is the resting row's: a state's highlight and outline lie
/// inside the rectangle and never move the content. A right-clicked row
/// (`secondary_selected`) draws nothing of its own, as the model states no
/// such state. Without an installed theme, or where it states a home the
/// look needs in a form gpui cannot draw, it is gpui-component's
/// `ListItem`.
pub struct ListRow {
    id: ElementId,
    children: Vec<AnyElement>,
    style: StyleRefinement,
    selected: bool,
    secondary: bool,
    alternate: bool,
    unfocused: bool,
}

impl ListRow {
    /// An empty row named `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            style: StyleRefinement::default(),
            selected: false,
            secondary: false,
            alternate: false,
            unfocused: false,
        }
    }

    /// Marks the row an alternate one, which takes `list.row`'s alternate
    /// fill: for every other row, where the application alternates them
    /// (`list.alternate_rows` stated `true`, [`super::TableParts::stripes`]).
    #[must_use]
    pub fn alternate(mut self, alternate: bool) -> Self {
        self.alternate = alternate;
        self
    }

    /// Whether the row's view has the focus: without it the row is drawn at
    /// its state with `UNFOCUSED_VIEW`.
    #[must_use]
    pub fn view_focused(mut self, focused: bool) -> Self {
        self.unfocused = !focused;
        self
    }

    /// gpui-component's own row.
    fn fallback(self) -> AnyElement {
        ListItem::new(self.id)
            .selected(self.selected)
            .secondary_selected(self.secondary)
            .children(self.children)
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Selectable for ListRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    fn secondary_selected(mut self, selected: bool) -> Self {
        self.secondary = selected;
        self
    }
}

impl ParentElement for ListRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ListRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// `part`, the highlight inset by `margin` (top, right, bottom, left), with
/// each corner it reaches of a box whose corners `outer` rounds (top left,
/// top right, bottom right, bottom left; `None` for a square one) rounded
/// at least so.
pub(super) fn meeting(
    mut part: PartStyle,
    margin: [f32; 4],
    outer: [Option<f32>; 4],
) -> Mapped<PartStyle> {
    if outer.iter().all(Option::is_none) {
        return Ok(part);
    }
    let mut radii = if part.stated.contains(PartStated::CORNERS) {
        super::ring_corners(&part.corners, "list.highlight.corners")?
    } else {
        [0.0; 4]
    };
    let [top, right, bottom, left] = margin.map(|m| m <= 0.0);
    let reached = [top && left, top && right, bottom && right, bottom && left];
    for ((radius, outer), reached) in radii.iter_mut().zip(outer).zip(reached) {
        if let Some(outer) = outer.filter(|_| reached) {
            *radius = radius.max(outer);
        }
    }
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    part.corners.radius = CornerRadius::PerCorner {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    };
    part.stated |= PartStated::CORNERS;
    Ok(part)
}

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut state = if self.selected {
            WidgetState::SELECTED
        } else {
            WidgetState::NONE
        };
        if self.unfocused {
            state |= WidgetState::UNFOCUSED_VIEW;
        }
        let query = ListQuery::new(state).alternate(self.alternate);
        let Some(source) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let Some(look) = source.look(|r| ListRowLook::of(r, query)) else {
            return self.fallback();
        };
        // The corners the caller rounds the row by, where it meets a rounded
        // frame, which the highlight takes where it reaches them.
        let rem = window.rem_size();
        let c = &self.style.corner_radii;
        let outer = [c.top_left, c.top_right, c.bottom_right, c.bottom_left]
            .map(|r| r.map(|r| f32::from(r.to_pixels(rem))));
        let met = |part: &PartStyle| meeting(part.clone(), look.margin, outer);
        let parts = match (
            met(&look.highlight.rest),
            met(&look.highlight.hovered),
            met(&look.highlight.pressed),
        ) {
            (Ok(rest), Ok(hovered), Ok(pressed)) => FrameParts {
                rest,
                hovered,
                pressed,
            },
            _ => return self.fallback(),
        };
        let Ok(frame) =
            PartFrame::answering((self.id.clone(), "highlight"), &parts, "list.highlight")
        else {
            return self.fallback();
        };
        let pointer = FramePointer::default();
        let [top, right, bottom, left] = look.margin.map(px);
        let label = div()
            .id("label")
            .flex_row_dir(cx)
            .items_center()
            .flex_grow_1()
            .min_w_0()
            .when_some(look.text, |label, text| label.text_color(text))
            .when_some(look.hover_text, |label, text| {
                label.group_hover(ROW_GROUP, move |style| style.text_color(text))
            })
            .children(self.children);
        div()
            .id(self.id)
            .group(ROW_GROUP)
            .relative()
            .flex_row_dir(cx)
            .items_center()
            .w_full()
            .when_some(look.stripe, |row, fill| row.bg(fill))
            .refine_style(&look.row)
            .refine_style(&self.style)
            .child(pointer_area(&pointer))
            .child(
                frame
                    .sharing(&pointer)
                    .absolute()
                    .top(top)
                    .right(right)
                    .bottom(bottom)
                    .left(left),
            )
            .child(label)
            .into_any_element()
    }
}
