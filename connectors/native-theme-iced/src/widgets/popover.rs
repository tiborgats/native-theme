//! [`Popover`]: content in the theme's popover panel, which fades in and
//! out (spec I15, kde-more.md K60).

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Vector, Widget, mouse,
    overlay, svg,
};
use iced_widget::tooltip::Position;
use native_theme::ResolvedTheme;

use super::appear::{Appear, Comings};
use super::boxes::boxed;
use super::dialog::stand::Stand;
use super::text_field::{state_mut, state_of};
use crate::opacity::{ink, with_opacity};
use crate::{Mapped, Unmapped};

mod anchored;
mod arrow;

pub use anchored::AnchoredPopover;
use arrow::Arrow;

#[cfg(test)]
mod tests;

/// The arrow of `r`'s popovers ([`Arrow`]), for the contract's walk.
///
/// # Errors
///
/// As [`Popover::new`], for the arrow.
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn popover_arrow(r: &ResolvedTheme) -> Mapped<impl std::fmt::Debug> {
    Arrow::of(r)
}

/// Content in the theme's popover: `popover.panel`'s box (KDE's panel
/// shadow K11) in `popover.text`'s colour, which fades in over
/// `popover.panel`'s `transition` from its first frame on and, closed by
/// [`Self::open`], out over `popover.exit_transition`; at once where the
/// theme states no transition or the user asks for less motion, and in at
/// once where the panel states its `fades`, its transition then not read.
/// Where the theme states a `popover.entrance_scale` other than 1 it grows
/// from that part of its size along the same transition, its arrow and its
/// content with it, past its size where the curve passes its end, and shrinks
/// back along the exit: about the arrow's tip, or about its middle where it
/// draws no arrow. While it grows, the pointer meets it where it will stand.
///
/// While it fades out it takes no input; once gone it lays out as nothing
/// and forgets its content's state. Where it stands is the application's: in
/// an `iced::widget::stack!`, or an overlay; [`super::AnchoredPopover`] puts
/// it beside its trigger. Keep it in the view while it
/// fades out: iced draws nothing the view no longer holds, so a popover the
/// application takes out of its view is gone at once.
///
/// Told by [`Self::beside`] on which side of its anchor it stands, it draws
/// the theme's arrow (`popover.arrow`) towards the anchor.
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
    /// The share of its size it grows from; `None` where it keeps its size.
    entrance_scale: Option<f32>,
    /// The theme's arrow, where it states one.
    arrow: Option<Arrow>,
    /// The side of its anchor the panel stands on, where the application
    /// names it, and where along its edge the arrow's tip is.
    beside: Option<(Position, Option<f32>)>,
}

impl<'a, Message, Renderer> Popover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + 'a,
{
    /// `content` in the popover of `r`, open.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where `popover.panel`, or the part of an arrow
    /// whose size the theme states, is one the painter cannot draw
    /// ([`super::part_box`]), and where `popover.entrance_scale` is not finite
    /// or below 0.
    pub fn new(
        r: &ResolvedTheme,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Mapped<Self> {
        let entrance_scale = r.popover.entrance_scale;
        if entrance_scale.is_some_and(|scale| !(scale.is_finite() && scale >= 0.0)) {
            return Err(Unmapped("popover.entrance_scale"));
        }
        Ok(Self {
            entrance_scale,
            panel: boxed(
                &r.popover.panel,
                "popover.panel",
                Some(&r.popover.text),
                content,
            )?,
            open: true,
            comings: Comings::popover(r),
            arrow: Arrow::of(r)?,
            beside: None,
        })
    }

    /// Whether the popover is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The side of its anchor the popover stands on, [`Position::Bottom`]
    /// for one under it. Where the theme states a least width and a least
    /// height for `popover.arrow`, the popover is then that height longer on
    /// the side of the anchor, and the arrow, a triangle as wide at the panel
    /// as that width, fills the room from the panel to the popover's edge,
    /// which the application puts at the anchor's: in the arrow's fill, or
    /// the panel's where it states none, and with the line the arrow states
    /// on that side of the panel, none where it states none. It points at
    /// `along`, in logical pixels from the panel's left edge, or from its top
    /// where the popover stands beside the anchor; from the middle where
    /// `None`; the panel's round corners stay clear of it. A theme that
    /// states no arrow, and [`Position::FollowCursor`], draw none and keep no
    /// room.
    ///
    /// This popover does not know where its anchor is:
    /// [`super::AnchoredPopover`] does, and takes the side with the room. An
    /// application that places it itself names the side it put it on, and
    /// leaves this out where the panel lies over the anchor, so that no
    /// arrow points away from it.
    #[must_use]
    pub fn beside(mut self, position: Position, along: Option<f32>) -> Self {
        self.beside = Some((position, along));
        self
    }

    /// The arrow drawn, and where.
    fn pointing(&self) -> Option<(Arrow, (Position, Option<f32>))> {
        self.arrow
            .zip(self.beside)
            .filter(|(_, (position, _))| !matches!(position, Position::FollowCursor))
    }

    /// How the popover whose panel is laid at `panel` stands in this frame:
    /// grown as far from `popover.entrance_scale` as it has come, about its
    /// arrow's tip, or about its panel's middle where it draws no arrow.
    fn stand(&self, appear: &Appear, panel: Rectangle) -> Stand {
        let Some(start) = self.entrance_scale else {
            return Stand::PLACE;
        };
        let about = match self.pointing() {
            Some((arrow, at)) => arrow.tip(panel, at),
            None => panel.center(),
        };
        Stand::growing(start, appear.progress(self.open, &self.comings), about)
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
    Renderer: svg::Renderer + 'a,
{
    Popover::new(r, content).map(Element::from)
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for Popover<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: svg::Renderer + 'a,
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
        let pointing = self.pointing();
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let panel = self.panel.as_widget_mut();
        let Some((arrow, (position, _))) = pointing else {
            let panel = panel.layout(child, renderer, limits);
            return layout::Node::with_children(panel.size(), vec![panel]);
        };
        let room = arrow.room(position);
        let panel = panel
            .layout(child, renderer, &limits.shrink(room))
            .translate(arrow.shift(position));
        let size = panel.size();
        let size = Size::new(size.width + room.width, size.height + room.height);
        layout::Node::with_children(size, vec![panel])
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
        let stand = self.stand(appear, panel.bounds());
        let view = stand.drawn_view(viewport);
        with_opacity(appear.opacity(self.open, &self.comings), || {
            let style = renderer::Style {
                text_color: ink(style.text_color),
            };
            stand.draw(renderer, |renderer| {
                self.panel
                    .as_widget()
                    .draw(child, renderer, theme, &style, panel, cursor, &view);
                if let Some((arrow, at)) = self.pointing() {
                    arrow.draw(renderer, panel.bounds(), at, &view);
                }
            });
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
    Renderer: svg::Renderer + 'a,
{
    fn from(popover: Popover<'a, Message, Renderer>) -> Self {
        Element::new(popover)
    }
}
