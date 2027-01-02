//! How a bar's and a context menu's open menus come and go: by
//! `menu.panel(NONE)`'s transition and the unrolling the theme states
//! ([`Unrolls`]), and out by `menu.exit_transition`. `iced_aw` 0.14.1 has no
//! menu left to draw once it closes one: its bar takes the menu's tree away
//! (`src/widget/menu/menu_tree.rs`, `update`) and neither its bar nor its
//! `ContextMenu` has an overlay then. So what the entries of each open menu
//! last drew is kept ([`Kept`]) and drawn again at a falling opacity, under
//! the menus opened since, or in an overlay of its own where none is open
//! ([`Leaving`]). It is a picture: no pointer and no key meets it.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use iced_core::layout::{self, Layout};
use iced_core::text;
use iced_core::time::Instant;
use iced_core::{
    Clipboard, Color, Event, Shell, Size, Theme, image, mouse, overlay, renderer, svg, window,
};

use super::scrolled::ShownScrollers;
use super::{EntryWidget, MenuLook, Picture};
use crate::widgets::appear::unroll::{Cut, Opening, Unrolls, of_depth};
use crate::widgets::appear::{Appear, Comings, overlay_index};

/// What the open menus drew in the last frame, in the order they drew it.
pub(super) type Drawings = Rc<RefCell<Vec<Kept>>>;

/// A part of an open menu as it was drawn, and how many menus lie above that
/// menu.
pub(super) struct Kept {
    depth: usize,
    part: Part,
}

enum Part {
    Entry(Box<(EntryWidget<()>, Picture)>),
    Scrollers(ShownScrollers),
}

impl Kept {
    pub(super) fn entry(depth: usize, entry: EntryWidget<()>, picture: Picture) -> Self {
        Self {
            depth,
            part: Part::Entry(Box::new((entry, picture))),
        }
    }

    pub(super) fn scrollers(depth: usize, shown: ShownScrollers) -> Self {
        Self {
            depth,
            part: Part::Scrollers(shown),
        }
    }

    /// Draws the part again, its menu at `opacity`.
    fn paint<Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        text_color: Color,
        opacity: f32,
    ) where
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>,
    {
        match &self.part {
            Part::Entry(drawn) => {
                let (entry, picture) = &**drawn;
                entry.paint(renderer, theme, text_color, Some(opacity), picture);
            }
            Part::Scrollers(shown) => shown.paint(renderer, theme, text_color, Some(opacity)),
        }
    }
}

/// A menu on its way out.
struct Gone {
    depth: usize,
    appear: Appear,
    parts: Vec<Kept>,
}

/// The motions of a bar's or a context menu's menus, kept with its wait.
#[derive(Default)]
pub(super) struct Motions {
    state: RefCell<State>,
    drawings: Drawings,
}

#[derive(Default)]
struct State {
    /// How far each open menu has come.
    open: Unrolls,
    /// Those closed since, the first to close first.
    gone: Vec<Gone>,
}

impl fmt::Debug for Motions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state.borrow();
        f.debug_struct("Motions")
            .field("open", &state.open)
            .field("gone", &state.gone.len())
            .finish_non_exhaustive()
    }
}

impl Motions {
    /// Sets off every menu that is open no more, `openings` those that are,
    /// from what it last drew.
    fn leave(&self, openings: &[Option<Opening>]) {
        let mut state = self.state.borrow_mut();
        for (depth, appear) in state.open.closed(openings) {
            let (parts, others) = (self.drawings.take().into_iter())
                .partition::<Vec<Kept>, _>(|kept| kept.depth == depth);
            self.drawings.replace(others);
            if !parts.is_empty() {
                state.gone.push(Gone {
                    depth,
                    appear,
                    parts,
                });
            }
        }
    }

    /// The motions once every menu is closed: what is left of the menus on
    /// their way out.
    pub(super) fn closed(&self) -> Self {
        self.leave(&[]);
        let gone = std::mem::take(&mut self.state.borrow_mut().gone);
        Self {
            state: RefCell::new(State {
                open: Unrolls::default(),
                gone,
            }),
            drawings: Drawings::default(),
        }
    }

    /// The frame at `now`, `openings` the menus open: whether another
    /// follows.
    pub(super) fn frame(
        &self,
        openings: &[Option<Opening>],
        comings: &[Comings; 2],
        now: Instant,
    ) -> bool {
        self.leave(openings);
        let comes = (self.state.borrow_mut().open).frame(openings, comings, now);
        self.fade(comings, now) || comes
    }

    /// The frame at `now` of the menus on their way out, those that are gone
    /// with it dropped: whether another follows.
    fn fade(&self, comings: &[Comings; 2], now: Instant) -> bool {
        let gone = &mut self.state.borrow_mut().gone;
        gone.retain_mut(|gone| gone.appear.frame(false, of_depth(comings, gone.depth), now));
        !gone.is_empty()
    }

    /// Takes `event`: a window of another size has the closed menus gone at
    /// once, as what they drew has no place in it.
    pub(super) fn see(&self, event: &Event) {
        if matches!(event, Event::Window(window::Event::Resized(_))) {
            self.state.borrow_mut().gone.clear();
            self.drawings.take();
        }
    }

    /// What is cut off each of the menus `openings` and the opacity of each,
    /// for a frame about to be drawn ([`Unrolls::cuts`],
    /// [`Unrolls::opacities`]).
    pub(super) fn drawn(
        &self,
        openings: &[Option<Opening>],
        comings: &[Comings; 2],
    ) -> (Vec<Option<Cut>>, Vec<Option<f32>>) {
        self.leave(openings);
        let open = &self.state.borrow().open;
        (
            open.cuts(openings, comings),
            open.opacities(openings, comings),
        )
    }

    /// Where the menus about to be drawn are to leave what they draw: none
    /// where the theme has them gone at once.
    pub(super) fn drawings(&self, comings: &[Comings; 2]) -> Option<Drawings> {
        self.drawings.take();
        (comings.iter())
            .any(|comings| comings.exit.is_some())
            .then(|| Rc::clone(&self.drawings))
    }

    /// Draws the menus on their way out.
    pub(super) fn paint<Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        text_color: Color,
        comings: &[Comings; 2],
    ) where
        Renderer: text::Renderer<Font = iced_core::Font>
            + svg::Renderer
            + image::Renderer<Handle = image::Handle>,
    {
        for gone in &self.state.borrow().gone {
            let opacity = (gone.appear).opacity(false, of_depth(comings, gone.depth));
            for part in &gone.parts {
                part.paint(renderer, theme, text_color, opacity);
            }
        }
    }
}

/// Whether `layout` is [`Leaving`]'s and not that of an overlay with a menu
/// open: where a redraw opens one, iced draws it in the layout of the overlay
/// before it (iced_runtime 0.14.0 `src/user_interface.rs`, `draw`).
pub(super) fn is_no_menus(layout: Layout<'_>) -> bool {
    layout.children().next().is_none()
}

/// The overlay of the menus of `motions` on their way out, now that none of
/// `look` is open; `None` once they are gone.
pub(super) fn leaving<'b, Message, Renderer>(
    motions: &'b Motions,
    look: &'b MenuLook,
) -> Option<overlay::Element<'b, Message, Theme, Renderer>>
where
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    motions.leave(&[]);
    let left = !motions.state.borrow().gone.is_empty();
    left.then(|| overlay::Element::new(Box::new(Leaving { motions, look })))
}

/// The menus on their way out over a window with none open, which the
/// pointer and the keys pass through.
struct Leaving<'b> {
    motions: &'b Motions,
    look: &'b MenuLook,
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer> for Leaving<'_>
where
    Renderer: text::Renderer<Font = iced_core::Font>
        + svg::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    fn layout(&mut self, _renderer: &Renderer, bounds: Size) -> layout::Node {
        layout::Node::new(bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
        (self.motions).paint(renderer, theme, style.text_color, &self.look.comings);
    }

    fn update(
        &mut self,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.motions.see(event);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            if self.motions.fade(&self.look.comings, *now) {
                shell.request_redraw();
            } else {
                // An overlay less, which the window's others are laid out
                // without.
                shell.invalidate_layout();
            }
        }
    }

    fn index(&self) -> f32 {
        overlay_index(false)
    }
}
