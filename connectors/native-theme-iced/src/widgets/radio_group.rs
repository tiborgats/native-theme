//! [`radio_group`]: radio buttons whose focus the arrow keys move.

use std::any::Any;

use iced_core::layout::{self, Layout};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, keyboard,
    mouse, overlay, renderer,
};
use native_theme::{Direction, ResolvedTheme};

use super::button::{AnswerRule, ButtonAnswers};
use super::checkbox::{Arrival, RadioSpot};

/// `content`, whose [`Radio`](super::Radio) buttons are one group for the
/// arrow keys, where the theme states `button.interaction` `GtkButton` or
/// `WinUiButton`: Down
/// and Right move the focus from the focused button to the next one in the
/// order they stand in and choose it, Up and Left to the one before, Right
/// and Left the other way round from right to left (gnome-rows.md GN-89.26;
/// from right to left not measured). A disabled button is passed over. At
/// the group's end, with Ctrl, Alt, Shift or Super held, and while no button
/// of the group holds the focus, the key goes on. Under `WinUiButton` Right
/// and Left go to the button that lies there, beside the focused one, from
/// right to left too, and go on where none does, as in one column; an
/// arrow with Ctrl alone moves the focus and chooses nothing, and the group
/// is one Tab stop: the button that holds the focus, else the chosen one,
/// else, which no source says, its first; iced's focus operations, one that
/// asks for an id too, meet that one alone, while Alt and a button's letter
/// ([`Radio::mnemonic`](super::Radio::mnemonic)) give any of them the
/// focus. Under any other interaction, and under none, `content` as it is.
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::{Radio, radio_group};
///
/// # #[derive(Clone, Copy, PartialEq)] enum Size { Small, Large }
/// # fn f(r: &ResolvedTheme, size: Size) -> native_theme_iced::Mapped<iced::Element<'static, Size>> {
/// let small = Radio::new(r, "Small", size == Size::Small)?.on_press_maybe(Some(Size::Small));
/// let large = Radio::new(r, "Large", size == Size::Large)?.on_press_maybe(Some(Size::Large));
/// Ok(radio_group(r, iced::widget::column![small, large]))
/// # }
/// ```
#[must_use]
pub fn radio_group<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Element::new(RadioGroup {
        content: content.into(),
        rule: ButtonAnswers::of(r).rule,
        rtl: r.context.direction == Direction::Rtl,
    })
}

/// The wrapper [`radio_group`] makes: it takes the arrows, and hands all
/// else to its content.
struct RadioGroup<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    rule: AnswerRule,
    rtl: bool,
}

/// Which radio button an arrow goes to from the focused one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// The next in the order they stand in.
    Next,
    /// The one before.
    Before,
    /// The one that lies at its right.
    Right,
    /// The one that lies at its left.
    Left,
}

/// Which radio button the key press `event` goes to, and what it does there;
/// `None` where it is no arrow alone, nor, under WinUI's `rule`, one with
/// Ctrl, and under every rule but GTK's and WinUI's.
fn moves_on(event: &Event, rule: AnswerRule, rtl: bool) -> Option<(Way, Arrival)> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(named),
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    let arrival = match rule {
        AnswerRule::Gtk | AnswerRule::WinUi if modifiers.is_empty() => Arrival::Chooses,
        AnswerRule::WinUi if *modifiers == keyboard::Modifiers::CTRL => Arrival::Alone,
        _ => return None,
    };
    let way = match named {
        keyboard::key::Named::ArrowDown => Way::Next,
        keyboard::key::Named::ArrowUp => Way::Before,
        keyboard::key::Named::ArrowRight if rule == AnswerRule::WinUi => Way::Right,
        keyboard::key::Named::ArrowLeft if rule == AnswerRule::WinUi => Way::Left,
        keyboard::key::Named::ArrowRight if !rtl => Way::Next,
        keyboard::key::Named::ArrowLeft if rtl => Way::Next,
        keyboard::key::Named::ArrowRight | keyboard::key::Named::ArrowLeft => Way::Before,
        _ => return None,
    };
    Some((way, arrival))
}

/// The operation that finds where the group's enabled radio buttons lie, in
/// the order they stand in, the focused one and the chosen one.
#[derive(Default)]
struct Find {
    focused: Option<usize>,
    chosen: Option<usize>,
    places: Vec<Rectangle>,
}

impl Find {
    /// The button `way` of the focused one; at the right or the left the
    /// nearest of those that share a part of its height.
    fn to(&self, way: Way) -> Option<usize> {
        let at = self.focused?;
        let beside = |right: bool| {
            let from = self.places.get(at)?;
            (self.places.iter().enumerate())
                .filter(|(_, b)| b.y < from.y + from.height && from.y < b.y + b.height)
                .map(|(i, b)| {
                    let off = b.center_x() - from.center_x();
                    (i, if right { off } else { -off })
                })
                .filter(|(_, off)| *off > 0.0)
                .min_by(|(_, a), (_, b)| a.total_cmp(b))
                .map(|(i, _)| i)
        };
        match way {
            Way::Next => at.checked_add(1).filter(|to| *to < self.places.len()),
            Way::Before => at.checked_sub(1),
            Way::Right => beside(true),
            Way::Left => beside(false),
        }
    }
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<RadioSpot>() {
            if spot.focused {
                self.focused = Some(self.places.len());
            }
            if spot.chosen {
                self.chosen = Some(self.places.len());
            }
            self.places.push(bounds);
        }
    }
}

/// The operation that makes the enabled radio button at `at` the group's one
/// Tab stop.
struct Stop {
    at: usize,
    met: usize,
}

impl Operation for Stop {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<RadioSpot>() {
            spot.passed_by = self.met != self.at;
            self.met = self.met.saturating_add(1);
        }
    }
}

/// The operation that gives the focus to the enabled radio button at `to`.
struct Go {
    to: usize,
    arrival: Arrival,
    met: usize,
}

impl Operation for Go {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<RadioSpot>() {
            spot.goes_here = (self.met == self.to).then_some(self.arrival);
            spot.focused = spot.goes_here.is_some();
            self.met = self.met.saturating_add(1);
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for RadioGroup<'_, Message, Renderer>
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn state(&self) -> tree::State {
        tree::State::None
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        self.content.as_widget_mut().layout(child, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = tree.children.first_mut() {
            let content = self.content.as_widget_mut();
            if self.rule == AnswerRule::WinUi {
                let mut find = Find::default();
                crate::scale::operate_on(&mut *content, child, layout, renderer, &mut find);
                let at = find.focused.or(find.chosen).unwrap_or_default();
                let mut stop = Stop { at, met: 0 };
                crate::scale::operate_on(&mut *content, child, layout, renderer, &mut stop);
            }
            content.operate(child, layout, renderer, operation);
        }
    }

    /// An arrow moves the focus before the content is handed the key press,
    /// which the button it goes to takes and is chosen by.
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
        let Some(child) = tree.children.first_mut() else {
            return;
        };
        if !shell.is_event_captured()
            && let Some((way, arrival)) = moves_on(event, self.rule, self.rtl)
        {
            let content = self.content.as_widget_mut();
            let mut find = Find::default();
            crate::scale::operate_on(&mut *content, child, layout, renderer, &mut find);
            if let Some(to) = find.to(way) {
                let mut go = Go {
                    to,
                    arrival,
                    met: 0,
                };
                crate::scale::operate_on(content, child, layout, renderer, &mut go);
            }
        }
        self.content.as_widget_mut().update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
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

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        tree.children
            .first()
            .map_or(mouse::Interaction::None, |child| {
                self.content
                    .as_widget()
                    .mouse_interaction(child, layout, cursor, viewport, renderer)
            })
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
        self.content
            .as_widget_mut()
            .overlay(child, layout, renderer, viewport, translation)
    }
}
