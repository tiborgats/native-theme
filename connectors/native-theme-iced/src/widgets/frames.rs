//! `iced_aw`'s widgets whose look is, in part or whole, builder calls and
//! public fields and no `Style`: [`labeled_frame`] and [`slide_bar`].
//!
//! Requires the `iced_aw` feature.

use iced_aw::widget::{LabeledFrame, SlideBar};
use iced_core::{Background, Color, Length, Theme};
use native_theme::{PartStated, ResolvedTheme, WidgetState};

use crate::borders::stroke_width;
use crate::styles::aw::{self, box_source};
use crate::{Mapped, fill_of};

/// `frame` with the theme's group box line round it: its style
/// [`crate::styles::aw::labeled_frame`], its stroke as wide as
/// `group_box.container(NONE)`'s where the theme states one. Its corners are
/// square whatever the theme states, as the widget draws the line as thin
/// quads of its own. Where the theme states nothing of a group box it changes
/// nothing.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a line or corners iced cannot
/// draw.
pub fn labeled_frame<'a, Message, Renderer>(
    r: &ResolvedTheme,
    frame: LabeledFrame<'a, Message, Theme, Renderer>,
) -> Mapped<LabeledFrame<'a, Message, Theme, Renderer>> {
    let part = r.group_box.container(WidgetState::NONE);
    let frame = if part.stated.contains(PartStated::STROKE) {
        frame.stroke_width(stroke_width(
            &part,
            "group_box.container(NONE).stroke.width",
        )?)
    } else {
        frame
    };
    Ok(frame.style(aw::labeled_frame(r)?))
}

/// `bar` in the theme's slider groove: `slider.track(NONE)`'s fill, line and
/// corners, the part before its value in `slider.active_track(NONE)`'s fill,
/// as high as the track's least height where `bar` sets no height of its
/// own. `SlideBar` has no style and no status, so it looks the same under
/// the pointer, held and at rest; [`crate::widgets::Slider`] is the theme's
/// slider.
///
/// A value the theme leaves unstated stays `bar`'s own, but for the black
/// line `iced_aw` gives every new bar: a groove the theme states no line for
/// has none unless `bar` was given another.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a fill, a line or corners iced
/// cannot draw.
pub fn slide_bar<'a, T, Message>(
    r: &ResolvedTheme,
    bar: SlideBar<'a, T, Message>,
) -> Mapped<SlideBar<'a, T, Message>>
where
    Message: Clone,
{
    let track = r.slider.track(WidgetState::NONE);
    let groove = box_source(
        &track,
        [
            "slider.track(NONE).fill",
            "slider.track(NONE).stroke.color",
            "slider.track(NONE).stroke.width",
            "slider.track(NONE).corners",
        ],
    )?;
    let active = fill_of(
        &r.slider.active_track(WidgetState::NONE),
        "slider.active_track(NONE).fill",
    )?;
    let [_, height] = track.min_size;
    let own = Background::Color(bar.background.unwrap_or(Color::TRANSPARENT));
    // `iced_aw`'s own line, which the theme's groove has not; another is one
    // the application gave the bar.
    let new = SlideBar::new(0.0..=1.0_f32, 0.0, |_| ());
    let own_width = if (bar.border_width, bar.border_color) == (new.border_width, new.border_color)
    {
        0.0
    } else {
        bar.border_width
    };
    let (_, border_color, border_width, border_radius) =
        groove.or((own, bar.border_color, own_width, bar.border_radius));
    let mut bar = bar;
    bar.height = bar.height.or(height.map(Length::Fixed));
    bar.color = active.unwrap_or(bar.color);
    bar.background = groove.background.or(bar.background);
    bar.border_color = border_color;
    bar.border_width = border_width;
    bar.border_radius = border_radius;
    Ok(bar)
}

#[cfg(test)]
mod tests;
