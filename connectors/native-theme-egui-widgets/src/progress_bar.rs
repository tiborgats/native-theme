//! [`ProgressBar`]: egui's progress bar, outlined as the theme states, and the busy bar the
//! theme's stripes are drawn in.

use std::time::Duration;

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, PartStyle, ResolvedTheme as NtResolvedTheme, WidgetState,
};
use native_theme_egui::{Note, Role, ThemeAtlas};

use crate::indicator::{Outline, inset_box, under_line};
use crate::parts::Parts;
use crate::{reads, scope};

/// The home of the busy bar's first bands.
const BUSY_FILL_HOME: &str = "progress_bar.fill(INDETERMINATE).fill";
/// The home of the busy bar's period.
const PERIOD_HOME: &str = "progress_bar.indeterminate_period_ms";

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
/// rounded ends, which egui draws as wide as they are, shows only as far as the progress goes,
/// as Breeze clips it.
///
/// As wide as the `Ui`'s available width, at least `progress_bar.track(NONE)`'s
/// minimum width (egui's own floor where unstated), or [`Self::desired_width`].
/// A radius or stroke left unstated is egui's own: half the bar's height, no
/// outline. With no atlas installed it adds `egui::ProgressBar` with no change
/// but the width.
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
/// where it states one. The bands move by one pair per `progress_bar.indeterminate_period_ms`,
/// in the theme's reading direction (`context.direction`), by whole pixels
/// (`TextureOptions::NEAREST_REPEAT`). They stand still under reduced motion, where no period is
/// stated, and where it is 0, which [`crate::fills_unmapped`] notes. egui's `ProgressBar` has no
/// such picture: its `animate` pulses the fill and turns an arc at its end
/// (`egui-0.38.0/src/widgets/progress_bar.rs`, `ProgressBar::ui`). Without the stripes, or without
/// an atlas, the busy bar is egui's own at 0, `egui::ProgressBar::new(0.0).animate(true)`. In
/// both forms its AccessKit node is a `ProgressIndicator` with no value: egui's bar reports its
/// progress, which a busy bar has not.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct ProgressBar {
    /// `None` for a busy bar.
    progress: Option<f32>,
    desired_width: Option<f32>,
    animate: bool,
}

impl ProgressBar {
    /// A bar showing `progress`, from `0.0` to `1.0`.
    pub fn new(progress: f32) -> Self {
        Self {
            progress: Some(progress),
            desired_width: None,
            animate: false,
        }
    }

    /// A busy bar: one whose end is unknown, so it shows no value and reports none (see the
    /// type's documentation). [`Self::animate`] is not read for it.
    pub fn busy() -> Self {
        Self {
            progress: None,
            desired_width: None,
            animate: false,
        }
    }

    /// The bar's width, as `egui::ProgressBar::desired_width`.
    pub fn desired_width(mut self, width: f32) -> Self {
        self.desired_width = Some(width);
        self
    }

    /// Whether the bar shows egui's busy animation while `progress` is below
    /// `1.0`, as `egui::ProgressBar::animate`. Under a stated corner radius,
    /// egui pulses the fill rather than drawing a spinning arc. Under reduced
    /// motion (the atlas's `AccessibilityPreferences::reduce_motion`) the bar
    /// holds still, as the crate's [`Spinner`](crate::spinner::Spinner) does.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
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
}

impl Bar {
    /// What a progress bar of a 0.8.0 theme reads: `progress_bar.track(NONE)`'s minimum width,
    /// its corners (a pill's on its minimum height) and its stroke, each where stated; a
    /// stroke stated as none is no outline.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self::at(r, WidgetState::NONE)
    }

    /// [`Self::of`], with the track queried in `state`.
    fn at(r: &NtResolvedTheme, state: WidgetState) -> Self {
        let track = r.progress_bar.track(state);
        let [width, height] = track.min_size;
        let outline = reads::stroke_width_of(&track)
            .and_then(scope::length)
            .filter(|w| *w > 0.0)
            .zip(reads::stroke_color_of(&track));
        Self {
            min_width: width.and_then(scope::length),
            radius: reads::radius(&track, width, height).filter(|r| r.is_finite()),
            outline,
        }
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
    /// The second bands' colour: `indeterminate_stripes.color`.
    pub(crate) second: egui::Color32,
    /// The time one pair of bands takes to pass, in seconds: `indeterminate_period_ms`;
    /// `None` where it is unstated or 0, and the bands stand still.
    pub(crate) period: Option<f64>,
    /// Whether the theme reads from right to left (`context.direction`): the bands move
    /// leftwards then.
    pub(crate) rtl: bool,
}

impl Busy {
    /// The busy bar `r` states.
    pub(crate) fn of(r: &NtResolvedTheme) -> Option<Self> {
        Self::read(r, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at `progress_bar.fill
    /// (INDETERMINATE).fill` where it is stated as gradients alone, and at
    /// `progress_bar.indeterminate_period_ms` where the stripes are stated and the period is 0:
    /// no motion can be drawn in no time.
    fn read(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) -> Option<Self> {
        let stripes = r.progress_bar.indeterminate_stripes?;
        let period = match r.progress_bar.indeterminate_period_ms {
            Some(0) => {
                let note = Note::unmapped(PERIOD_HOME);
                if !unmapped.contains(&note) {
                    unmapped.push(note);
                }
                None
            }
            period => period.map(|ms| Duration::from_millis(u64::from(ms)).as_secs_f64()),
        };
        let fill = r.progress_bar.fill(WidgetState::INDETERMINATE);
        let first = reads::fill(&fill, BUSY_FILL_HOME, unmapped)?;
        Some(Self {
            width: scope::length(stripes.width).filter(|w| *w > 0.0)?,
            first,
            second: reads::to_color32(stripes.color),
            period,
            rtl: r.context.direction == Direction::Rtl,
        })
    }

    /// The bands' left `uv` at `time` seconds, while they move: the phase of the pair passed,
    /// from 0 up to 1, negative from left to right, so that the bands move in the reading
    /// direction; 0 where they stand still.
    fn start(&self, time: f64, moving: bool) -> f32 {
        let phase = match self.period {
            Some(period) if moving => (time / period).rem_euclid(1.0) as f32,
            _ => 0.0,
        };
        if self.rtl { phase } else { -phase }
    }
}

/// [`Busy::read`]'s notes for `r`, for [`crate::fills_unmapped`].
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    let _ = Busy::read(r, unmapped);
}

impl egui::Widget for ProgressBar {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let ProgressBar {
            progress,
            desired_width,
            animate,
        } = self;
        let Some(progress) = progress else {
            return busy(ui, desired_width);
        };
        determinate(ui, progress, desired_width, animate)
    }
}

/// The busy bar: the stripes where the installed theme states them, else egui's own animated
/// bar at 0 with its value cleared.
fn busy(ui: &mut egui::Ui, desired_width: Option<f32>) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|a| a.resolved(ui.ctx()));
    let read = r.and_then(|r| Busy::of(r).map(|busy| (r, busy)));
    let Some((r, look)) = read else {
        let response = determinate(ui, 0.0, desired_width, true);
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.clear_numeric_value());
        return response;
    };
    let still = atlas
        .as_ref()
        .is_some_and(|a| a.accessibility().reduce_motion);
    let track = r.progress_bar.track(WidgetState::INDETERMINATE);
    let fill = r.progress_bar.fill(WidgetState::INDETERMINATE);
    let bar = Bar::at(r, WidgetState::INDETERMINATE);
    scope::open(ui, Role::ProgressBar, true, |ui| {
        let width = desired_width.unwrap_or_else(|| {
            let available = ui.available_size_before_wrap().x;
            bar.min_width.map_or(available, |min| available.max(min))
        });
        let height = ui.spacing().interact_size.y;
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::new(egui::Role::ProgressIndicator));
        let mut parts = Parts::default();
        parts.push("fill", rect);
        parts.store(ui.ctx(), response.id);
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let half = 0.5 * rect.height();
        let track_radius = bar.radius.unwrap_or(half);
        let painter = ui.painter();
        let ground = reads::fill(
            &track,
            "progress_bar.track(INDETERMINATE).fill",
            &mut Vec::new(),
        )
        .unwrap_or(ui.visuals().extreme_bg_color);
        let outline = match bar.outline {
            Some((line, color)) => egui::Stroke::new(line, color),
            None => egui::Stroke::NONE,
        };
        Outline::Box(rect, track_radius.into()).paint(
            painter,
            Some(ground),
            outline,
            under_line(&track),
        );
        if bar.outline.is_none() && sided(&track) {
            native_theme_egui::paint_edges(painter, rect, &track);
        }
        let radius = reads::radius(&fill, Some(rect.width()), Some(rect.height()))
            .filter(|r| r.is_finite())
            .unwrap_or(track_radius);
        let moving = look.period.is_some() && !still;
        let time = ui.input(|i| i.time);
        if let Some(period) = look.period.filter(|_| moving) {
            let n = band_texels(ui.ctx(), &look);
            ui.ctx()
                .request_repaint_after_secs(next_step(time, period, n) as f32);
        }
        let line = reads::stroke_width_of(&fill)
            .and_then(scope::length)
            .filter(|w| *w > 0.0)
            .zip(reads::stroke_color_of(&fill));
        let line = match line {
            Some((line, color)) => egui::Stroke::new(line, color),
            None => egui::Stroke::NONE,
        };
        // the bands end under the line as a fill does, each staying where it is on the bar
        let inset = under_line(&fill) * line.width;
        let pair = look.width + look.width;
        let (left, pairs) = (inset / pair, rect.width() / pair);
        let start = look.start(time, moving);
        let uv = egui::Rect::from_min_max(
            egui::pos2(start + left, 0.0),
            egui::pos2(start + pairs - left, 1.0),
        );
        let texture = bands(ui.ctx(), &look);
        let (place, corners) = inset_box(rect, radius.into(), inset);
        let mut stripes = egui::epaint::RectShape::filled(place, corners, egui::Color32::WHITE)
            .with_texture(texture, uv);
        if inset > 0.0 {
            stripes = stripes.with_round_to_pixels(false);
        }
        painter.add(stripes);
        Outline::Box(rect, radius.into()).paint(painter, None, line, under_line(&fill));
        response
    })
}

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
/// the bands move by whole texels. Kept per viewport in `ctx`'s temporary data and loaded again
/// only when a colour or `n` changes; the one it replaces is freed with its handle.
fn bands(ctx: &egui::Context, look: &Busy) -> egui::TextureId {
    #[derive(Clone)]
    struct Loaded {
        key: (egui::Color32, egui::Color32, usize),
        handle: egui::TextureHandle,
    }
    let n = band_texels(ctx, look);
    let key = (look.first, look.second, n);
    let id = egui::Id::unique(("native-theme-egui-widgets::busy_bands", ctx.viewport_id()));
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

/// A bar showing `progress`: egui's own in the role's scope, with the theme's outline.
fn determinate(
    ui: &mut egui::Ui,
    progress: f32,
    desired_width: Option<f32>,
    animate: bool,
) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let read = atlas
        .as_ref()
        .and_then(|a| a.resolved(ui.ctx()).map(Bar::of));
    let min_width = read.and_then(|b| b.min_width);
    let still = atlas
        .as_ref()
        .is_some_and(|a| a.accessibility().reduce_motion);
    let bar = egui::ProgressBar::new(progress).animate(animate && !still);
    let Some(Bar {
        radius, outline, ..
    }) = read
    else {
        let bar = sized(bar, ui, desired_width, min_width);
        return ui.add(bar);
    };
    let stated = radius.map(|r| to_corner_radius(egui::CornerRadius::default(), r));
    // The track where its stroke is stated per side and not reduced to one outline.
    let sided = atlas
        .as_ref()
        .and_then(|a| a.resolved(ui.ctx()))
        .map(|r| r.progress_bar.track(WidgetState::NONE))
        .filter(sided);
    scope::open(ui, Role::ProgressBar, true, |ui| {
        let bar = sized(bar, ui, desired_width, min_width);
        let first = ui
            .ctx()
            .graphics_mut(|graphics| graphics.entry(ui.layer_id()).next_idx());
        let response = match stated {
            Some(radius) => ui.add(bar.corner_radius(radius)),
            None => ui.add(bar),
        };
        let outer = response.rect;
        // egui's own radius where the theme states none: half the bar's height
        // (`egui-0.37.0/src/widgets/progress_bar.rs`, `ProgressBar::ui`).
        let radius = stated.unwrap_or_else(|| (0.5 * outer.height()).into());
        // egui's fill: from the bar's start, `progress` of its width, at least as wide as
        // its rounded ends (`egui/src/widgets/progress_bar.rs`); of those no more shows than
        // `progress` of the bar.
        let rounded = f32::from(radius.sw.max(radius.nw)).min(0.5 * outer.height());
        let reached = outer.width() * progress.clamp(0.0, 1.0);
        let from_start =
            |width: f32| egui::Rect::from_min_size(outer.min, egui::vec2(width, outer.height()));
        let filled = from_start(reached);
        if reached < rounded + rounded {
            let drawn = from_start(rounded + rounded);
            ui.ctx().graphics_mut(|graphics| {
                let list = graphics.entry(ui.layer_id());
                let after_track = egui::layers::ShapeIdx(first.0.saturating_add(1));
                list.mutate_shape(after_track, |fill| {
                    if matches!(&fill.shape, egui::Shape::Rect(rect) if rect.rect == drawn) {
                        fill.clip_rect = fill.clip_rect.intersect(filled);
                    }
                });
            });
        }
        let mut parts = Parts::default();
        parts.push("fill", filled);
        parts.store(ui.ctx(), response.id);
        if !ui.is_rect_visible(response.rect) {
            return response;
        }
        if let Some((width, color)) = outline {
            ui.painter().rect_stroke(
                response.rect,
                radius,
                egui::Stroke::new(width, color),
                egui::StrokeKind::Inside,
            );
        } else if let Some(track) = sided {
            // A line on some sides only, which no one outline holds: each side as stated.
            native_theme_egui::paint_edges(ui.painter(), response.rect, &track);
        }
        response
    })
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
