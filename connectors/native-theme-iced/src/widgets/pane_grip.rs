//! The mark in the middle of a pane grid's splits, `splitter.grip`.

use iced_core::layout::{self, Layout};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, renderer, touch, window,
};
use iced_widget::PaneGrid;
use iced_widget::pane_grid::{Axis, Node, Pane, Split, State};
use native_theme::{PartStated, ResolvedTheme, WidgetState};

use super::text_field::{state_mut, state_of};
use crate::fade::{PartFades, PartMoves, ShownPart};
use crate::paint::bar::Bar;
use crate::paint::{Look, paint_part};
use crate::{Mapped, Unmapped, fill_of};

/// [`super::pane_grid_lines`] with the splitter's mark in the middle of
/// each split of `state`, the state `grid` was made of: `splitter.grip`'s
/// fill and corners in its `min_size`, the first across the split and the
/// second along it, drawn over the panes, which it may reach into, at
/// `HOVER` where the pointer is where iced takes hold of the split, and at
/// `HOVER | PRESSED` while it is dragged. `leeway` is the one the grid's
/// `on_resize` took, `None` for a grid without one, whose marks and lines
/// are drawn at `DISABLED`. A theme that states no fill for the mark draws none, and a
/// maximized pane shows none.
///
/// The mark and the line between the panes go from one state's look to the
/// next's each by the fades its part states, else by its transition. On its
/// way the line is drawn over iced's own, which is in
/// `splitter.handle(HOVER).fill` at once where the grid takes
/// [`crate::styles::pane_grid`]; one of which a state's fill is translucent or
/// not stated changes at once.
///
/// iced's `PaneGrid` has no place for a mark on a split and keeps its state
/// to itself, which is why both are asked for again.
///
/// # Errors
///
/// [`crate::Unmapped`] as [`super::pane_grid_lines`], where the theme states
/// the mark in a form the painter cannot draw, and where it states its fill
/// and not its size.
pub fn pane_grid_splits<'a, T, Message, Renderer>(
    r: &ResolvedTheme,
    state: &State<T>,
    leeway: Option<f32>,
    grid: PaneGrid<'a, Message, Theme, Renderer>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    let (states, motions) = match leeway {
        Some(_) => (STATES, Motions::of(r)),
        None => {
            let none = Motions {
                line: None,
                mark: None,
            };
            ([WidgetState::DISABLED; 3], none)
        }
    };
    let [rest, hover, pressed] = states;
    let looks = [grip(r, rest)?, grip(r, hover)?, grip(r, pressed)?];
    let node = match state.maximized() {
        Some(_) => None,
        None => Some(state.layout().clone()),
    };
    let panes = state.iter().map(|(pane, _)| *pane).collect();
    super::lines_between(r, leeway.is_none(), grid, |grid| {
        Element::new(Gripped {
            grid,
            node,
            panes,
            leeway,
            looks,
            motions,
        })
    })
}

/// `splitter.grip(state)`; `None` where it states no fill.
pub(crate) fn grip(r: &ResolvedTheme, state: WidgetState) -> Mapped<Option<Bar>> {
    let part = r.splitter.grip(state);
    let sized = |side: Option<f32>| side.is_some_and(|side| side.is_finite() && side > 0.0);
    if part.stated.contains(PartStated::FILL) && !part.min_size.into_iter().all(sized) {
        return Err(Unmapped("splitter.grip(..).min_size"));
    }
    Bar::of(&part, "splitter.grip(..)")
}

/// A split's states in a grid that is resized: at rest, under the pointer and
/// dragged.
const STATES: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
];

/// The index in [`STATES`] of a split's `state`.
fn place(state: WidgetState) -> Option<usize> {
    STATES.iter().position(|one| *one == state)
}

/// How a split's line and its mark go from one state's look to the next's.
struct Motions {
    /// The line's, and its look in each of [`STATES`]; `None` at once.
    line: Option<(PartMoves, [Look; 3])>,
    mark: Option<PartMoves>,
}

impl Motions {
    /// Those of `r`: of the line only where the theme states an opaque fill
    /// in each state, as iced's own colour stands in for one it leaves
    /// unstated, and iced's own line shows through a translucent one.
    fn of(r: &ResolvedTheme) -> Self {
        let homes = (
            "splitter.handle(NONE).transition",
            "splitter.handle(NONE).fades",
        );
        let line = PartMoves::of(r, homes, STATES, |state| r.splitter.handle(state));
        let line = line.and_then(|moves| {
            let fill = |state| fill_of(&r.splitter.handle(state), "splitter.handle(..).fill");
            let opaque = |state| fill(state).ok().flatten().filter(|fill| fill.a >= 1.0);
            let [rest, hover, pressed] = STATES.map(opaque);
            let looks = [rest?, hover?, pressed?].map(|color| super::lines_look(Some(color)));
            Some((moves, looks))
        });
        let homes = (
            "splitter.grip(NONE).transition",
            "splitter.grip(NONE).fades",
        );
        Self {
            line,
            mark: PartMoves::of(r, homes, STATES, |state| r.splitter.grip(state)),
        }
    }
}

/// Reads the motion of the splits of `r`, for [`super::transitions_unmapped`].
pub(super) fn read_motions(r: &ResolvedTheme) {
    let _ = Motions::of(r);
}

/// A pane grid with a mark on each of its splits.
struct Gripped<'a, Message, Renderer> {
    grid: Element<'a, Message, Theme, Renderer>,
    /// The grid's splits; `None` while a pane is maximized.
    node: Option<Node>,
    /// The panes in the order the grid lays them out.
    panes: Vec<Pane>,
    leeway: Option<f32>,
    /// The mark in each of [`STATES`].
    looks: [Option<Bar>; 3],
    /// None in a grid that is not resized.
    motions: Motions,
}

/// A split and the gap it leaves between its panes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    split: Split,
    axis: Axis,
    gap: Rectangle,
}

/// The split under the pointer and whether it is dragged.
type Taken = Option<(Split, bool)>;

#[derive(Debug, Default)]
struct Hold {
    /// The split the press took hold of, until the release.
    held: Option<Split>,
    /// What the last frame showed.
    drawn: Option<Taken>,
    /// The ways of the lines and of the marks, by the splits' places in `of`.
    lines: PartFades,
    marks: PartFades,
    of: Vec<Split>,
}

/// The state of `split` where `taken` is the one under the pointer.
fn state_in(taken: Taken, split: Split) -> WidgetState {
    let [rest, hover, pressed] = STATES;
    match taken {
        Some((at, true)) if at == split => pressed,
        Some((at, false)) if at == split => hover,
        _ => rest,
    }
}

/// The box of `node`'s panes, each of which lies where `panes` says, its
/// splits added to `lines`.
fn region(node: &Node, panes: &[(Pane, Rectangle)], lines: &mut Vec<Line>) -> Option<Rectangle> {
    match node {
        Node::Pane(pane) => panes
            .iter()
            .find(|(at, _)| at == pane)
            .map(|(_, bounds)| *bounds),
        Node::Split { id, axis, a, b, .. } => {
            let first = region(a, panes, lines)?;
            let second = region(b, panes, lines)?;
            let whole = first.union(&second);
            let gap = match axis {
                Axis::Vertical => {
                    let from = first.x + first.width;
                    Rectangle {
                        x: from,
                        width: second.x - from,
                        ..whole
                    }
                }
                Axis::Horizontal => {
                    let from = first.y + first.height;
                    Rectangle {
                        y: from,
                        height: second.y - from,
                        ..whole
                    }
                }
            };
            lines.push(Line {
                split: *id,
                axis: *axis,
                gap,
            });
            Some(whole)
        }
    }
}

/// The split iced takes hold of at `position` in a grid at `origin`: the
/// first made of those whose gap, `leeway` wider and begun on a whole pixel
/// of the grid, holds it (iced_widget 0.14.2 `src/pane_grid.rs`,
/// `hovered_split`, and `src/pane_grid/axis.rs`, `split_line_bounds`).
fn split_at(lines: &[Line], leeway: f32, origin: Point, position: Point) -> Option<Split> {
    let begun = |at: f32, origin: f32| (at - origin - leeway / 2.0).round() + origin;
    lines
        .iter()
        .filter(|line| {
            let gap = line.gap;
            let taken = match line.axis {
                Axis::Vertical => Rectangle {
                    x: begun(gap.x, origin.x),
                    width: gap.width + leeway,
                    ..gap
                },
                Axis::Horizontal => Rectangle {
                    y: begun(gap.y, origin.y),
                    height: gap.height + leeway,
                    ..gap
                },
            };
            taken.contains(position)
        })
        .map(|line| line.split)
        .min()
}

impl<Message, Renderer: iced_core::Renderer> Gripped<'_, Message, Renderer> {
    fn lines(&self, layout: Layout<'_>) -> Vec<Line> {
        let mut lines = Vec::new();
        if let Some(node) = &self.node {
            let panes: Vec<_> = (self.panes.iter().copied())
                .zip(layout.children().map(|pane| pane.bounds()))
                .collect();
            let _ = region(node, &panes, &mut lines);
        }
        lines
    }

    /// What the split at `line`, the one at `index`, draws where `taken` is
    /// the split under the pointer: its line while that is on its way, and
    /// its mark.
    fn parts(
        &self,
        hold: Option<&Hold>,
        (index, line): (usize, &Line),
        taken: Taken,
    ) -> (Option<Look>, Option<Bar>) {
        let state = state_in(taken, line.split);
        let way = self.motions.line.as_ref().and_then(|(moves, looks)| {
            let [rest, ..] = looks;
            let look = |state| place(state).and_then(|at| looks.get(at)).unwrap_or(rest);
            (hold?.lines).look(index, Some(moves), state, |state| look(state).clone())
        });
        let mark = |state| place(state).and_then(|at| self.looks.get(at)?.as_ref());
        let own = mark(state);
        let Some(shape) = own.or_else(|| self.looks.iter().flatten().next()) else {
            return (way, None);
        };
        let moved = hold.and_then(|hold| {
            (hold.marks).look(index, self.motions.mark.as_ref(), state, |state| {
                mark(state).map_or_else(
                    || shape.look().clone().cleared(),
                    |mark| mark.look().clone(),
                )
            })
        });
        let mark = match moved {
            Some(look) => Some(shape.in_look(look)),
            None => own.cloned(),
        };
        (way, mark)
    }

    /// The split held, else the one under the pointer.
    fn taken(
        &self,
        tree: &Tree,
        lines: &[Line],
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> Taken {
        match state_of::<Hold>(tree).and_then(|hold| hold.held) {
            Some(split) => Some((split, true)),
            None => self
                .under(tree, lines, layout, cursor, viewport, renderer)
                .map(|split| (split, false)),
        }
    }

    /// The split under the pointer where the grid shows that it would take
    /// hold of it, which it does not while a pane is dragged.
    fn under(
        &self,
        tree: &Tree,
        lines: &[Line],
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> Option<Split> {
        let origin = layout.bounds().position();
        let split = split_at(lines, self.leeway?, origin, cursor.position()?)?;
        let child = tree.children.first()?;
        let shown = self
            .grid
            .as_widget()
            .mouse_interaction(child, layout, cursor, viewport, renderer);
        matches!(
            shown,
            mouse::Interaction::ResizingHorizontally | mouse::Interaction::ResizingVertically
        )
        .then_some(split)
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Gripped<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hold>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Hold::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.grid)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.grid));
    }

    fn size(&self) -> Size<Length> {
        self.grid.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.grid.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => self.grid.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(child) = tree.children.first() {
            self.grid
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
        if self.looks.iter().all(Option::is_none) && self.motions.line.is_none() {
            return;
        }
        let lines = self.lines(layout);
        let taken = self.taken(tree, &lines, layout, cursor, viewport, renderer);
        let hold = state_of::<Hold>(tree);
        let (mut ways, mut marks) = (Vec::new(), Vec::new());
        for (index, line) in lines.iter().enumerate() {
            let (way, mark) = self.parts(hold, (index, line), taken);
            ways.extend(way.map(|look| (look, line.gap)));
            let Some(mark) = mark else {
                continue;
            };
            let bounds = match line.axis {
                Axis::Vertical => mark.centred(line.gap),
                Axis::Horizontal => mark.centred_turned(line.gap),
            };
            marks.extend(bounds.map(|bounds| (mark, bounds)));
        }
        // Over what the panes show, which iced draws above a layer's quads.
        if !(ways.is_empty() && marks.is_empty())
            && let Some(clip) = layout.bounds().intersection(viewport)
        {
            renderer.with_layer(clip, |renderer| {
                for (look, bounds) in ways {
                    paint_part(renderer, bounds, &look);
                }
                for (look, bounds) in marks {
                    look.paint(renderer, Some(bounds));
                }
            });
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let lines = self.lines(layout);
        let held = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if cursor.is_over(layout.bounds()) =>
            {
                Some(self.under(tree, &lines, layout, cursor, viewport, renderer))
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                Some(None)
            }
            _ => None,
        };
        if let Some(child) = tree.children.first_mut() {
            self.grid.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        if let (Some(held), Some(hold)) = (held, state_mut::<Hold>(tree)) {
            hold.held = held;
        }
        let taken = self.taken(tree, &lines, layout, cursor, viewport, renderer);
        if let Some(hold) = state_mut::<Hold>(tree) {
            if let Event::Window(window::Event::RedrawRequested(now)) = event {
                hold.drawn = Some(taken);
                if !lines
                    .iter()
                    .map(|line| line.split)
                    .eq(hold.of.iter().copied())
                {
                    hold.of = lines.iter().map(|line| line.split).collect();
                    hold.lines.clear();
                    hold.marks.clear();
                }
                let shown = |moves| {
                    (lines.iter().enumerate()).map(move |(index, line)| ShownPart {
                        index,
                        state: state_in(taken, line.split),
                        moves,
                    })
                };
                let rest = WidgetState::NONE;
                let line = self.motions.line.as_ref().map(|(moves, _)| moves);
                let line_runs = hold.lines.frame(rest, shown(line), *now);
                let mark = self.motions.mark.as_ref();
                if hold.marks.frame(rest, shown(mark), *now) || line_runs {
                    shell.request_redraw();
                }
            } else if hold.drawn.is_some_and(|last| last != taken) {
                shell.request_redraw();
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match tree.children.first() {
            Some(child) => self
                .grid
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::default(),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.grid
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        self.grid
            .as_widget_mut()
            .overlay(child, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests;
