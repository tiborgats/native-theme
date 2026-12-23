//! [`Popover`]: content in the theme's popover panel, which fades in and
//! out (spec I15, kde-more.md K60).

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay,
};
use native_theme::ResolvedTheme;

use super::appear::{Appear, Comings};
use super::boxes::boxed;
use super::text_field::{state_mut, state_of};
use crate::Mapped;
use crate::opacity::{ink, with_opacity};

#[cfg(test)]
mod tests;

/// Content in the theme's popover: `popover.panel`'s box (KDE's panel
/// shadow K11) in `popover.text`'s colour, which fades in over
/// `popover.panel`'s `transition` from its first frame on and, closed by
/// [`Self::open`], out over `popover.exit_transition`; at once where the
/// theme states no transition or the user asks for less motion, and in at
/// once where the panel states its `fades`, its transition then not read.
///
/// While it fades out it takes no input; once gone it lays out as nothing
/// and forgets its content's state. Where it stands is the application's: in
/// an `iced::widget::stack!`, or an overlay. Keep it in the view while it
/// fades out: iced draws nothing the view no longer holds, so a popover the
/// application takes out of its view is gone at once.
///
/// iced has no opacity for a group of widgets. The panel, the text in the
/// colour it hands down and what this crate's widgets draw fade; a colour the
/// application sets itself (`text(..).color(..)`) is there at once.
///
/// Requires the `widgets` feature (on by default).
pub struct Popover<'a, Message, Renderer> {
    panel: Element<'a, Message, Theme, Renderer>,
    open: bool,
    comings: Comings,
}

impl<'a, Message, Renderer> Popover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    /// `content` in the popover of `r`, open.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where `popover.panel` states a value the painter
    /// cannot draw ([`super::part_box`]).
    pub fn new(
        r: &ResolvedTheme,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Mapped<Self> {
        Ok(Self {
            panel: boxed(
                &r.popover.panel,
                "popover.panel",
                Some(&r.popover.text),
                content,
            )?,
            open: true,
            comings: Comings::popover(r),
        })
    }

    /// Whether the popover is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Whether the popover is there: open, or on its way out.
    fn is_shown(&self, tree: &Tree) -> bool {
        self.open
            || state_of::<Appear>(tree)
                .is_some_and(|appear| appear.is_shown(self.open, &self.comings))
    }
}

/// `content` in the theme's popover, open: [`Popover::new`], which fades
/// in, and is gone at once when the view no longer holds it.
///
/// # Errors
///
/// As [`Popover::new`].
pub fn popover<'a, Message, Renderer>(
    r: &ResolvedTheme,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Mapped<Element<'a, Message, Theme, Renderer>>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    Popover::new(r, content).map(Element::from)
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for Popover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Appear>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Appear::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.panel)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.panel));
    }

    fn size(&self) -> Size<Length> {
        self.panel.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.panel.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        if !self.is_shown(tree) {
            tree.children = self.children();
            return layout::Node::new(Size::ZERO);
        }
        match tree.children.first_mut() {
            Some(child) => {
                let panel = self.panel.as_widget_mut().layout(child, renderer, limits);
                layout::Node::with_children(panel.size(), vec![panel])
            }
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
        if self.open
            && let (Some(child), Some(panel)) =
                (tree.children.first_mut(), layout.children().next())
        {
            self.panel
                .as_widget_mut()
                .operate(child, panel, renderer, operation);
        }
    }

    /// The panel's clock; and the content's events while the popover is
    /// open, only the window's (its fades') while it leaves.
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
        if let Some(appear) = state_mut::<Appear>(tree) {
            appear.update(self.open, &self.comings, event, shell);
        }
        let cursor = if self.open {
            cursor
        } else if matches!(event, Event::Window(_)) {
            mouse::Cursor::Unavailable
        } else {
            return;
        };
        if let (Some(child), Some(panel)) = (tree.children.first_mut(), layout.children().next()) {
            self.panel.as_widget_mut().update(
                child, event, panel, cursor, renderer, clipboard, shell, viewport,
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
        let (Some(appear), Some(child), Some(panel)) = (
            state_of::<Appear>(tree),
            tree.children.first(),
            layout.children().next(),
        ) else {
            return;
        };
        let cursor = if self.open {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        with_opacity(appear.opacity(self.open, &self.comings), || {
            let style = renderer::Style {
                text_color: ink(style.text_color),
            };
            self.panel
                .as_widget()
                .draw(child, renderer, theme, &style, panel, cursor, viewport);
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match (tree.children.first(), layout.children().next()) {
            (Some(child), Some(panel)) if self.open => self
                .panel
                .as_widget()
                .mouse_interaction(child, panel, cursor, viewport, renderer),
            _ => mouse::Interaction::default(),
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
        if !self.open {
            return None;
        }
        let child = tree.children.first_mut()?;
        let panel = layout.children().next()?;
        self.panel
            .as_widget_mut()
            .overlay(child, panel, renderer, viewport, translation)
    }
}

impl<'a, Message, Renderer> From<Popover<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(popover: Popover<'a, Message, Renderer>) -> Self {
        Element::new(popover)
    }
}
