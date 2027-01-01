//! A list's row (0.8.3 spec, the gpui part, G7): [`ListRow`], a
//! `ListDelegate`'s item drawn from `list.row`, `list.highlight` and
//! `list.item_label` at its state.

use std::rc::Rc;

use gpui::{
    AnyElement, App, DefiniteLength, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, Rems, RenderOnce, StatefulInteractiveElement as _, StyleRefinement,
    Styled, WeakEntity, Window, canvas, div, prelude::FluentBuilder as _, px, rems,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use gpui_component::list::ListItem;
use gpui_component::{
    ActiveTheme as _, Icon, IconName, Selectable, Sizable as _, StyledExt as _, h_flex,
};
use native_theme::{
    CornerRadius, Corners, IconStated, IconStyle, ListQuery, PartStated, PartStyle, ResolvedTheme,
    TextStated, WidgetState,
};

use super::dim::Dim;
use super::frame::{FramePointer, Outside, Place, RoundClip, Spot, pointer_area, under_pointer};
use super::interaction::Toolkit;
use super::list_select::{TreeSelection, arrow_presses};
use super::part_rings::RowFocus;
use super::tree_place::{
    ARROW_GROUP, TreeLook, TreePlace, bar_in_tree, empty_takes, highlight_in_tree, label_in_tree,
};
use super::{
    BUTTON_ICON_SIZE, ButtonIcon, FrameLook, FrameParts, LabelFont, PartFrame, ThemeSource,
    at_opacity, item_icon_opacity, item_opacity, item_own_colours,
};
use crate::Mapped;
use crate::icons::OwnColours;
use crate::toolkit::geometry;

/// The space between a row's icon and its text where the theme leaves it
/// unstated: the `gap_x_1` of gpui-component's `ListItem`
/// (`list/list_item.rs`).
const ICON_GAP: Rems = rems(0.25);

/// A row's side padding where `list.row(NONE)` states none: the `px_3` of
/// gpui-component's `ListItem` (`list/list_item.rs`).
const PADDING_X: Rems = rems(0.75);

/// Its padding above and below where `list.row(NONE)` states none: that
/// `ListItem`'s `py_1`.
pub(super) const PADDING_Y: Rems = rems(0.25);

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
    /// The colour `tree.item_label` states for a pressed row of a tree.
    press_text: Option<Hsla>,
    /// `geometry::list_item`: the row's height, padding and font, all
    /// from rest, so no state changes the row's size; [`PADDING_X`] or
    /// [`PADDING_Y`] on a side where the theme states no padding.
    row: StyleRefinement,
    /// `list.container`'s fill at the row's state, what a row in a
    /// `ListItem` covers that item's own fills with.
    ground: Option<Hsla>,
    /// Whether the theme alternates its rows' fills: `list.alternate_rows`
    /// stated `true`. Whether a view alternates is the application's, as in
    /// Qt (`alternatingRowColors`); the theme's answer
    /// ([`super::TableParts::stripes`]) tells it which rows to mark
    /// ([`ListRow::alternate`]).
    pub(crate) alternates: bool,
    /// What dims the label ([`item_opacity`]), whose colours above are drawn
    /// inside it by `dims`.
    opacity: Option<f32>,
    /// [`Dim::on`] the row at its state and under the pointer.
    dims: [Dim; 2],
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
        Self::under(r, query, &|query| r.list.highlight(query))
    }

    /// This look with `highlight_at` for what `list.highlight` is at a query.
    fn under(
        r: &ResolvedTheme,
        query: ListQuery,
        highlight_at: &dyn Fn(ListQuery) -> PartStyle,
    ) -> Mapped<Self> {
        let dim = Dim::of(r);
        let at = |s| {
            let mut asked = query;
            asked.state = s;
            asked
        };
        let part = |s| dim.part(s, |s| highlight_at(at(s)));
        let answers = Toolkit::list(r) == Some(Toolkit::Qt);
        let highlight = if query.state.contains(WidgetState::DISABLED) {
            FrameParts::inert(query.state, answers, part)
        } else {
            FrameParts::pointed(query.state, part)
        };
        PartFrame::answering("list-row-look", &highlight, "list.highlight")?;
        let stripe = query
            .variant
            .alternate
            .then(|| crate::fill_of(&r.list.row(query), "list.row"))
            .transpose()?
            .flatten();
        let style = |s: WidgetState| r.list.item_label(at(s));
        let hovered = under_pointer(query.state, answers);
        let dims = [query.state, hovered].map(|s| {
            let row = super::dim::ground_of(r, [r.list.container(s), r.list.row(at(s))]);
            dim.on(s, row, |s| highlight_at(at(s)))
        });
        let [rest, over] = dims;
        Ok(Self {
            opacity: item_opacity(r, query.state, style),
            margin: margin_of(&highlight.rest),
            highlight,
            stripe,
            text: crate::text_color_of(&rest.label(query.state, style)),
            hover_text: crate::text_color_of(&over.label(hovered, style)),
            press_text: None,
            dims,
            row: {
                let mut row = crate::geometry::list_item(r)?;
                row.padding.top.get_or_insert(PADDING_Y.into());
                row.padding.right.get_or_insert(PADDING_X.into());
                row.padding.bottom.get_or_insert(PADDING_Y.into());
                row.padding.left.get_or_insert(PADDING_X.into());
                row
            },
            ground: crate::fill_of(&r.list.container(query.state), "list.container")?,
            alternates: r.list.alternate_rows == Some(true),
        })
    }

    /// This look with the highlight over the row's whole box, its corners
    /// square (`list.striped_highlight_fills_row`).
    fn filling_the_row(mut self) -> Self {
        let parts = &mut self.highlight;
        for part in [&mut parts.rest, &mut parts.hovered, &mut parts.pressed] {
            part.corners = Corners::NONE;
            part.stated |= PartStated::CORNERS;
        }
        self.margin = [0.0; 4];
        self
    }

    /// This look of a tree's row: what `tree.row` and `tree.item_label` state
    /// in place of the list's, the row's height and padding and the label's
    /// colour.
    fn in_tree(mut self, r: &ResolvedTheme, query: ListQuery) -> Self {
        let own = r.tree.row(WidgetState::NONE);
        let row = geometry::height_rule(self.row, own.min_size[1], r.context.text_scale);
        self.row = geometry::padding(row, crate::padding_of(&own));
        let label = |s| {
            let mut asked = query;
            asked.state = s;
            label_in_tree(r, asked)
        };
        let hovered = under_pointer(query.state, Toolkit::list(r) == Some(Toolkit::Qt));
        let pressed = hovered | WidgetState::PRESSED;
        let [rest, over] = self.dims;
        self.opacity = item_opacity(r, query.state, label);
        self.text = crate::text_color_of(&rest.label(query.state, label));
        self.hover_text = crate::text_color_of(&over.label(hovered, label));
        self.press_text = (!query.state.contains(WidgetState::DISABLED)
            && r.tree
                .item_label(pressed)
                .stated
                .contains(TextStated::COLOR))
        .then(|| crate::text_color_of(&over.label(pressed, label)))
        .flatten();
        self
    }

    /// This look in a disabled view, whose ground and alternate fill are
    /// dimmed: a row that covers a `ListItem`'s fills (`covers`) takes them
    /// opaque, as they show over the window's background, an alternate fill
    /// else lying on the view's own ground. The label stands on the
    /// highlight, `highlight_at` a query, else on the alternate fill.
    fn in_disabled_view(
        mut self,
        r: &ResolvedTheme,
        query: ListQuery,
        covers: bool,
        highlight_at: &dyn Fn(ListQuery) -> PartStyle,
    ) -> Mapped<Self> {
        let dim = Dim::of(r);
        let ground = dim.part_over(query.state, r.colors.window.background, |s| {
            r.list.container(s)
        });
        let at = |s| {
            let mut asked = query;
            asked.state = s;
            asked
        };
        let row = |s| r.list.row(at(s));
        let hovered = under_pointer(query.state, Toolkit::list(r) == Some(Toolkit::Qt));
        self.dims = [query.state, hovered].map(|s| {
            let view = super::dim::ground_of(r, [ground.clone()]);
            let under = super::dim::ground_of(r, [ground.clone(), dim.part(s, row)]);
            dim.on(s, view, row).on(s, under, |s| highlight_at(at(s)))
        });
        if self.stripe.is_some() {
            let under = ground.fill.fallback_color().filter(|_| covers);
            let stripe = dim.part_over(query.state, under, row);
            self.stripe = crate::fill_of(&stripe, "list.row")?;
        }
        self.ground = crate::fill_of(&ground, "list.container")?;
        Ok(self)
    }
}

/// The bar at the start of a row at `query` over its highlight,
/// `list.selection_indicator` with the highlight's flags; `None` where the
/// theme states no fill for it.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states one gpui cannot draw.
pub(super) fn row_bar(r: &ResolvedTheme, query: ListQuery) -> Mapped<Option<Spot>> {
    bar_of(r, query, &|query| r.list.selection_indicator(query))
}

/// [`row_bar`] with `bar_at` for what `list.selection_indicator` is at a
/// query.
fn bar_of(
    r: &ResolvedTheme,
    query: ListQuery,
    bar_at: &dyn Fn(ListQuery) -> PartStyle,
) -> Mapped<Option<Spot>> {
    let dim = Dim::of(r);
    let part = |s| {
        dim.part(s, |s| {
            let mut asked = query;
            asked.state = s;
            bar_at(asked)
        })
    };
    let parts = if query.state.contains(WidgetState::DISABLED) {
        let answers = Toolkit::list(r) == Some(Toolkit::Qt);
        FrameParts::inert(query.state, answers, part)
    } else {
        FrameParts::pointed(query.state, part)
    };
    Spot::of(&parts, "list.selection_indicator", Place::Start)
}

/// How a row with an icon draws it and makes room for it.
struct RowIcon {
    size: Option<Pixels>,
    inset: Option<f32>,
    gap: Option<Pixels>,
    /// The content's height, for an icon as large as the function is given.
    line: LabelFont,
    room: Pixels,
    /// `list.item_icon` at the row's state, and under the pointer.
    icons: [IconStyle; 2],
    /// `list.item_label`'s colour in the enabled row, and under the pointer.
    enabled: [Option<Hsla>; 2],
    /// What dims it ([`item_icon_opacity`]).
    opacity: Option<f32>,
    /// How one in its own colours is drawn ([`item_own_colours`]).
    own: OwnColours,
}

impl RowIcon {
    /// The icon of a row at `query` whose label `opacity` dims, `dims` as
    /// [`ListRowLook::dims`].
    fn of(
        r: &ResolvedTheme,
        query: ListQuery,
        opacity: Option<f32>,
        dims: [Dim; 2],
    ) -> Mapped<Self> {
        let l = &r.list;
        let icon = |s: WidgetState| {
            let mut asked = query;
            asked.state = s;
            l.item_icon(asked)
        };
        let mut hovered = query;
        hovered.state = under_pointer(query.state, Toolkit::list(r) == Some(Toolkit::Qt));
        let label = |s: WidgetState| {
            let mut asked = query;
            asked.state = s;
            l.item_label(asked)
        };
        let [rest, over] = dims;
        Ok(Self {
            size: l.icon_size.and_then(super::length),
            inset: l.icon_inset.filter(|v| v.is_finite()),
            gap: l.icon_text_gap.and_then(super::length),
            line: LabelFont::of(
                &l.item_label(WidgetState::NONE),
                r.typography.line_height_multiplier,
                "list.item_label",
            )?,
            room: l.icon_room.and_then(super::length).unwrap_or_default(),
            icons: [
                rest.mark(query.state, icon, label),
                over.mark(hovered.state, icon, label),
            ],
            enabled: [query, hovered].map(|mut asked| {
                asked.state = asked.state.difference(WidgetState::DISABLED);
                crate::text_color_of(&l.item_label(asked))
            }),
            opacity: item_icon_opacity(opacity, icon),
            own: item_own_colours(r, opacity, query.state, icon),
        })
    }

    /// What an icon of one colour is painted in at `icons[at]`: the theme's
    /// colour, else `text`.
    fn colour(&self, at: usize, text: Hsla) -> Hsla {
        match self.icons.get(at) {
            Some(icon) if icon.stated.contains(IconStated::COLOR) => crate::icon_color(icon),
            Some(icon) => crate::at_icon_opacity(icon, text),
            None => text,
        }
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
///   engine. In a view of alternate rows or grid lines
///   ([`striped`](Self::striped)) it is the whole rectangle with square
///   corners where `list.striped_highlight_fills_row` is stated `true`;
/// - over the highlight, a bar at its start where the theme states
///   `list.selection_indicator`'s fill at those flags;
/// - the content, lettered `list.item_label` at the state, and at the state
///   with `HOVER` while the pointer is on the row.
///
/// - before the content its icon ([`ListRow::icon`]), `list.icon_size` in
///   size and `list.icon_inset` from the row's side, drawn as
///   `list.item_icon` at the state says; the row is then as high as the
///   larger of its line and the icon plus `list.icon_room`.
///
/// - for a checkable row ([`ListRow::checked`]), before its icon and its
///   text, its box: `list.item_check`'s size, its margin from the row's
///   leading edge and before the text, the row at least as high as the box
///   and its margins above and below, drawn as the check box's indicator
///   at the row's check state, disabled where the row is, under the pointer
///   on the row the indicator's hovered look but in a disabled row, and in
///   a selected row as in an unselected one (kde-more.md K822, K1007). A
///   left press on an enabled row's box goes to [`ListRow::on_check`] and
///   to no row. Where the theme states no size or no margin on the row's
///   leading side or before its text, the row is gpui-component's
///   `ListItem` with its check icon, which knows no view without the focus:
///   an enabled one is lettered in `list.item_label` at rest or `SELECTED`,
///   as the highlight it paints is asked, a disabled one and its check at
///   `DISABLED`. Not drawn: a partly checked box.
///
/// - for the view's current row ([`ListRow::current`]) in a view with the
///   focus, `list.item_focus` at the row's state with `FOCUSED`, at rest,
///   under the pointer and pressed as the highlight is asked, after the
///   highlight (over a hover box): its fill and line in the row's rectangle
///   inset by its margin, with its corners; in a row with an icon the box
///   begins the row's leading padding before the text, the icon outside it
///   (kde-more.md K267), and where the row's or the caller's leading padding
///   is a fraction of the row's width the frame is left out. The row does
///   not know how the view took the focus, so it asks without
///   `FOCUS_VISIBLE`. A disabled current row, never selected, takes it
///   with `DISABLED` too (kde-more.md K275 (5)); a disabled view's rows
///   take none.
/// - Over all of it, the focus ring the theme states for `list.row`, round
///   the row's rectangle by its own offset, on the same current row: where
///   its trigger is the keyboard, once a key made the row current or gave
///   its view the focus, until a press on a row or, where the theme gives
///   the focus back as no key's, the window made active again. A
///   [`super::SelectRow`] and a [`super::SelectingTree`]'s row ask their
///   view; another keeps the answer itself while it is drawn and current.
///
/// In a view without the focus ([`ListRow::view_focused`]) the row is drawn
/// at its state with `UNFOCUSED_VIEW`, as Qt draws a view's rows from the
/// Inactive group. Right to left, the content runs from the right.
///
/// A disabled row ([`ListRow::disabled`]) is drawn at `DISABLED`, never
/// selected; a row of a disabled view ([`ListRow::view_disabled`]) at
/// `DISABLED`, the selected one with `SELECTED`. Both take `HOVER` while
/// the pointer is on them, as Qt's do, only where the theme states
/// `list.interaction` (kde-breeze); elsewhere they do not answer it, as
/// gpui-component's disabled `ListItem`. Where the theme states the label's
/// colour at `DISABLED` as at rest, `colors.disabled_opacity` dims the label
/// and the icon of every such row, the selected one too; where it states
/// another, the state's colour dims the label and an icon of a single
/// colour, the opacity one in colours of its own.
///
/// gpui-component's `Tree` takes a `ListItem` for a row: a [`ListRow`]
/// turns into one that draws it alone (`ListItem::from`), over the list's
/// own ground.
///
/// A tree's row ([`ListRow::tree`], which a [`super::SelectingTree`] gives
/// its rows) under a theme that states `tree.indent` begins with the room of
/// its levels and the box of its arrow, empty for a row that is no folder,
/// `tree.arrow_gap` or, before an icon, `tree.arrow_icon_gap` before its
/// content; a caller's padding on the leading side stands in place of the
/// box's own distance from the edge. The arrow is drawn as `tree.arrow`
/// says, pointing down in an open folder's row and to the row's end in a
/// closed one's, over `tree.branch_line`'s lines. Where
/// `tree.highlight_after_arrow` states it, the highlight and the current
/// row's frame begin after the box, and the pointer on a folder's box is on
/// the arrow alone. The row's height, its padding above and below, its
/// highlight, its bar and its label's colour are `tree.row`'s,
/// `tree.highlight`'s, `tree.selection_indicator`'s and `tree.item_label`'s
/// where they state them. Under another theme it is a list's row, without an
/// arrow.
///
/// Every size is the resting row's: a state's highlight and outline lie
/// inside the rectangle and never move the content. A right-clicked row
/// (`secondary_selected`) draws nothing of its own, as the model states no
/// such state. A selected row among selected neighbours
/// (`selected_neighbors`, a multiple selection's) draws its highlight as a
/// lone selected row does, each row inset by its own margin with its own
/// corners, as KDE draws several selected rows (probe Q63, K1172: two
/// rows of the view's ground between adjacent rows, from the highlight's
/// margin 1 above and below); only gpui-component's own row joins a run
/// into one block. Without an installed theme, or where it states a home the
/// look needs in a form gpui cannot draw, it is gpui-component's
/// `ListItem`.
pub struct ListRow {
    id: ElementId,
    children: Vec<AnyElement>,
    style: StyleRefinement,
    selected: bool,
    secondary: bool,
    neighbours: (bool, bool),
    alternate: bool,
    striped: bool,
    current: bool,
    /// How the view's focus shows, where its view tells.
    view_focus: Option<RowFocus>,
    unfocused: bool,
    disabled: bool,
    view_disabled: bool,
    icon: Option<ButtonIcon>,
    covers: bool,
    check: Option<bool>,
    on_check: Option<Rc<CheckToggle>>,
    bar: Option<Mapped<Option<Spot>>>,
    tree: Option<TreePlace>,
    /// The selection of the tree whose row this is and the row's index there,
    /// which a press on its arrow goes to.
    arrow_of: Option<(WeakEntity<TreeSelection>, usize)>,
}

/// What a press on a checkable row's box hands its new state to.
type CheckToggle = dyn Fn(&bool, &mut Window, &mut App);

impl ListRow {
    /// An empty row named `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            style: StyleRefinement::default(),
            selected: false,
            secondary: false,
            neighbours: (false, false),
            alternate: false,
            striped: false,
            current: false,
            view_focus: None,
            unfocused: false,
            disabled: false,
            view_disabled: false,
            icon: None,
            covers: false,
            check: None,
            on_check: None,
            bar: None,
            tree: None,
            arrow_of: None,
        }
    }

    /// Makes the row one of a tree, at `place` in it: under a theme that
    /// states `tree` it lays its indentation and draws its arrow and its
    /// branch lines itself. In gpui-component's own `Tree` a click anywhere
    /// on a folder's row opens or closes it, the arrow's box no other.
    #[must_use]
    pub fn tree(mut self, place: TreePlace) -> Self {
        self.tree = Some(place);
        self
    }

    /// Whose presses the row's arrow answers: row `row`'s of the tree
    /// `selection` is of.
    pub(super) fn arrow_of(mut self, selection: WeakEntity<TreeSelection>, row: usize) -> Self {
        self.arrow_of = Some((selection, row));
        self
    }

    /// Draws `bar` at the row's start in place of `list.selection_indicator`:
    /// a drop-down's row's, its own widget's.
    pub(super) fn bar(mut self, bar: Mapped<Option<Spot>>) -> Self {
        self.bar = Some(bar);
        self
    }

    /// Makes the row a checkable one, its box `checked` or not
    /// (`list.item_check`).
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.check = Some(checked);
        self
    }

    /// What a left press on the box of an enabled checkable row hands the
    /// box's new state to; the press goes no further, so it selects no row
    /// (kde-more.md K1007). Where the theme states no place for the box,
    /// that is a press on the check's place after the row's text, which is
    /// empty while the row is unchecked.
    #[must_use]
    pub fn on_check(mut self, on_check: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_check = Some(Rc::new(on_check));
        self
    }

    /// Whether this one row of its view is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the row's whole view is disabled
    /// ([`ViewFrame::disabled`](super::ViewFrame::disabled)).
    #[must_use]
    pub fn view_disabled(mut self, disabled: bool) -> Self {
        self.view_disabled = disabled;
        self
    }

    /// The icon before the row's content.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Marks the row an alternate one, which takes `list.row`'s alternate
    /// fill: for every other row, where the application alternates them
    /// (`list.alternate_rows` stated `true`, [`super::TableParts::stripes`]).
    #[must_use]
    pub fn alternate(mut self, alternate: bool) -> Self {
        self.alternate = alternate;
        self
    }

    /// Whether the row's view shows alternate rows or grid lines, for every
    /// row of such a view: the highlight is then the row's whole box with
    /// square corners where the theme states so
    /// (`list.striped_highlight_fills_row`, macOS). An
    /// [`alternate`](Self::alternate) row's view does.
    #[must_use]
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Marks the row its view's current one, the one the keys act on, which
    /// in a view with the focus takes `list.item_focus`'s frame, as KDE
    /// rings a focused view's current, unselected item (kde-more.md K267),
    /// and `list.row`'s focus ring where the theme states one.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// How the focus of the row's view shows, a key's or not, which the view
    /// keeps.
    pub(super) fn view_focus(mut self, focus: RowFocus) -> Self {
        self.view_focus = Some(focus);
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
        self.fallback_lettered(None)
    }

    /// gpui-component's own row lettered in `text`, the
    /// theme's label on the highlight the item paints, where there is one:
    /// the item keeps the window's text colour on it, which need not be
    /// readable there, and mutes a disabled one's. Its check stands where the
    /// item draws its own, muted as that one is, but in the text's colour on
    /// the highlight and in a disabled row; its place
    /// takes the press [`ListRow::on_check`] answers, checked or not. The
    /// item is told of no check (`ListItem::confirmed`): a confirmed one
    /// answers no pointer, which a checked row does.
    fn fallback_lettered(self, text: Option<Hsla>) -> AnyElement {
        let icon = self.icon.map(|icon| match icon.upstream() {
            Ok(icon) => icon.into_any_element(),
            Err(element) => element,
        });
        let off = self.disabled || self.view_disabled;
        let on_highlight = text.is_some() && self.selected && !off;
        // The item sets a disabled one's colour after its style.
        let off_text = text.filter(|_| off);
        let on_check = self.on_check.filter(|_| !off);
        let item = ListItem::new(self.id)
            .selected(self.selected)
            .selected_neighbors(self.neighbours.0, self.neighbours.1)
            .secondary_selected(self.secondary)
            .disabled(off)
            .when_some(self.check, |item, checked| {
                item.suffix(move |_, cx| {
                    div()
                        .debug_selector(|| "native-list-row-item-check".into())
                        .flex()
                        .flex_none()
                        .items_center()
                        .self_stretch()
                        .w_5()
                        .when(!on_highlight, |place| {
                            place.text_color(off_text.unwrap_or(cx.theme().muted_foreground))
                        })
                        .when(checked, |place| {
                            place.child(Icon::new(IconName::Check).small())
                        })
                        .when_some(on_check.clone(), |place, on_check| {
                            place.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                on_check(&!checked, window, cx);
                            })
                        })
                })
            })
            .when_some(text, |item, text| item.text_color(text))
            .refine_style(&self.style);
        match (icon, off_text) {
            (Some(icon), _) => item.child(
                h_flex()
                    .gap_x(ICON_GAP)
                    .when_some(off_text, |row, text| row.text_color(text))
                    .child(icon)
                    .child(div().flex_1().min_w_0().children(self.children)),
            ),
            (None, Some(text)) => {
                item.child(div().w_full().text_color(text).children(self.children))
            }
            (None, None) => item.children(self.children),
        }
        .into_any_element()
    }
}

/// `row` as the row gpui-component's `Tree` asks for, which puts its own
/// states on the item it is given: the row covers that item's fills.
impl From<ListRow> for ListItem {
    fn from(mut row: ListRow) -> Self {
        row.covers = true;
        let id = row.id.clone();
        ListItem::new(id).p_0().child(row)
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

    fn selected_neighbors(mut self, previous: bool, next: bool) -> Self {
        self.neighbours = (previous, next);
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
        let off = self.disabled || self.view_disabled;
        let selected = self.selected && (self.view_disabled || !self.disabled);
        let mut state = if selected {
            WidgetState::SELECTED
        } else {
            WidgetState::NONE
        };
        if self.unfocused {
            state |= WidgetState::UNFOCUSED_VIEW;
        }
        if off {
            state |= WidgetState::DISABLED;
        }
        let query = ListQuery::new(state).alternate(self.alternate);
        let current = self.current && !self.unfocused && !self.view_disabled;
        // Its own answer, where its view keeps none: a press on it clears it,
        // and a window in the background, whose view is drawn without the
        // focus, leaves it.
        let (kept, seen) = match self.view_focus {
            Some(focus) => (None, current.then(|| focus.shows())),
            None if super::part_rings::row_has_ring(query, cx) => {
                let key = (self.id.clone(), "row-focus-visible");
                let away = self.current && !self.view_disabled && !window.is_window_active();
                let (kept, seen) = super::focus_kept(key, current || away, false, window, cx);
                let seen = seen.filter(|_| current);
                (
                    Some(kept).filter(|_| seen == Some(true)),
                    seen.map(|by_key| (by_key, None)),
                )
            }
            None => (None, None),
        };
        let ring = super::part_rings::row_ring(&self.id, query, seen, window, cx);
        // Whether the pointer is on the arrow's box, where it is then not on
        // the row, or a press there none on the row.
        let pressable = self.arrow_of.is_some() && !self.view_disabled;
        let apart = self.tree.is_some_and(|place| {
            ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| {
                let tree = &r.tree;
                let of_folder =
                    tree.highlight_after_arrow == Some(true) || tree.toggles_at_press == Some(true);
                tree.indent.is_some()
                    && ((place.is_folder() && of_folder) || (pressable && empty_takes(r)))
            })
        });
        let arrow_hovered = apart
            .then(|| window.use_keyed_state((self.id.clone(), "arrow-hovered"), cx, |_, _| false));
        let Some(source) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let over_arrow = arrow_hovered.as_ref().is_some_and(|on| *on.read(cx));
        let rtl = LayoutDirection::global(cx).is_rtl();
        let tree = self.tree.and_then(|place| {
            let ThemeSource::Next(r) = source;
            TreeLook::of(r, query, place, self.view_disabled)
        });
        let after = tree.as_ref().is_some_and(|tree| tree.after);
        let (on_arrow, press_on_arrow) = (over_arrow && after, over_arrow && !after);
        let look = source.look(|r| {
            let highlight_at = |query| match &tree {
                Some(_) => highlight_in_tree(r, query),
                None => r.list.highlight(query),
            };
            let look = ListRowLook::under(r, query, &highlight_at)?;
            let fills = (self.striped || self.alternate)
                && r.list.striped_highlight_fills_row == Some(true);
            let look = if fills { look.filling_the_row() } else { look };
            let look = if self.view_disabled {
                look.in_disabled_view(r, query, self.covers, &highlight_at)?
            } else {
                look
            };
            Ok(match &tree {
                Some(_) => look.in_tree(r, query),
                None => look,
            })
        });
        let Some(mut look) = look else {
            return self.fallback();
        };
        if press_on_arrow {
            look.highlight.pressed = look.highlight.hovered.clone();
            look.press_text = None;
        }
        let with_icon = match &self.icon {
            Some(_) => match source.look(|r| RowIcon::of(r, query, look.opacity, look.dims)) {
                Some(icon) => Some(icon),
                None => return self.fallback(),
            },
            None => None,
        };
        let check = match self.check {
            Some(checked) => {
                let ThemeSource::Next(r) = source;
                // The item fills a selected row as in a focused view, and a
                // disabled one not at all.
                let item_text = || {
                    let state = if off {
                        WidgetState::DISABLED
                    } else if selected {
                        WidgetState::SELECTED
                    } else {
                        WidgetState::NONE
                    };
                    let label = |state| {
                        let asked = ListQuery::new(state).alternate(self.alternate);
                        r.list.item_label(asked)
                    };
                    crate::text_color_of(&Dim::of(r).text(state, label))
                };
                let Some(place) = CheckPlace::of(r, query, rtl) else {
                    let text = item_text();
                    return self.fallback_lettered(text);
                };
                let state = if off {
                    WidgetState::DISABLED
                } else {
                    WidgetState::NONE
                };
                let shape = r.marks.check.as_ref();
                let indicator =
                    |state| super::checkbox::indicator_alone(r, false, checked, shape, state, cx);
                let Some(rest) = indicator(state) else {
                    let text = item_text();
                    return self.fallback_lettered(text);
                };
                // A disabled row's box is unchanged by the pointer (K1007).
                let hovered = (!off).then(|| indicator(WidgetState::HOVER)).flatten();
                Some((checked, place, rest, hovered))
            }
            None => None,
        };
        let rem = window.rem_size();
        let inset = match &tree {
            Some(tree) => tree.inset,
            None => with_icon.as_ref().and_then(|at| at.inset),
        };
        // A leading padding that is a fraction of the row's width is not
        // known before the row is laid: the tree's parts then stand as from
        // the row's edge.
        let start = row_start(&look.row, &self.style, inset, rtl, rem).unwrap_or_default();
        if let Some(tree) = tree.as_ref().filter(|tree| tree.after) {
            let [_, right, _, left] = &mut look.margin;
            let leading = if rtl { right } else { left };
            *leading += tree.end(start);
        }
        // The corners the caller rounds the row by, where it meets a rounded
        // frame, which the highlight takes where it reaches them.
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
        let outside = Outside::default();
        let pointer = FramePointer::away(outside.clone());
        let ThemeSource::Next(r) = source;
        let Ok(bar) = self.bar.clone().unwrap_or_else(|| match &tree {
            Some(_) => bar_of(r, query, &|query| bar_in_tree(r, query)),
            None => row_bar(r, query),
        }) else {
            return self.fallback();
        };
        let [top, right, bottom, left] = look.margin.map(px);
        let bar = bar.map(|bar| {
            div()
                .absolute()
                .top(top)
                .right(right)
                .bottom(bottom)
                .left(left)
                .child(bar.sharing(&pointer).over())
        });
        // Under Qt's raster rule a hovered highlight over the row's own
        // opaque ground is painted as Qt lays it, its corner pixels
        // included (kde-more.md K306), where it changes at once.
        let qt_raster = r.layout.raster_rule == Some(native_theme::RasterRule::QtRaster);
        let at_once = |part: &PartStyle| {
            part.transition
                .is_none_or(|t| t.duration_ms == 0 && t.delay_ms == 0)
        };
        let raster = look
            .stripe
            .or(look.ground.filter(|_| self.covers))
            .filter(|ground| {
                qt_raster
                    && ground.a >= 1.0
                    && self.style.background.is_none()
                    && at_once(&parts.rest)
                    && at_once(&parts.hovered)
                    && at_once(&parts.pressed)
            })
            .map(|ground| {
                qt_layer(&pointer, parts.clone(), ground)
                    .absolute()
                    .top(top)
                    .right(right)
                    .bottom(bottom)
                    .left(left)
            });
        // Asked with the flags the highlight is asked with, and `FOCUSED`.
        let focused = query.state | WidgetState::FOCUSED;
        let focus = source
            .look(|r| {
                let part = |s| {
                    let mut asked = query;
                    asked.state = s;
                    r.list.item_focus(asked)
                };
                Ok(if focused.contains(WidgetState::DISABLED) {
                    FrameParts::inert(focused, Toolkit::list(r) == Some(Toolkit::Qt), part)
                } else {
                    FrameParts::pointed(focused, part)
                })
            })
            .filter(|parts| {
                let drawn = |part: &PartStyle| {
                    part.stated
                        .intersects(PartStated::FILL | PartStated::STROKE)
                };
                current && (drawn(&parts.rest) || drawn(&parts.hovered) || drawn(&parts.pressed))
            });
        // In a row with an icon the box begins the row's leading padding
        // before the text, the icon outside it; where a padding is a
        // fraction of the row's width that place is not known before the
        // row is laid, and the frame alone is left out. In a tree's row
        // without one it begins where the highlight does.
        let lead = match (&with_icon, &tree) {
            (Some(at), tree) => {
                let size = at.size.unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(rem));
                let gap = at.gap.unwrap_or_else(|| ICON_GAP.to_pixels(rem));
                text_lead(&look.row, &self.style, inset, rtl, rem)
                    .map(|lead| lead + f32::from(size) + f32::from(gap))
                    .map(|lead| match tree {
                        Some(tree) => lead + tree.lead(true),
                        None => lead,
                    })
            }
            (None, Some(tree)) if tree.after => Some(tree.end(start)),
            (None, _) => Some(0.0),
        };
        let focus = match focus.zip(lead) {
            Some((parts, lead)) => {
                let Ok(frame) =
                    PartFrame::answering((self.id.clone(), "current"), &parts, "list.item_focus")
                else {
                    return self.fallback();
                };
                let [top, right, bottom, left] = margin_of(&parts.rest);
                let (left, right) = if rtl {
                    (left, right + lead)
                } else {
                    (left + lead, right)
                };
                let [top, right, bottom, left] = [top, right, bottom, left].map(px);
                Some(
                    frame
                        .sharing(&pointer)
                        .absolute()
                        .top(top)
                        .right(right)
                        .bottom(bottom)
                        .left(left),
                )
            }
            None => None,
        };
        let [dim, dim_hovered] = look.dims;
        let label = at_opacity(div(), look.opacity)
            .id("label")
            .flex_row_dir(cx)
            .items_center()
            .flex_grow_1()
            .min_w_0()
            .when_some(look.text, |label, text| {
                label.text_color(dim.inside(look.opacity, text))
            })
            .when_some(look.hover_text.filter(|_| !on_arrow), |label, text| {
                let text = dim_hovered.inside(look.opacity, text);
                label.group_hover(ROW_GROUP, move |style| style.text_color(text))
            })
            .when_some(look.press_text, |label, text| {
                label.group_active(ROW_GROUP, move |style| style.text_color(text))
            })
            .children(self.children);
        let base = window.text_style().color;
        let text = look.text.unwrap_or(base);
        let hover_text = look.hover_text.unwrap_or(text);
        let ground = look.ground.filter(|_| self.covers);
        // The focused view's chosen row is the one lettered in the
        // selection's text colour, which the icon takes too.
        let on_selection = selected && !self.unfocused && !off;
        let icon = self.icon.zip(with_icon).map(|(icon, at)| {
            let size = at.size.unwrap_or_else(|| BUTTON_ICON_SIZE.to_pixels(rem));
            let line = at.line.line_height.to_pixels(at.line.size.into(), rem);
            let high = px(f32::from(line.max(size)) + f32::from(at.room));
            let ink = |state: usize, dim: Dim, text: Hsla| {
                let drawn = dim.inside(at.opacity, at.colour(state, text));
                let enabled = at.enabled.get(state).copied().flatten().unwrap_or(text);
                match at.icons.get(state) {
                    Some(style) => icon.ink((at.own, dim), drawn, style, enabled),
                    None => drawn,
                }
            };
            let (colour, hovered) = (ink(0, dim, text), ink(1, dim_hovered, hover_text));
            let gap = at.gap.unwrap_or_else(|| ICON_GAP.to_pixels(rem));
            at_opacity(div(), at.opacity)
                .debug_selector(|| "native-list-row-icon".into())
                .flex()
                .flex_none()
                .items_center()
                .relative()
                .h(high)
                .map(|icon| if rtl { icon.ml(gap) } else { icon.mr(gap) })
                .text_color(colour)
                .when(!on_arrow, |icon| {
                    icon.group_hover(ROW_GROUP, move |style| style.text_color(hovered))
                })
                .child(icon.drawn_as(size, at.own, on_selection))
        });
        let check_lead = check.as_ref().map(|(_, place, _, _)| place.leading);
        let check_high = check.as_ref().and_then(|(_, place, _, _)| place.high);
        let on_check = self.on_check.filter(|_| !off);
        let check = check.map(|(checked, place, rest, hovered)| {
            let layer = |indicator: AnyElement| {
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(indicator)
            };
            let shows_hover = hovered.is_some();
            div()
                .id("check")
                .debug_selector(|| "native-list-row-check".into())
                .relative()
                .flex_none()
                .w(px(place.size[0]))
                .h(px(place.size[1]))
                .map(|b| {
                    if rtl {
                        b.ml(px(place.before_text))
                    } else {
                        b.mr(px(place.before_text))
                    }
                })
                .child(layer(rest).when(shows_hover, |rest| {
                    rest.group_hover(ROW_GROUP, |style| style.invisible())
                }))
                .children(hovered.map(|hovered| {
                    layer(hovered)
                        .invisible()
                        .group_hover(ROW_GROUP, |style| style.visible())
                }))
                .when_some(on_check, |b, on_check| {
                    b.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        on_check(&!checked, window, cx);
                    })
                })
        });
        // A tree's row: before its content the room of its levels and of its
        // arrow's box, which lies over that room.
        let room = tree.as_ref().map(|tree| match check_lead {
            Some(before_check) => tree.end(0.0) + before_check,
            None => tree.lead(icon.is_some()),
        });
        let check_lead = check_lead.filter(|_| tree.is_none());
        let lines = tree.as_ref().and_then(|tree| tree.lines(start, rtl));
        let arrow_of = self.arrow_of.filter(|_| !self.view_disabled);
        let boxed = tree.as_ref().filter(|tree| tree.has_box(pressable));
        let arrow = boxed.map(|tree| {
            let group = if tree.after { ARROW_GROUP } else { ROW_GROUP };
            let arrow = tree
                .arrow_box(group, !press_on_arrow, rtl)
                .when(after, |arrow| {
                    let taken = canvas(
                        move |bounds, _, _| outside.set(Some(bounds)),
                        |_, (), _, _| {},
                    );
                    arrow.child(taken.absolute().top_0().left_0().size_full())
                })
                .when_some(arrow_hovered, |arrow, hovered| {
                    arrow.on_hover(move |on, _, cx| {
                        hovered.update(cx, |hovered, cx| {
                            *hovered = *on;
                            cx.notify();
                        });
                    })
                })
                .when_some(arrow_of, |arrow, (selection, row)| {
                    arrow_presses(arrow, selection, row)
                });
            let padding = [
                self.style.padding.top.or(look.row.padding.top),
                self.style.padding.bottom.or(look.row.padding.bottom),
            ];
            tree.arrow_at(arrow, start, padding, rtl)
        });
        div()
            .id(self.id)
            .group(ROW_GROUP)
            .relative()
            .flex_row_dir(cx)
            .items_center()
            .w_full()
            // Painted as a fill a `ViewFrame` cuts by its round corners
            // (`ViewFrame::rows_cut`), a `bg` being square on official GPUI;
            // a background of the caller's takes its place, as its style
            // refines the row's.
            .when_some(
                look.stripe
                    .or(ground)
                    .filter(|_| self.style.background.is_none()),
                |row, fill| {
                    row.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, (), window, cx| {
                                RoundClip::paint_square(bounds, fill, window, cx);
                            },
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    )
                },
            )
            .refine_style(&look.row)
            .when_some(inset, |row, inset| {
                if rtl {
                    row.pr(px(inset))
                } else {
                    row.pl(px(inset))
                }
            })
            .when_some(check_lead, |row, lead| {
                if rtl {
                    row.pr(px(lead))
                } else {
                    row.pl(px(lead))
                }
            })
            .when_some(check_high, |row, high| row.min_h(px(high)))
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
            .children(raster)
            .children(bar)
            .children(focus)
            .children(lines)
            .children(arrow)
            .children(room.map(|room| div().flex_none().w(px(room))))
            .children(check)
            .children(icon)
            .child(label)
            .when_some(ring, |row, ring| ring.draw(row, window))
            .when_some(kept, |row, kept| {
                row.capture_any_mouse_down(move |_, _, cx| {
                    kept.update(cx, |seen, cx| {
                        seen.keyboard = false;
                        cx.notify();
                    });
                })
            })
            .into_any_element()
    }
}

/// Where the cell of a tree's row at `place` begins, from the row's leading
/// edge, in a row whose padding is the theme's: after its arrow's box where
/// the highlight begins there, else with the row. `None` under a theme that
/// states no tree.
pub(super) fn tree_cell_start(place: TreePlace, window: &Window, cx: &App) -> Option<Pixels> {
    let ThemeSource::Next(r) = ThemeSource::of(cx)?;
    let rtl = LayoutDirection::global(cx).is_rtl();
    let query = ListQuery::new(WidgetState::NONE);
    let tree = TreeLook::of(r, query, place, false)?;
    if !tree.after {
        return Some(px(0.));
    }
    let row = ListRowLook::of(r, query).ok()?.in_tree(r, query).row;
    let style = StyleRefinement::default();
    let start = row_start(&row, &style, tree.inset, rtl, window.rem_size())?;
    Some(px(tree.end(start)))
}

/// Where a row's icon begins less the row's leading padding, from the row's
/// leading edge: the icon's inset `inset` there, or the caller's padding on
/// that side over it, less the padding `row` and the caller's `style` give
/// the row's text. `None` where a padding is a fraction of the row's width.
fn text_lead(
    row: &StyleRefinement,
    style: &StyleRefinement,
    inset: Option<f32>,
    rtl: bool,
    rem: Pixels,
) -> Option<f32> {
    let padding = row_start(row, style, None, rtl, rem)?;
    Some(row_start(row, style, inset, rtl, rem)? - padding)
}

/// Where what a row lays first begins, from the row's leading edge: the
/// caller's padding on that side, the one `style` gives; else `inset`, else
/// the padding of `row`. `None` where a padding is a fraction of the row's
/// width.
fn row_start(
    row: &StyleRefinement,
    style: &StyleRefinement,
    inset: Option<f32>,
    rtl: bool,
    rem: Pixels,
) -> Option<f32> {
    let leading = |s: &StyleRefinement| {
        if rtl { s.padding.right } else { s.padding.left }
    };
    match (leading(style), inset) {
        (None, Some(inset)) => Some(inset),
        (caller, _) => match caller.or(leading(row)) {
            None => Some(0.0),
            Some(DefiniteLength::Absolute(length)) => Some(f32::from(length.to_pixels(rem))),
            Some(DefiniteLength::Fraction(_)) => None,
        },
    }
}

/// Where a checkable row's box lies (`list.item_check`, kde-more.md K822,
/// K1007): its size, its room from the row's leading edge and before the
/// row's text, and the least height of the row that holds it.
#[derive(Clone, Copy, Debug)]
struct CheckPlace {
    size: [f32; 2],
    leading: f32,
    before_text: f32,
    /// The box's height and its room above and below it, where both rooms
    /// are stated.
    high: Option<f32>,
}

impl CheckPlace {
    /// The place `list.item_check` states for `query` under `r`, `rtl` the
    /// reading direction; `None` where it states no size, or no room on the
    /// row's leading side or before the text (kde-breeze's right to left,
    /// which the probe read no ink of).
    fn of(r: &ResolvedTheme, query: ListQuery, rtl: bool) -> Option<Self> {
        let part = r.list.item_check(query);
        let length = |v: f32| (v.is_finite() && v >= 0.0).then_some(v);
        let side =
            |flag: PartStated, v: f32| part.stated.contains(flag).then(|| length(v)).flatten();
        // A dimension's `Option` says whether it is stated.
        let size = |v: Option<f32>| v.and_then(length);
        let m = &part.margin;
        let (leading, trailing) = if rtl {
            (
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_LEFT, m.left),
            )
        } else {
            (
                side(PartStated::MARGIN_LEFT, m.left),
                side(PartStated::MARGIN_RIGHT, m.right),
            )
        };
        let [width, height] = [size(part.min_size[0])?, size(part.min_size[1])?];
        let above = side(PartStated::MARGIN_TOP, m.top);
        let below = side(PartStated::MARGIN_BOTTOM, m.bottom);
        Some(Self {
            size: [width, height],
            leading: leading?,
            before_text: trailing?,
            high: above
                .zip(below)
                .map(|(above, below)| above + height + below),
        })
    }
}

/// An element laid over a row's highlight box, under `layout.raster_rule`
/// `QtRaster`, that paints the box hovered or pressed as Qt's raster lays
/// it ([`qt_highlight`]) over `ground`, the row's opaque fill, while the
/// frame sharing `pointer` shows that look; nothing at rest, nor where the
/// look is no box [`qt_highlight`] lays.
fn qt_layer(
    pointer: &FramePointer,
    parts: FrameParts,
    ground: Hsla,
) -> impl IntoElement + Styled + use<> {
    let pointer = pointer.clone();
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let part = match pointer.look(window) {
                FrameLook::Rest => return,
                FrameLook::Hovered => &parts.hovered,
                FrameLook::Pressed => &parts.pressed,
            };
            let scale = window.scale_factor();
            let viewport = window.viewport_size();
            let device_at = |v: Pixels| (f64::from(f32::from(v)) * f64::from(scale)).round() as i64;
            let device = native_theme::DevicePixels::new(
                0,
                0,
                device_at(viewport.width).saturating_sub(1),
                device_at(viewport.height).saturating_sub(1),
            );
            if let Some(quads) = qt_highlight(bounds, part, ground, scale, device) {
                for (bounds, colour) in quads {
                    window.paint_quad(gpui::fill(bounds, colour));
                }
            }
        },
    )
}

/// The quads, each one device row's run of one colour, of a row's
/// highlight `part` in the box `boxed` as Qt's raster paints Breeze's row
/// (kde-more.md K461, probe H4 (a)): one path, `part.stroke_inset` inside
/// the box (half the line where unstated), its corners the part's less the
/// inset round, in `drawRoundedRect`'s order; its brush the part's fill to
/// the path ([`native_theme::qt_fill_path`]) and its line by Qt's thin line
/// drawer ([`native_theme::qt_pen_path`]), each laid over `ground` in Qt's
/// 8-bit steps ([`native_theme::qt_raster_composite`]), a pixel two pieces
/// of a corner's curve meet in taking both passes (K306's corner pixels,
/// #e5e7e9 and #1d2124). Every device pixel of the box, cut to the box as
/// whole device pixels ([`native_theme::qt_clip_rect`]), the part's clip
/// `PartClip::DevicePixelBox` (K451, K764), on `device`, the window's.
/// `None` where the part states another clip or none, is no solid fill with
/// one line at full opacity, the line is no thin pen at `scale`, or a
/// colour cannot be laid.
fn qt_highlight(
    boxed: gpui::Bounds<Pixels>,
    part: &PartStyle,
    ground: Hsla,
    scale: f32,
    device: native_theme::DevicePixels,
) -> Option<Vec<(gpui::Bounds<Pixels>, Hsla)>> {
    use native_theme::{Paint, QtBoxPath, QtFillRule, QtPath, QtPenJoin, QtPenLaid, Stroke};
    let Paint::Solid(fill) = &part.fill else {
        return None;
    };
    let Stroke::Uniform { width, color, .. } = &part.stroke else {
        return None;
    };
    if part.clip != Some(native_theme::PartClip::DevicePixelBox)
        || part.opacity < 1.0
        || ground.a < 1.0
        || !(scale.is_finite() && scale > 0.0)
    {
        return None;
    }
    let s = f64::from(scale);
    let f = |v: Pixels| f64::from(f32::from(v));
    let inset = f64::from(part.stroke_inset.unwrap_or(*width / 2.0));
    let radii = if part.stated.contains(PartStated::CORNERS) {
        super::ring_corners(&part.corners, "list.highlight.corners").ok()?
    } else {
        [0.0; 4]
    };
    let radii = radii.map(|radius| [(f64::from(radius) - inset).max(0.0); 2]);
    let path = QtPath::rounded_box(
        [
            f(boxed.left()) + inset,
            f(boxed.top()) + inset,
            f(boxed.size.width) - inset - inset,
            f(boxed.size.height) - inset - inset,
        ],
        radii,
        QtBoxPath::TopClockwise,
    )?;
    let mut outline = QtPath::default();
    outline.add_rect([
        f(boxed.left()),
        f(boxed.top()),
        f(boxed.size.width),
        f(boxed.size.height),
    ]);
    let clip = native_theme::qt_clip_rect(&outline, s, [0.0, 0.0], device)?;
    if clip.right < clip.left || clip.bottom < clip.top {
        return None;
    }
    let QtPenLaid::Thin(pen) = native_theme::qt_pen_path(
        &path,
        s,
        [0.0, 0.0],
        f64::from(*width),
        QtPenJoin::default(),
        device,
        clip,
    )?
    else {
        return None;
    };
    let brush = native_theme::qt_fill_path(&path, QtFillRule::OddEven, s, [0.0, 0.0], clip)?;
    let under = {
        let rgba: gpui::Rgba = ground.into();
        [rgba.r, rgba.g, rgba.b].map(crate::colors::channel_byte)
    };
    let fill = native_theme::qt_raster_source8(*fill, 1.0)?;
    let ink = native_theme::qt_raster_source8(*color, 1.0)?;
    let pixel = |x: i64, y: i64| -> Option<[u8; 3]> {
        let filled = match brush.at(x, y) {
            Some(cover) if cover > 0 => native_theme::qt_raster_composite(under, fill, &[cover])?,
            _ => under,
        };
        native_theme::qt_raster_composite(filled, ink, pen.at(x, y))
    };
    let at = |v: i64| px((v as f64 / s) as f32);
    let quad_of = |y: i64, from: i64, to: i64, [r, g, b]: [u8; 3]| {
        let colour: Hsla = gpui::Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: 1.0,
        }
        .into();
        (
            gpui::Bounds::from_corners(
                gpui::point(at(from), at(y)),
                gpui::point(at(to), at(y.saturating_add(1))),
            ),
            colour,
        )
    };
    let mut quads = Vec::new();
    for y in clip.top..=clip.bottom {
        let mut run: Option<(i64, [u8; 3])> = None;
        for x in clip.left..=clip.right {
            let now = pixel(x, y)?;
            match run {
                Some((_, colour)) if colour == now => {}
                Some((from, colour)) => {
                    quads.push(quad_of(y, from, x, colour));
                    run = Some((x, now));
                }
                None => run = Some((x, now)),
            }
        }
        if let Some((from, colour)) = run {
            quads.push(quad_of(y, from, clip.right.saturating_add(1), colour));
        }
    }
    Some(quads)
}
