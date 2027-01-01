//! [`Tooltip`]: a text in the theme's tooltip, shown and hidden by the
//! theme's times (spec I15, kde-more.md K82, K97, K98).

use std::cell::Cell;
use std::time::Duration;

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::text;
use iced_core::time::Instant;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Pixels, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, keyboard, mouse, overlay, touch, window,
};
use iced_widget::container;
use iced_widget::tooltip::Position;
use native_theme::{ResolvedTheme, TooltipCharTime, TooltipDismissal, TooltipReshowFrom};

use super::appear::{Appear, Comings, overlay_index};
use super::drop_down::moved;
use super::text_field::{state_mut, state_of};
use super::text_line::{TextLine, TextLines};
use crate::Mapped;
use crate::mapping::padding_inside;
use crate::opacity::{ink, with_opacity};
use crate::paint::part_box;

#[cfg(test)]
mod tests;

thread_local! {
    /// What the tooltips of the application know of each other: iced's
    /// interface runs on one thread.
    static SHOWINGS: Cell<Showings> = const { Cell::new(Showings::NONE) };
    /// Whether the pointer was on a control with a tooltip at the event
    /// that goes through the widgets now: such a control inside another
    /// keeps the pointer from the outer one's tooltip.
    static IS_CLAIMED: Cell<bool> = const { Cell::new(false) };
}

/// The tooltips shown so far.
#[derive(Clone, Copy)]
struct Showings {
    /// When the last one was shown; none after a press, a key, the wheel or
    /// the window's loss of the focus, as the two below.
    last: Option<Instant>,
    /// When it was hidden, where it is.
    closed: Option<Instant>,
    /// The number of the one that stands.
    standing: Option<u64>,
    /// How many there were, which numbers them: the last is the only one
    /// drawn, so one before it goes without fading (K97).
    count: u64,
}

impl Showings {
    const NONE: Self = Self {
        last: None,
        closed: None,
        standing: None,
        count: 0,
    };

    /// Counts a tooltip shown at `now` and gives its number.
    fn show(now: Instant) -> u64 {
        let count = SHOWINGS.get().count.wrapping_add(1);
        SHOWINGS.set(Self {
            last: Some(now),
            closed: None,
            standing: Some(count),
            count,
        });
        count
    }

    /// The tooltip numbered `number` is hidden at `now`.
    fn close(number: u64, now: Instant) {
        let showings = SHOWINGS.get();
        if showings.standing == Some(number) {
            SHOWINGS.set(Self {
                closed: Some(now),
                standing: None,
                ..showings
            });
        }
    }

    /// The next tooltip waits its whole delay again.
    fn forget() {
        SHOWINGS.set(Self {
            last: None,
            closed: None,
            standing: None,
            ..SHOWINGS.get()
        });
    }

    /// Whether the tooltip numbered `number` went for another's sake.
    fn is_replaced(number: u64) -> bool {
        SHOWINGS.get().count != number
    }
}

/// The times of the theme's tooltips, each at once where the theme states
/// none but `hide`, which then never comes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Times {
    /// `timings.tooltip_show_ms`.
    show: Duration,
    /// `timings.tooltip_reshow_ms` and `tooltip_reshow_delay_ms`, where the
    /// theme states both.
    reshow: Option<(Duration, Duration)>,
    /// `timings.tooltip_reshow_from` `Closed`: the first of them counts from
    /// the last tooltip's hiding, not its showing.
    from_closing: bool,
    /// `timings.tooltip_linger_ms`.
    linger: Duration,
    /// `timings.tooltip_hide_ms`, longer by `tooltip_hide_per_char` for a
    /// long text.
    hide: Option<Duration>,
}

impl Times {
    /// The times of a tooltip reading `tip`.
    fn of(r: &ResolvedTheme, tip: &str) -> Self {
        let t = &r.timings;
        let ms = |ms: u32| Duration::from_millis(u64::from(ms));
        let longer = |per: TooltipCharTime| {
            let units = u32::try_from(tip.encode_utf16().count()).unwrap_or(u32::MAX);
            ms(per.ms).saturating_mul(units.saturating_sub(per.after_chars))
        };
        Self {
            show: t.tooltip_show_ms.map(ms).unwrap_or_default(),
            reshow: t
                .tooltip_reshow_ms
                .map(ms)
                .zip(t.tooltip_reshow_delay_ms.map(ms)),
            from_closing: t.tooltip_reshow_from == Some(TooltipReshowFrom::Closed),
            linger: t.tooltip_linger_ms.map(ms).unwrap_or_default(),
            hide: t.tooltip_hide_ms.map(|hide| {
                ms(hide).saturating_add(t.tooltip_hide_per_char.map(longer).unwrap_or_default())
            }),
        }
    }

    /// Whether a tooltip at `now` comes within the window of the last, which
    /// has not begun while that one stands where it counts from its hiding.
    fn within(&self, now: Instant) -> bool {
        let showings = SHOWINGS.get();
        if self.from_closing && self.reshow.is_some() && showings.standing.is_some() {
            return true;
        }
        let from = if self.from_closing {
            showings.closed
        } else {
            showings.last
        };
        match (self.reshow, from) {
            (Some((window, _)), Some(last)) => now.saturating_duration_since(last) < window,
            _ => false,
        }
    }

    /// The wait of a tooltip whose control the pointer reaches at `now`.
    fn waiting(&self, now: Instant) -> Phase {
        let delay = match self.reshow {
            Some((_, delay)) if self.within(now) => delay,
            _ => self.show,
        };
        Phase::Waiting {
            until: after(now, delay),
        }
    }
}

/// `time` after `from`; `None` past the clock's end, which never comes.
fn after(from: Instant, time: Duration) -> Option<Instant> {
    from.checked_add(time)
}

/// Where a tooltip is on its way. Every time is a frame's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// The pointer is elsewhere and the tip is gone or going.
    #[default]
    Away,
    /// The pointer rests on the control.
    Waiting {
        /// When the tip shows.
        until: Option<Instant>,
    },
    /// The tip stands.
    Shown {
        since: Instant,
        /// When the pointer left the control, where it did.
        left: Option<Instant>,
    },
    /// The tip was hidden, or kept from showing, with the pointer on the
    /// control: it waits until the pointer has left.
    Spent,
}

/// A tooltip's state in the widget's tree.
#[derive(Debug, Default)]
struct State {
    phase: Phase,
    /// The number in [`Showings`] of the tip last shown, which may be fading
    /// out.
    number: u64,
    appear: Appear,
    /// Whether the last event found the pointer on the control, and where.
    over: Option<Point>,
    /// What [`TooltipDismissal::QToolTip`] goes by; at rest under any other
    /// rule.
    qt: QtState,
}

/// What a tooltip under [`TooltipDismissal::QToolTip`] knows of its window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct QtState {
    /// The window is not the active one: no tip comes.
    inactive: bool,
    /// The window became the active one with the pointer on the control, or a
    /// key came while the tip waited: the tip waits for a move of the pointer
    /// (K974, K1284).
    unmoved: bool,
    /// A press or the wheel came with the pointer on the control since the
    /// window was last left, and the pointer has not left the control: the
    /// tip waits until it has, also where the window becomes the active one
    /// by that press, before or after it.
    pressed: bool,
    /// Whether the control held the focus at the last frame with the pointer
    /// on it or its tip shown.
    focused: Option<bool>,
}

/// Whether a widget an operation reaches holds the focus.
struct HoldsFocus(bool);

impl Operation for HoldsFocus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn widget::operation::Focusable,
    ) {
        self.0 |= state.is_focused();
    }
}

impl State {
    fn is_open(&self) -> bool {
        matches!(self.phase, Phase::Shown { .. })
    }

    /// Whether the tip is drawn: shown, or fading out, and not replaced by
    /// another control's.
    fn is_drawn(&self, comings: &Comings) -> bool {
        self.appear.is_shown(self.is_open(), comings) && !Showings::is_replaced(self.number)
    }

    /// A press, a key, the wheel or the window's loss of the focus: the tip
    /// goes, or does not come.
    fn dismiss(&mut self) {
        Showings::forget();
        self.phase = if self.over.is_some() {
            Phase::Spent
        } else {
            Phase::Away
        };
    }

    /// What `event` changes of a tip under [`TooltipDismissal::QToolTip`]
    /// beside what hides any, with the pointer `over` the control; whether it
    /// needs a frame.
    fn qt_event(&mut self, event: &Event, over: Option<Point>) -> bool {
        self.qt.pressed &= over.is_some();
        match event {
            Event::Window(window::Event::Unfocused) => {
                self.qt.inactive = true;
                self.qt.unmoved = false;
                self.qt.pressed = false;
            }
            Event::Window(window::Event::Focused) => {
                self.qt.inactive = false;
                if self.over.is_some() && !self.is_open() {
                    self.phase = Phase::Spent;
                    self.qt.unmoved = !self.qt.pressed;
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. })
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                self.qt.unmoved = false;
                self.qt.pressed = over.is_some();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if self.qt.unmoved => {
                self.qt.unmoved = false;
                if over.is_some() && self.phase == Phase::Spent {
                    self.phase = Phase::Away;
                    return true;
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
                if over.is_some() && matches!(self.phase, Phase::Away | Phase::Waiting { .. }) =>
            {
                self.phase = Phase::Spent;
                self.qt.unmoved = true;
            }
            _ => {}
        }
        false
    }

    /// Notes at a frame whether the control holds the focus, `None` where
    /// the pointer is elsewhere and no tip shown. Where that changed, a
    /// shown tip goes, and the next waits its whole delay (K930, K931).
    fn note_focus(&mut self, focused: Option<bool>) {
        let before = std::mem::replace(&mut self.qt.focused, focused);
        if before.is_none() || focused.is_none() || before == focused {
            return;
        }
        if self.is_open() {
            self.dismiss();
        } else {
            Showings::forget();
        }
    }

    /// The frame at `now`, and the time of the next change that no event
    /// brings.
    fn frame(&mut self, now: Instant, times: &Times) -> Option<Instant> {
        let over = self.over.is_some();
        if Showings::is_replaced(self.number) {
            self.appear = Appear::default();
            if self.is_open() {
                self.phase = if over { Phase::Spent } else { Phase::Away };
            }
        }
        self.phase = match self.phase {
            Phase::Away if over && !self.qt.inactive => times.waiting(now),
            Phase::Waiting { .. } | Phase::Spent if !over => Phase::Away,
            Phase::Shown { since, left } => Phase::Shown {
                since,
                left: if over { None } else { left.or(Some(now)) },
            },
            phase => phase,
        };
        if let Phase::Waiting { until: Some(until) } = self.phase
            && until <= now
        {
            self.number = Showings::show(now);
            self.phase = Phase::Shown {
                since: now,
                left: None,
            };
        }
        let next = match self.phase {
            Phase::Waiting { until } => until,
            Phase::Shown { since, left } => {
                let hide = times.hide.and_then(|hide| after(since, hide));
                let gone = left.and_then(|left| after(left, times.linger));
                hide.into_iter().chain(gone).min()
            }
            _ => None,
        };
        if self.is_open() && next.is_some_and(|at| at <= now) {
            Showings::close(self.number, now);
            self.phase = if over { Phase::Spent } else { Phase::Away };
            return None;
        }
        next
    }
}

/// A control taken out of the view takes its shown tip with it.
impl Drop for State {
    fn drop(&mut self) {
        if self.is_open() {
            Showings::close(self.number, Instant::now());
        }
    }
}

/// A widget with a text in the theme's tooltip beside it while the pointer
/// rests on it: `tooltip.panel`'s box with its shadow, the text in
/// `tooltip.text`'s font, size, line and colour inside the panel's padding
/// and line, on as many lines as `tooltip.panel`'s greatest width needs, each
/// on the pixel row the platform puts it on, as a [`super::TextLine`].
///
/// The theme's times rule it (`timings.tooltip_*`). It shows once the
/// pointer has rested on the control for `tooltip_show_ms`, or for
/// `tooltip_reshow_delay_ms` where another tooltip was shown less than
/// `tooltip_reshow_ms` before, or hidden less than that before where
/// `tooltip_reshow_from` is `Closed`. It goes `tooltip_linger_ms` after the pointer
/// has left, and `tooltip_hide_ms` after it was shown, later by
/// `tooltip_hide_per_char` for a long text; a press, a key, the wheel or the
/// window's loss of the focus hides it at once, and it then stays away until
/// the pointer has left the control and come back. Where the theme states
/// `tooltip.dismissal` `QToolTip` (kde-breeze), a key hides none (K930) but
/// ends, as the others do, the time in which the next comes quickly (K931),
/// and keeps one still waiting from showing until the pointer has moved on
/// the control and then rested for the whole `tooltip_show_ms` (K1284);
/// the control's gaining or losing the keyboard focus hides it too; and in a
/// window that is not the active one none comes, nor, once it is the active
/// one again, before the pointer moves on the control (K974). iced tells a
/// widget nothing of the focus of others: a focus that moves between two of
/// them hides no tooltip.
/// A time the theme leaves unstated is none: it shows and goes
/// at once, and stays while the pointer does. It fades in over
/// `tooltip.panel`'s transition and out over `tooltip.exit_transition`,
/// but for a tooltip that another control's replaces, which is gone as the
/// other shows (K97).
///
/// Of two controls with a tooltip, one inside the other, the inner one
/// shows its own while the pointer is on it, and the outer one none.
///
/// An empty text shows no tooltip.
///
/// Requires the `widgets` feature (on by default).
pub struct Tooltip<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    tip: Element<'a, Message, Theme, Renderer>,
    is_empty: bool,
    position: Position,
    gap: f32,
    snap: bool,
    id: Option<widget::Id>,
    times: Times,
    comings: Comings,
    /// `tooltip.dismissal` `QToolTip`.
    qt: bool,
}

impl<'a, Message, Renderer> Tooltip<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    /// `content` with the tooltip `tip` of `r` at its `position`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where `tooltip.panel` states a value the painter
    /// cannot draw ([`super::part_box`]).
    pub fn new(
        r: &ResolvedTheme,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        tip: impl Into<String>,
        position: Position,
    ) -> Mapped<Self> {
        let t = &r.tooltip;
        let tip = tip.into();
        let (is_empty, times) = (tip.is_empty(), Times::of(r, &tip));
        let written = Element::from(TextLines(TextLine::new(r, &t.text, tip)));
        let mut padded =
            container(written).padding(padding_inside(&t.panel, iced_core::Padding::ZERO));
        if let Some(width) = t.panel.max_size[0] {
            padded = padded.max_width(width);
        }
        Ok(Self {
            content: content.into(),
            tip: part_box(&t.panel, "tooltip.panel", Some(&t.text), padded)?,
            is_empty,
            position,
            gap: 0.0,
            snap: true,
            id: None,
            times,
            comings: Comings::tooltip(r),
            qt: t.dismissal == Some(TooltipDismissal::QToolTip),
        })
    }

    /// The room between the control and the tooltip, 0 unless set: the theme
    /// states none.
    #[must_use]
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().0;
        self
    }

    /// Whether the tooltip is kept inside the window, as it is unless set
    /// otherwise.
    #[must_use]
    pub fn snap_within_viewport(mut self, snap: bool) -> Self {
        self.snap = snap;
        self
    }

    /// The name an operation finds the shown tooltip's panel by.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for Tooltip<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content), Tree::new(&self.tip)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.content, &self.tip]);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => self.content.as_widget_mut().layout(child, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            self.content
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    /// The content's, then the tooltip's clock, which takes no event from
    /// it: a control with a tooltip inside the content has the pointer
    /// first.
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
        let before = IS_CLAIMED.replace(false);
        if let Some(child) = tree.children.first_mut() {
            self.content.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let is_claimed = IS_CLAIMED.get();
        let over = if self.is_empty || is_claimed {
            None
        } else {
            cursor.position_over(layout.bounds())
        };
        IS_CLAIMED.set(before || is_claimed || over.is_some());
        let is_open = state_of::<State>(tree).is_some_and(State::is_open);
        let focused = if self.qt
            && (over.is_some() || is_open)
            && matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && let Some(child) = tree.children.first_mut()
        {
            let mut holds = HoldsFocus(false);
            crate::scale::operate_on(
                self.content.as_widget_mut(),
                child,
                layout,
                renderer,
                &mut holds,
            );
            Some(holds.0)
        } else {
            None
        };
        if let Some(state) = state_mut::<State>(tree) {
            let was_drawn = state.is_drawn(&self.comings);
            let was_open = state.is_open();
            if self.qt && !self.is_empty && state.qt_event(event, over) {
                shell.request_redraw();
            }
            match event {
                _ if self.is_empty => *state = State::default(),
                Event::Keyboard(keyboard::Event::KeyPressed { .. }) if self.qt => {
                    Showings::forget();
                }
                Event::Mouse(
                    mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. },
                )
                | Event::Touch(touch::Event::FingerPressed { .. })
                | Event::Keyboard(keyboard::Event::KeyPressed { .. })
                | Event::Window(window::Event::Unfocused) => {
                    state.over = over;
                    state.dismiss();
                }
                Event::Mouse(_) => {
                    if over.is_some() != state.over.is_some() {
                        shell.request_redraw();
                    } else if state.is_open()
                        && self.position == Position::FollowCursor
                        && over != state.over
                    {
                        shell.invalidate_layout();
                        shell.request_redraw();
                    }
                    state.over = over;
                }
                Event::Window(window::Event::RedrawRequested(now)) => {
                    state.over = over;
                    if self.qt {
                        state.note_focus(focused);
                    }
                    if let Some(next) = state.frame(*now, &self.times) {
                        shell.request_redraw_at(next);
                    }
                    let open = state.is_open();
                    state.appear.update(open, &self.comings, event, shell);
                }
                _ => {}
            }
            if state.is_open() != was_open {
                shell.request_redraw();
            }
            if state.is_drawn(&self.comings) != was_drawn {
                shell.invalidate_layout();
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
                .content
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            None => mouse::Interaction::default(),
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
            self.content
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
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
        let shown = state_of::<State>(tree)
            .filter(|state| state.is_drawn(&self.comings))
            .map(|state| (state.is_open(), state));
        let control = moved(layout.bounds(), translation);
        let shown = shown.map(|(is_open, state)| {
            let pointer = state.over.map_or(control.position(), |at| {
                Point::new(at.x + translation.x, at.y + translation.y)
            });
            let opacity = state.appear.opacity(is_open, &self.comings);
            (is_open, opacity, pointer)
        });
        let [content_tree, tip_tree] = tree.children.as_mut_slice() else {
            return None;
        };
        let content = self.content.as_widget_mut().overlay(
            content_tree,
            layout,
            renderer,
            viewport,
            translation,
        );
        let index = |is_open: bool| match &content {
            // A group of overlays has the index of its lowest: between the
            // control's own panel and the leaving ones of other controls.
            Some(content) if !is_open => content.as_overlay().index() / 2.0,
            _ => overlay_index(is_open),
        };
        let tip = shown.map(|(is_open, opacity, pointer)| {
            overlay::Element::new(Box::new(Tip {
                index: index(is_open),
                element: &mut self.tip,
                tree: tip_tree,
                control,
                pointer,
                position: self.position,
                gap: self.gap,
                snap: self.snap,
                id: self.id.as_ref(),
                opacity,
            }))
        });
        match (content, tip) {
            (None, tip) => tip,
            (content, None) => content,
            (Some(content), Some(tip)) => {
                Some(overlay::Group::with_children(vec![content, tip]).overlay())
            }
        }
    }
}

/// The tooltip over the window: its layout the window's, so that nothing
/// cuts the panel's shadow, with the panel in it. It takes no event and
/// shows no pointer of its own.
struct Tip<'a, 'b, Message, Renderer> {
    element: &'b mut Element<'a, Message, Theme, Renderer>,
    tree: &'b mut Tree,
    /// The control's bounds and the pointer in the window.
    control: Rectangle,
    pointer: Point,
    position: Position,
    gap: f32,
    snap: bool,
    id: Option<&'b widget::Id>,
    opacity: f32,
    /// Its place among the window's overlays ([`overlay_index`]).
    index: f32,
}

/// Where a panel of size `panel` stands, `gap` from `control` at its
/// `position`, in `window` where it is kept in it, on a whole pixel.
///
/// The places are those of iced's own tooltip (iced_widget 0.14.2
/// `src/tooltip.rs`, `Overlay::layout`, copyright 2019 Héctor Ramón, Iced
/// contributors, MIT licence).
pub(super) fn place(
    control: Rectangle,
    pointer: Point,
    panel: Size,
    position: Position,
    gap: f32,
    window: Option<Size>,
) -> Point {
    let across = control.x + (control.width - panel.width) / 2.0;
    let down = control.y + (control.height - panel.height) / 2.0;
    let mut at = match position {
        Position::Top => Point::new(across, control.y - panel.height - gap),
        Position::Bottom => Point::new(across, control.y + control.height + gap),
        Position::Left => Point::new(control.x - panel.width - gap, down),
        Position::Right => Point::new(control.x + control.width + gap, down),
        Position::FollowCursor => Point::new(pointer.x, pointer.y - panel.height),
    };
    if let Some(window) = window {
        at.x = at.x.min(window.width - panel.width).max(0.0);
        at.y = at.y.min(window.height - panel.height).max(0.0);
    }
    Point::new(at.x.floor(), at.y.floor())
}

/// `element` laid out within `most`, its size whole pixels: a panel as wide
/// as its text, with its line on the pixels' edges.
pub(super) fn whole<Message, Renderer>(
    element: &mut dyn Widget<Message, Theme, Renderer>,
    tree: &mut Tree,
    renderer: &Renderer,
    most: Size,
) -> layout::Node
where
    Renderer: iced_core::Renderer,
{
    let size = element
        .layout(tree, renderer, &layout::Limits::new(Size::ZERO, most))
        .size();
    let least = Size::new(
        size.width.ceil().min(most.width),
        size.height.ceil().min(most.height),
    );
    element.layout(tree, renderer, &layout::Limits::new(least, most))
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for Tip<'_, '_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let most = if self.snap { bounds } else { Size::INFINITE };
        let panel = whole(self.element.as_widget_mut(), self.tree, renderer, most);
        let at = place(
            self.control,
            self.pointer,
            panel.size(),
            self.position,
            self.gap,
            self.snap.then_some(bounds),
        );
        layout::Node::with_children(bounds, vec![panel.move_to(at)])
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        if let Some(panel) = layout.children().next() {
            operation.container(self.id, panel.bounds());
            operation.traverse(&mut |operation| {
                self.element
                    .as_widget_mut()
                    .operate(self.tree, panel, renderer, operation);
            });
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
        let window = layout.bounds();
        let Some(panel) = layout.children().next() else {
            return;
        };
        // A layer of its own, over the texts of an overlay of the control's.
        renderer.with_layer(window, |renderer| {
            with_opacity(self.opacity, || {
                let style = renderer::Style {
                    text_color: ink(style.text_color),
                };
                self.element.as_widget().draw(
                    self.tree,
                    renderer,
                    theme,
                    &style,
                    panel,
                    mouse::Cursor::Unavailable,
                    &window,
                );
            });
        });
    }

    fn index(&self) -> f32 {
        self.index
    }
}

impl<'a, Message, Renderer> From<Tooltip<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(tooltip: Tooltip<'a, Message, Renderer>) -> Self {
        Element::new(tooltip)
    }
}
