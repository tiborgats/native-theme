//! A date picker's calendar that fades in, by `calendar.popup`'s transition
//! ([`Comings::calendar`]).

use iced_core::layout::{self, Layout};
use iced_core::theme::palette::{Extended, Pair};
use iced_core::widget::Operation;
use iced_core::{Clipboard, Event, Point, Shell, Size, Theme, mouse, overlay, renderer};
use iced_widget::Renderer;

use super::{is_calendar, node_of};
use crate::opacity::{ink, with_opacity};
use crate::widgets::appear::{Appear, Comings};

/// `iced_aw`'s calendar on its way in. Its drawing is `iced_aw`'s own, whose
/// colours come from the picker's style and, its buttons', from the window's
/// theme: the crate's style gives its own at the opacity drawn at
/// (`date_picker_from`), and what reads the theme reads it faded
/// ([`faded`]).
pub(super) struct Fading<'b, Message> {
    pub(super) inner: overlay::Element<'b, Message, Theme, Renderer>,
    pub(super) appear: &'b mut Appear,
    pub(super) comings: Comings,
}

/// Whether `layout` is the calendar's: while the picker is closed its overlay
/// is its underlay's own.
fn is_open(layout: Layout<'_>) -> bool {
    is_calendar(&node_of(layout, Point::ORIGIN))
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for Fading<'_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let inner = self.inner.as_overlay();
        let opacity = self.appear.opacity(true, &self.comings);
        if opacity >= 1.0 || !is_open(layout) {
            inner.draw(renderer, theme, style, layout, cursor);
            return;
        }
        with_opacity(opacity, || {
            let style = renderer::Style {
                text_color: ink(style.text_color),
            };
            inner.draw(renderer, &faded(theme), &style, layout, cursor);
        });
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if is_open(layout) {
            self.appear.update(true, &self.comings, event, shell);
        } else {
            *self.appear = Appear::default();
        }
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// `theme` with every colour of its palettes at the opacity drawn at now.
fn faded(theme: &Theme) -> Theme {
    let mut palette = theme.palette();
    for color in [
        &mut palette.background,
        &mut palette.text,
        &mut palette.primary,
        &mut palette.success,
        &mut palette.warning,
        &mut palette.danger,
    ] {
        *color = ink(*color);
    }
    let extended = faded_pairs(*theme.extended_palette());
    Theme::custom_with_fn("fading", palette, move |_| extended)
}

/// [`faded`], the pairs of `extended`.
fn faded_pairs(mut extended: Extended) -> Extended {
    let Extended {
        background: b,
        primary,
        secondary,
        success,
        warning,
        danger,
        ..
    } = &mut extended;
    let grounds: [&mut Pair; 8] = [
        &mut b.base,
        &mut b.weakest,
        &mut b.weaker,
        &mut b.weak,
        &mut b.neutral,
        &mut b.strong,
        &mut b.stronger,
        &mut b.strongest,
    ];
    let kinds: [&mut Pair; 15] = [
        &mut primary.base,
        &mut primary.weak,
        &mut primary.strong,
        &mut secondary.base,
        &mut secondary.weak,
        &mut secondary.strong,
        &mut success.base,
        &mut success.weak,
        &mut success.strong,
        &mut warning.base,
        &mut warning.weak,
        &mut warning.strong,
        &mut danger.base,
        &mut danger.weak,
        &mut danger.strong,
    ];
    for pair in grounds.into_iter().chain(kinds) {
        pair.color = ink(pair.color);
        pair.text = ink(pair.text);
    }
    extended
}
