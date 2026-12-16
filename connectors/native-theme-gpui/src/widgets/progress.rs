//! `ProgressBar` (gpui-widgets spec §2.5): gpui-base's headless progress indicator,
//! painted from `ProgressBarWidget`.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, Hsla, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    div, ease_in_out, prelude::FluentBuilder as _, px, relative,
};
use gpui_base::{
    LayoutDirection, LogicalStyledExt as _, Progress as BaseProgress, ProgressIndicator,
    ProgressTrack, Transition, transition,
};
use gpui_component::{ActiveTheme as _, StyledExt as _};

use super::{Part, PartBounds, PartFrame, ThemeSource, finite, length, line_widths, part_bounds};
use crate::{Mapped, control_line, fill, radius};

/// The bar's height where the theme states none: gpui-component's own at
/// its default `Size::Medium`, 8 (progress/progress.rs:106).
const UPSTREAM_HEIGHT: f32 = 8.;

/// The bar's least width where the theme states none: gpui-component's
/// `Progress` sets none (progress/progress.rs, `RenderOnce for Progress`).
const UPSTREAM_MIN_WIDTH: f32 = 0.;

/// The period of an indeterminate bar's sweep, which the model does not
/// state: gpui-component's `Animation::new(Duration::from_secs(1)).repeat()`
/// (progress/progress.rs:160).
const LOADING_PERIOD: Duration = Duration::from_secs(1);

/// How far in from either end of the track a still indeterminate fill
/// stands under reduced motion: gpui-component's `relative(0.325)`
/// (progress/progress.rs:174-175).
const LOADING_STILL_INSET: f32 = 0.325;

/// Where an indeterminate bar's fill lies at `delta` of its sweep, as the
/// fractions of the track left before its start and after its end:
/// gpui-component's `progress-loading` motion (progress/progress.rs:161-168),
/// the end running out over the whole turn, `ease_in_out(1 − delta)` short of
/// the track's end, and the start following over its second half,
/// `ease_in_out((delta − 0.5) / 0.5)` from the track's start.
fn loading_span(delta: f32) -> (f32, f32) {
    let start = if delta > 0.5 {
        ease_in_out(((delta - 0.5) / 0.5).clamp(0., 1.))
    } else {
        0.
    };
    (start, ease_in_out(1. - delta))
}

/// What a progress bar paints, from `ProgressBarWidget`
/// (`docs/archive/todo_gpui-widgets-spec.md` §2.5).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProgressBarLook {
    /// `progress_bar.track(NONE).min_size[1]`: the bar's height, frame
    /// included; gpui-component's own, 8, where the theme states none.
    pub height: Pixels,
    /// `progress_bar.track(NONE).min_size[0]`; none, 0, where the theme
    /// states none, as gpui-component's.
    pub min_width: Pixels,
    /// `progress_bar.track(NONE).corners`.
    pub radius: Pixels,
    /// `progress_bar.track(NONE).stroke.width`; the widest side's where the
    /// theme states the line on some sides only (`border_sides`).
    pub border_width: Pixels,
    /// The line's width on each side, top, right, bottom, left, where the
    /// theme states it per side and the sides differ; `None` where
    /// `border_width` is every side's.
    pub border_sides: Option<[Pixels; 4]>,
    /// `progress_bar.track(NONE).stroke.color`.
    pub border: Hsla,
    /// `progress_bar.track(NONE).fill`.
    pub track: Hsla,
    /// `progress_bar.fill(NONE).fill`.
    pub fill: Hsla,
}

impl ProgressBarLook {
    /// The look of a progress bar of a 0.8.0 theme, each field read at its
    /// home: the track's `progress_bar.track(NONE)` (its minimum height, an
    /// exact height being stated as its minimum and maximum, its minimum
    /// width, corners, stroke and fill) and the fill's
    /// `progress_bar.fill(NONE).fill`.
    ///
    /// A size the theme leaves unstated is gpui-component's own.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where the theme leaves one of the
    /// others unstated, states it in a form gpui cannot draw, or gives a
    /// length that is not finite.
    pub fn of(r: &native_theme::ResolvedTheme) -> Mapped<Self> {
        use native_theme::WidgetState;
        let p = &r.progress_bar;
        let track = p.track(WidgetState::NONE);
        let (border, border_widths) =
            control_line(&track, "progress_bar.track(NONE).stroke.color")?;
        finite(
            Self::from_reads(&ProgressBarReads {
                height: track.min_size[1],
                min_width: track.min_size[0],
                radius: radius(&track, "progress_bar.track(NONE).corners")?,
                border_widths,
                border,
                track: fill(&track, "progress_bar.track(NONE).fill")?,
                fill: fill(&p.fill(WidgetState::NONE), "progress_bar.fill(NONE).fill")?,
            }),
            "progress_bar.track(NONE)",
        )
    }

    fn from_reads(p: &ProgressBarReads) -> Option<Self> {
        let (border_width, border_sides) = line_widths(p.border_widths)?;
        Some(Self {
            height: length(p.height.unwrap_or(UPSTREAM_HEIGHT))?,
            min_width: length(p.min_width.unwrap_or(UPSTREAM_MIN_WIDTH))?,
            radius: length(p.radius)?,
            border_width,
            border_sides,
            border: p.border,
            track: p.track,
            fill: p.fill,
        })
    }
}

/// The values [`ProgressBarLook::of`] builds the look from; a size `None`
/// where the theme states none.
struct ProgressBarReads {
    height: Option<f32>,
    min_width: Option<f32>,
    radius: f32,
    border_widths: [f32; 4],
    border: Hsla,
    track: Hsla,
    fill: Hsla,
}

/// A progress bar whose track, fill and frame are `ProgressBarWidget`'s
/// (`docs/archive/todo_gpui-widgets-spec.md` §2.5), on gpui-base's headless
/// `Progress`: it reports itself as a progress indicator with its value out
/// of 100. The fill follows a new value over `progress_bar.fill(NONE)`'s
/// `transition` where the theme states one (on KDE none: it jumps, K55),
/// else on gpui-component's eased transition (progress/progress.rs:116-123).
/// A [`loading`](Self::loading) bar is indeterminate: where the theme
/// states `indeterminate_stripes`, the stripes fill the bar and move
/// ([`Stripes`], K56); else its fill sweeps across the track on
/// gpui-component's motion.
///
/// The fill runs from the start edge of the layout direction
/// (`LayoutDirection::global`), the right in a right-to-left layout, and a
/// loading fill sweeps from it, as gpui-component's (gpui-component 0.10.0
/// progress/progress.rs, `inset_s` and the `progress-loading` motion).
///
/// As wide as its container, and at least `min_width`. Without a native
/// theme it renders gpui-component's `Progress`.
pub struct ProgressBar {
    id: ElementId,
    value: f32,
    label: Option<SharedString>,
    loading: bool,
    style: StyleRefinement,
    observer: Option<PartBounds>,
}

impl ProgressBar {
    /// A new bar at 0.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            label: None,
            loading: false,
            style: StyleRefinement::default(),
            observer: None,
        }
    }

    /// Hands `observer` the bounds of the fill as a frame lays it out
    /// ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    /// The value, in percent, clamped to 0–100.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = if value.is_finite() {
            value.clamp(0., 100.)
        } else {
            0.
        };
        self
    }

    /// Whether the bar is indeterminate. The value is then ignored: the
    /// theme's stripes move over the bar where it states them, and stand
    /// still under reduced motion; else the fill, in the theme's colours and
    /// radius, sweeps across the track once a second on gpui-component's own
    /// motion (progress/progress.rs:154-165), and stands still in the middle
    /// of the track under reduced motion (`App::reduce_motion`, :166-169). It
    /// reports itself as an indeterminate progress indicator, with no value.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The name a screen reader announces.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn fallback(self) -> AnyElement {
        gpui_component::progress::Progress::new(self.id)
            .value(self.value)
            .loading(self.loading)
            .when_some(self.label, |bar, label| bar.accessibility_label(label))
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for ProgressBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(look) = ThemeSource::of(cx).and_then(|t| t.look(ProgressBarLook::of)) else {
            return self.fallback();
        };
        let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let (stated, stripes) = (value_motion(r), Stripes::of(r));
        let Ok(frames) = Frames::of(r, &look, self.loading) else {
            return self.fallback();
        };
        let motion = cx.theme().motion_tokens();
        let policy = match stated {
            Some(stated) => super::frame::Motion::policy(stated),
            None => Transition::new(motion.duration_normal).easing(motion.easing_move.clone()),
        };
        let shown = transition(
            (self.id.clone(), "indicator"),
            self.value,
            policy,
            window,
            cx,
        );
        let loading = self.loading;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let stripes = stripes.filter(|_| loading);
        let indicator = ProgressIndicator::new()
            .absolute()
            .top_0()
            .h_full()
            .child(frames.fill.absolute().size_full())
            .child(
                div()
                    .absolute()
                    .size_full()
                    .debug_selector(|| "native-progress-fill".into()),
            )
            .children(
                self.observer
                    .as_ref()
                    .map(|o| part_bounds(Part::Fill, o, px(0.))),
            );
        // As gpui-component lays its indicator out (progress/progress.rs:156-180):
        // sweeping from the start edge, still in the middle under reduced
        // motion, or as wide as the value from the start edge.
        let indicator = if let Some(stripes) = stripes {
            let radius = look.radius;
            let still = cx.reduce_motion();
            let painted = move |shift: f32| {
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, (), window, _| stripes.paint(bounds, radius, shift, rtl, window),
                )
                .absolute()
                .size_full()
            };
            let striped = ProgressIndicator::new()
                .absolute()
                .size_full()
                .child(
                    div()
                        .absolute()
                        .size_full()
                        .debug_selector(|| "native-progress-stripes".into()),
                )
                .children(
                    self.observer
                        .as_ref()
                        .map(|o| part_bounds(Part::Fill, o, px(0.))),
                );
            if still {
                striped.child(painted(0.)).into_any_element()
            } else {
                striped
                    .with_animation(
                        "native-theme-progress-stripes",
                        Animation::new(stripes.period).repeat(),
                        move |bar, delta| bar.child(painted(delta)),
                    )
                    .into_any_element()
            }
        } else if loading && !cx.reduce_motion() {
            indicator
                .with_animation(
                    "native-theme-progress-loading",
                    Animation::new(LOADING_PERIOD).repeat(),
                    move |bar, delta| {
                        let (start, end) = loading_span(delta);
                        if rtl {
                            bar.right(relative(start)).left(relative(end))
                        } else {
                            bar.left(relative(start)).right(relative(end))
                        }
                    },
                )
                .into_any_element()
        } else if loading {
            indicator
                .left(relative(LOADING_STILL_INSET))
                .right(relative(LOADING_STILL_INSET))
                .into_any_element()
        } else {
            indicator
                .inset_s(px(0.), cx)
                .w(relative((shown / 100.).clamp(0., 1.)))
                .into_any_element()
        };
        BaseProgress::new(self.id)
            .value(self.value)
            .indeterminate(loading)
            .when_some(self.label, |bar, label| bar.accessibility_label(label))
            .relative()
            .w_full()
            .min_w(look.min_width)
            .h(look.height)
            .refine_style(&self.style)
            .debug_selector(|| "native-progress".into())
            // The track, the fill `track_height` tall across it from its start,
            // and the track's line over both, as it edges the bar, not a box
            // the fill sits inside; but under a fill whose own line the
            // theme states, as Breeze draws the one groove over the other.
            .child(
                ProgressTrack::new()
                    .absolute()
                    .size_full()
                    .rounded(look.radius)
                    .overflow_hidden()
                    .child(frames.track.absolute().size_full())
                    .child(indicator),
            )
            .children(frames.edge.map(|edge| edge.absolute().size_full()))
            .into_any_element()
    }
}

/// The bar's boxes: the track's fill and line and the filled part's, each
/// fill ending under its line as the stroke's alignment says.
struct Frames {
    track: PartFrame,
    fill: PartFrame,
    /// The track's line alone, over the filled part, where the theme states
    /// no line of that part's own, none at all included.
    edge: Option<PartFrame>,
}

impl Frames {
    fn of(r: &native_theme::ResolvedTheme, look: &ProgressBarLook, loading: bool) -> Mapped<Self> {
        use native_theme::{Corners, PartStated, PartStyle, WidgetState};
        let rounded = |mut part: PartStyle| {
            part.corners = Corners::uniform(f32::from(look.radius));
            part.stated |= PartStated::CORNERS;
            part
        };
        let p = &r.progress_bar;
        let track = rounded(p.track(WidgetState::NONE));
        let track = || {
            PartFrame::new(&track, "progress_bar.track(NONE).stroke.color")
                .map(|frame| frame.filled([look.track; 3]))
        };
        let state = if loading {
            WidgetState::INDETERMINATE
        } else {
            WidgetState::NONE
        };
        let fill = rounded(p.fill(state));
        let own = fill.stated.contains(PartStated::STROKE);
        let filled = PartFrame::new(&fill, "progress_bar.fill(NONE).stroke.color")?;
        let clear = gpui::transparent_black();
        Ok(Self {
            track: if own {
                track()?
            } else {
                track()?.lined(|_| clear)
            },
            fill: filled.filled([look.fill; 3]),
            edge: if own {
                None
            } else {
                Some(track()?.filled([clear; 3]))
            },
        })
    }
}

/// How a known value's fill goes to a new value: over
/// `progress_bar.fill(NONE)`'s `transition` where the theme states one, so
/// a stated 0 ms jumps, as Breeze's bar does (kde-more.md K55), and so does
/// a curve gpui cannot draw, as the check box's mark appears at once; `None`
/// where the theme states none, and gpui-component's eased transition
/// stays.
fn value_motion(r: &native_theme::ResolvedTheme) -> Option<Option<super::frame::Motion>> {
    use native_theme::{PartStated, WidgetState};
    let fill = r.progress_bar.fill(WidgetState::NONE);
    if !fill.stated.contains(PartStated::TRANSITION) {
        return None;
    }
    Some(super::frame::Motion::of_part(&fill).flatten())
}

/// An indeterminate bar's stripes (kde-more.md K56): upright bands
/// `progress_bar.indeterminate_stripes.width` wide over the whole bar,
/// clipped to its rounded box, the first in
/// `progress_bar.fill(INDETERMINATE)`'s fill, every second in the stripes'
/// colour, moving one pair in reading direction each
/// `indeterminate_period_ms`, linearly and without end; still under reduced
/// motion.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stripes {
    width: Pixels,
    colours: [Hsla; 2],
    period: Duration,
}

impl Stripes {
    /// The stripes of a 0.8.0 theme; `None` where it states none, their
    /// width is not above 0, or the indeterminate fill has no colour. Where
    /// the theme states no period, one pair moves in gpui-component's
    /// sweep's, [`LOADING_PERIOD`].
    fn of(r: &native_theme::ResolvedTheme) -> Option<Self> {
        use native_theme::WidgetState;
        let p = &r.progress_bar;
        let stripes = p.indeterminate_stripes.as_ref()?;
        let width = length(stripes.width).filter(|width| *width > px(0.))?;
        let first = fill(
            &p.fill(WidgetState::INDETERMINATE),
            "progress_bar.fill(INDETERMINATE).fill",
        )
        .ok()?;
        let period = match p.indeterminate_period_ms {
            Some(ms) if ms > 0 => Duration::from_millis(u64::from(ms)),
            _ => LOADING_PERIOD,
        };
        Some(Self {
            width,
            colours: [first, crate::hsla(stripes.color)],
            period,
        })
    }

    /// Paints the stripes on `bounds`, rounded by `radius`, moved `shift` of
    /// a pair from the start edge, the right where `rtl`: the bar in the
    /// first colour, then each second band as the bar in the second colour
    /// inside the band's strip, so a band at an end takes the end's corner.
    fn paint(
        &self,
        bounds: gpui::Bounds<Pixels>,
        radius: Pixels,
        shift: f32,
        rtl: bool,
        window: &mut Window,
    ) {
        let [first, second] = self.colours;
        let bar = |colour: Hsla| gpui::fill(bounds, colour).corner_radii(radius);
        window.paint_quad(bar(first));
        let width = f32::from(self.width);
        let (left, right) = (f32::from(bounds.left()), f32::from(bounds.right()));
        let offset = 2. * width * shift.rem_euclid(1.);
        let bands = ((right - left) / width).ceil() as i32;
        for band in (-2..=bands).filter(|band| band.rem_euclid(2) == 1) {
            let from = offset + band as f32 * width;
            let to = from + width;
            let (x0, x1) = if rtl {
                (right - to, right - from)
            } else {
                (left + from, left + to)
            };
            let (x0, x1) = (x0.max(left), x1.min(right));
            if x1 <= x0 {
                continue;
            }
            let strip = gpui::Bounds::from_corners(
                gpui::point(px(x0), bounds.top()),
                gpui::point(px(x1), bounds.bottom()),
            );
            window.with_content_mask(Some(gpui::ContentMask { bounds: strip }), |window| {
                window.paint_quad(bar(second));
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// gpui-component's sweep (progress/progress.rs:161-168): the fill grows
    /// from the track's start over the first half turn, then its start runs
    /// after its end, and the turn ends with the fill gone at the far end.
    #[test]
    fn the_loading_fill_sweeps_from_the_start_to_the_end() {
        assert_eq!(loading_span(0.), (0., 1.));
        assert_eq!(loading_span(0.5), (0., 0.5));
        assert_eq!(loading_span(1.), (1., 0.));
        let (start, end) = loading_span(0.75);
        assert_eq!(start, ease_in_out(0.5));
        assert_eq!(end, ease_in_out(0.25));
    }
}
