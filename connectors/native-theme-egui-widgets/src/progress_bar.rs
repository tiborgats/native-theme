//! [`ProgressBar`]: egui's progress bar, outlined as the theme states, and the busy bar the
//! theme's stripes are drawn in.

use std::sync::Arc;
use std::time::Duration;

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, PartStyle, ProgressLabelLayout, ProgressShortFill, ProgressStripes,
    ResolvedTheme as NtResolvedTheme, TextStyle, WidgetState,
};
use native_theme_egui::{Note, Role, ThemeAtlas};

use crate::fade::Faded;
use crate::indicator::{
    Outline, fill_end, inset_box, line_centre, line_inset, off_half, under_line,
};
use crate::parts::Parts;
use crate::{fade, reads, scope, text};

use moving::Moving;

mod moving;

/// The home of the busy bar's first bands.
const BUSY_FILL_HOME: &str = "progress_bar.fill(INDETERMINATE).fill";
/// The whole bar in percent.
const WHOLE: f32 = 100.0;

/// A progress bar: egui's own in the `Role::ProgressBar` scope,
/// with the theme's corner radius, minimum width, and optional track outline
/// (`progress_bar`); or, made by [`Self::busy`], a bar whose end is unknown.
///
/// **Tier W.** Wraps `egui::ProgressBar` in `Role::ProgressBar` (which
/// carries the fill, track colour, and track height) and applies
/// `progress_bar.track(NONE)`'s minimum width, corner radius, and inset stroke
/// (egui's built-in `ProgressBar` paints no outline on its own), or, where the
/// stroke is stated per side and no one outline holds it, each side's line as
/// `native_theme_egui::paint_edges` draws it. Layout, fill,
/// and accessibility (`Role::ProgressIndicator`) remain egui's. A fill shorter than its two
/// rounded ends, which egui draws as wide as they are, shows only as far as the progress goes
/// where the theme states `progress_bar.short_fill` `BreezeCut` (K924), cut straight at its own
/// length; elsewhere it is egui's, shown whole. No fill is shorter than `progress_bar.fill`'s
/// stated least width, at 0 too.
///
/// As wide as the `Ui`'s available width, at least `progress_bar.track(NONE)`'s
/// minimum width (egui's own floor where unstated), or [`Self::desired_width`].
/// A radius or stroke left unstated is egui's own: half the bar's height, no
/// outline. With no atlas installed it adds `egui::ProgressBar` with no change
/// but the width.
///
/// **Its text** ([`Self::show_percentage`], [`Self::text`]; **tier P** where the theme states
/// `progress_bar.label_layout` and `label_gap`), in `progress_bar.label`'s font and colour at
/// `NONE` or `DISABLED`, the bar as wide as without it. `QProgressBar`: at the bar's trailing end,
/// as Breeze draws it (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K237), centred in a box
/// as wide as the wider of itself and "100%", `label_end_inset` before the bar's edge; the groove
/// ends `label_gap` before the box, and the bar is as high as the text where that is higher than
/// the groove, which lies in its middle. `GtkProgressBar`: above the groove, `label_gap` between
/// them, from the bar's start, the groove as long as the bar. Where the theme states no layout or
/// no gap, the text is egui's own, over the bar.
///
/// From right to left (`context.direction`) the bar fills from its right end and its text stands
/// at the left one.
///
/// **The busy bar** ([`Self::busy`], **tier P** where the theme states stripes): where
/// `progress_bar.indeterminate_stripes` is stated and `progress_bar.fill(INDETERMINATE)` states
/// a fill egui can paint, the bar is allocated as egui's (its width as above, its height the
/// scope's `interact_size.y`) and painted here, as Breeze paints it
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K56): the track,
/// `progress_bar.track(INDETERMINATE)`, with its line; over the whole bar one textured rectangle
/// of two bands, each `indeterminate_stripes.width` wide, the first in
/// `progress_bar.fill(INDETERMINATE)`'s fill, the second in the stripes' colour, rounded by that
/// fill's corners (unstated: the track's, then half the height); then the line that fill states,
/// where it states one. In a disabled `Ui` the parts are asked with `DISABLED` too, and the second
/// band is in the stripes' `disabled_color` where stated. The bands move by one pair per `progress_bar.indeterminate_period_ms`,
/// in the theme's reading direction (`context.direction`), against it where the theme states
/// `progress_bar.indeterminate_reversed` true (a short Breeze step seen backwards, K532), by whole pixels
/// (`TextureOptions::NEAREST_REPEAT`). They stand still under reduced motion (unless the theme
/// states `progress_bar.indeterminate_ignores_motion` true, as kde-breeze, whose stripes go on
/// at an animation factor of 0, K56, K110), where no period is
/// stated, and where it is 0, the theme's "the stripes stand still" (Breeze's
/// `ProgressBarAnimated` off, K492), drawn at their first place with no note. egui's `ProgressBar` has no
/// such picture: its `animate` pulses the fill and turns an arc at its end
/// (`egui-0.38.0/src/widgets/progress_bar.rs`, `ProgressBar::ui`). Without the stripes, or without
/// an atlas, the busy bar is egui's own with `animate`, filled whole, its fill pulsing. In
/// every form its AccessKit node is a `ProgressIndicator` with no value: egui's bar reports its
/// progress, which a busy bar has not.
///
/// Where `progress_bar.indeterminate_motion` states how the fill moves, the bar is painted here
/// whatever stripes are stated: the groove as above (under `IndeterminateMotion::Segments` only
/// where `progress_bar.track(INDETERMINATE)` states a fill), and over it each piece
/// `ProgressBarWidget::indeterminate_spans` gives at the context's time, from the bar's leading
/// end, in `progress_bar.fill(INDETERMINATE)`'s fill, corners and line; one at an end of the bar
/// is no shorter than that fill's least width, so that what rests there
/// (`progress_bar.indeterminate_rest_ms`) is a dot. Standing still, under reduced
/// motion as the stripes do or at a period of 0, it is filled whole. A motion without a period
/// or with a curve that is none is noted ([`crate::fills_unmapped`]), and the bar is the one
/// drawn without it.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct ProgressBar {
    /// `None` for a busy bar.
    progress: Option<f32>,
    desired_width: Option<f32>,
    animate: bool,
    shown: Option<Shown>,
    backdrop: Option<egui::Color32>,
}

/// The text beside the groove that says the value.
enum Shown {
    Percentage,
    Text(String),
}

impl Shown {
    /// What stands beside a bar showing `progress`.
    fn words(&self, progress: f32) -> String {
        match self {
            // cut, not rounded, as egui's and Qt's: 100% is said only once it is reached
            Self::Percentage => format!("{}%", (progress.clamp(0.0, 1.0) * WHOLE).floor()),
            Self::Text(words) => words.clone(),
        }
    }
}

impl ProgressBar {
    /// A bar showing `progress`, from `0.0` to `1.0`.
    pub fn new(progress: f32) -> Self {
        Self {
            progress: Some(progress),
            desired_width: None,
            animate: false,
            shown: None,
            backdrop: None,
        }
    }

    /// Shows the progress in percent, "40%", as `egui::ProgressBar::show_percentage`: beside the
    /// groove where the theme states the text's place (see the type's documentation). Off by
    /// default; not read for a busy bar.
    pub fn show_percentage(mut self) -> Self {
        self.shown = Some(Shown::Percentage);
        self
    }

    /// Shows `text` where [`Self::show_percentage`] shows the percentage, as
    /// `egui::ProgressBar::text`.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.shown = Some(Shown::Text(text.into()));
        self
    }

    /// A busy bar: one whose end is unknown, so it shows no value and reports none (see the
    /// type's documentation). [`Self::animate`] is not read for it.
    pub fn busy() -> Self {
        Self {
            progress: None,
            desired_width: None,
            animate: false,
            shown: None,
            backdrop: None,
        }
    }

    /// The bar's width, as `egui::ProgressBar::desired_width`.
    pub fn desired_width(mut self, width: f32) -> Self {
        self.desired_width = Some(width);
        self
    }

    /// Whether the bar shows egui's busy animation while `progress` is below
    /// `1.0`, as `egui::ProgressBar::animate`: egui pulses the fill, without the
    /// arc it turns in its end, which the scope takes away. Under reduced
    /// motion (the atlas's `AccessibilityPreferences::reduce_motion`) the bar
    /// holds still, as the crate's [`Spinner`](crate::spinner::Spinner) does.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// The colour under the bar, which a disabled one is faded over as one widget; defaults to
    /// `colors.window.background` when omitted.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }
}

/// What a progress bar reads of a theme: its least width, its corner radius and its outline,
/// each `None` where the theme states none egui can draw and egui's own stays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bar {
    /// `progress_bar.track(NONE)`'s minimum width.
    pub(crate) min_width: Option<f32>,
    /// `progress_bar.track(NONE)`'s corners as one radius; `None`, egui's own, half the bar's
    /// height.
    pub(crate) radius: Option<f32>,
    /// The outline's width and colour where it has one wider than nothing; `None`, egui's own
    /// bar, which has no outline.
    pub(crate) outline: Option<(f32, egui::Color32)>,
    /// The fill's own line (`progress_bar.fill`'s stroke), its width and colour where it has
    /// one wider than nothing; `None`, none.
    pub(crate) fill_line: Option<(f32, egui::Color32)>,
}

impl Bar {
    /// What a progress bar of a 0.8.0 theme reads: `progress_bar.track(NONE)`'s minimum width,
    /// its corners (a pill's on its minimum height) and its stroke, and `progress_bar.fill(NONE)`'s
    /// stroke, each where stated; a stroke stated as none is no line.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self::at(r, WidgetState::NONE)
    }

    /// [`Self::of`], with the track and the fill queried in `state`.
    fn at(r: &NtResolvedTheme, state: WidgetState) -> Self {
        let track = r.progress_bar.track(state);
        let [width, height] = track.min_size;
        let line = |part: &PartStyle| {
            reads::stroke_width_of(part)
                .and_then(scope::length)
                .filter(|w| *w > 0.0)
                .zip(reads::stroke_color_of(part))
        };
        Self {
            min_width: width.and_then(scope::length),
            radius: reads::radius(&track, width, height).filter(|r| r.is_finite()),
            outline: line(&track),
            fill_line: line(&r.progress_bar.fill(state)),
        }
    }

    /// The corners' radius of a bar at `rect`: the stated one, else egui's own.
    fn radius_in(&self, rect: egui::Rect) -> f32 {
        let half = 0.5 * rect.height();
        self.radius.unwrap_or(half)
    }
}

/// What a busy bar reads of a theme (K56), where it draws the stripes: `None` where
/// `progress_bar.indeterminate_stripes` is unstated, its width not above 0, or
/// `progress_bar.fill(INDETERMINATE)` states no fill egui can paint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Busy {
    /// `indeterminate_stripes.width`: one band's width, in points.
    pub(crate) width: f32,
    /// The first bands' colour: `progress_bar.fill(INDETERMINATE)`'s fill.
    pub(crate) first: egui::Color32,
    /// The second bands' colour: `indeterminate_stripes.color`, of a disabled bar its
    /// `disabled_color` where stated.
    pub(crate) second: egui::Color32,
    /// The state the bar's parts are asked in: `INDETERMINATE`, with `DISABLED` while disabled.
    state: WidgetState,
    /// The time one pair of bands takes to pass, in seconds: `indeterminate_period_ms`;
    /// `None` where it is unstated or 0, and the bands stand still.
    pub(crate) period: Option<f64>,
    /// Whether the bands move leftwards: from right to left (`context.direction`), the other
    /// way where the theme states them seen moving against the reading direction
    /// (`indeterminate_reversed`, K532).
    pub(crate) leftwards: bool,
    /// The colours of a disabled bar that take no fade.
    own: OwnBusy,
}

/// The parts of a disabled busy bar the theme gives a colour of their own, other than the
/// enabled one ([`fade::own_disabled`]): each is drawn in it as stated, and the fade dims the
/// others alone.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct OwnBusy {
    track: bool,
    line: bool,
    first: bool,
    second: bool,
    fill_line: bool,
}

impl OwnBusy {
    /// Those of `r`, whose bands are `stripes` where it states them.
    fn of(r: &NtResolvedTheme, stripes: Option<&ProgressStripes>) -> Self {
        let p = &r.progress_bar;
        let own = |color: &dyn Fn(WidgetState) -> Option<egui::Color32>| {
            let off = WidgetState::INDETERMINATE | WidgetState::DISABLED;
            fade::own_disabled(off, color).is_some()
        };
        let fill = |part: PartStyle| reads::fill(&part, BUSY_FILL_HOME, &mut Vec::new());
        Self {
            track: own(&|q| fill(p.track(q))),
            line: own(&|q| reads::stroke_color_of(&p.track(q))),
            first: own(&|q| fill(p.fill(q))),
            second: stripes.is_some_and(|s| s.disabled_color.is_some_and(|c| c != s.color)),
            fill_line: own(&|q| reads::stroke_color_of(&p.fill(q))),
        }
    }
}

impl Busy {
    /// The busy bar `r` states, `enabled` or not.
    pub(crate) fn of(r: &NtResolvedTheme, enabled: bool) -> Option<Self> {
        Self::read(r, enabled, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at `progress_bar.fill
    /// (INDETERMINATE).fill` where it is stated as gradients alone. A period of 0 is the
    /// theme's "the stripes stand still" (Breeze's `ProgressBarAnimated` off, K492), drawn as
    /// it states.
    fn read(r: &NtResolvedTheme, enabled: bool, unmapped: &mut Vec<Note>) -> Option<Self> {
        let stripes = r.progress_bar.indeterminate_stripes?;
        let period = r
            .progress_bar
            .indeterminate_period_ms
            .filter(|ms| *ms > 0)
            .map(|ms| Duration::from_millis(u64::from(ms)).as_secs_f64());
        let (state, second) = if enabled {
            (WidgetState::INDETERMINATE, stripes.color)
        } else {
            (
                WidgetState::INDETERMINATE | WidgetState::DISABLED,
                stripes.disabled_color.unwrap_or(stripes.color),
            )
        };
        let first = reads::fill(&r.progress_bar.fill(state), BUSY_FILL_HOME, unmapped)?;
        Some(Self {
            width: scope::length(stripes.width).filter(|w| *w > 0.0)?,
            first,
            second: reads::to_color32(second),
            state,
            period,
            leftwards: (r.context.direction == Direction::Rtl)
                != (r.progress_bar.indeterminate_reversed == Some(true)),
            own: if enabled {
                OwnBusy::default()
            } else {
                OwnBusy::of(r, Some(&stripes))
            },
        })
    }

    /// The bands' left `uv` at `time` seconds, while they move: the phase of the pair passed,
    /// from 0 up to 1, negative where they move rightwards ([`Self::leftwards`]); 0 where they
    /// stand still.
    fn start(&self, time: f64, moving: bool) -> f32 {
        let phase = match self.period {
            Some(period) if moving => (time / period).rem_euclid(1.0) as f32,
            _ => 0.0,
        };
        if self.leftwards { phase } else { -phase }
    }
}

/// [`Busy::read`]'s notes for `r`, for [`crate::fills_unmapped`].
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    for enabled in [true, false] {
        let _ = Busy::read(r, enabled, unmapped);
    }
    moving::noted(r, unmapped);
}

impl egui::Widget for ProgressBar {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let ProgressBar {
            progress,
            desired_width,
            animate,
            shown,
            backdrop,
        } = self;
        let Some(progress) = progress else {
            return busy(ui, desired_width, backdrop);
        };
        let shown = shown.as_ref();
        determinate(ui, (progress, animate), shown, desired_width, backdrop)
    }
}

/// A disabled bar faded as one widget over its backdrop, where a disabled `Ui` dims by an
/// opacity: egui fades each shape on its own, which shows the groove through the fill.
#[derive(Debug, Clone, Copy)]
struct AsOne {
    ground: egui::Color32,
    alpha: f32,
    /// The painter's opacity before the fade, which the composed colours are painted at.
    before: f32,
}

impl AsOne {
    /// The fade of a bar on `backdrop` in the calling `ui` under `r`; `None` where nothing is
    /// faded, or there is no backdrop and the theme states no `colors.window.background` to fade
    /// over, and egui's own stands.
    fn of(ui: &egui::Ui, r: &NtResolvedTheme, backdrop: Option<egui::Color32>) -> Option<Self> {
        let (alpha, before) = fade::outer_fade(ui)?;
        let ground = backdrop.or(reads::window_background(r))?;
        Some(Self {
            ground,
            alpha,
            before,
        })
    }

    /// What `parts`, each over the one before it on the ground, show faded.
    fn over(&self, parts: &[egui::Color32]) -> egui::Color32 {
        let shown = parts.iter().fold(self.ground, |under, c| under.blend(*c));
        fade::faded(self.ground, shown, self.alpha)
    }

    /// The fade of what a busy bar lays on the ground itself.
    fn faded(self) -> Faded {
        Faded::over(self.ground, self.alpha)
    }

    /// The colours egui paints a bar in, of `visuals`: the groove's fill, the bar's over it, and
    /// the text and the turning arc over both.
    fn lay(&self, visuals: &mut egui::Visuals) {
        let (track, fill) = (visuals.extreme_bg_color, visuals.selection.bg_fill);
        visuals.extreme_bg_color = self.over(&[track]);
        visuals.selection.bg_fill = self.over(&[track, fill]);
        let text = &mut visuals.override_text_color;
        *text = text.map(|c| self.over(&[track, fill, c]));
        for colour in [
            &mut visuals.selection.stroke.color,
            &mut visuals.widgets.noninteractive.fg_stroke.color,
        ] {
            *colour = self.over(&[track, fill, *colour]);
        }
    }

    /// `painter` for a part that takes the fade by itself: at the opacity of the disabled `Ui`.
    fn apart(&self, painter: &egui::Painter) -> egui::Painter {
        let mut painter = painter.clone();
        painter.set_opacity(self.before * self.alpha);
        painter
    }
}

/// The busy bar: its fill moved as the installed theme states ([`moving`]), or the stripes where
/// it states them, else egui's own animated
/// bar with its value cleared, filled whole as the stripes fill it: at 0 egui draws no more than
/// its rounded ends, of a square bar nothing.
fn busy(
    ui: &mut egui::Ui,
    desired_width: Option<f32>,
    backdrop: Option<egui::Color32>,
) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|a| a.resolved(ui.ctx()));
    // still under reduced motion and under none, unless the theme states that the bar moves
    // whatever the motion preference is (`indeterminate_ignores_motion`: Breeze's stripes go on
    // at an animation factor of 0, K56, K110)
    let still = |r: &NtResolvedTheme| {
        atlas
            .as_ref()
            .is_some_and(|a| a.accessibility().reduce_motion)
            && r.progress_bar.indeterminate_ignores_motion != Some(true)
    };
    if let Some((r, look)) = r.and_then(|r| Some((r, Moving::of(r, ui.is_enabled())?))) {
        return moving::bar(ui, r, (look, still(r)), desired_width, backdrop);
    }
    let read = r.and_then(|r| Busy::of(r, ui.is_enabled()).map(|busy| (r, busy)));
    let Some((r, look)) = read else {
        // egui animates only a bar short of the whole (`ProgressBar::ui`)
        let whole: f32 = 1.0;
        let pulsing = (whole.next_down(), true);
        let response = determinate(ui, pulsing, None, desired_width, backdrop);
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.clear_numeric_value());
        return response;
    };
    let still = still(r);
    let track = r.progress_bar.track(look.state);
    let fill = r.progress_bar.fill(look.state);
    let bar = Bar::at(r, look.state);
    let least = least_width(desired_width, bar.min_width);
    let as_one = AsOne::of(ui, r, backdrop);
    scope::open_in_line(ui, Role::ProgressBar, true, |ui| {
        if let Some(as_one) = as_one {
            ui.set_opacity(as_one.before);
        }
        (
            striped(
                ui,
                as_one,
                (desired_width, least),
                (&look, still),
                (&bar, &track, &fill),
            ),
            least,
        )
    })
}

/// The busy bar's stripes in its scope `ui`, `desired_width` wide, else as wide as the room left
/// on the line, at least `least` ([`least_width`]).
fn striped(
    ui: &mut egui::Ui,
    as_one: Option<AsOne>,
    (desired_width, least): (Option<f32>, f32),
    (look, still): (&Busy, bool),
    (bar, track, fill): (&Bar, &PartStyle, &PartStyle),
) -> egui::Response {
    let width = desired_width.unwrap_or_else(|| ui.available_size_before_wrap().x.max(least));
    let height = ui.spacing().interact_size.y;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::new(egui::Role::ProgressIndicator));
    let mut parts = Parts::default();
    parts.push("fill", rect);
    parts.store(ui.ctx(), response.id);
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let track_radius = bar.radius_in(rect);
    let painter = ui.painter();
    let own = look.own;
    let on_track = groove(ui, rect, as_one, (bar, track, own));
    let on_bands = on_track.map(|track| track.on((look.first, own.first)));
    let look = &Busy {
        first: shown(on_track, (look.first, own.first)),
        second: shown(on_track, (look.second, own.second)),
        ..*look
    };
    let radius = reads::radius(fill, Some(rect.width()), Some(rect.height()))
        .filter(|r| r.is_finite())
        .unwrap_or(track_radius);
    let moving = look.period.is_some() && !still;
    let time = ui.input(|i| i.time);
    if let Some(period) = look.period.filter(|_| moving) {
        let n = band_texels(ui.ctx(), look);
        ui.ctx()
            .request_repaint_after_secs(next_step(time, period, n) as f32);
    }
    let line = reads::stroke_width_of(fill)
        .and_then(scope::length)
        .filter(|w| *w > 0.0)
        .zip(reads::stroke_color_of(fill));
    let line = match line {
        Some((line, color)) => egui::Stroke::new(line, shown(on_bands, (color, own.fill_line))),
        None => egui::Stroke::NONE,
    };
    // the bands end under the line as a fill does, each staying where it is on the bar
    let inset = fill_end(line.width, under_line(fill), line_centre(fill, line.width));
    let pair = look.width + look.width;
    let (left, pairs) = (inset / pair, rect.width() / pair);
    let start = look.start(time, moving);
    let uv = egui::Rect::from_min_max(
        egui::pos2(start + left, 0.0),
        egui::pos2(start + pairs - left, 1.0),
    );
    let texture = bands(ui.ctx(), look);
    let (place, corners) = inset_box(rect, radius.into(), inset);
    let mut stripes = egui::epaint::RectShape::filled(place, corners, egui::Color32::WHITE)
        .with_texture(texture, uv);
    if inset > 0.0 {
        stripes = stripes.with_round_to_pixels(false);
    }
    painter.add(stripes);
    Outline::Box(rect, radius.into()).paint_at(
        painter,
        None,
        line,
        (under_line(fill), line_inset(fill)),
    );
    response
}

/// `colour` as it shows `on` a part of a bar faded as one: as it is where it is `own`, one the
/// theme gives the disabled bar of its own, and in a bar that is not faded.
fn shown(on: Option<Faded>, (colour, own): (egui::Color32, bool)) -> egui::Color32 {
    on.map_or(colour, |on| on.shown((colour, own)))
}

/// Paints a busy bar's groove at `rect`, its `track`, and gives the fade of what lies on it.
fn groove(
    ui: &egui::Ui,
    rect: egui::Rect,
    as_one: Option<AsOne>,
    (bar, track, own): (&Bar, &PartStyle, OwnBusy),
) -> Option<Faded> {
    let painter = ui.painter();
    let ground = reads::fill(
        track,
        "progress_bar.track(INDETERMINATE).fill",
        &mut Vec::new(),
    )
    .unwrap_or(ui.visuals().extreme_bg_color);
    let under = as_one.map(AsOne::faded);
    let on_track = under.map(|under| under.on((ground, own.track)));
    let outline = match bar.outline {
        Some((line, color)) => egui::Stroke::new(line, shown(on_track, (color, own.line))),
        None => egui::Stroke::NONE,
    };
    let fill = Some(shown(under, (ground, own.track)));
    let bed = (under_line(track), line_inset(track));
    let edge = Outline::Box(rect, bar.radius_in(rect).into());
    if bar.outline.is_none() && sided(track) {
        edge.paint_at(painter, fill, outline, bed);
        let painter = as_one.map_or_else(|| painter.clone(), |as_one| as_one.apart(painter));
        native_theme_egui::paint_edges(&painter, rect, track);
    } else {
        edge.paint_part(painter, track, fill, outline, bed);
    }
    on_track
}

/// A bar's least width: `desired_width` where given, else the theme's `min_width`, else egui's
/// own floor, `ProgressBar`'s 96 points (`egui-0.38.0/src/widgets/progress_bar.rs`,
/// `ProgressBar::ui`: the room left on the line `at_least(96.0)`), the width that wraps it in a
/// wrapping row as egui wraps its own.
fn least_width(desired_width: Option<f32>, min_width: Option<f32>) -> f32 {
    desired_width
        .or(min_width)
        .unwrap_or(EGUI_PROGRESS_BAR_FLOOR)
}

/// The least length of the fill `part` in a bar `whole` long; 0 where the theme states none.
fn least_fill(part: &PartStyle, whole: f32) -> f32 {
    let [length, _] = part.min_size;
    length
        .and_then(scope::length)
        .unwrap_or_default()
        .min(whole)
}

/// egui's own least width of a `ProgressBar` given no width (`egui-0.38.0/src/widgets/
/// progress_bar.rs`, `ProgressBar::ui`, `at_least(96.0)`).
pub(super) const EGUI_PROGRESS_BAR_FLOOR: f32 = 96.0;

/// Whether `track`'s stroke is stated per side and not reduced to one outline.
fn sided(track: &PartStyle) -> bool {
    reads::stroke_width_of(track).is_none()
        && native_theme_egui::edge_strokes_of(track)
            .iter()
            .any(Option::is_some)
}

/// The texture of a busy bar's bands: one row of `n` texels in the first colour and `n` in the
/// second, `n` the band's width in physical pixels (at least 1, at most half the largest
/// texture side), repeated by the nearest texel, so that every frame shows two flat colours and
/// the bands move by whole texels. Kept per viewport and state in `ctx`'s temporary data and
/// loaded again only when a colour or `n` changes; the one it replaces is freed with its handle.
fn bands(ctx: &egui::Context, look: &Busy) -> egui::TextureId {
    #[derive(Clone)]
    struct Loaded {
        key: (egui::Color32, egui::Color32, usize),
        handle: egui::TextureHandle,
    }
    let n = band_texels(ctx, look);
    let key = (look.first, look.second, n);
    let disabled = look.state.contains(WidgetState::DISABLED);
    let kept = "native-theme-egui-widgets::busy_bands";
    let id = egui::Id::unique((kept, ctx.viewport_id(), disabled));
    if let Some(loaded) = ctx
        .data(|d| d.get_temp::<Loaded>(id))
        .filter(|l| l.key == key)
    {
        return loaded.handle.id();
    }
    let pixels: Vec<egui::Color32> = std::iter::repeat_n(look.first, n)
        .chain(std::iter::repeat_n(look.second, n))
        .collect();
    let image = egui::ColorImage::new([pixels.len(), 1], pixels);
    let handle = ctx.load_texture(
        "native-theme-egui-widgets busy bands",
        image,
        egui::TextureOptions::NEAREST_REPEAT,
    );
    let texture = handle.id();
    ctx.data_mut(|d| d.insert_temp(id, Loaded { key, handle }));
    texture
}

/// One band's width in [`bands`]' texture: its width in physical pixels, at least 1 and at most
/// half the largest texture side.
fn band_texels(ctx: &egui::Context, look: &Busy) -> usize {
    let side = ctx.input(|i| i.max_texture_side) as f32;
    (look.width * ctx.pixels_per_point())
        .round()
        .clamp(1.0, (0.5 * side).max(1.0)) as usize
}

/// The seconds from `time` until moving bands next move by one texel: a pair of bands, `n + n`
/// texels, passes in `period`.
fn next_step(time: f64, period: f64, n: usize) -> f64 {
    let n = n as f64;
    let step = period / (n + n);
    ((time / step).floor() + 1.0) * step - time
}

/// The text outside a bar's groove, laid out where the theme states its place.
struct Label {
    galley: Arc<egui::Galley>,
    /// The style it is laid in.
    style: TextStyle,
    stands: Stands,
    /// From the groove to the text's box.
    gap: f32,
    /// Whether it is in a disabled colour of its own, which takes no fade.
    own: bool,
}

/// Where a [`Label`] stands.
enum Stands {
    /// At the bar's end (K237).
    Beside {
        /// The width of its box: the wider of itself and "100%", in whole points.
        width: f32,
        /// From the box to the bar's edge.
        inset: f32,
    },
    /// Over the groove, from the bar's start, where egui starts the text it writes over the bar
    /// (the theme states no place along the bar).
    Above,
}

impl Label {
    /// `words` as `r` states the text of a bar in `ui`; `None` where it states no
    /// `progress_bar.label_layout` or no `progress_bar.label_gap`.
    fn of(ui: &egui::Ui, atlas: &ThemeAtlas, r: &NtResolvedTheme, words: String) -> Option<Self> {
        let layout = r.progress_bar.label_layout?;
        let gap = r.progress_bar.label_gap.and_then(scope::length)?;
        let inset = r.progress_bar.label_end_inset.and_then(scope::length);
        let style = r.progress_bar.label(if ui.is_enabled() {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        });
        let lay = |words| text::line(ui, text::rich(ui, atlas, &style, words), f32::INFINITY);
        let galley = lay(words);
        let stands = match layout {
            ProgressLabelLayout::QProgressBar => {
                let full = lay(Shown::Percentage.words(1.0));
                Stands::Beside {
                    width: galley.size().x.max(full.size().x).ceil(),
                    inset: inset.unwrap_or_default(),
                }
            }
            ProgressLabelLayout::GtkProgressBar => Stands::Above,
            _ => return None,
        };
        Some(Self {
            galley,
            own: !ui.is_enabled()
                && fade::own_disabled_label(WidgetState::DISABLED, |q| r.progress_bar.label(q))
                    .is_some(),
            style,
            stands,
            gap,
        })
    }

    /// The height of a bar whose groove is `high`.
    fn height(&self, high: f32) -> f32 {
        let text = self.galley.size().y;
        match self.stands {
            Stands::Beside { .. } => high.max(text),
            Stands::Above => text + self.gap + high,
        }
    }

    /// The groove, `high`, of a bar at `whole`.
    fn groove(&self, whole: egui::Rect, high: f32, rtl: bool) -> egui::Rect {
        match self.stands {
            Stands::Beside { width, inset } => {
                // the groove ends where the bar does at the end the text is not at
                let long = (whole.width() - width - self.gap - inset).max(0.0);
                egui::Rect::from_center_size(
                    at_end(whole, 0.0, long, !rtl).center(),
                    egui::vec2(long, high),
                )
            }
            Stands::Above => {
                egui::Rect::from_x_y_ranges(whole.x_range(), whole.bottom() - high..=whole.bottom())
            }
        }
    }

    /// Paints it in a bar at `whole`: at its right end, or from its left one over the groove;
    /// mirrored where `rtl`.
    fn paint(&self, ui: &egui::Ui, whole: egui::Rect, rtl: bool) -> egui::Rect {
        let size = self.galley.size();
        let place = match self.stands {
            Stands::Beside { width, inset } => at_end(whole, inset, width, rtl),
            Stands::Above => at_end(whole, 0.0, size.x, !rtl).with_max_y(whole.top() + size.y),
        };
        let top = text::centred(ui.ctx(), &self.galley, place.center().y, Some(&self.style));
        // started at Qt's pen across its box where the theme states Qt's metrics (K325, K350)
        let left = text::centred_x(ui.ctx(), &self.galley, place);
        ui.painter().galley(
            egui::pos2(left, top),
            self.galley.clone(),
            ui.visuals().text_color(),
        );
        place
    }
}

/// The part of `bar`, `width` wide and as high as it, that ends `inset` before its right edge;
/// where `rtl`, that starts `inset` after its left one.
fn at_end(bar: egui::Rect, inset: f32, width: f32, rtl: bool) -> egui::Rect {
    let left = if rtl {
        bar.left() + inset
    } else {
        bar.right() - inset - width
    };
    egui::Rect::from_x_y_ranges(left..=left + width, bar.y_range())
}

/// A bar showing `progress`, pulsing where `animate`, and what `shown` says beside it: egui's own
/// in the role's scope, with the theme's outline.
fn determinate(
    ui: &mut egui::Ui,
    (progress, animate): (f32, bool),
    shown: Option<&Shown>,
    desired_width: Option<f32>,
    backdrop: Option<egui::Color32>,
) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let still = atlas
        .as_ref()
        .is_some_and(|a| a.accessibility().reduce_motion);
    let bar = egui::ProgressBar::new(progress).animate(animate && !still);
    // egui's own text, over the bar.
    let lettered = |bar: egui::ProgressBar| match shown {
        Some(Shown::Percentage) => bar.show_percentage(),
        Some(Shown::Text(words)) => bar.text(words.clone()),
        None => bar,
    };
    let Some((atlas, r)) = atlas
        .as_ref()
        .and_then(|a| a.resolved(ui.ctx()).map(|r| (a, r)))
    else {
        let bar = sized(lettered(bar), ui, desired_width, None);
        return ui.add(bar);
    };
    let Bar {
        min_width,
        radius,
        outline,
        fill_line,
    } = Bar::of(r);
    let rtl = r.context.direction == Direction::Rtl;
    let stated = radius.map(|r| to_corner_radius(egui::CornerRadius::default(), r));
    let track = r.progress_bar.track(WidgetState::NONE);
    let track_line = outline.map(|(width, color)| {
        let bed = (under_line(&track), line_inset(&track));
        (egui::Stroke::new(width, color), bed)
    });
    let fill_line = fill_line.map(|(width, color)| {
        let part = r.progress_bar.fill(WidgetState::NONE);
        (
            egui::Stroke::new(width, color),
            (under_line(&part), line_inset(&part)),
        )
    });
    // The track where its stroke is stated per side and not reduced to one outline.
    let sided = Some(track).filter(sided);
    let least = least_width(desired_width, min_width);
    let as_one = AsOne::of(ui, r, backdrop);
    let taken = fade::outer_fade(ui);
    scope::open_in_line(ui, Role::ProgressBar, true, |ui| {
        let (groove, filling) = {
            let visuals = ui.visuals();
            (visuals.extreme_bg_color, visuals.selection.bg_fill)
        };
        let laid = |ui: &mut egui::Ui| {
            let label = shown.and_then(|shown| Label::of(ui, atlas, r, shown.words(progress)));
            let bar = match stated {
                Some(radius) => bar.corner_radius(radius),
                None => bar,
            };
            // The bar faded as one is painted in the composed colours, at the opacity before the
            // fade; the text beside the groove takes the fade by itself, or none in a disabled
            // colour of its own.
            let egui_paints = |ui: &mut egui::Ui, bar: egui::ProgressBar| {
                if let Some(as_one) = as_one {
                    as_one.lay(ui.visuals_mut());
                    ui.set_opacity(as_one.before);
                }
                ui.add(bar)
            };
            let first = text::next_shape(ui);
            // The whole bar, where the groove is a part of it.
            let mut beside = None;
            let response = match &label {
                Some(label) => {
                    let width = desired_width
                        .unwrap_or_else(|| ui.available_size_before_wrap().x.max(least));
                    let high = ui.spacing().interact_size.y;
                    let (_, whole) = ui.allocate_space(egui::vec2(width, label.height(high)));
                    let groove = label.groove(whole, high, rtl);
                    let mut inner = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(groove)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    let response = egui_paints(&mut inner, bar.desired_width(groove.width()));
                    if let Some(Shown::Text(words)) = shown {
                        response.widget_info(|| {
                            let mut info = egui::WidgetInfo::labeled(
                                egui::Role::ProgressIndicator,
                                ui.is_enabled(),
                                words,
                            );
                            info.value = Some(f64::from(progress * WHOLE).floor());
                            info
                        });
                    }
                    beside = Some((label, whole));
                    response
                }
                None => {
                    let bar = sized(lettered(bar), ui, desired_width, min_width);
                    egui_paints(ui, bar)
                }
            };
            let outer = response.rect;
            // egui's own radius where the theme states none: half the bar's height
            // (`egui-0.37.0/src/widgets/progress_bar.rs`, `ProgressBar::ui`).
            let radius = stated.unwrap_or_else(|| (0.5 * outer.height()).into());
            // egui's fill: from the bar's start, `progress` of its width, at least as wide as
            // its rounded ends (`egui/src/widgets/progress_bar.rs`) and as the theme's least length;
            // of those ends no more shows than `progress` of the bar. From right to left both lie
            // at its right end.
            let rounded = f32::from(radius.sw.max(radius.nw)).min(0.5 * outer.height());
            let own = outer.width() * progress.clamp(0.0, 1.0);
            let shortest = least_fill(&r.progress_bar.fill(WidgetState::NONE), outer.width());
            let reached = own.max(shortest);
            // longer than egui's
            let longer = reached > own.max(rounded + rounded);
            let drawn = reached.max(rounded + rounded);
            let from_start = |width: f32| at_end(outer, 0.0, width, !rtl);
            // Breeze cuts a fill shorter than its ends at its own length (K924), egui shows it
            // whole
            let cut = r.progress_bar.short_fill == Some(ProgressShortFill::BreezeCut);
            let filled = from_start(if cut { reached } else { drawn });
            let place = from_start(drawn);
            let after_track = first.0.saturating_add(1);
            if ui.is_rect_visible(outer) && (rtl || longer || (cut && reached < drawn)) {
                ui.ctx().graphics_mut(|graphics| {
                    let list = graphics.entry(ui.layer_id());
                    list.mutate_shape(egui::layers::ShapeIdx(after_track), |fill| {
                        if let egui::Shape::Rect(rect) = &mut fill.shape {
                            rect.rect = place;
                            fill.clip_rect = fill.clip_rect.intersect(filled);
                        }
                    });
                });
            }
            let mut parts = Parts::default();
            parts.push("fill", filled);
            let response = match beside {
                Some((label, whole)) => {
                    parts.push("groove", outer);
                    let taken = taken.filter(|_| label.own);
                    let place = fade::unfaded(ui, taken, |ui| label.paint(ui, whole, rtl));
                    parts.push("label", place);
                    // the whole bar answers, its text too
                    ui.interact(whole, response.id, egui::Sense::hover())
                }
                None => response,
            };
            parts.store(ui.ctx(), response.id);
            if !ui.is_rect_visible(outer) {
                return response;
            }
            let fill_at = egui::layers::ShapeIdx(after_track);
            let mut painter = ui.painter().clone();
            let (mut track_line, mut fill_line) = (track_line, fill_line);
            if let Some(as_one) = as_one {
                painter.set_opacity(as_one.before);
                if let Some((line, _)) = &mut track_line {
                    line.color = as_one.over(&[groove, line.color]);
                }
                if let Some((line, _)) = &mut fill_line {
                    line.color = as_one.over(&[groove, filling, line.color]);
                }
            }
            lay_lines(
                &painter,
                radius,
                &[(first, outer, track_line), (fill_at, place, fill_line)],
            );
            if let Some(track) = sided.filter(|_| outline.is_none()) {
                // A line on some sides only, which no one outline holds: each side as stated.
                let painter =
                    as_one.map_or_else(|| painter.clone(), |as_one| as_one.apart(&painter));
                native_theme_egui::paint_edges(&painter, outer, &track);
            }
            response
        };
        (laid(ui), least)
    })
}

/// A part of a bar egui has painted: its fill's index, its box, and its line with the share of
/// the line's width from its outer edge where the fill ends under it and its centre's stated
/// inset ([`line_inset`]); `None`, no line.
type Lined = (
    egui::layers::ShapeIdx,
    egui::Rect,
    Option<(egui::Stroke, (f32, Option<f32>))>,
);

/// Lays the lines of a bar egui has painted, each over its own part as Breeze paints them
/// (kde.md B1, B3): for each part, the fill egui painted at its index, its box and its line
/// with the share of the line's width from its outer edge where the fill ends under it
/// (kde-more.md K215), the line inside the box's edge at `corners`, and the fill ending there.
/// The lines go through `painter`, so faded as it fades, and are then moved under what follows
/// their fills.
fn lay_lines(painter: &egui::Painter, corners: egui::CornerRadius, parts: &[Lined]) {
    let mut laid = Vec::new();
    for &(at, rect, line) in parts {
        let Some((line, (under, inset))) = line else {
            continue;
        };
        let outline = Outline::Box(rect, corners).snapped(painter);
        let drawn = outline.shapes_at(painter, None, line, (under, inset));
        let half = 0.5 * line.width;
        let centre = inset.unwrap_or(half);
        laid.push((
            at,
            outline,
            fill_end(line.width, under, centre),
            outline.path(painter, centre, off_half(centre, line.width)),
            painter.add(egui::Shape::Vec(drawn)),
        ));
    }
    let layer = painter.layer_id();
    painter.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(layer);
        for (at, outline, end, path, drawn) in laid {
            let mut line = egui::Shape::Noop;
            list.mutate_shape(drawn, |c| {
                line = std::mem::replace(&mut c.shape, egui::Shape::Noop);
            });
            list.mutate_shape(at, |c| {
                let fill = match &c.shape {
                    egui::Shape::Rect(fill) => outline.filled_at(end, fill.fill, path),
                    other => other.clone(),
                };
                c.shape = egui::Shape::Vec(vec![fill, line]);
            });
        }
    });
}

/// `bar` as wide as `desired_width`, else as egui sizes it with `min_width` for its floor:
/// the available width, at least that (`egui/src/widgets/progress_bar.rs:113-114`).
fn sized(
    bar: egui::ProgressBar,
    ui: &egui::Ui,
    desired_width: Option<f32>,
    min_width: Option<f32>,
) -> egui::ProgressBar {
    match (desired_width, min_width) {
        (Some(width), _) => bar.desired_width(width),
        (None, Some(min)) => bar.desired_width(ui.available_size_before_wrap().x.max(min)),
        (None, None) => bar,
    }
}
