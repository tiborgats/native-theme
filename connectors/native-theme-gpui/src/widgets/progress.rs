//! `ProgressBar` (gpui-widgets spec §2.5): gpui-base's headless progress indicator,
//! painted from `ProgressBarWidget`.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Div, ElementId, Hsla, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    div, ease_in_out, prelude::FluentBuilder as _, px, relative,
};
use gpui_base::{
    LayoutDirection, LogicalStyledExt as _, Progress as BaseProgress, ProgressIndicator,
    ProgressTrack, Transition, transition,
};
use gpui_component::{ActiveTheme as _, StyledExt as _};
use native_theme::{Color, WidgetState};

use super::dim::Dim;
use super::frame::painted_fill;
use super::{
    A11yDisabled, LabelFont, Part, PartBounds, PartFrame, ThemeSource, finite, length, line_widths,
    part_bounds,
};
use crate::{FrameLine, Mapped, frame_line, radius};

mod busy;

/// The bar's height where the theme states none: gpui-component's own at
/// its default `Size::Medium`, 8 (progress/progress.rs:114).
const UPSTREAM_HEIGHT: f32 = 8.;

/// The bar's least width where the theme states none: gpui-component's
/// `Progress` sets none (progress/progress.rs, `RenderOnce for Progress`).
const UPSTREAM_MIN_WIDTH: f32 = 0.;

/// The period of an indeterminate bar's sweep, which the model does not
/// state: gpui-component's `Animation::new(Duration::from_secs(1)).repeat()`
/// (progress/progress.rs:169).
const LOADING_PERIOD: Duration = Duration::from_secs(1);

/// How far in from either end of the track a still indeterminate fill
/// stands under reduced motion: gpui-component's `relative(0.325)`
/// (progress/progress.rs:183-184).
const LOADING_STILL_INSET: f32 = 0.325;

/// Where an indeterminate bar's fill lies at `delta` of its sweep, as the
/// fractions of the track left before its start and after its end:
/// gpui-component's `progress-loading` motion (progress/progress.rs:170-177),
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

/// What a progress bar paints, from `ProgressBarWidget`: gpui-component's own
/// draws its track as the fill at a fifth of its alpha, and no frame.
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
    /// `progress_bar.track(NONE).stroke.color`; where the theme states the
    /// sides in colours of their own, that of the round ends
    /// (`border_colors`).
    pub border: Hsla,
    /// The line's colour on each side, top, right, bottom, left, where the
    /// sides differ in it; `None` where `border` is every side's.
    pub border_colors: Option<[Hsla; 4]>,
    /// `progress_bar.track(NONE).fill`; of a fill with linear gradients what
    /// lies under them, transparent for gradients alone, which the widget
    /// paints over it. So is `fill`.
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
        Self::at(r, WidgetState::NONE, r.colors.window.background)
    }

    /// [`ProgressBarLook::of`] with `state`, none or `DISABLED`, added to
    /// both parts' own, on `ground`.
    pub(super) fn at(
        r: &native_theme::ResolvedTheme,
        state: WidgetState,
        ground: Option<Color>,
    ) -> Mapped<Self> {
        let p = &r.progress_bar;
        let dim = Dim::of(r);
        let track = dim.part(state, |s| p.track(s));
        let filled = dim.part_over(state, ground, |s| p.fill(s));
        let line = dim.part_over(state, ground, |s| p.track(s));
        let line = frame_line(&line, "progress_bar.track(NONE).stroke.color")?;
        finite(
            Self::from_reads(&ProgressBarReads {
                height: track.min_size[1],
                min_width: track.min_size[0],
                radius: radius(&track, "progress_bar.track(NONE).corners")?,
                line,
                track: painted_fill(&track, "progress_bar.track(NONE).fill")?,
                fill: painted_fill(&filled, "progress_bar.fill(NONE).fill")?,
            }),
            "progress_bar.track(NONE)",
        )
    }

    fn from_reads(p: &ProgressBarReads) -> Option<Self> {
        let (border_width, border_sides) = line_widths(p.line.widths)?;
        Some(Self {
            height: length(p.height.unwrap_or(UPSTREAM_HEIGHT))?,
            min_width: length(p.min_width.unwrap_or(UPSTREAM_MIN_WIDTH))?,
            radius: length(p.radius)?,
            border_width,
            border_sides,
            border: p.line.color,
            border_colors: p.line.colors,
            track: p.track,
            fill: p.fill,
        })
    }
}

/// The text beside a bar's groove that says its value
/// ([`ProgressBar::show_value`]): `progress_bar.label`, its box
/// `label_gap` after the groove, the theme's space between widgets
/// (`layout.widget_gap`) where that is unstated, and `label_end_inset`
/// before the bar's edge, at the edge where that is unstated.
#[derive(Debug)]
pub(super) struct ValueText {
    font: LabelFont,
    /// The text's colour; gpui's own where none is stated.
    pub(super) colour: Option<Hsla>,
    gap: Option<Pixels>,
    end_inset: Option<Pixels>,
}

impl ValueText {
    /// The text at `state`; where `progress_bar.label` states no font, the
    /// body text's (`typography.body`), and no colour, the body text's, as
    /// `ProgressBarWidget::label` says.
    pub(super) fn of(r: &native_theme::ResolvedTheme, state: WidgetState) -> Mapped<Self> {
        let p = &r.progress_bar;
        let dim = Dim::of(r);
        let label = dim.text(state, |s| p.label(s));
        let body = &r.typography.body;
        let line_height = r.typography.line_height_multiplier;
        let font = match LabelFont::of(&label, line_height, "progress_bar.label") {
            Ok(font) => font,
            Err(_) => LabelFont::of(body, line_height, "typography.body")?,
        };
        Ok(Self {
            font,
            colour: crate::text_color_of(&label)
                .or_else(|| crate::text_color_of(body).map(|own| dim.own_label(state, own))),
            gap: p.label_gap.or(r.layout.widget_gap).and_then(length),
            end_inset: p.label_end_inset.and_then(length),
        })
    }

    /// The box of the text for `value`, as wide as the wider of the text and
    /// "100%", the text centred in it, so that the groove keeps its length
    /// while the value grows; on its right the bar's edge, on its left where
    /// `rtl`.
    fn draw(self, value: f32, rtl: bool) -> Div {
        // Whole percents, cut, as `QProgressBar` shows them (K761).
        let text = format!("{}%", value as u32);
        self.font
            .text()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .whitespace_nowrap()
            .debug_selector(|| "native-progress-value".into())
            .when_some(self.colour, |label, colour| label.text_color(colour))
            .when_some(
                self.gap,
                |label, gap| {
                    if rtl { label.mr(gap) } else { label.ml(gap) }
                },
            )
            .when_some(self.end_inset, |label, inset| {
                if rtl {
                    label.ml(inset)
                } else {
                    label.mr(inset)
                }
            })
            .child(self.font.room_for(self.font.weight, ["100%".into()]))
            .child(
                div()
                    .debug_selector(|| "native-progress-value-text".into())
                    .child(text),
            )
    }

    /// The text for `value` above the groove, `gap` between the two, from
    /// the bar's start: the theme states no place along the bar.
    fn above(self, value: f32, cx: &App) -> Div {
        self.font
            .text()
            .flex_none()
            .w_full()
            .whitespace_nowrap()
            .text_start(cx)
            .debug_selector(|| "native-progress-value-text".into())
            .when_some(self.colour, |label, colour| label.text_color(colour))
            .when_some(self.gap, |label, gap| label.mb(gap))
            .child(format!("{}%", value as u32))
    }
}

/// The values [`ProgressBarLook::of`] builds the look from; a size `None`
/// where the theme states none.
struct ProgressBarReads {
    height: Option<f32>,
    min_width: Option<f32>,
    radius: f32,
    line: FrameLine,
    track: Hsla,
    fill: Hsla,
}

/// A progress bar whose track, fill and frame are `ProgressBarWidget`'s, where
/// gpui-component's are its own ([`ProgressBarLook`]), on gpui-base's headless
/// `Progress`: it reports itself as a progress indicator with its value out
/// of 100. The fill follows a new value over `progress_bar.fill(NONE)`'s
/// `transition` where the theme states one (on KDE none: it jumps, K55),
/// else on gpui-component's eased transition (progress/progress.rs:126-133).
/// It is never shorter than that part's `min_size[0]`, at 0 too.
/// A [`loading`](Self::loading) bar is indeterminate: where the theme states
/// `progress_bar.indeterminate_motion`, its fill in
/// `progress_bar.fill(INDETERMINATE)` moves as that says
/// (`ProgressBarWidget::indeterminate_spans`), over no groove where its
/// motion is `Segments` and `progress_bar.track(INDETERMINATE)` shows no
/// fill; else where it states `indeterminate_stripes`, the stripes fill the
/// bar and move (`Stripes`, K56); else its fill sweeps across the track on
/// gpui-component's motion.
///
/// The fill runs from the start edge of the layout direction
/// (`LayoutDirection::global`), the right in a right-to-left layout, and a
/// loading fill sweeps from it, as gpui-component's (gpui-component 0.10.0
/// progress/progress.rs, `inset_s` and the `progress-loading` motion).
///
/// With [`show_value`](Self::show_value), where the theme states
/// `progress_bar.label_layout` `QProgressBar` (kde-breeze), the value stands
/// beside the groove, at the bar's end, as `QProgressBar` shows it
/// (kde-more.md K237): the bar stays as wide, its groove shorter by the
/// text, `progress_bar.label_gap` and `label_end_inset`, and is as high as
/// the taller of the two. Under `GtkProgressBar` it stands above the
/// groove, from the bar's start, `label_gap` between the two, and the groove
/// is as wide as the bar. Where the theme leaves the layout unstated, the
/// bar shows no value, as gpui-component's `Progress`. A
/// disabled bar ([`disabled`](Self::disabled)) asks every part with
/// `DISABLED`, and `colors.disabled_opacity` dims a part the theme states
/// no disabled look for, the fill and the lines over the
/// [`backdrop`](Self::backdrop), which no theme can tell: a bar on a card or
/// in a dialog names it.
///
/// As wide as its container, and at least `min_width`. Without a native
/// theme it renders gpui-component's `Progress`.
pub struct ProgressBar {
    id: ElementId,
    value: f32,
    label: Option<SharedString>,
    loading: bool,
    shows_value: bool,
    disabled: bool,
    backdrop: Option<Hsla>,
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
            shows_value: false,
            disabled: false,
            backdrop: None,
            style: StyleRefinement::default(),
            observer: None,
        }
    }

    /// Whether the value is written beside or above the groove, "40%", where
    /// the theme states `progress_bar.label_layout`; off by default. A
    /// [`loading`](Self::loading) bar has neither the text nor room for it.
    #[must_use]
    pub fn show_value(mut self, show: bool) -> Self {
        self.shows_value = show;
        self
    }

    /// Whether the bar is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The opaque colour under the bar, which a disabled one's fill and
    /// lines are faded over, as [`Slider::backdrop`](super::Slider::backdrop):
    /// the card's or the dialog's it stands on; the window's,
    /// `colors.window.background`, where not given.
    #[must_use]
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.backdrop = Some(backdrop);
        self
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

    /// Whether the bar is indeterminate. The value is then ignored: the fill
    /// moves as the theme's `indeterminate_motion` states, or its stripes move
    /// over the bar where it states them; both stand still, the former as the
    /// whole bar, where the theme's period is 0, and under reduced motion
    /// unless the theme states `indeterminate_ignores_motion`
    /// (kde-breeze's, K56, K110); else the fill, in the theme's colours and
    /// radius, sweeps across the track once a second on gpui-component's own
    /// motion (progress/progress.rs:166-181), and stands still in the middle
    /// of the track under reduced motion (`App::reduce_motion`, :182-185). It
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
        let state = if self.disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let backdrop = self.backdrop.map(|colour| {
            let gpui::Rgba { r, g, b, a } = colour.into();
            Color::new(r, g, b, a)
        });
        let ground = |r: &native_theme::ResolvedTheme| backdrop.or(r.colors.window.background);
        let look =
            ThemeSource::of(cx).and_then(|t| t.look(|r| ProgressBarLook::at(r, state, ground(r))));
        let Some(look) = look else {
            return self.fallback();
        };
        let laid = ThemeSource::of(cx)
            .and_then(|t| t.look(|r| Ok(r.progress_bar.label_layout)))
            .flatten();
        // Whether the text stands above the groove, else beside it.
        let above = match laid {
            Some(native_theme::ProgressLabelLayout::QProgressBar) => Some(false),
            Some(native_theme::ProgressLabelLayout::GtkProgressBar) => Some(true),
            _ => None,
        };
        let text = match above.filter(|_| self.shows_value && !self.loading) {
            Some(above) => {
                match ThemeSource::of(cx).and_then(|t| t.look(|r| ValueText::of(r, state))) {
                    Some(text) => Some((text, above)),
                    None => return self.fallback(),
                }
            }
            None => None,
        };
        let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let (stated, stripes) = (value_motion(r), Stripes::of(r, state, ground(r)));
        let short_fill = r.progress_bar.short_fill;
        let least = least_length(&r.progress_bar.fill(state));
        let Ok(frames) = Frames::of(r, &look, (state, ground(r)), self.loading) else {
            return self.fallback();
        };
        let on = ground(r);
        let rtl = LayoutDirection::global(cx).is_rtl();
        let busy = if self.loading {
            busy::Busy::now(&self.id, &look, (state, on), window, cx)
        } else {
            None
        };
        let drawn = |busy: busy::Busy| -> Mapped<_> {
            let indicator = busy.indicator(rtl, self.observer.as_ref())?;
            Ok((indicator, busy.groove()?))
        };
        let Ok(busy) = busy.map(drawn).transpose() else {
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
        let stripes = stripes.filter(|_| loading);
        // Breeze's cut (`progress_bar.short_fill`, kde-more.md K924): a fill
        // no longer than the groove is thick is the fill as long as the
        // groove is thick, from the start, cut straight at its own length.
        let cut = !loading && short_fill == Some(native_theme::ProgressShortFill::BreezeCut);
        let fill = if cut {
            frames
                .fill
                .absolute()
                .top_0()
                .bottom_0()
                .inset_s(px(0.), cx)
                .w_full()
                .min_w(look.height)
        } else {
            frames.fill.absolute().size_full()
        };
        let indicator = ProgressIndicator::new()
            .absolute()
            .top_0()
            .h_full()
            .when(cut, |indicator| indicator.overflow_hidden())
            .child(fill)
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
        // As gpui-component lays its indicator out (progress/progress.rs:165-190):
        // sweeping from the start edge, still in the middle under reduced
        // motion, or as wide as the value from the start edge.
        let (busy, own_groove) = busy.unzip();
        let indicator = if let Some(busy) = busy {
            busy
        } else if let Some(stripes) = stripes {
            let radius = look.radius;
            let reduced = cx.reduce_motion();
            let still = reduced && !stripes.ignores_motion;
            // gpui's animations stand still under reduced motion; stripes
            // that move whatever the motion run on the clock, from the
            // first frame that drew them.
            let clocked = (reduced && !still)
                .then(|| {
                    let now = cx.background_executor().now();
                    let since =
                        window.use_keyed_state((self.id.clone(), "stripes-start"), cx, |_, _| now);
                    stripes.period.map(|period| {
                        let elapsed = now.saturating_duration_since(*since.read(cx));
                        (elapsed.as_secs_f64() / period.as_secs_f64()).fract() as f32
                    })
                })
                .flatten();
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
            match (clocked, stripes.period.filter(|_| !still)) {
                (Some(shift), _) => {
                    window.request_animation_frame();
                    striped.child(painted(shift)).into_any_element()
                }
                (None, None) => striped.child(painted(0.)).into_any_element(),
                (None, Some(period)) => striped
                    .with_animation(
                        "native-theme-progress-stripes",
                        Animation::new(period).repeat(),
                        move |bar, delta| bar.child(painted(delta)),
                    )
                    .into_any_element(),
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
                .when_some(least, |indicator, least| indicator.min_w(least))
                .into_any_element()
        };
        let bar = BaseProgress::new(self.id)
            .value(self.value)
            .indeterminate(loading)
            .when_some(self.label, |bar, label| bar.accessibility_label(label))
            .relative()
            .w_full()
            .min_w(look.min_width)
            .debug_selector(|| "native-progress".into());
        // The track, the fill `track_height` tall across it from its start,
        // and the track's line over both, as it edges the bar, not a box the
        // fill sits inside; but under a fill whose own line the theme states,
        // as Breeze draws the one groove over the other.
        // The groove's frame lies beside the rounded clip of the fill, not
        // in it: GPUI Fast lays a clip's coverage over its children's own
        // antialiased edges, which would thin the groove's round ends.
        let [groove, edge] = own_groove.unwrap_or([Some(frames.track), frames.edge]);
        let groove = groove.map(|groove| groove.absolute().size_full());
        let track = ProgressTrack::new()
            .absolute()
            .size_full()
            .rounded(look.radius)
            .overflow_hidden()
            .child(indicator);
        let edge = edge.map(|edge| edge.absolute().size_full());
        let bar = match text {
            None => bar
                .h(look.height)
                .refine_style(&self.style)
                .children(groove)
                .child(track)
                .children(edge),
            Some((text, above)) => {
                let groove = div()
                    .relative()
                    .h(look.height)
                    .debug_selector(|| "native-progress-groove".into())
                    .children(groove)
                    .child(track)
                    .children(edge);
                if above {
                    bar.flex()
                        .flex_col()
                        .refine_style(&self.style)
                        .child(text.above(self.value, cx))
                        .child(groove.flex_none().w_full())
                } else {
                    bar.flex_row_dir(cx)
                        .items_center()
                        .refine_style(&self.style)
                        .child(groove.flex_1().min_w_0())
                        .child(text.draw(self.value, rtl))
                }
            }
        };
        // gpui-base's bar sets its role and value on what it renders.
        let bar = RenderOnce::render(bar, window, cx).into_element();
        A11yDisabled::new(bar, self.disabled).into_any_element()
    }
}

/// The least length `fill` is drawn at, at the value 0 and for a busy bar's
/// piece without length too: its `min_size[0]`, where the theme states one.
fn least_length(fill: &native_theme::PartStyle) -> Option<Pixels> {
    fill.min_size[0].and_then(length)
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
    /// The frames at `state`, none or `DISABLED`, on `ground`; the fill's
    /// with `INDETERMINATE` too where `loading`.
    fn of(
        r: &native_theme::ResolvedTheme,
        look: &ProgressBarLook,
        (state, ground): (WidgetState, Option<Color>),
        loading: bool,
    ) -> Mapped<Self> {
        use native_theme::{Corners, PartStated, PartStyle};
        let rounded = |mut part: PartStyle| {
            part.corners = Corners::uniform(f32::from(look.radius));
            part.stated |= PartStated::CORNERS;
            part
        };
        let p = &r.progress_bar;
        let dim = Dim::of(r);
        // What lies over the groove is faded over the ground, not over the
        // groove, which would show through it, as
        // `SliderLook::faded_over` fades a rail's fill.
        let track = rounded(dim.part_over(state, ground, |s| p.track(s)));
        let track = || {
            PartFrame::new(&track, "progress_bar.track(NONE).stroke.color")
                .map(|frame| frame.filled([look.track; 3], |faded_already| faded_already))
        };
        let fill_state = if loading {
            state | WidgetState::INDETERMINATE
        } else {
            state
        };
        let fill = rounded(dim.part_over(fill_state, ground, |s| p.fill(s)));
        let own = fill.stated.contains(PartStated::STROKE);
        let filled = PartFrame::new(&fill, "progress_bar.fill(NONE).stroke.color")?;
        let clear = gpui::transparent_black();
        Ok(Self {
            track: if own {
                track()?
            } else {
                track()?.lined(|_| clear)
            },
            fill: filled.filled([look.fill; 3], |faded_already| faded_already),
            edge: if own {
                None
            } else {
                Some(track()?.line_only())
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
    use native_theme::PartStated;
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
/// `indeterminate_period_ms`, linearly and without end, against it where
/// the theme states `indeterminate_reversed` (kde-breeze where Breeze's
/// step moves them more than half a pair a frame, the period as they are
/// seen, K532); still at a period of 0, and under reduced motion unless
/// the theme says they move whatever the motion preference
/// (`indeterminate_ignores_motion`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stripes {
    width: Pixels,
    colours: [Hsla; 2],
    /// `None` where they stand still.
    period: Option<Duration>,
    /// Whether they move under reduced motion too:
    /// `progress_bar.indeterminate_ignores_motion` stated `true`, as Breeze's
    /// stripes go on with its animations off (kde-more.md K56, K110).
    ignores_motion: bool,
    /// Whether they move against the reading direction:
    /// `progress_bar.indeterminate_reversed` stated `true`.
    reversed: bool,
}

impl Stripes {
    /// The stripes of a 0.8.0 theme; `None` where it states none, their
    /// width is not above 0, or the indeterminate fill has no colour. Where
    /// the theme states no period, one pair moves in gpui-component's
    /// sweep's, [`LOADING_PERIOD`]; where it states 0, they stand still
    /// (Breeze's animation turned off, probe Q5, K492). `state` is none
    /// or `DISABLED`, a dimmed stripe faded over `ground`.
    fn of(
        r: &native_theme::ResolvedTheme,
        state: WidgetState,
        ground: Option<Color>,
    ) -> Option<Self> {
        let p = &r.progress_bar;
        let stripes = p.indeterminate_stripes.as_ref()?;
        let width = length(stripes.width).filter(|width| *width > px(0.))?;
        let dim = Dim::of(r);
        let first = crate::fill(
            &dim.part_over(WidgetState::INDETERMINATE | state, ground, |s| p.fill(s)),
            "progress_bar.fill(INDETERMINATE).fill",
        )
        .ok()?;
        let second = match stripes.disabled_color {
            Some(disabled)
                if state.contains(WidgetState::DISABLED) && disabled != stripes.color =>
            {
                crate::hsla(disabled)
            }
            _ => {
                let own = crate::hsla(stripes.color);
                match (dim.at(state), ground) {
                    (Some(opacity), Some(ground)) => {
                        let ground = crate::hsla(ground);
                        super::faded(ground, ground, own, opacity)
                    }
                    (opacity, _) => super::colour_at(own, opacity),
                }
            }
        };
        let period = match p.indeterminate_period_ms {
            Some(0) => None,
            Some(ms) => Some(Duration::from_millis(u64::from(ms))),
            None => Some(LOADING_PERIOD),
        };
        Some(Self {
            width,
            colours: [first, second],
            period,
            ignores_motion: p.indeterminate_ignores_motion == Some(true),
            reversed: p.indeterminate_reversed == Some(true),
        })
    }

    /// Paints the stripes on `bounds`, rounded by `radius`, moved `shift` of
    /// a pair from the start edge, the right where `rtl`, towards it where
    /// they are `reversed`: the bar in the first colour, then each second
    /// band as the bar in the second colour inside the band's strip, so a
    /// band at an end takes the end's corner.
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
        let shift = if self.reversed { -shift } else { shift };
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

    /// gpui-component's sweep (progress/progress.rs:170-177): the fill grows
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
