//! What stands before the content of a tree's row under a theme that states
//! it (`tree`): the room of its levels, its folder's arrow and the branch
//! lines, drawn by the row ([`ListRow::tree`](super::ListRow::tree)).

use gpui::{
    Bounds, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    StatefulInteractiveElement as _, Styled as _, canvas, div, point, prelude::FluentBuilder as _,
    px, size,
};
use gpui_base::Placement;
use gpui_component::tree::{TreeEntry, TreeState};
use gpui_component::{Icon, IconName, Sizable as _};
use native_theme::{
    Direction, IconStated, ListQuery, MarkShape, PartStated, PartStyle, ResolvedTheme, Stroke,
    TextStated, TextStyle, WidgetState,
};

use super::dim::Dim;
use super::frame::under_pointer;
use super::interaction::Toolkit;
use super::{Mark, length};

/// The group a tree's arrow takes its box's states from, where those are not
/// the row's (`tree.highlight_after_arrow`).
pub(super) const ARROW_GROUP: &str = "native-tree-arrow";

/// Where a row stands in its tree: its level, whether it is a folder, open or
/// closed, and at which levels its branch lines run on below it. A row drawn
/// with it ([`ListRow::tree`](super::ListRow::tree)) lays the room of its
/// level, its arrow and its lines itself, as a
/// [`SelectingTree`](super::SelectingTree) has its rows do; in another tree
/// the application asks for it, [`TreePlace::all`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreePlace {
    depth: usize,
    /// Whether the folder is open; `None` for a row that is none.
    open: Option<bool>,
    /// A bit for each level, the lowest the first's: whether the row of that
    /// level, itself or one above it, has a further sibling.
    further: u64,
}

impl TreePlace {
    /// Of each of `tree`'s visible rows, in their order. The branch lines are
    /// known down to 64 levels.
    #[must_use]
    pub fn all(tree: &TreeState) -> Vec<Self> {
        Self::of((0..).map_while(|row| tree.entry(row)))
    }

    /// Of each of `entries`, rows that follow one another in a tree.
    pub(super) fn of<'a>(entries: impl Iterator<Item = &'a TreeEntry>) -> Vec<Self> {
        let rows: Vec<(usize, Option<bool>)> = entries
            .map(|entry| {
                let open = entry.is_folder().then(|| entry.is_expanded());
                (entry.depth(), open)
            })
            .collect();
        Self::placed(&rows)
    }

    /// Of rows of these levels, each a folder open or closed, or none.
    fn placed(rows: &[(usize, Option<bool>)]) -> Vec<Self> {
        let mut after = 0;
        let mut places: Vec<Self> = rows
            .iter()
            .rev()
            .map(|&(depth, open)| {
                let further = after & levels_to(depth);
                after = further | level_bit(depth);
                Self {
                    depth,
                    open,
                    further,
                }
            })
            .collect();
        places.reverse();
        places
    }

    /// A row under `folder`, its place among the folder's own rows known: the
    /// lines of the levels down to the folder's run on as the folder's do.
    pub(super) fn under(self, folder: Self) -> Self {
        let above = levels_to(folder.depth);
        Self {
            further: (self.further & !above) | (folder.further & above),
            ..self
        }
    }

    /// Whether the row is a folder.
    pub(super) fn is_folder(self) -> bool {
        self.open.is_some()
    }

    /// Whether the line of `level` runs on below the row.
    fn runs_on(self, level: usize) -> bool {
        self.further & level_bit(level) != 0
    }
}

/// The bit of `level` in [`TreePlace::further`]; none past the last.
fn level_bit(level: usize) -> u64 {
    u32::try_from(level)
        .ok()
        .and_then(|level| 1u64.checked_shl(level))
        .unwrap_or_default()
}

/// The bits of `level` and of each above it.
fn levels_to(level: usize) -> u64 {
    match level_bit(level) {
        0 => u64::MAX,
        own => own | (own - 1),
    }
}

/// `list.item_label` at `query` in a tree's row: in the colour
/// `tree.item_label` states there, where it states one.
pub(super) fn label_in_tree(r: &ResolvedTheme, query: ListQuery) -> TextStyle {
    let mut label = r.list.item_label(query);
    let own = r.tree.item_label(query.state);
    if own.stated.contains(TextStated::COLOR) {
        label.color = own.color;
        label.stated |= TextStated::COLOR;
        if own.from_state.contains(TextStated::COLOR) {
            label.from_state |= TextStated::COLOR;
        }
    }
    label
}

/// `list.highlight` at `query` in a tree's row: under what `tree.highlight`
/// states there.
pub(super) fn highlight_in_tree(r: &ResolvedTheme, query: ListQuery) -> PartStyle {
    laid_over(r.list.highlight(query), r.tree.highlight(query.state))
}

/// `list.selection_indicator` at `query` in a tree's row: under what
/// `tree.selection_indicator` states there.
pub(super) fn bar_in_tree(r: &ResolvedTheme, query: ListQuery) -> PartStyle {
    laid_over(
        r.list.selection_indicator(query),
        r.tree.selection_indicator(query.state),
    )
}

/// Whether the arrow's box takes the press in a row that is no folder too,
/// for nothing: where the arrow acts at the press and its box lies inside the
/// row's highlight, as in WinUI, whose leaf keeps its arrow unseen
/// (windows.md E150, E153).
pub(super) fn empty_takes(r: &ResolvedTheme) -> bool {
    r.tree.toggles_at_press == Some(true) && r.tree.highlight_after_arrow != Some(true)
}

/// `part` with every property `own` states in its place.
fn laid_over(mut part: PartStyle, own: PartStyle) -> PartStyle {
    let stated = own.stated;
    let states = |property| stated.contains(property);
    if states(PartStated::FILL) {
        part.fill = own.fill;
    }
    if states(PartStated::STROKE) {
        part.stroke = own.stroke;
    }
    if states(PartStated::CORNERS) {
        part.corners = own.corners;
    }
    if states(PartStated::SHADOWS) {
        part.shadows = own.shadows;
    }
    if states(PartStated::OPACITY) {
        part.opacity = own.opacity;
    }
    if states(PartStated::TRANSFORM) {
        part.transform = own.transform;
    }
    if states(PartStated::PADDING_TOP) {
        part.padding.top = own.padding.top;
    }
    if states(PartStated::PADDING_RIGHT) {
        part.padding.right = own.padding.right;
    }
    if states(PartStated::PADDING_BOTTOM) {
        part.padding.bottom = own.padding.bottom;
    }
    if states(PartStated::PADDING_LEFT) {
        part.padding.left = own.padding.left;
    }
    if states(PartStated::MARGIN_TOP) {
        part.margin.top = own.margin.top;
    }
    if states(PartStated::MARGIN_RIGHT) {
        part.margin.right = own.margin.right;
    }
    if states(PartStated::MARGIN_BOTTOM) {
        part.margin.bottom = own.margin.bottom;
    }
    if states(PartStated::MARGIN_LEFT) {
        part.margin.left = own.margin.left;
    }
    if states(PartStated::FOCUS) {
        part.focus = own.focus;
    }
    if states(PartStated::RIPPLE) {
        part.ripple = own.ripple;
    }
    if states(PartStated::TRANSITION) {
        part.transition = own.transition;
    }
    if states(PartStated::CURSOR) {
        part.cursor = own.cursor;
    }
    if states(PartStated::FADES) {
        part.fades = own.fades;
    }
    if states(PartStated::STROKE_INSET) {
        part.stroke_inset = own.stroke_inset;
    }
    if states(PartStated::CLIP) {
        part.clip = own.clip;
    }
    for (of, own) in part.min_size.iter_mut().zip(own.min_size) {
        *of = own.or(*of);
    }
    for (of, own) in part.max_size.iter_mut().zip(own.max_size) {
        *of = own.or(*of);
    }
    part.stated |= stated;
    part.from_state = part.from_state.difference(stated) | own.from_state;
    part
}

/// What the theme's `tree` lays before a row's content.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TreeLook {
    place: TreePlace,
    /// `tree.indent`.
    indent: f32,
    /// How far a first level's box stands from the row's edge, where that is
    /// not the row's own padding.
    pub(super) inset: Option<f32>,
    /// How wide the arrow's box is, as the arrow where the theme states no
    /// size of a box.
    room: f32,
    /// How high it is; `None` as the row.
    high: Option<f32>,
    /// From the box to the row's text and to its icon, where stated.
    gap: Option<f32>,
    icon_gap: Option<f32>,
    /// Whether the row's highlight begins after the box, whose states the
    /// arrow then shows (`tree.highlight_after_arrow`).
    pub(super) after: bool,
    /// Whether the box of a row that is no folder takes a press too, for
    /// nothing ([`empty_takes`]).
    empty_takes: bool,
    arrow: ArrowLook,
    line: Option<(f32, Hsla)>,
    /// The side of the square the lines leave to a folder's arrow, where
    /// stated.
    line_room: Option<f32>,
}

/// How a row's arrow is drawn.
#[derive(Clone, Debug, PartialEq)]
struct ArrowLook {
    /// The mark, its size and its stroke's width; gpui-component's chevron
    /// where the theme leaves one of them unstated, as an
    /// [`Expander`](super::Expander)'s.
    shape: Option<MarkShape>,
    size: Option<f32>,
    stroke: Option<f32>,
    /// At rest, under the pointer and pressed; `None` in the colour of the
    /// text it stands before.
    colours: [Option<Hsla>; 3],
}

impl TreeLook {
    /// What `r` lays before the row at `place`, asked at `query`, in a view
    /// disabled or not; `None` where it states no indentation of a tree, or
    /// neither a width of the arrow's box nor a size of the arrow.
    pub(super) fn of(
        r: &ResolvedTheme,
        query: ListQuery,
        place: TreePlace,
        view_disabled: bool,
    ) -> Option<Self> {
        let tree = &r.tree;
        let stated = |v: Option<f32>| v.and_then(length).map(f32::from);
        let indent = stated(tree.indent)?;
        let arrow = ArrowLook::of(r, query, place.open == Some(true));
        let button = tree.arrow_button(query.state);
        // The leading side of the direction the theme was resolved for.
        let (side, inset) = if r.context.direction == Direction::Rtl {
            (PartStated::MARGIN_RIGHT, button.margin.right)
        } else {
            (PartStated::MARGIN_LEFT, button.margin.left)
        };
        let gap = stated(tree.arrow_gap);
        let line = match view_disabled {
            true => tree.branch_line_disabled.as_ref(),
            false => None,
        };
        let [width, high] = button.min_size;
        Some(Self {
            place,
            indent,
            inset: stated(button.stated.contains(side).then_some(inset)),
            room: stated(width).or(arrow.size)?,
            high: stated(high),
            gap,
            icon_gap: stated(tree.arrow_icon_gap).or(gap),
            after: tree.highlight_after_arrow == Some(true),
            empty_takes: empty_takes(r),
            arrow,
            line: match line.or(tree.branch_line.as_ref()) {
                Some(Stroke::Uniform { width, color, .. }) => Some((*width, crate::hsla(*color))),
                _ => None,
            },
            line_room: stated(tree.branch_line_arrow_room),
        })
    }

    /// Whether `r` has a tree's rows lay their indentation and their arrow.
    pub(super) fn stated(r: &ResolvedTheme) -> bool {
        let first = TreePlace {
            depth: 0,
            open: None,
            further: 0,
        };
        Self::of(r, ListQuery::new(WidgetState::NONE), first, false).is_some()
    }

    /// Where the row's box begins in a row whose first level begins at
    /// `start`.
    fn column(&self, start: f32) -> f32 {
        start + self.place.depth as f32 * self.indent
    }

    /// Where its box ends: where the row's highlight begins, in a theme that
    /// has it begin after the arrow.
    pub(super) fn end(&self, start: f32) -> f32 {
        self.column(start) + self.room
    }

    /// The room between where the first level begins and the row's content,
    /// its text or, `icon`, its icon.
    pub(super) fn lead(&self, icon: bool) -> f32 {
        let gap = if icon { self.icon_gap } else { self.gap };
        match gap {
            Some(gap) => self.end(0.0) + gap,
            None => self.end(0.0),
        }
    }

    /// Whether the row draws its box: a folder's, and where `pressed` is
    /// answered one that is no folder's but takes a press for nothing.
    pub(super) fn has_box(&self, pressed: bool) -> bool {
        self.place.is_folder() || (pressed && self.empty_takes)
    }

    /// The row's box, a folder's arrow in it, which takes the group of the
    /// states it shows from `group`, the pressed one where `presses`, in a
    /// layout right to left where `rtl`.
    pub(super) fn arrow_box(
        &self,
        group: &'static str,
        presses: bool,
        rtl: bool,
    ) -> gpui::Stateful<gpui::Div> {
        if !self.place.is_folder() {
            return self
                .empty_box()
                .debug_selector(|| "native-tree-leaf-box".into());
        }
        let [rest, hovered, pressed] = self.arrow.colours;
        let pressed = pressed.filter(|_| presses);
        let open = self.place.open == Some(true);
        let mark = match (&self.arrow.shape, self.arrow.size, self.arrow.stroke) {
            (Some(shape), Some(size), Some(stroke)) => {
                Mark::in_text_colour(shape, px(size), px(stroke))
                    .pointing(if open {
                        Placement::Bottom
                    } else {
                        Placement::Right
                    })
                    .into_any_element()
            }
            (_, size, _) => {
                let icon = Icon::new(match (open, rtl) {
                    (true, _) => IconName::ChevronDown,
                    (false, false) => IconName::ChevronRight,
                    (false, true) => IconName::ChevronLeft,
                });
                match size {
                    Some(size) => icon.with_size(px(size)),
                    None => icon.xsmall(),
                }
                .into_any_element()
            }
        };
        self.empty_box()
            .group(ARROW_GROUP)
            .debug_selector(|| "native-tree-arrow".into())
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("mark")
                    .flex_none()
                    .when_some(rest, |mark, colour| mark.text_color(colour))
                    .when_some(hovered, |mark, colour| {
                        mark.group_hover(group, move |style| style.text_color(colour))
                    })
                    .when_some(pressed, |mark, colour| {
                        mark.group_active(group, move |style| style.text_color(colour))
                    })
                    .child(mark),
            )
    }

    /// The room of the row's arrow, for it to stand in.
    fn empty_box(&self) -> gpui::Stateful<gpui::Div> {
        div()
            .id("tree-arrow")
            .flex_none()
            .w(px(self.room))
            .map(|room| match self.high {
                Some(high) => room.h(px(high)),
                None => room.h_full(),
            })
    }

    /// `arrow`, the row's [`TreeLook::arrow_box`], in its place in a row whose
    /// first level begins at `start`: in the middle of the row's content, or
    /// as high as the row, whose padding above and below is `padding`.
    pub(super) fn arrow_at(
        &self,
        arrow: impl IntoElement,
        start: f32,
        padding: [Option<gpui::DefiniteLength>; 2],
        rtl: bool,
    ) -> gpui::Div {
        let [top, bottom] = padding.map(|side| side.filter(|_| self.high.is_some()));
        let column = px(self.column(start));
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .map(|place| {
                if rtl {
                    place.right(column)
                } else {
                    place.left(column)
                }
            })
            .flex()
            .items_center()
            .when_some(top, |place, top| place.pt(top))
            .when_some(bottom, |place, bottom| place.pb(bottom))
            .child(arrow)
    }

    /// The branch lines over a row whose first level begins at `start`;
    /// `None` where the theme states none.
    pub(super) fn lines(&self, start: f32, rtl: bool) -> Option<impl IntoElement + use<>> {
        let (width, colour) = self.line?;
        let (place, columns) = (
            self.place,
            Columns {
                start,
                indent: self.indent,
                room: self.room,
                width,
                free: self.line_room.map(|room| room / 2.0),
                rtl,
            },
        );
        Some(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, (), window, _| {
                    let row = [bounds.size.width, bounds.size.height].map(f32::from);
                    for [x, y, wide, high] in branch_lines(place, columns, row) {
                        let at = bounds.origin + point(px(x), px(y));
                        let line = Bounds::new(at, size(px(wide), px(high)));
                        window.paint_quad(gpui::fill(line, colour));
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }
}

impl ArrowLook {
    /// The arrow `r` gives a row at `query`, of an `open` folder or not.
    fn of(r: &ResolvedTheme, query: ListQuery, open: bool) -> Self {
        let dim = Dim::of(r);
        let way = if open {
            WidgetState::OPEN
        } else {
            WidgetState::NONE
        };
        let label = |state| {
            let mut asked = query;
            asked.state = state;
            label_in_tree(r, asked)
        };
        let at = |state| dim.icon_beside(state, |state| r.tree.arrow(state | way), label);
        let answers = Toolkit::list(r) == Some(Toolkit::Qt);
        let hovered = under_pointer(query.state, answers);
        let pressed = if hovered.contains(WidgetState::HOVER) {
            hovered | WidgetState::PRESSED
        } else {
            hovered
        };
        let rest = at(query.state);
        let stated = |v: f32| length(v).map(f32::from);
        Self {
            shape: r.tree.arrow_shape.clone().or_else(|| r.marks.arrow.clone()),
            size: rest
                .stated
                .contains(IconStated::SIZE)
                .then_some(rest.size)
                .and_then(stated),
            stroke: rest.stroke_width.and_then(stated),
            colours: [query.state, hovered, pressed].map(|state| {
                let icon = at(state);
                icon.stated
                    .contains(IconStated::COLOR)
                    .then(|| crate::icon_color(&icon))
            }),
        }
    }
}

/// Where the branch lines of a tree's row run ([`branch_lines`]).
#[derive(Clone, Copy, Debug)]
struct Columns {
    /// Where the first level's box begins, from the row's leading edge.
    start: f32,
    indent: f32,
    /// How wide each level's box is.
    room: f32,
    /// How wide the lines are.
    width: f32,
    /// How much a folder leaves free to each side of its lines; `None` where
    /// its lines run as another row's.
    free: Option<f32>,
    rtl: bool,
}

/// The pieces of the branch lines of the row at `place` in a row of the size
/// `[width, height]`, each its left, its top, its width and its height
/// (`tree.branch_line`, `tree.branch_line_arrow_room`), no two over each
/// other.
fn branch_lines(place: TreePlace, columns: Columns, [wide, high]: [f32; 2]) -> Vec<[f32; 4]> {
    let Columns {
        start,
        indent,
        room,
        width,
        free,
        rtl,
    } = columns;
    let left = |level: usize| {
        let leading = start + level as f32 * indent;
        if rtl { wide - leading - room } else { leading }
    };
    let upright = |level: usize| (left(level) + (room - width) / 2.0).floor();
    let lying = ((high - width) / 2.0).floor();
    let mut lines: Vec<[f32; 4]> = (0..place.depth)
        .filter(|&level| place.runs_on(level))
        .map(|level| [upright(level), 0.0, width, high])
        .collect();
    let (x, further) = (upright(place.depth), place.runs_on(place.depth));
    let free = free.filter(|_| place.is_folder());
    if let Some(free) = free {
        lines.push([x, 0.0, width, lying - free]);
        if further {
            lines.push([x, lying + free, width, high - lying - free]);
        }
    } else {
        let end = if further { high } else { lying + width };
        lines.push([x, 0.0, width, end]);
    }
    let (from, to) = match (rtl, free) {
        (false, Some(free)) => (x + free, left(place.depth) + room),
        (false, None) => (x + width, left(place.depth) + room),
        (true, Some(free)) => (left(place.depth), x - free + width),
        (true, None) => (left(place.depth), x),
    };
    lines.push([from, lying, to - from, width]);
    lines.retain(|[_, _, wide, high]| *wide > 0.0 && *high > 0.0);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEAF: Option<bool> = None;
    const OPEN: Option<bool> = Some(true);

    /// KDE's columns: 20 a level, a line of 1, 12 free round the arrow.
    fn kde(rtl: bool) -> Columns {
        Columns {
            start: 0.0,
            indent: 20.0,
            room: 20.0,
            width: 1.0,
            free: Some(6.0),
            rtl,
        }
    }

    /// The lines run on at the levels with a further sibling, whatever
    /// stands between: the last row of the inner folder keeps the outer
    /// folder's line and not its own.
    #[test]
    fn a_row_knows_which_lines_run_on() {
        let rows = [
            (0, OPEN),
            (1, OPEN),
            (2, LEAF),
            (2, LEAF),
            (1, LEAF),
            (0, LEAF),
        ];
        let further: Vec<u64> = TreePlace::placed(&rows).iter().map(|p| p.further).collect();
        assert_eq!(further, [0b1, 0b11, 0b111, 0b011, 0b001, 0b0]);
        let deep = TreePlace::placed(&[(70, LEAF), (70, LEAF)]);
        assert_eq!(deep.first().map(|p| p.further), Some(0), "past 64 levels");
    }

    /// A folder's rows seen apart take its own lines above them.
    #[test]
    fn rows_under_a_folder_take_its_lines() {
        let folder = TreePlace::placed(&[(1, OPEN), (1, LEAF)]);
        let under = TreePlace::placed(&[(2, LEAF), (2, LEAF)]);
        let further = folder.first().map(|folder| -> Vec<u64> {
            let under = under.iter().map(|place| place.under(*folder));
            under.map(|place| place.further).collect()
        });
        assert_eq!(further, Some(vec![0b110, 0b010]));
    }

    /// kde-more.md K1307 in a row of 24: before a leaf upright on column 9
    /// and lying on row 11 from there to 19; before a folder upright on rows
    /// 0 to 4 and 17 to 23, lying from 15 to 19; a last one's ends at the
    /// lying one; an ancestor's runs on.
    #[test]
    fn kde_s_branch_lines_run_where_measured() {
        let at = |depth, open, further| TreePlace {
            depth,
            open,
            further,
        };
        let row = [300.0, 24.0];
        assert_eq!(
            branch_lines(at(0, LEAF, 1), kde(false), row),
            [[9.0, 0.0, 1.0, 24.0], [10.0, 11.0, 10.0, 1.0]]
        );
        assert_eq!(
            branch_lines(at(0, OPEN, 1), kde(false), row),
            [
                [9.0, 0.0, 1.0, 5.0],
                [9.0, 17.0, 1.0, 7.0],
                [15.0, 11.0, 5.0, 1.0],
            ]
        );
        assert_eq!(
            branch_lines(at(1, LEAF, 1), kde(false), row),
            [
                [9.0, 0.0, 1.0, 24.0],
                [29.0, 0.0, 1.0, 12.0],
                [30.0, 11.0, 10.0, 1.0],
            ]
        );
        let high = branch_lines(at(0, LEAF, 0), kde(false), [300.0, 26.0]);
        assert_eq!(high.first(), Some(&[9.0, 0.0, 1.0, 13.0]), "a row of 26");
    }

    /// kde-more.md K1310: in a view 296 wide, right to left, the upright line
    /// is on 285, and the lying one runs from it to the row's text, before a
    /// folder on 276 to 279.
    #[test]
    fn kde_s_branch_lines_right_to_left() {
        let at = |open| TreePlace {
            depth: 0,
            open,
            further: 1,
        };
        assert_eq!(
            branch_lines(at(LEAF), kde(true), [296.0, 24.0]),
            [[285.0, 0.0, 1.0, 24.0], [276.0, 11.0, 9.0, 1.0]]
        );
        assert_eq!(
            branch_lines(at(OPEN), kde(true), [296.0, 24.0]),
            [
                [285.0, 0.0, 1.0, 5.0],
                [285.0, 17.0, 1.0, 7.0],
                [276.0, 11.0, 4.0, 1.0],
            ]
        );
    }
}
