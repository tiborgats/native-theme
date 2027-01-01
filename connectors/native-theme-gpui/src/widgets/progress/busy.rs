//! A busy bar whose theme states how its fill moves
//! (`progress_bar.indeterminate_motion`; 0.8.4 spec, K2), at a moment of the clock.

use std::time::Duration;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, relative,
};
use gpui_base::ProgressIndicator;
use native_theme::{Color, IndeterminateMotion, PartStated, PartStyle, ResolvedTheme, WidgetState};

use super::{Dim, ProgressBarLook, least_length};
use crate::Mapped;
use crate::widgets::frame::or_rounded;
use crate::widgets::{Part, PartBounds, PartFrame, ThemeSource, part_bounds};

/// What a busy bar draws at one moment.
#[derive(Clone, Debug)]
pub(super) struct Busy {
    /// The pieces of the fill, each from its start to its end as parts of
    /// the bar's length from the leading edge.
    spans: Vec<[f32; 2]>,
    /// `progress_bar.fill(INDETERMINATE)`.
    fill: PartStyle,
    /// The groove, `progress_bar.track(INDETERMINATE)`, and the colour of its
    /// fill; `None` where it is not drawn.
    groove: Option<(PartStyle, gpui::Hsla)>,
}

impl Busy {
    /// The busy bar `id` of `look` at `state`, none or `DISABLED`, on
    /// `ground`, as it is now; `None` where the theme states no motion that
    /// can be drawn. The next frame is asked for while it moves; it stands
    /// still where the theme's period is 0, and under reduced motion, unless
    /// the theme states that it ignores the preference
    /// (`indeterminate_ignores_motion`).
    pub(super) fn now(
        id: &ElementId,
        look: &ProgressBarLook,
        (state, ground): (WidgetState, Option<Color>),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Self> {
        let reduced = cx.reduce_motion();
        let moves = ThemeSource::of(cx)?.look(|r| {
            let p = &r.progress_bar;
            Ok(
                if p.indeterminate_motion.is_some() && p.indeterminate_period_ms == Some(0) {
                    Some(false)
                } else {
                    p.indeterminate_spans(Duration::ZERO)
                        .map(|_| !reduced || p.indeterminate_ignores_motion == Some(true))
                },
            )
        })??;
        let elapsed = moves.then(|| {
            let now = cx.background_executor().now();
            let since = window.use_keyed_state((id.clone(), "busy-start"), cx, |_, _| now);
            window.request_animation_frame();
            now.saturating_duration_since(*since.read(cx))
        });
        ThemeSource::of(cx)?.look(|r| Self::at(r, look, (state, ground), elapsed))?
    }

    /// The bar `elapsed` after its start, or standing still where that is
    /// `None`: the fill is then the whole bar's.
    fn at(
        r: &ResolvedTheme,
        look: &ProgressBarLook,
        (state, ground): (WidgetState, Option<Color>),
        elapsed: Option<Duration>,
    ) -> Mapped<Option<Self>> {
        let p = &r.progress_bar;
        let spans = match elapsed {
            Some(elapsed) => p.indeterminate_spans(elapsed),
            None => Some(vec![[0., 1.]]),
        };
        let Some(spans) = spans else {
            return Ok(None);
        };
        let state = state | WidgetState::INDETERMINATE;
        let dim = Dim::of(r);
        let radius = f32::from(look.radius);
        let colour = crate::fill_color(&dim.part(state, |s| p.track(s)));
        let shown = !matches!(
            p.indeterminate_motion,
            Some(IndeterminateMotion::Segments(_))
        ) || colour.is_some_and(|colour| colour.a > 0.);
        Ok(Some(Self {
            spans,
            fill: or_rounded(dim.part_over(state, ground, |s| p.fill(s)), radius),
            groove: colour.filter(|_| shown).map(|colour| {
                let track = dim.part_over(state, ground, |s| p.track(s));
                (or_rounded(track, radius), colour)
            }),
        }))
    }

    /// The groove's frame under the fill and its line alone over it, each
    /// where it is drawn: the line lies over the fill unless the fill states
    /// a line of its own.
    pub(super) fn groove(&self) -> Mapped<[Option<PartFrame>; 2]> {
        let Some((track, colour)) = &self.groove else {
            return Ok([None, None]);
        };
        let clear = gpui::transparent_black();
        let frame = || PartFrame::new(track, "progress_bar.track(INDETERMINATE).stroke.color");
        let under = frame()?.filled([*colour; 3], |own| own);
        Ok(if self.fill.stated.contains(PartStated::STROKE) {
            [Some(under), None]
        } else {
            [Some(under.lined(|_| clear)), Some(frame()?.line_only())]
        })
    }

    /// The pieces of the fill over the whole bar, the first told to
    /// `observer`; from the right where `rtl`. None is shorter than
    /// [`least_length`], from the end of the bar it stands at, the near one
    /// where it stands at neither or both.
    pub(super) fn indicator(&self, rtl: bool, observer: Option<&PartBounds>) -> Mapped<AnyElement> {
        let least = least_length(&self.fill);
        let pieces = self
            .spans
            .iter()
            .enumerate()
            .map(|(ix, &[start, end])| {
                let frame =
                    PartFrame::new(&self.fill, "progress_bar.fill(INDETERMINATE).stroke.color")?;
                let from_far = end >= 1. && start > 0.;
                let place = relative(if from_far { 1. - end } else { start });
                Ok(div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(relative(end - start))
                    .when_some(least, |piece, least| piece.min_w(least))
                    .map(|piece| {
                        if rtl == from_far {
                            piece.left(place)
                        } else {
                            piece.right(place)
                        }
                    })
                    .debug_selector(move || format!("native-progress-busy-{ix}"))
                    .child(frame.absolute().size_full())
                    .children(
                        observer
                            .filter(|_| ix == 0)
                            .map(|o| part_bounds(Part::Fill, o, px(0.))),
                    ))
            })
            .collect::<Mapped<Vec<_>>>()?;
        Ok(ProgressIndicator::new()
            .absolute()
            .size_full()
            .children(pieces)
            .into_any_element())
    }
}
