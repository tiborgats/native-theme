//! The busy bar whose fill moves as the theme states
//! (`progress_bar.indeterminate_motion`).

use iced_core::time::{Duration, Instant};
use iced_core::{Rectangle, Shell, renderer};
use native_theme::{
    IndeterminateMotion, MotionPreference, ProgressBarWidget, ResolvedTheme, WidgetState,
};

use super::least_length;
use crate::Mapped;
use crate::fade::note_undrawn;
use crate::paint::{Look, paint_part, paint_part_at, rounded_or};
use crate::widgets::row::part_opacity;

/// How a busy bar's fill moves, and the groove it moves in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Moving {
    /// The groove, `progress_bar.track(INDETERMINATE)`; `None` where the bar
    /// has none.
    pub(super) groove: Option<Look>,
    /// The bar that states the motion, whose fill moves; `None` where it
    /// stands still.
    bar: Option<Box<ProgressBarWidget>>,
    /// The least length of a piece at an end of the bar,
    /// `progress_bar.fill(INDETERMINATE).min_size[0]`; none where unstated.
    least: f32,
}

impl Moving {
    /// The motion `r`'s busy bar states, its parts asked with `state`, its
    /// groove on corners of `radius` where the theme states none; `None`
    /// where the theme states no motion. It stands still under less motion
    /// unless the theme states that it ignores it, where the period is
    /// unstated or 0, where it states a list of no piece, and where the curve
    /// of a piece's way draws none or the rests at the ends leave it no time,
    /// which [`crate::widgets::transitions_unmapped`] names.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the groove cannot be drawn.
    pub(super) fn of(r: &ResolvedTheme, state: WidgetState, radius: f32) -> Mapped<Option<Self>> {
        let bar = &r.progress_bar;
        let Some(motion) = &bar.indeterminate_motion else {
            return Ok(None);
        };
        let timed = bar.indeterminate_period_ms.is_some_and(|ms| ms > 0);
        let drawn = !timed || bar.indeterminate_spans(Duration::ZERO).is_some();
        if !drawn {
            note_undrawn("progress_bar.indeterminate_motion");
        }
        let home = "progress_bar.track(INDETERMINATE)";
        let flags = WidgetState::INDETERMINATE;
        let groove = Look::of(&rounded_or(bar.track(state | flags), radius), home, None)?
            .at_opacity(part_opacity(r, state, flags, |s| bar.track(s), home)?);
        let filled = groove.fill().is_some_and(|fill| fill.a > 0.0);
        let shown = filled || !matches!(motion, IndeterminateMotion::Segments(_));
        let empty =
            matches!(motion, IndeterminateMotion::Segments(segments) if segments.is_empty());
        let moves = drawn
            && !empty
            && (bar.indeterminate_ignores_motion == Some(true)
                || r.context.motion == MotionPreference::Full);
        Ok(Some(Self {
            groove: shown.then_some(groove),
            bar: (timed && moves).then(|| Box::new(bar.clone())),
            least: least_length(&bar.fill(state | flags)),
        }))
    }

    /// Whether the fill moves.
    pub(super) fn moves(&self) -> bool {
        self.bar.is_some()
    }

    /// Asks `shell`, `elapsed` after the fill set off, now `now`, for the
    /// frame in which something next changes: the next one, or, between two
    /// pieces, the one in which the next sets off.
    pub(super) fn ask<Message>(
        &self,
        shell: &mut Shell<'_, Message>,
        (elapsed, now): (Duration, Instant),
    ) {
        let Some(bar) = &self.bar else {
            return;
        };
        match until_the_next(bar, elapsed).and_then(|wait| now.checked_add(wait)) {
            Some(next) => shell.request_redraw_at(next),
            None => shell.request_redraw(),
        }
    }

    /// Paints the fill `look` in `room`, the room in the groove, `elapsed`
    /// after it set off: its pieces, from the right where `rtl`, each a part
    /// of its own length, one at an end at least the fill's least, within
    /// `viewport`; over the whole room where it stands still.
    pub(super) fn paint<Renderer: renderer::Renderer>(
        &self,
        renderer: &mut Renderer,
        room: Rectangle,
        look: &Look,
        (elapsed, rtl): (Duration, bool),
        viewport: &Rectangle,
    ) {
        let spans = self
            .bar
            .as_ref()
            .and_then(|bar| bar.indeterminate_spans(elapsed));
        let Some(spans) = spans else {
            paint_part(renderer, room, look);
            return;
        };
        let room = crate::scale::on_pixels(room);
        for span in spans {
            let [start, end] = at_least(span, self.least / room.width);
            let span = if rtl {
                [1.0 - end, 1.0 - start]
            } else {
                [start, end]
            };
            match in_an_end(span, room, look) {
                None => {
                    let [left, right] = span;
                    let piece = Rectangle {
                        x: room.x + left * room.width,
                        width: (right - left) * room.width,
                        ..room
                    };
                    paint_part_at(renderer, piece, look);
                }
                Some((whole, clip)) => {
                    let clip = clip.intersection(viewport);
                    if let Some(clip) = clip.filter(|_| look.draws()) {
                        renderer.with_layer(clip, |renderer| {
                            paint_part_at(renderer, whole, look);
                        });
                    }
                }
            }
        }
    }
}

/// The piece `near` to `far` made `least` long from the end of the bar it
/// stands at where it is shorter, all three parts of the bar's length; one
/// at neither end as it is.
fn at_least([near, far]: [f32; 2], least: f32) -> [f32; 2] {
    let least = least.min(1.0);
    if far - near >= least {
        [near, far]
    } else if near <= 0.0 {
        [0.0, least]
    } else if far >= 1.0 {
        [1.0 - least, 1.0]
    } else {
        [near, far]
    }
}

/// For a piece over the part `left` to `right` of `room` whose own corners
/// would reach out of the room's, as it is shorter than the room is high, so
/// less round, and lies in the curve of an end: what is drawn in its place,
/// and the layer that is cut to. At an end that is as much of the end as the
/// room is high, which a longer piece goes on from; beside one the whole
/// room's part. The layer reaches the whole physical pixels the room's sides
/// touch.
fn in_an_end(
    [left, right]: [f32; 2],
    room: Rectangle,
    look: &Look,
) -> Option<(Rectangle, Rectangle)> {
    let least = room.height.min(room.width);
    let round = look.radii().into_iter().fold(0.0, f32::max);
    let beside = left.min(1.0 - right) * room.width;
    if (right - left) * room.width >= least || beside >= round.min(least / 2.0) {
        return None;
    }
    let far = room.x + room.width;
    let end = Rectangle {
        width: least,
        ..room
    };
    let whole = if left <= 0.0 {
        end
    } else if right >= 1.0 {
        Rectangle {
            x: far - least,
            ..end
        }
    } else {
        room
    };
    let scale = crate::scale::current();
    let down = |at: f32| (at * scale).floor() / scale;
    let up = |at: f32| (at * scale).ceil() / scale;
    let from = if left <= 0.0 {
        down(room.x)
    } else {
        room.x + left * room.width
    };
    let to = if right >= 1.0 {
        up(far)
    } else {
        room.x + right * room.width
    };
    let clip = Rectangle {
        x: from,
        y: down(room.y),
        width: to - from,
        height: up(room.y + room.height) - down(room.y),
    };
    Some((whole, clip))
}

/// How long until the next piece sets off, `elapsed` after the first cycle's
/// start; `None` where the fill is on its way.
fn until_the_next(bar: &ProgressBarWidget, elapsed: Duration) -> Option<Duration> {
    let Some(IndeterminateMotion::Segments(segments)) = &bar.indeterminate_motion else {
        return None;
    };
    let ms = |ms: u32| u128::from(ms) * 1_000_000;
    let period = ms(bar.indeterminate_period_ms?);
    let at = elapsed.as_nanos().checked_rem(period)?;
    if (segments.iter()).any(|piece| (ms(piece.start_ms)..ms(piece.end_ms)).contains(&at)) {
        return None;
    }
    let wait = segments
        .iter()
        .map(|piece| ms(piece.start_ms))
        .filter_map(|start| match start.checked_sub(at) {
            Some(wait) if wait > 0 => Some(wait),
            _ => start.checked_add(period)?.checked_sub(at),
        })
        .min()?;
    u64::try_from(wait).ok().map(Duration::from_nanos)
}

#[cfg(test)]
mod tests;
