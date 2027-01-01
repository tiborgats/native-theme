//! [`CheckRow`]: a list's row with a check box before its text
//! (`list.item_check`; kde-more.md K822, K1007).

use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::widget::{Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Padding, Point, Rectangle, Shell, Size, Theme, Widget,
    mouse, renderer, svg, text, window,
};
use native_theme::{Direction, PartStated, ResolvedTheme, WidgetState};

use super::checkbox::{
    Checkbox, Checked, Control, IndicatorFades, ToggleLook, draw_indicator, fade_needs_window,
    toggle_look,
};
use super::list::{AW_ROW_PADDING, list_look};
use super::marked::TextLook;
use super::row::paint_list_row;
use super::rows::layers::{LayerFades, LayerMoves, ShownRow, frame_state, place_of, row_state};
use super::rows::{RowPaint, index_of, unfocused_flag};
use super::scroll::asked;
use super::text_field::{state_mut, state_of};
use super::text_line::TextLine;
use crate::Mapped;

/// A row of a list whose item can be checked: a check box before its text,
/// as a `QListView` draws a checkable item.
///
/// Where the theme states `list.item_check`'s size and its margin on the
/// row's leading side and before the text (kde-breeze, left to right), the
/// row is as wide as the room it is given and as high as `list.row`'s least
/// height, else its text's line and `list.row`'s padding above and below
/// (none where unstated), and at least as high as the box and the margins
/// above and below it where both are stated (kde-more.md K822: rows 26 high
/// with a box of 16). The box stands the leading margin from the row's
/// leading edge, centred across the row, the room it leaves above it cut
/// to a whole pixel in the row's own coordinates, so a row laid at a
/// fractional y has its box at one too; where the room is odd the odd
/// pixel goes below, which is not measured (K1007 read an even room, 26
/// less 16). The text
/// starts the margin before the text after the box (K822, K1007: the box at
/// x 7 on rows 5 to 20 of 26, the text at 32). The box is the check box's
/// indicator, `checkbox.indicator` at the row's check state: disabled where
/// the row is, hovered while the pointer is anywhere on an enabled row, and
/// in a selected row as in an unselected one (K1007). The row is drawn as
/// [`super::List`] draws its rows: `list.row` under `list.highlight` at its
/// state, selected ([`Self::selected`]), hovered or pressed, disabled, and,
/// unless the view holds the focus in an active window
/// ([`Self::view_focused`]), `UNFOCUSED_VIEW` (K1007: an unfocused or
/// inactive selection #c2e0f5); its text lettered `list.item_label` at that
/// state.
///
/// A click on an enabled row's box, pressed and released on it, toggles the
/// check ([`Self::on_toggle`]) and is no press of the row (K1007: it does
/// not select the row); a press elsewhere on an enabled row is the row's
/// ([`Self::on_press`]), the caller selecting it; on a disabled row
/// nothing.
///
/// Where the theme states no such place (right to left under kde-breeze,
/// which no probe read), the crate's [`Checkbox`] labelled by the row's
/// text in `checkbox.label`'s font, size and line, the nearest of its
/// widgets, as high as a [`super::List`]'s row (`list.row`'s least height
/// and padding): a click anywhere on it toggles it, and the selection is
/// not shown. Not drawn: a partly checked box; a whole
/// view disabled, whose ground and selection K1007 read apart from a
/// disabled row's, as a `CheckRow` is one row and has no view to disable
/// (a row is disabled by itself, [`Self::enabled`]).
pub struct CheckRow<'a, Message, Renderer> {
    row: Parts<'a, Message>,
    shape: Shape<'a, Message, Renderer>,
}

/// What a [`CheckRow`] shows and sends.
struct Parts<'a, Message> {
    label: String,
    checked: bool,
    selected: bool,
    view_focused: bool,
    enabled: bool,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    on_press: Option<Message>,
}

/// How a [`CheckRow`] is drawn: as a list's checkable row where the theme
/// places its box, else as a check box.
enum Shape<'a, Message, Renderer> {
    Row(Arc<CheckLook>),
    Own(Checkbox<'a, Message, Renderer>),
}

impl<'a, Message, Renderer> CheckRow<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    /// A row of `r` showing `label`, its box `checked`, not selected, in a
    /// view without the focus, enabled, toggling nothing until
    /// [`Self::on_toggle`] gives it a message.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the list's rows, their
    /// highlight or the check box in a form iced cannot draw.
    pub fn new(r: &ResolvedTheme, label: &str, checked: bool) -> Mapped<Self> {
        let shape = match CheckLook::of(r)? {
            Some(look) => Shape::Row(Arc::new(look)),
            None => {
                let label =
                    TextLine::new(r, &r.checkbox.label(WidgetState::NONE), label.to_owned());
                let check = if checked { Checked::On } else { Checked::Off };
                let row = r.list.row(WidgetState::NONE);
                Shape::Own(Checkbox::new(r, label, check)?.in_a_row(
                    row.min_size[1].filter(|h| h.is_finite()),
                    crate::padding_with(&row, 0.0, Padding::new(AW_ROW_PADDING)),
                ))
            }
        };
        Ok(Self {
            row: Parts {
                label: label.to_owned(),
                checked,
                selected: false,
                view_focused: false,
                enabled: true,
                on_toggle: None,
                on_press: None,
            },
            shape,
        })
    }
}

impl<'a, Message, Renderer> CheckRow<'a, Message, Renderer> {
    /// Whether the row is drawn selected; a disabled row never is (K275).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.row.selected = selected;
        self
    }

    /// Whether the view the row lies in holds the keyboard focus: the row
    /// is drawn `UNFOCUSED_VIEW` where it does not, or while its window is
    /// in the background.
    #[must_use]
    pub fn view_focused(mut self, focused: bool) -> Self {
        self.row.view_focused = focused;
        self
    }

    /// Whether the row takes the pointer: a disabled row is drawn so and
    /// does nothing.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.row.enabled = enabled;
        self
    }

    /// The message a click on the box sends, from the check it asks for.
    #[must_use]
    pub fn on_toggle(mut self, on_toggle: impl Fn(bool) -> Message + 'a) -> Self {
        self.row.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// The message a press on the row but its box sends.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.row.on_press = Some(message);
        self
    }
}

/// Where a checkable row's box lies (`list.item_check`, kde-more.md K822):
/// its size, its room from the row's leading edge and before the row's
/// text, and the least height of a row that holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    size: Size,
    leading: f32,
    before_text: f32,
    /// The box's height and its room above and below it, where both rooms
    /// are stated.
    high: Option<f32>,
}

impl Place {
    /// The place `list.item_check(NONE)` states under `r`; `None` where it
    /// states no size, or no room on the row's leading side or before its
    /// text.
    fn of(r: &ResolvedTheme) -> Option<Self> {
        let part = r.list.item_check(WidgetState::NONE);
        let length = |v: f32| (v.is_finite() && v >= 0.0).then_some(v);
        let side =
            |flag: PartStated, v: f32| part.stated.contains(flag).then(|| length(v)).flatten();
        let m = &part.margin;
        let (leading, trailing) = if r.context.direction == Direction::Rtl {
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
        let [width, height] = part.min_size.map(|v| v.and_then(length));
        let (width, height) = (width?, height?);
        let above = side(PartStated::MARGIN_TOP, m.top);
        let below = side(PartStated::MARGIN_BOTTOM, m.bottom);
        Some(Self {
            size: Size::new(width, height),
            leading: leading?,
            before_text: trailing?,
            high: above
                .zip(below)
                .map(|(above, below)| above + height + below),
        })
    }
}

/// What a [`CheckRow`] reads of the theme, once.
#[derive(Clone, Debug)]
struct CheckLook {
    place: Place,
    /// An enabled row's paint in [`super::list::row_states`]'s states.
    rows: Vec<RowPaint>,
    /// A disabled row's.
    disabled: Vec<RowPaint>,
    /// How an enabled row and a disabled one go from one state's look to the
    /// next's.
    moves: [LayerMoves; 2],
    /// [`super::rows::RowsLook::qt`].
    qt: bool,
    toggle: ToggleLook,
    text: TextLook,
    /// `list.row(NONE)`'s least height where stated.
    least: Option<f32>,
    /// `list.row(NONE)`'s padding, top, right, bottom, left, none where
    /// unstated.
    padding: [f32; 4],
    rtl: bool,
}

impl CheckLook {
    /// The look of a checkable row under `r`; `None` where the theme places
    /// no box ([`Place::of`]).
    fn of(r: &ResolvedTheme) -> Mapped<Option<Self>> {
        let Some(place) = Place::of(r) else {
            return Ok(None);
        };
        let row = r.list.row(WidgetState::NONE);
        let toggle = toggle_look(r, Control::Checkbox)?;
        fade_needs_window(&toggle)?;
        let (on, off) = (list_look(r, true)?, list_look(r, false)?);
        Ok(Some(Self {
            place,
            rows: on.rows,
            disabled: off.rows,
            moves: [on.moves, off.moves],
            qt: on.qt,
            toggle,
            text: TextLook::of(r, &r.list.item_label(WidgetState::NONE)),
            least: row.min_size[1].filter(|h| h.is_finite() && *h > 0.0),
            padding: crate::padding_of(&row).map(Option::unwrap_or_default),
            rtl: r.context.direction == Direction::Rtl,
        }))
    }

    /// The row's height for its text's `line`.
    fn height(&self, line: f32) -> f32 {
        let [top, _, bottom, _] = self.padding;
        let row = self.least.unwrap_or(line + top + bottom);
        row.max(self.place.high.unwrap_or(self.place.size.height))
    }

    /// Where the text starts from the row's leading edge.
    fn text_start(&self) -> f32 {
        self.place.leading + self.place.size.width + self.place.before_text
    }

    /// The box of the row laid at `bounds`: the leading margin from its
    /// leading edge, its top half the room the box leaves, cut to a whole
    /// pixel in the row's own coordinates (K1007: rows 5 to 20 of 26; an
    /// odd room not measured).
    fn box_at(&self, bounds: Rectangle) -> Rectangle {
        let size = self.place.size;
        let x = if self.rtl {
            bounds.x + bounds.width - self.place.leading - size.width
        } else {
            bounds.x + self.place.leading
        };
        let below = ((bounds.height - size.height) / 2.0).trunc().max(0.0);
        Rectangle {
            x,
            y: bounds.y + below,
            width: size.width,
            height: size.height,
        }
    }

    /// The x the text of `width` starts at in the row laid at `bounds`.
    fn text_x(&self, bounds: Rectangle, width: f32) -> f32 {
        if self.rtl {
            bounds.x + bounds.width - self.text_start() - width
        } else {
            bounds.x + self.text_start()
        }
    }
}

/// The state of the pointer on a row and of the window it lies in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct RowState {
    hovered: bool,
    /// A press of the left button went down on the box.
    box_pressed: bool,
    /// A press of the left button went down on the row but its box.
    row_pressed: bool,
    /// The window is in the background.
    window_inactive: bool,
}

/// What a row keeps in its tree: its state and its changes of look under
/// way.
#[derive(Debug, Default)]
struct Kept {
    row: RowState,
    fades: LayerFades,
}

/// The flags a row is drawn in: its view's index in
/// [`super::rows::VIEW`], the view lacking the focus where it does not
/// hold it or its window is in the background.
fn view_index(view_focused: bool, window_inactive: bool) -> usize {
    usize::from(!view_focused || window_inactive)
}

/// The pointer's index in the list's pointer states: pressed while a press
/// went down on the row and the pointer is on it, hovered, at rest.
fn pointer_index(state: &RowState, over: bool) -> usize {
    match (over, state.row_pressed || state.box_pressed) {
        (true, true) => 2,
        (true, false) => 1,
        (false, _) => 0,
    }
}

impl<Message> Parts<'_, Message> {
    /// The row's paint in `state` with the pointer `over` it or not.
    fn paint<'l>(&self, look: &'l CheckLook, state: &RowState, over: bool) -> Option<&'l RowPaint> {
        let rows = if self.enabled {
            &look.rows
        } else {
            &look.disabled
        };
        let selected = self.enabled && self.selected;
        let view = view_index(self.view_focused, state.window_inactive);
        rows.get(index_of(selected, pointer_index(state, over), view)?)
    }

    /// The state of [`Self::paint`], and how the row goes to it.
    fn shown<'l>(&self, look: &'l CheckLook, state: &RowState, over: bool) -> ShownRow<'l> {
        let [on, off] = &look.moves;
        let always = asked(self.enabled);
        let pointer = pointer_index(state, over);
        let row = row_state(self.enabled && self.selected, pointer, always, look.qt);
        ShownRow {
            index: 0,
            state: row | self.view_flag(state),
            focus: frame_state(row, always, None),
            moves: if self.enabled { on } else { off },
        }
    }

    /// The flag of the row's view.
    fn view_flag(&self, state: &RowState) -> WidgetState {
        unfocused_flag(view_index(self.view_focused, state.window_inactive) == 0)
    }

    /// The box's state: checked or not, disabled where the row is, else
    /// hovered while the pointer is `over` the row (K1007).
    fn box_state(&self, over: bool) -> WidgetState {
        let mut state = if self.checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
        if !self.enabled {
            state |= WidgetState::DISABLED;
        } else if over {
            state |= WidgetState::HOVER;
        }
        state
    }
}

/// A [`CheckRow`] drawn as a list's checkable row.
struct Drawn<'a, Message> {
    row: Parts<'a, Message>,
    look: Arc<CheckLook>,
}

impl<'a, Message, Renderer> From<CheckRow<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer + 'a,
{
    fn from(CheckRow { row, shape }: CheckRow<'a, Message, Renderer>) -> Self {
        match shape {
            Shape::Own(checkbox) => {
                let on_toggle = row.on_toggle.filter(|_| row.enabled);
                Element::from(checkbox.on_toggle_maybe(on_toggle))
            }
            Shape::Row(look) => Element::new(Drawn { row, look }),
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Drawn<'_, Message>
where
    Message: Clone,
    Renderer: text::Renderer<Font = iced_core::Font> + svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = &*self.look;
        let size = look.text.size(renderer);
        let line = look.text.line(size);
        let width = look.text.width(renderer, &self.row.label);
        let [_, right, _, left] = look.padding;
        let end = if look.rtl { left } else { right };
        let natural = Size::new(look.text_start() + width + end, look.height(line));
        layout::Node::new(limits.resolve(Length::Fill, Length::Shrink, natural))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let on_box = cursor.is_over(self.look.box_at(bounds));
        let over = cursor.is_over(bounds);
        let Some(Kept { row: state, fades }) = state_mut::<Kept>(tree) else {
            return;
        };
        let before = *state;
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Mouse(mouse::Event::CursorLeft) => {
                state.hovered = over;
            }
            Event::Window(window::Event::Focused) => state.window_inactive = false,
            Event::Window(window::Event::Unfocused) => state.window_inactive = true,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if over && self.row.enabled =>
            {
                if on_box {
                    state.box_pressed = true;
                } else {
                    state.row_pressed = true;
                    if let Some(message) = &self.row.on_press {
                        shell.publish(message.clone());
                    }
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.box_pressed
                    && on_box
                    && self.row.enabled
                    && let Some(on_toggle) = &self.row.on_toggle
                {
                    shell.publish(on_toggle(!self.row.checked));
                    shell.capture_event();
                }
                state.box_pressed = false;
                state.row_pressed = false;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let shown = self.row.shown(&self.look, state, over);
                if fades.frame(self.row.view_flag(state), &[shown], *now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        if *state != before {
            shell.request_redraw();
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
        if self.row.enabled && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let look = &*self.look;
        let Some(Kept { row: state, fades }) = state_of::<Kept>(tree) else {
            return;
        };
        let over = cursor.is_over(bounds);
        let row = &self.row;
        let paint = row.paint(look, state, over);
        let way = fades.way(
            row.shown(look, state, over),
            |state| {
                let off = state.contains(WidgetState::DISABLED);
                let rows = if off { &look.disabled } else { &look.rows };
                rows.get(place_of(state)?)
            },
            |_| None,
        );
        // The row stands in no frame of the crate's: its highlight is
        // fitted to none, and none is dimmed with its label.
        if let Some(paint) = paint {
            let (under, highlight) = way.parts(paint);
            if let Some(under) = under {
                under.paint(renderer, bounds, *viewport, bounds, 0.0);
            }
            paint_list_row(renderer, bounds, *viewport, bounds, 0.0, (highlight, None));
            paint.look.paint_bar(renderer, bounds, look.rtl);
        }
        let color = paint.map_or(style.text_color, |paint| {
            paint.label(style.text_color, true)
        });
        let toggle = &look.toggle;
        draw_indicator(
            renderer,
            look.box_at(bounds),
            (toggle, Control::Checkbox),
            (row.box_state(over), &IndicatorFades::default()),
            |state| toggle.faded_at(state, None),
            color,
            viewport,
        );
        let width = look.text.width(renderer, &self.row.label);
        let at = Point::new(look.text_x(bounds, width), bounds.center_y());
        look.text.draw(renderer, &self.row.label, at, color, clip);
    }
}

#[cfg(test)]
mod tests;
