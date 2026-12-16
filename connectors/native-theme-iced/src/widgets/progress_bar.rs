//! [`ProgressBar`]: a progress bar in the theme's look: the groove and the
//! filled part as `progress_bar.*` states them.

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::time::Instant;
use iced_core::widget::{Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Rectangle, Shell, Size, Theme, Widget, mouse, window,
};
use native_theme::{Direction, ResolvedTheme, WidgetState};

use super::{state_mut, state_of};
use crate::fade::{Fade, Motion};
use crate::paint::{Look, paint_part};
use crate::{Mapped, padding_of};

/// What a [`ProgressBar`] draws, read once from the theme
/// ([`progress_bar_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ProgressBarLook {
    /// The groove.
    pub(crate) track: Look,
    /// The filled part of a known value.
    pub(crate) fill: Look,
    /// The whole bar while the value is unknown.
    pub(crate) busy: Look,
    /// How the filled part goes to a new value; `None` at once.
    motion: Option<Motion>,
    /// The bar's least width, where stated.
    min_width: Option<f32>,
    height: f32,
    /// The groove's padding, round the filled part: top, right, bottom, left.
    padding: [f32; 4],
    /// The bar fills from right to left.
    rtl: bool,
}

/// The [`ProgressBarLook`] of a theme `r`.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the painter cannot
/// draw, or a fill's curve that cannot be drawn.
pub(crate) fn progress_bar_look(r: &ResolvedTheme) -> Mapped<ProgressBarLook> {
    let bar = &r.progress_bar;
    let track = bar.track(WidgetState::NONE);
    let fill = bar.fill(WidgetState::NONE);
    let busy = bar.fill(WidgetState::INDETERMINATE);
    let [min_width, height] = track.min_size;
    Ok(ProgressBarLook {
        motion: Motion::of(r, fill.transition, "progress_bar.fill(NONE).transition")?,
        fill: Look::of(&fill, "progress_bar.fill", None)?,
        busy: Look::of(&busy, "progress_bar.fill", None)?,
        min_width,
        height: height.unwrap_or(iced_widget::ProgressBar::<Theme>::DEFAULT_GIRTH),
        padding: padding_of(&track).map(Option::unwrap_or_default),
        rtl: r.context.direction == Direction::Rtl,
        track: Look::of(&track, "progress_bar.track", None)?,
    })
}

/// A progress bar of the theme's look, `progress_bar.track`'s least height
/// high, iced's own where unstated, the part of it `value` gives filled from
/// the side reading starts at. A new value is shown at once, or moved to
/// where the filled part states a `transition`. A part shorter than it is
/// high is the end of one as long as it is high, cut at the value, so that
/// its corners stay the groove's (Breeze's `drawProgressBarContentsControl`).
///
/// A bar whose value is unknown (`None`) is filled whole, in the look of
/// `WidgetState::INDETERMINATE`; `progress_bar.indeterminate_stripes` and
/// `progress_bar.indeterminate_period_ms` are not read yet.
///
/// ```rust,no_run
/// use native_theme_iced::native_theme::ResolvedTheme;
/// use native_theme_iced::widgets::ProgressBar;
///
/// # fn f(resolved: &ResolvedTheme, loaded: f32) -> native_theme_iced::Mapped<iced::Element<'static, ()>> {
/// // `loaded` a share of 1.
/// Ok(ProgressBar::new(resolved, Some(loaded))?.width(200.0).into())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct ProgressBar {
    look: ProgressBarLook,
    /// The share filled, from 0 to 1; `None` while unknown.
    value: Option<f32>,
    width: Length,
}

impl ProgressBar {
    /// A progress bar of `r` at `value`, a share of the whole held to 0 to 1
    /// (none of it filled for one that is not a number), or `None` while the
    /// end is unknown; as wide as it can be.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states a value the bar cannot
    /// draw.
    pub fn new(r: &ResolvedTheme, value: Option<f32>) -> Mapped<Self> {
        Ok(Self {
            look: progress_bar_look(r)?,
            value: value.map(|value| {
                if value.is_nan() {
                    0.0
                } else {
                    value.clamp(0.0, 1.0)
                }
            }),
            width: Length::Fill,
        })
    }

    /// The bar's width.
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        Self {
            width: width.into(),
            ..self
        }
    }
}

/// A known value, on its way where the theme moves it, and the time of the
/// last frame.
#[derive(Default)]
struct State(Option<(Fade<f32>, Instant)>);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ProgressBar
where
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fixed(self.look.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = match self.look.min_width {
            Some(width) => limits.min_width(width),
            None => *limits,
        };
        layout::atomic(&limits, self.width, self.look.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };
        let Some(State(state)) = state_mut::<State>(tree) else {
            return;
        };
        let Some(value) = self.value else {
            *state = None;
            return;
        };
        let (shown, last) = state.get_or_insert_with(|| (Fade::new(value, *now), *now));
        shown.go(value, self.look.motion, *now);
        *last = *now;
        shown.request_frames(*now, shell);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        paint_part(renderer, bounds, &self.look.track);
        let [top, right, bottom, left] = self.look.padding;
        let room = Rectangle {
            x: bounds.x + left,
            y: bounds.y + top,
            width: bounds.width - left - right,
            height: bounds.height - top - bottom,
        };
        if !(room.width > 0.0 && room.height > 0.0) {
            return;
        }
        let Some(value) = self.value else {
            paint_part(renderer, room, &self.look.busy);
            return;
        };
        let value = match state_of::<State>(tree) {
            Some(State(Some((shown, now)))) if self.look.motion.is_some() => {
                shown.look(*now).clamp(0.0, 1.0)
            }
            _ => value,
        };
        let width = value * room.width;
        if width > 0.0 {
            let filled = |width: f32| Rectangle {
                x: if self.look.rtl {
                    room.x + room.width - width
                } else {
                    room.x
                },
                width,
                ..room
            };
            let least = room.height.min(room.width);
            if width >= least {
                paint_part(renderer, filled(width), &self.look.fill);
            } else if let Some(clip) = filled(width).intersection(viewport) {
                renderer.with_layer(clip, |renderer| {
                    paint_part(renderer, filled(least), &self.look.fill);
                });
            }
        }
    }
}

impl<'a, Message, Renderer> From<ProgressBar> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(bar: ProgressBar) -> Self {
        Element::new(bar)
    }
}

#[cfg(test)]
mod tests;
