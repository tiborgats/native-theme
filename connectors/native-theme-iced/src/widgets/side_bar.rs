//! [`SideBar`]: the platform's side bar, a panel of rows of which one is
//! chosen, and [`ListRow`], one row of it.

use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::svg;
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme,
    keyboard, mouse, renderer, touch, window,
};
use iced_widget::button::DEFAULT_PADDING;
use native_theme::{Direction, IconStated, PartStated, ResolvedTheme, WidgetState};

use super::button::{Icon, IconPaint};
use super::row::{RowLook, paint_row};
use super::text_field::{state_mut, state_of};
use crate::focus_ring::{Focus, RingLook, key_or_pointer};
use crate::paint::{Look, paint_part};
use crate::{Mapped, RingHomes, part_ring_look, text_color_of, to_color};

/// The pointer's states a row is read in: at rest, hovered, pressed.
const POINTER: [WidgetState; 3] = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];

/// The view's states a row is read in: the side bar holding the focus,
/// and lacking it.
const VIEW: [WidgetState; 2] = [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW];

/// How many states a row is read in: unselected and selected, each in
/// every pointer's and view's state.
pub(crate) const STATES: usize = 2 * POINTER.len() * VIEW.len();

/// The states a row is read in, in the order of [`SideBarLook::rows`],
/// each with its flags and a name for the contract's rows.
pub(crate) fn row_states() -> Vec<(WidgetState, String)> {
    let mut states = Vec::with_capacity(STATES);
    for (selected, chosen) in [
        (WidgetState::NONE, "unselected"),
        (WidgetState::SELECTED, "selected"),
    ] {
        for (pointer, at) in POINTER.iter().zip(["rest", "hovered", "pressed"]) {
            for (view, held) in VIEW.iter().zip(["", ", unfocused view"]) {
                states.push((selected | *pointer | *view, format!("{chosen}, {at}{held}")));
            }
        }
    }
    states
}

/// The index in [`SideBarLook::rows`] of a row selected or not, in the
/// pointer's state `pointer` and the view's `view`, each an index into its
/// table.
fn index_of(selected: bool, pointer: usize, view: usize) -> Option<usize> {
    usize::from(selected)
        .checked_mul(POINTER.len())?
        .checked_add(pointer)?
        .checked_mul(VIEW.len())?
        .checked_add(view)
}

/// What a row draws in one state: its highlight and label colour
/// ([`RowLook`]), and its icon's paint.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RowState {
    pub(crate) look: RowLook,
    pub(crate) icon: IconPaint,
}

/// What a [`SideBar`] reads of the theme, once ([`side_bar_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SideBarLook {
    /// `sidebar.container`, without the focus and with it.
    pub(crate) panel: [Look; 2],
    /// The rows' room inside the panel, top, right, bottom, left: the
    /// panel's line on each side plus its padding where stated.
    pub(crate) inset: [f32; 4],
    /// The corner radius of the panel's inside, which a row's highlight
    /// meets.
    pub(crate) inner_radius: f32,
    /// Each row state of [`row_states`].
    pub(crate) rows: Vec<RowState>,
    /// `sidebar.item`'s margin, on each side it states one.
    pub(crate) margin: Padding,
    /// `sidebar.item`'s padding, iced's button padding on a side it
    /// leaves unstated.
    pub(crate) padding: Padding,
    /// `sidebar.item_icon(NONE)`'s size, where stated.
    pub(crate) icon_size: Option<f32>,
    /// `sidebar.icon_inset`, where stated.
    pub(crate) icon_inset: Option<f32>,
    /// `sidebar.icon_text_gap`, none where unstated.
    pub(crate) icon_gap: f32,
    /// `sidebar.icon_room`, none where unstated.
    pub(crate) icon_room: f32,
    /// `sidebar.item_gap`, none where unstated.
    pub(crate) gap: f32,
    /// `sidebar.width`, where stated.
    pub(crate) width: Option<f32>,
    /// A section header's colour: `sidebar.section_header(NONE)`'s where
    /// stated, else `sidebar.item_label(NONE)`'s.
    pub(crate) header: Option<Color>,
    /// The ring round the panel for a focus a pointer gave and one a key
    /// gave.
    pub(crate) ring: (Option<RingLook>, Option<RingLook>),
    /// The context's direction is right to left: the rows are mirrored.
    pub(crate) rtl: bool,
}

/// The [`SideBarLook`] of `r`.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states the panel, a row or the
/// panel's focus in a form iced cannot draw.
pub(crate) fn side_bar_look(r: &ResolvedTheme) -> Mapped<SideBarLook> {
    let s = &r.sidebar;
    let panel = [
        Look::of(
            &s.container(WidgetState::NONE),
            "sidebar.container(NONE)",
            None,
        )?,
        Look::of(
            &s.container(WidgetState::FOCUSED),
            "sidebar.container(FOCUSED)",
            None,
        )?,
    ];
    let rest = s.container(WidgetState::NONE);
    let lines = panel[0].line_sides();
    let mut inset = lines;
    for (side, pad) in inset.iter_mut().zip(crate::padding_of(&rest)) {
        *side += pad.unwrap_or_default();
    }
    let [line_top, _, _, line_left] = lines;
    let [radius, _, _, _] = panel[0].radii();
    let inner_radius = (radius - line_top.max(line_left)).max(0.0);
    let rows = row_states()
        .into_iter()
        .map(|(flags, _)| {
            let icon = s.item_icon(flags);
            Ok(RowState {
                look: RowLook::of(
                    &s.item(flags),
                    "sidebar.item(..)",
                    Some(&s.item_label(flags)),
                )?,
                icon: IconPaint {
                    color: icon
                        .stated
                        .contains(IconStated::COLOR)
                        .then(|| to_color(icon.color)),
                    opacity: icon
                        .stated
                        .contains(IconStated::OPACITY)
                        .then_some(icon.opacity),
                },
            })
        })
        .collect::<Mapped<Vec<_>>>()?;
    let item = s.item(WidgetState::NONE);
    let side = |bit: PartStated, v: f32| if item.stated.contains(bit) { v } else { 0.0 };
    let m = &item.margin;
    let margin = Padding {
        top: side(PartStated::MARGIN_TOP, m.top),
        right: side(PartStated::MARGIN_RIGHT, m.right),
        bottom: side(PartStated::MARGIN_BOTTOM, m.bottom),
        left: side(PartStated::MARGIN_LEFT, m.left),
    };
    let icon = s.item_icon(WidgetState::NONE);
    let header = s.section_header(WidgetState::NONE);
    let ring =
        |flags: WidgetState| part_ring_look(r, &s.container(flags), RingHomes::SIDEBAR, radius);
    Ok(SideBarLook {
        panel,
        inset,
        inner_radius,
        rows,
        margin,
        padding: crate::padding_with(&item, 0.0, DEFAULT_PADDING),
        icon_size: icon.stated.contains(IconStated::SIZE).then_some(icon.size),
        icon_inset: s.icon_inset,
        icon_gap: s.icon_text_gap.unwrap_or_default(),
        icon_room: s.icon_room.unwrap_or_default(),
        gap: s.item_gap.unwrap_or_default(),
        width: s.width,
        header: text_color_of(&header).or_else(|| text_color_of(&s.item_label(WidgetState::NONE))),
        ring: (
            ring(WidgetState::FOCUSED)?,
            ring(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE)?,
        ),
        rtl: r.context.direction == Direction::Rtl,
    })
}

/// One row of a list or a side bar: a label, the caller's element, and an
/// optional icon before it.
pub struct ListRow<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    icon: Option<Icon>,
}

impl<'a, Message, Renderer> ListRow<'a, Message, Renderer> {
    /// A row of `label`, with no icon.
    pub fn new(label: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    /// The row with `icon` before its label: in the row's icon colour, the
    /// label's where the theme states none, for [`Icon::in_text_color`];
    /// in its own colours for [`Icon::in_own_colors`].
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl<'a, Message, Renderer> From<Element<'a, Message, Theme, Renderer>>
    for ListRow<'a, Message, Renderer>
{
    fn from(label: Element<'a, Message, Theme, Renderer>) -> Self {
        Self::new(label)
    }
}

/// The platform's side bar: a panel of rows, the one at `selected` chosen
/// (none where it is past the last), with section headers between them.
///
/// The panel is `sidebar.container`, read `FOCUSED` while it holds the
/// focus (a KDE side bar's single line on the edge towards the content,
/// mirrored from right to left by the preset). Each row is
/// `sidebar.item` in its state, selected, hovered and pressed together, so
/// the theme's rules decide, read `UNFOCUSED_VIEW` while the side bar lacks
/// the focus, as a list's rows are; its highlight inset by the item's
/// margin and drawn by the crate's row painter; its label in
/// `sidebar.item_label`'s colour. A row's content lies inside the item's
/// margin and padding (iced's button padding on a side it leaves
/// unstated); an icon at `sidebar.icon_inset` from the margin where stated
/// (else at the padding), `sidebar.item_icon`'s size where stated (else
/// the svg's own), the label `sidebar.icon_text_gap` after it; the row as
/// high as the higher of its label and icon, plus `sidebar.icon_room` for
/// a row with an icon, its padding and margin; rows `sidebar.item_gap`
/// apart; all mirrored from right to left. The rows start at the panel's
/// inside, its line and its padding where stated; rows past its end are
/// cut, with no scrolling.
///
/// The width is `width()` where set, else `sidebar.width` where the theme
/// states one, else the widest row's; the height fills its room, as
/// `iced_aw`'s side bar does.
///
/// A press on a row chooses it and gives the side bar the focus, as an
/// item view takes it; while it holds the focus Up, Down, Home and End
/// choose the row above, below, the first and the last, on every press,
/// repeats too. The focus shows as the panel's focused look and as
/// `sidebar.container(FOCUSED)`'s ring round the panel where the theme
/// states one, else the theme's `focus_ring` (none on KDE, whose item views
/// draw none).
///
/// A section header is the caller's element, laid like a row without an
/// icon, in `sidebar.section_header(NONE)`'s colour where the theme states
/// one, else `sidebar.item_label(NONE)`'s; it takes no pointer and no
/// selection.
pub struct SideBar<'a, Message, Renderer> {
    rows: Vec<ListRow<'a, Message, Renderer>>,
    headers: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,
    selected: usize,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
    width: Length,
    id: Option<widget::Id>,
    look: Arc<SideBarLook>,
}

impl<'a, Message, Renderer> SideBar<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + 'a,
{
    /// The side bar of the theme `r` showing `rows`, the one at `selected`
    /// chosen; `on_select` makes the message that chooses a row.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the panel, a row or the
    /// panel's focus in a form iced cannot draw.
    pub fn new<R>(
        r: &ResolvedTheme,
        rows: impl IntoIterator<Item = R>,
        selected: usize,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Mapped<Self>
    where
        R: Into<ListRow<'a, Message, Renderer>>,
    {
        let look = side_bar_look(r)?;
        Ok(Self {
            rows: rows.into_iter().map(Into::into).collect(),
            headers: Vec::new(),
            selected,
            on_select: Box::new(on_select),
            width: look.width.map_or(Length::Shrink, Length::Fixed),
            id: None,
            look: Arc::new(look),
        })
    }

    /// A section header `header` before the row at `before_row`; after the
    /// last row where it is past the last.
    #[must_use]
    pub fn section(
        mut self,
        before_row: usize,
        header: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        self.headers.push((before_row, header.into()));
        self.headers.sort_by_key(|(before, _)| *before);
        self
    }

    /// The side bar's width, in place of the theme's.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The side bar's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// The side bar's own state: its focus, the row the pointer holds pressed,
/// and what was shown at the last redraw.
struct State {
    focus: Focus,
    pressed: Option<usize>,
    shown: Option<Shown>,
}

/// What a redraw showed: the row hovered, the row pressed, the focus.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    hovered: Option<usize>,
    pressed: Option<usize>,
    focus: Focus,
}

impl<Message, Renderer> SideBar<'_, Message, Renderer> {
    /// The rows' room: the panel `bounds` inside its line and padding.
    fn inside(&self, bounds: Rectangle) -> Rectangle {
        let [top, right, bottom, left] = self.look.inset;
        Rectangle {
            x: bounds.x + left,
            y: bounds.y + top,
            width: (bounds.width - left - right).max(0.0),
            height: (bounds.height - top - bottom).max(0.0),
        }
    }

    /// The row under `cursor` that the panel shows.
    fn row_at(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        if !cursor.is_over(self.inside(layout.bounds())) {
            return None;
        }
        layout
            .children()
            .take(self.rows.len())
            .position(|row| cursor.is_over(row.bounds()))
    }

    /// The row `key` chooses from the selected one: the one above, below,
    /// the first or the last; the first for Up and Down where none is
    /// chosen.
    fn target(&self, key: keyboard::key::Named) -> Option<usize> {
        use keyboard::key::Named;
        let last = self.rows.len().checked_sub(1)?;
        let chosen = (self.selected <= last).then_some(self.selected);
        match (key, chosen) {
            (Named::Home, _) | (Named::ArrowUp | Named::ArrowDown, None) => Some(0),
            (Named::End, _) => Some(last),
            (Named::ArrowUp, Some(at)) => Some(at.saturating_sub(1)),
            (Named::ArrowDown, Some(at)) => Some(at.saturating_add(1).min(last)),
            _ => None,
        }
    }

    /// The state of row `i` in `state`, with the pointer over row `hovered`.
    fn row_state(&self, state: &State, i: usize, hovered: Option<usize>) -> Option<&RowState> {
        let pointer = if state.pressed == Some(i) && hovered == Some(i) {
            2
        } else if hovered == Some(i) && state.pressed.is_none() {
            1
        } else {
            0
        };
        let view = usize::from(!(state.focus.field && state.focus.window));
        self.look
            .rows
            .get(index_of(i == self.selected, pointer, view)?)
    }
}

impl<Message, Renderer> iced_core::Widget<Message, Theme, Renderer>
    for SideBar<'_, Message, Renderer>
where
    Renderer: svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            pressed: None,
            shown: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.rows
            .iter()
            .map(|row| &row.label)
            .chain(self.headers.iter().map(|(_, header)| header))
            .map(Tree::new)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&Element<'_, Message, Theme, Renderer>> = self
            .rows
            .iter()
            .map(|row| &row.label)
            .chain(self.headers.iter().map(|(_, header)| header))
            .collect();
        tree.diff_children(&children);
        let count = self.rows.len();
        if let Some(state) = state_mut::<State>(tree) {
            state.pressed = state.pressed.filter(|i| *i < count);
            state.shown = None;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fill)
    }

    /// One node per row, the label's node inside it and the icon's after
    /// it, then one per section header, the header's node inside it.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = Arc::clone(&self.look);
        let (m, p) = (look.margin, look.padding);
        let [top, right, bottom, left] = look.inset;
        let limits = limits.width(self.width).height(Length::Fill);
        let room = (limits.max().width - left - right).max(0.0);
        let icon_x = |icon: bool| match (icon, look.icon_inset) {
            (true, Some(inset)) => m.left + inset,
            _ => m.left + p.left,
        };
        let count = self.rows.len();
        let split = count.min(tree.children.len());
        let (row_trees, header_trees) = tree.children.split_at_mut(split);
        let mut rows: Vec<(layout::Node, Option<Size>)> = Vec::with_capacity(count);
        for (row, child) in self.rows.iter_mut().zip(row_trees.iter_mut()) {
            let icon = row.icon.as_ref().map(|icon| match look.icon_size {
                Some(size) => Size::new(size, size),
                None => {
                    let own = renderer.measure_svg(&icon.handle);
                    Size::new(own.width as f32, own.height as f32)
                }
            });
            let before = match icon {
                Some(size) => icon_x(true) + size.width + look.icon_gap,
                None => icon_x(false),
            };
            let label_room = (room - before - p.right - m.right).max(0.0);
            let inner = layout::Limits::new(Size::ZERO, Size::new(label_room, f32::INFINITY));
            rows.push((
                row.label.as_widget_mut().layout(child, renderer, &inner),
                icon,
            ));
        }
        let header_room = (room - m.x() - p.x()).max(0.0);
        let headers: Vec<layout::Node> = self
            .headers
            .iter_mut()
            .zip(header_trees.iter_mut())
            .map(|((_, header), child)| {
                header.as_widget_mut().layout(
                    child,
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(header_room, f32::INFINITY)),
                )
            })
            .collect();
        let natural_row = rows
            .iter()
            .map(|(label, icon)| {
                let before = match icon {
                    Some(size) => icon_x(true) + size.width + look.icon_gap,
                    None => icon_x(false),
                };
                before + label.size().width + p.right + m.right
            })
            .chain(headers.iter().map(|h| h.size().width + m.x() + p.x()))
            .fold(0.0, f32::max);
        let natural = Size::new(left + natural_row + right, top + bottom);
        let size = limits.resolve(self.width, Length::Fill, natural);
        let width = (size.width - left - right).max(0.0);
        let mirrored = |x: f32, w: f32| if look.rtl { width - x - w } else { x };
        let mut y = top;
        let place = |node: layout::Node, y: &mut f32| {
            let inner = node.size();
            let height = inner.height + m.y() + p.y();
            let x = mirrored(m.left + p.left, inner.width);
            let placed = layout::Node::with_children(
                Size::new(width, height),
                vec![node.move_to(Point::new(x, m.top + p.top))],
            )
            .move_to(Point::new(left, *y));
            *y += height + look.gap;
            placed
        };
        let mut headers = headers
            .into_iter()
            .zip(self.headers.iter().map(|(before, _)| *before))
            .peekable();
        let mut row_nodes: Vec<layout::Node> = Vec::with_capacity(count);
        let mut header_nodes: Vec<layout::Node> = Vec::with_capacity(self.headers.len());
        for (i, (label, icon)) in rows.into_iter().enumerate() {
            while let Some((node, _)) = headers.next_if(|(_, before)| *before <= i) {
                header_nodes.push(place(node, &mut y));
            }
            let text = label.size();
            let content = icon.map_or(text.height, |icon| {
                text.height.max(icon.height) + look.icon_room
            });
            let height = content + m.y() + p.y();
            let middle = m.top + p.top + content / 2.0;
            let text_x = match icon {
                Some(size) => icon_x(true) + size.width + look.icon_gap,
                None => icon_x(false),
            };
            let mut children = vec![label.move_to(Point::new(
                mirrored(text_x, text.width),
                middle - text.height / 2.0,
            ))];
            if let Some(size) = icon {
                children.push(layout::Node::new(size).move_to(Point::new(
                    mirrored(icon_x(true), size.width),
                    middle - size.height / 2.0,
                )));
            }
            row_nodes.push(
                layout::Node::with_children(Size::new(width, height), children)
                    .move_to(Point::new(left, y)),
            );
            y += height + look.gap;
        }
        for (node, _) in headers {
            header_nodes.push(place(node, &mut y));
        }
        row_nodes.extend(header_nodes);
        layout::Node::with_children(size, row_nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(state) = state_mut::<State>(tree) {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }
        operation.container(self.id.as_ref(), layout.bounds());
        operation.traverse(&mut |operation| {
            let elements = self
                .rows
                .iter_mut()
                .map(|row| &mut row.label)
                .chain(self.headers.iter_mut().map(|(_, header)| header));
            for ((element, child), node) in elements
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
                if let Some(content) = node.children().next() {
                    element
                        .as_widget_mut()
                        .operate(child, content, renderer, operation);
                }
            }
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
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        if let Some(key) = key_or_pointer(event) {
            state.focus.key_last = key;
        }
        match event {
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => state.focus.window = false,
            _ => {}
        }
        let elements = self
            .rows
            .iter_mut()
            .map(|row| &mut row.label)
            .chain(self.headers.iter_mut().map(|(_, header)| header));
        for ((element, child), node) in elements
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            if let Some(content) = node.children().next() {
                element.as_widget_mut().update(
                    child, event, content, cursor, renderer, clipboard, shell, viewport,
                );
            }
        }
        let hit = self.row_at(layout, cursor);
        let over = cursor.is_over(layout.bounds());
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && !over
        {
            state.focus.unfocus();
        }
        if !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if over =>
                {
                    state.focus.focus();
                    if let Some(i) = hit {
                        state.pressed = Some(i);
                        if i != self.selected {
                            shell.publish((self.on_select)(i));
                        }
                    }
                    shell.capture_event();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(
                    touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
                ) => {
                    if state.pressed.take().is_some() {
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key:
                        keyboard::Key::Named(
                            named @ (keyboard::key::Named::ArrowUp
                            | keyboard::key::Named::ArrowDown
                            | keyboard::key::Named::Home
                            | keyboard::key::Named::End),
                        ),
                    ..
                }) if state.focus.field && state.focus.window => {
                    if let Some(next) = self.target(*named).filter(|next| *next != self.selected) {
                        shell.publish((self.on_select)(next));
                    }
                    shell.capture_event();
                }
                _ => {}
            }
        }
        let shown = Shown {
            hovered: hit,
            pressed: state.pressed,
            focus: state.focus,
        };
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            state.shown = Some(shown);
        } else if state.focus != before || state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
    }

    /// The panel; the rows, each its highlight, icon and label, and the
    /// section headers, cut by the panel's inside; the ring round the
    /// panel.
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
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let look = &*self.look;
        let bounds = layout.bounds();
        let focused = state.focus.field && state.focus.window;
        let [rest, held] = &look.panel;
        paint_part(renderer, bounds, if focused { held } else { rest });
        let inside = self.inside(bounds);
        let hovered = self.row_at(layout, cursor);
        if let Some(clip) = inside.intersection(viewport) {
            renderer.with_layer(clip, |renderer| {
                let mut nodes = layout.children();
                let mut children = tree.children.iter();
                for (i, row) in self.rows.iter().enumerate() {
                    let (Some(node), Some(child)) = (nodes.next(), children.next()) else {
                        break;
                    };
                    let Some(paint) = self.row_state(state, i, hovered) else {
                        continue;
                    };
                    let bounds = node.bounds();
                    if bounds.intersection(&clip).is_none() {
                        continue;
                    }
                    paint_row(
                        renderer,
                        bounds,
                        clip,
                        inside,
                        look.inner_radius,
                        &paint.look,
                    );
                    let color = paint.look.text().unwrap_or(style.text_color);
                    let mut parts = node.children();
                    if let Some(label) = parts.next() {
                        row.label.as_widget().draw(
                            child,
                            renderer,
                            theme,
                            &renderer::Style { text_color: color },
                            label,
                            cursor,
                            &clip,
                        );
                    }
                    if let (Some(icon), Some(at)) = (&row.icon, parts.next()) {
                        let ink = IconPaint {
                            color: if icon.own_colors {
                                None
                            } else {
                                Some(paint.icon.color.unwrap_or(color))
                            },
                            opacity: paint.icon.opacity,
                        };
                        let at = at.bounds();
                        renderer.draw_svg(ink.svg(&icon.handle), at, at);
                    }
                }
                let header_style = renderer::Style {
                    text_color: look.header.unwrap_or(style.text_color),
                };
                for ((_, header), (node, child)) in self.headers.iter().zip(nodes.zip(children)) {
                    if let Some(content) = node.children().next() {
                        header.as_widget().draw(
                            child,
                            renderer,
                            theme,
                            &header_style,
                            content,
                            cursor,
                            &clip,
                        );
                    }
                }
            });
        }
        let (pointer, key) = look.ring;
        if let Some(ring) = state.focus.shown(pointer, key) {
            let quads: Vec<_> = [ring.quad(bounds), ring.inner_quad(bounds)]
                .into_iter()
                .flatten()
                .collect();
            renderer.with_layer(*viewport, |renderer| {
                for (quad, background) in quads {
                    renderer.fill_quad(quad, background);
                }
            });
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.row_at(layout, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Message, Renderer> From<SideBar<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + 'a,
{
    fn from(bar: SideBar<'a, Message, Renderer>) -> Self {
        Element::new(bar)
    }
}

#[cfg(test)]
mod tests;
