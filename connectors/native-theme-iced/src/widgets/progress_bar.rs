//! [`ProgressBar`]: a progress bar in the theme's look: the groove, the
//! filled part and the value's text as `progress_bar.*` states them.

use iced_core::layout::{self, Layout};
use iced_core::renderer;
use iced_core::text;
use iced_core::time::Instant;
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Widget, mouse, window,
};
use native_theme::{Direction, ResolvedTheme, WidgetState};

use super::one_line::OneLine;
use super::{state_mut, state_of};
use crate::fade::{Fade, Motion};
use crate::paint::{Look, paint_part};
use crate::{Mapped, padding_of};

/// The text Breeze measures the room of the value's text by
/// (`progress_bar.label`): the box is as wide as the wider of the two.
const WHOLE: &str = "100%";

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
    /// The value's text, with no content.
    pub(crate) label: OneLine<'static, iced_core::Font>,
    /// From the groove to the text's box and from the box to the bar's own
    /// edge; none where unstated, as iced's own `row` sets its children.
    label_room: [f32; 2],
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

/// The [`ProgressBarLook`] of a theme `r`'s bar, `enabled` or not.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the painter cannot
/// draw.
pub(crate) fn progress_bar_look(r: &ResolvedTheme, enabled: bool) -> Mapped<ProgressBarLook> {
    let bar = &r.progress_bar;
    let state = if enabled {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    };
    let track = bar.track(state);
    let fill = bar.fill(state);
    let busy = bar.fill(state | WidgetState::INDETERMINATE);
    let [min_width, height] = track.min_size;
    let stated = |length: Option<f32>| length.filter(|length| length.is_finite());
    Ok(ProgressBarLook {
        // A part that states its fades, or that it has none, changes at
        // once, its transition not read (S §2.5).
        motion: Motion::of(
            r,
            fill.transition.filter(|_| fill.stated_fades().is_none()),
            "progress_bar.fill(NONE).transition",
        ),
        fill: Look::of(&fill, "progress_bar.fill", None)?,
        busy: Look::of(&busy, "progress_bar.fill", None)?,
        label: OneLine::new(r, &bar.label(state), ""),
        label_room: [bar.label_gap, bar.label_end_inset]
            .map(|length| stated(length).unwrap_or_default()),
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
/// where the filled part states a `transition` and no `fades`. A part
/// shorter than it is high is the end of one as long as it is high, cut at
/// the value, so that its corners stay the groove's (Breeze's
/// `drawProgressBarContentsControl`).
/// [`Self::label`] shows the value's text beside it.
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
/// Ok(ProgressBar::new(resolved, Some(loaded))?
///     .label(format!("{:.0}%", loaded * 100.0))
///     .width(200.0)
///     .into())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct ProgressBar {
    look: ProgressBarLook,
    /// [`Self::look`] disabled.
    disabled: ProgressBarLook,
    enabled: bool,
    /// The share filled, from 0 to 1; `None` while unknown.
    value: Option<f32>,
    /// The value's text, where the application shows one.
    label: Option<String>,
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
            look: progress_bar_look(r, true)?,
            disabled: progress_bar_look(r, false)?,
            enabled: true,
            value: value.map(|value| {
                if value.is_nan() {
                    0.0
                } else {
                    value.clamp(0.0, 1.0)
                }
            }),
            label: None,
            width: Length::Fill,
        })
    }

    /// The value's text, "40%" (KDE's bars show it), in
    /// `progress_bar.label`: at the bar's end, at its start under a theme
    /// read from right to left, centred in a box as wide as the wider of it
    /// and "100%", the groove `progress_bar.label_gap` from the box and the
    /// box `progress_bar.label_end_inset` from the bar's edge (none where
    /// the theme leaves them unstated). The bar is then as high as the text
    /// where that is higher than the groove, which lies in the middle. An
    /// empty text keeps its room; a bar whose value is unknown shows none
    /// and keeps none. The text's font is the theme's with the
    /// `system-fonts` feature, the renderer's own without it.
    #[must_use]
    pub fn label(self, label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..self
        }
    }

    /// Whether the bar is drawn enabled; a disabled one asks its groove, its
    /// filled part and its text with `DISABLED`.
    #[must_use]
    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    /// The bar's width.
    #[must_use]
    pub fn width(self, width: impl Into<Length>) -> Self {
        Self {
            width: width.into(),
            ..self
        }
    }

    /// The look drawn.
    fn look(&self) -> &ProgressBarLook {
        if self.enabled {
            &self.look
        } else {
            &self.disabled
        }
    }

    /// The text drawn: none while the value is unknown.
    fn line(&self) -> Option<OneLine<'_, iced_core::Font>> {
        self.value?;
        let label = self.label.as_deref()?;
        Some(self.look().label.with_content(label))
    }
}

/// A known value, on its way where the theme moves it, and the time of the
/// last frame.
#[derive(Default)]
struct State(Option<(Fade<f32>, Instant)>);

/// The groove, then the text where the bar shows one.
impl<Message, Renderer> Widget<Message, Theme, Renderer> for ProgressBar
where
    Renderer: text::Renderer<Font = iced_core::Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.line()
            .iter()
            .map(|line| Tree::new(line as &dyn Widget<Message, Theme, Renderer>))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let line = self.line();
        let lines: Vec<&dyn Widget<Message, Theme, Renderer>> =
            line.iter().map(|line| line as _).collect();
        tree.diff_children(&lines);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let look = self.look();
        let limits = match look.min_width {
            Some(width) => limits.min_width(width),
            None => *limits,
        };
        let line = self.line().zip(tree.children.first_mut());
        let Some((mut line, tree)) = line else {
            let size = limits.resolve(self.width, look.height, Size::new(0.0, look.height));
            let groove = layout::Node::new(size);
            return layout::Node::with_children(size, vec![groove]);
        };
        // The whole text's box on whole pixels, as Qt's font metrics give it.
        let whole = line.size_of(WHOLE, renderer);
        let own = self
            .label
            .as_deref()
            .map_or(Size::ZERO, |own| line.size_of(own, renderer));
        let room = whole.width.max(own.width).ceil();
        let height = look.height.max(whole.height);
        let size = limits.resolve(self.width, height, Size::new(0.0, height));
        let [gap, inset] = look.label_room;
        let width = (size.width - room - gap - inset).max(0.0);
        let text = Widget::<Message, Theme, Renderer>::layout(
            &mut line,
            tree,
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(room, size.height)),
        );
        let start = if look.rtl {
            inset
        } else {
            size.width - inset - room
        };
        let at = Point::new(
            start + (room - text.size().width) / 2.0,
            (size.height - text.size().height) / 2.0,
        );
        let groove = layout::Node::new(Size::new(width, look.height)).move_to(Point::new(
            if look.rtl { size.width - width } else { 0.0 },
            ((size.height - look.height) / 2.0).floor(),
        ));
        layout::Node::with_children(size, vec![groove, text.move_to(at)])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(((mut line, tree), layout)) = self
            .line()
            .zip(tree.children.first_mut())
            .zip(layout.children().nth(1))
        {
            Widget::<Message, Theme, Renderer>::operate(
                &mut line, tree, layout, renderer, operation,
            );
        }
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
        shown.go(value, self.look().motion, *now);
        *last = *now;
        shown.request_frames(*now, shell);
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
        let look = self.look();
        let mut parts = layout.children();
        let Some(bounds) = parts.next().map(|groove| groove.bounds()) else {
            return;
        };
        if let Some(((line, tree), layout)) =
            self.line().zip(tree.children.first()).zip(parts.next())
        {
            Widget::<Message, Theme, Renderer>::draw(
                &line, tree, renderer, theme, style, layout, cursor, viewport,
            );
        }
        paint_part(renderer, bounds, &look.track);
        let [top, right, bottom, left] = look.padding;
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
            paint_part(renderer, room, &look.busy);
            return;
        };
        let value = match state_of::<State>(tree) {
            Some(State(Some((shown, now)))) if look.motion.is_some() => {
                shown.look(*now).clamp(0.0, 1.0)
            }
            _ => value,
        };
        let width = value * room.width;
        if width > 0.0 {
            let filled = |width: f32| Rectangle {
                x: if look.rtl {
                    room.x + room.width - width
                } else {
                    room.x
                },
                width,
                ..room
            };
            let least = room.height.min(room.width);
            if width >= least {
                paint_part(renderer, filled(width), &look.fill);
            } else if let Some(clip) = filled(width).intersection(viewport) {
                renderer.with_layer(clip, |renderer| {
                    paint_part(renderer, filled(least), &look.fill);
                });
            }
        }
    }
}

impl<'a, Message, Renderer> From<ProgressBar> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = iced_core::Font> + 'a,
{
    fn from(bar: ProgressBar) -> Self {
        Element::new(bar)
    }
}

#[cfg(test)]
mod tests;
