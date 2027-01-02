//! [`Footer`], the buttons under a dialog's content.

use iced_core::layout::{self, Layout, flex};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Alignment, Clipboard, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, mouse, overlay, renderer, touch,
};

use crate::widgets::text_field::state_mut;

/// The footer's own focus, which a Kirigami dialog opened again gives it
/// where its footer is one Close button (kde-more.md K939): a Tab stop
/// while it holds the focus alone, Tab going on from it to its first
/// button, as from the dialog itself; it draws no ring and takes no key,
/// and a press anywhere takes it away, as one does iced's `text_input`'s.
/// It hands an operation itself (`Operation::custom`) before its focus, so
/// that the dialog can give it the focus ([`super::focus::focus_footer`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FooterFocus {
    pub(super) focused: bool,
}

impl Focusable for FooterFocus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

/// Buttons in a row, as iced's `Row` lays them, and where they do not fit
/// in one, in as many as they need, each row at the right end: the dialog
/// mirrors them from right to left. iced's own `Row::wrap` gives a widget
/// that fills (a space that parts the buttons) a row of its own also where
/// all fit.
pub(super) struct Footer<'a, Message, Renderer> {
    buttons: Vec<Element<'a, Message, Theme, Renderer>>,
    rules: Rules,
    narrow: Narrow,
    /// The buttons of a column from top to bottom, as indices.
    column: Vec<usize>,
    /// The first of the column's buttons that cancels, where the dialog
    /// knows which one does.
    cancel: Option<usize>,
}

/// What the theme states of the buttons' row and of the column they stand
/// in instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rules {
    /// The room between two buttons and between two rows.
    pub(super) gap: f32,
    /// The room between two buttons of a column.
    pub(super) stack_gap: f32,
    /// The room over the button that cancels in a column of three or more,
    /// where stated.
    pub(super) cancel_gap: Option<f32>,
    /// The most buttons of one row, where stated: more stand in a column.
    pub(super) most: Option<u32>,
}

/// The dialog's width less its paddings may fall short of the row's own it
/// was made from by the rounding of the numbers.
const ROUNDING: f32 = 0.01;

/// How the buttons share their row, and stand where they do not fit in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Narrow {
    /// In as many rows as they need.
    Rows,
    /// In a column, each as wide as the row (`dialog.button_row_stacks`
    /// `true`).
    Stacked,
    /// In equal shares of the row at every width, `min_shares` or more,
    /// fewer buttons in the trailing ones (`dialog.button_row_shares`
    /// `Equal`), one that needs more than its share as wide as it needs and
    /// those after it sharing the rest; in a column where one is wider than
    /// its share and the theme stacks them.
    Equal { min_shares: u32, stacks: bool },
    /// In the one row, each at most an equal share of it in whole pixels
    /// (`dialog.button_row_shares` `EqualUpToNatural`, kde-more.md K1070),
    /// where all fit too: at the dialog's own width, measured with each as
    /// wide as it is, a wider one is cut beside a narrower. What a narrower
    /// one leaves goes to no other, and none has a least width.
    Shares,
}

/// The widest of the widths the buttons need.
fn widest(needs: &[Option<f32>]) -> f32 {
    needs.iter().flatten().copied().fold(0.0, f32::max)
}

/// The widths of buttons that need `needs`, from the row's leading one on,
/// in as many shares of `share` and `empty` more before them that hold no
/// button: each an equal part of what those before it leave, one that needs
/// more as wide as it needs, and those after it share the rest
/// (`DialogButtonShares::Equal`; WinUI's 84.67, 89 and 80.33 of 254,
/// windows-rows.md W-39). The row never grows past its shares: one takes
/// more than it needs, or than its part, only of what the later ones do not
/// need, the empty shares' room with it, and where the row cannot hold what
/// all need, each that needs more than its part has its part.
fn shared(needs: &[Option<f32>], share: f32, empty: f32) -> Vec<Option<f32>> {
    let mut left = needs.iter().flatten().count();
    let mut rest = share * left as f32;
    let mut spare = share * empty;
    (needs.iter().enumerate())
        .map(|(at, need)| {
            let need = (*need)?;
            let part = rest / left as f32;
            let later: f32 = needs.iter().skip(at.saturating_add(1)).flatten().sum();
            let most = rest + spare - later;
            let width = need.max(part).min(most).max(need.min(part));
            let taken = (width - rest).max(0.0);
            spare -= taken;
            rest += taken - width;
            left = left.saturating_sub(1);
            Some(width)
        })
        .collect()
}

impl<'a, Message, Renderer> Footer<'a, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    /// `buttons` from the row's leading one to its trailing one, a column of
    /// them in the order of `column`, which names each once.
    pub(super) fn new(
        buttons: impl Iterator<Item = Element<'a, Message, Theme, Renderer>>,
        rules: Rules,
        narrow: Narrow,
        column: Vec<usize>,
    ) -> Self {
        Self {
            buttons: buttons
                .filter(|button| !button.as_widget().size_hint().is_void())
                .collect(),
            rules,
            narrow,
            column,
            cancel: None,
        }
    }

    /// This footer, whose button `cancel`, an index, is the first of its
    /// column that cancels.
    pub(super) fn cancelled_by(self, cancel: Option<usize>) -> Self {
        Self { cancel, ..self }
    }

    /// Whether each child is a button: not a space that fills and only
    /// parts the buttons, which has no share and no place in a column. A
    /// widget that fills and has a state or children of its own (iced's
    /// `button` and `container` as wide as their room) is no such space.
    fn are_buttons(&self) -> Vec<bool> {
        (self.buttons.iter())
            .map(|button| {
                let widget = button.as_widget();
                !(widget.size_hint().width.is_fill()
                    && widget.tag() == tree::Tag::stateless()
                    && widget.children().is_empty())
            })
            .collect()
    }

    fn count(&self) -> usize {
        (self.are_buttons().iter())
            .filter(|is_button| **is_button)
            .count()
    }

    /// Whether they are more than stand in one row.
    fn is_over(&self) -> bool {
        (self.rules.most.and_then(|most| usize::try_from(most).ok()))
            .is_some_and(|most| self.count() > most)
    }

    /// The width each button needs, in a room `height` high; none for a
    /// child that only parts them.
    fn needs(&mut self, trees: &mut [Tree], renderer: &Renderer, height: f32) -> Vec<Option<f32>> {
        let are_buttons = self.are_buttons();
        let limits = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(f32::INFINITY, height),
            Size::new(true, true),
        );
        (self.buttons.iter_mut().zip(trees).zip(are_buttons))
            .map(|((button, tree), is_button)| {
                is_button.then(|| {
                    let node = button.as_widget_mut().layout(tree, renderer, &limits);
                    node.size().width
                })
            })
            .collect()
    }

    /// The children as wide as `widths` has them, those without a width of
    /// no size.
    fn as_wide(
        &mut self,
        trees: &mut [Tree],
        renderer: &Renderer,
        widths: &[Option<f32>],
        height: f32,
    ) -> Vec<layout::Node> {
        (self.buttons.iter_mut().zip(trees).zip(widths))
            .map(|((button, tree), width)| {
                let limits = match *width {
                    Some(width) => {
                        layout::Limits::new(Size::new(width, 0.0), Size::new(width, height))
                    }
                    None => layout::Limits::new(Size::ZERO, Size::ZERO),
                };
                button.as_widget_mut().layout(tree, renderer, &limits)
            })
            .collect()
    }

    /// The buttons in a column, each as wide as the room of `limits`, or as
    /// the widest of them where nothing bounds it.
    fn stacked(
        &mut self,
        trees: &mut [Tree],
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = limits.max();
        let needs = self.needs(trees, renderer, room.height);
        let width = if room.width.is_finite() {
            room.width
        } else {
            widest(&needs)
        };
        let widths: Vec<_> = needs.iter().map(|need| need.map(|_| width)).collect();
        let mut nodes = self.as_wide(trees, renderer, &widths, room.height);
        let cancel_gap = (self.rules.cancel_gap).filter(|_| needs.iter().flatten().count() > 2);
        let (mut top, mut is_first) = (0.0, true);
        for &at in &self.column {
            if widths.get(at).is_none_or(Option::is_none) {
                continue;
            }
            if let Some(node) = nodes.get_mut(at) {
                if !is_first {
                    top += match cancel_gap {
                        Some(gap) if self.cancel == Some(at) => gap,
                        _ => self.rules.stack_gap,
                    };
                }
                is_first = false;
                node.move_to_mut(Point::new(0.0, top));
                top += node.size().height;
            }
        }
        layout::Node::with_children(Size::new(width, top), nodes)
    }

    /// The buttons in equal shares of the room of `limits`, or of the room
    /// in which the widest of them has its own width where nothing bounds
    /// it: at least `min_shares`, [`Rules::gap`] apart, fewer buttons in
    /// the trailing ones; one that needs more than its share by [`shared`].
    /// Where `stacks`, and one is wider than its share, in a column.
    fn equal(
        &mut self,
        trees: &mut [Tree],
        renderer: &Renderer,
        limits: &layout::Limits,
        (min_shares, stacks): (u32, bool),
    ) -> layout::Node {
        let count = self.count();
        let shares = match usize::try_from(min_shares) {
            Ok(min_shares) => count.max(min_shares),
            Err(_) => count,
        };
        let empty = shares.saturating_sub(count) as f32;
        let shares = shares as f32;
        let gap = self.rules.gap;
        let gaps = gap * (shares - 1.0).max(0.0);
        let room = limits.max();
        let needs = self.needs(trees, renderer, room.height);
        let share = if room.width.is_finite() {
            let share = ((room.width - gaps) / shares).max(0.0);
            if stacks && widest(&needs) > share + ROUNDING {
                return self.stacked(trees, renderer, limits);
            }
            share
        } else {
            widest(&needs)
        };
        let widths = shared(&needs, share, empty);
        let mut nodes = self.as_wide(trees, renderer, &widths, room.height);
        let height = (nodes.iter()).fold(0.0, |high: f32, node| high.max(node.size().height));
        let row: f32 = (widths.iter().flatten()).map(|width| width + gap).sum();
        let mut x = shares * share + gaps + gap - row;
        for (node, width) in nodes.iter_mut().zip(&widths) {
            let down = (height - node.size().height) / 2.0;
            node.move_to_mut(Point::new(x, down));
            if let Some(width) = width {
                x += width + gap;
            }
        }
        layout::Node::with_children(Size::new(shares * share + gaps, height), nodes)
    }

    /// The children in the order Tab meets them where they are laid as
    /// `layout` has them: a column's from top to bottom, a row's from its
    /// leading end.
    fn order(&self, layout: Layout<'_>) -> Vec<usize> {
        let boxes: Vec<Rectangle> = layout.children().map(|child| child.bounds()).collect();
        let (mut bottom, mut is_first) = (0.0, true);
        let is_column = self.column.iter().filter_map(|at| boxes.get(*at)).all(|b| {
            let is_below = is_first || b.y >= bottom - ROUNDING;
            (bottom, is_first) = (b.y + b.height, false);
            is_below
        });
        if is_column {
            self.column.clone()
        } else {
            (0..self.buttons.len()).collect()
        }
    }

    /// The buttons in rows no wider than the room of `limits`, as
    /// [`Narrow`] says.
    fn rows(
        &mut self,
        trees: &mut [Tree],
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Size {
            width: room,
            height,
        } = limits.max();
        let widest = if self.narrow == Narrow::Shares {
            let count = self.buttons.len() as f32;
            let gaps = self.rules.gap * (count - 1.0);
            ((room - gaps) / count).floor().max(0.0)
        } else {
            room
        };
        let most = Size::new(widest, height);
        let within = |least: f32, most: Size| {
            let least = Size::new(least, 0.0);
            layout::Limits::with_compression(least, most, Size::new(true, true))
        };
        let mut rows: Vec<(Vec<layout::Node>, Size)> = vec![(Vec::new(), Size::ZERO)];
        for (button, tree) in self.buttons.iter_mut().zip(trees) {
            // A button cut to its share fills it, though its label with the
            // "…" is narrower.
            let least = if self.narrow == Narrow::Shares {
                let whole = Size::new(f32::INFINITY, height);
                let whole = (button.as_widget_mut()).layout(tree, renderer, &within(0.0, whole));
                whole.size().width.min(widest)
            } else {
                0.0
            };
            let node = (button.as_widget_mut()).layout(tree, renderer, &within(least, most));
            let size = node.size();
            // What only parts the buttons takes no room here.
            let is_first = |row: Size| row.width <= 0.0 || size.width <= 0.0;
            let is_over = |row: Size| {
                self.narrow != Narrow::Shares && row.width + self.rules.gap + size.width > room
            };
            if (rows.last()).is_some_and(|(_, row)| !is_first(*row) && is_over(*row)) {
                rows.push((Vec::new(), Size::ZERO));
            }
            let Some((nodes, row)) = rows.last_mut() else {
                continue;
            };
            let before = if is_first(*row) { 0.0 } else { self.rules.gap };
            nodes.push(node.move_to(Point::new(row.width + before, 0.0)));
            row.width += before + size.width;
            row.height = row.height.max(size.height);
        }
        let width = (rows.iter()).fold(0.0, |width: f32, (_, row)| width.max(row.width));
        let mut placed = Vec::with_capacity(self.buttons.len());
        let mut top = 0.0;
        for (i, (nodes, row)) in rows.into_iter().enumerate() {
            if i > 0 {
                top += self.rules.gap;
            }
            for node in nodes {
                let low = (row.height - node.size().height) / 2.0;
                placed.push(node.translate(Vector::new(width - row.width, top + low)));
            }
            top += row.height;
        }
        layout::Node::with_children(Size::new(width, top), placed)
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Footer<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<FooterFocus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(FooterFocus::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.buttons.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.buttons);
    }

    fn size(&self) -> Size<Length> {
        let shrink = Size::new(Length::Shrink, Length::Shrink);
        self.buttons.iter().fold(shrink, |size, button| {
            let own = button.as_widget().size_hint();
            Size::new(
                size.width.enclose(own.width),
                size.height.enclose(own.height),
            )
        })
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        if self.is_over() {
            return self.stacked(&mut tree.children, renderer, limits);
        }
        if let Narrow::Equal { min_shares, stacks } = self.narrow
            && self.count() > 0
        {
            return self.equal(&mut tree.children, renderer, limits, (min_shares, stacks));
        }
        // Without bounds while the dialog measures its own width.
        if self.narrow == Narrow::Shares && limits.max().width.is_finite() {
            return self.rows(&mut tree.children, renderer, limits);
        }
        let size = self.size();
        let mut row = |limits: &layout::Limits| {
            flex::resolve(
                flex::Axis::Horizontal,
                renderer,
                limits,
                size.width,
                size.height,
                Padding::ZERO,
                self.rules.gap,
                Alignment::Center,
                &mut self.buttons,
                &mut tree.children,
            )
        };
        let room = limits.max();
        let natural = layout::Limits::with_compression(
            Size::ZERO,
            Size::new(f32::INFINITY, room.height),
            Size::new(true, true),
        );
        if row(&natural).size().width <= room.width + ROUNDING {
            return row(limits);
        }
        if self.narrow == Narrow::Stacked {
            return self.stacked(&mut tree.children, renderer, limits);
        }
        self.rows(&mut tree.children, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if let Some(focus) = state_mut::<FooterFocus>(tree) {
            operation.custom(None, bounds, focus);
            if focus.focused {
                operation.focusable(None, bounds, focus);
            }
        }
        operation.container(None, bounds);
        let order = self.order(layout);
        operation.traverse(&mut |operation| {
            super::visit_in(
                order.iter().copied(),
                &mut self.buttons,
                &mut tree.children,
                layout,
                renderer,
                operation,
            );
        });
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
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && let Some(focus) = state_mut::<FooterFocus>(tree)
        {
            focus.focused = false;
        }
        for ((button, tree), layout) in
            (self.buttons.iter_mut().zip(&mut tree.children)).zip(layout.children())
        {
            button.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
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
        for ((button, tree), layout) in
            (self.buttons.iter().zip(&tree.children)).zip(layout.children())
        {
            button
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        (self.buttons.iter().zip(&tree.children))
            .zip(layout.children())
            .map(|((button, tree), layout)| {
                button
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        overlay::from_children(
            &mut self.buttons,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
