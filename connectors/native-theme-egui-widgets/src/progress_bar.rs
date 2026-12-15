//! [`ProgressBar`]: egui's progress bar, outlined as the theme states.

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{ResolvedTheme as NtResolvedTheme, WidgetState};
use native_theme_egui::{Role, ThemeAtlas};

use crate::parts::Parts;
use crate::{reads, scope};

/// A determinate progress bar: egui's own in the `Role::ProgressBar` scope,
/// with the theme's corner radius, minimum width, and optional track outline
/// (`progress_bar`).
///
/// **Tier W.** Wraps `egui::ProgressBar` in `Role::ProgressBar` (which
/// carries the fill, track colour, and track height) and applies
/// `progress_bar.track(NONE)`'s minimum width, corner radius, and inset stroke
/// (egui's built-in `ProgressBar` paints no outline on its own), or, where the
/// stroke is stated per side and no one outline holds it, each side's line as
/// `native_theme_egui::paint_edges` draws it. Layout, fill,
/// and accessibility (`Role::ProgressIndicator`) remain egui's.
///
/// As wide as the `Ui`'s available width, at least `progress_bar.track(NONE)`'s
/// minimum width (egui's own floor where unstated), or [`Self::desired_width`].
/// A radius or stroke left unstated is egui's own: half the bar's height, no
/// outline. With no atlas installed it adds `egui::ProgressBar` with no change
/// but the width.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct ProgressBar {
    progress: f32,
    desired_width: Option<f32>,
    animate: bool,
}

impl ProgressBar {
    /// A bar showing `progress`, from `0.0` to `1.0`.
    pub fn new(progress: f32) -> Self {
        Self {
            progress,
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
        let track = r.progress_bar.track(WidgetState::NONE);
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

impl egui::Widget for ProgressBar {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let ProgressBar {
            progress,
            desired_width,
            animate,
        } = self;
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let theme = ui.ctx().theme();
        let read = atlas
            .as_ref()
            .and_then(|a| a.resolved_for(theme).map(Bar::of));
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
            .and_then(|a| a.resolved_for(theme))
            .map(|r| r.progress_bar.track(WidgetState::NONE))
            .filter(|track| {
                reads::stroke_width_of(track).is_none()
                    && native_theme_egui::edge_strokes_of(track)
                        .iter()
                        .any(Option::is_some)
            });
        scope::open(ui, Role::ProgressBar, true, |ui| {
            let bar = sized(bar, ui, desired_width, min_width);
            let response = match stated {
                Some(radius) => ui.add(bar.corner_radius(radius)),
                None => ui.add(bar),
            };
            let outer = response.rect;
            // egui's own radius where the theme states none: half the bar's height
            // (`egui-0.37.0/src/widgets/progress_bar.rs`, `ProgressBar::ui`).
            let radius = stated.unwrap_or_else(|| (0.5 * outer.height()).into());
            // egui's fill: from the bar's start, `progress` of its width, at least as wide as
            // its rounded ends (`egui/src/widgets/progress_bar.rs`).
            let rounded = f32::from(radius.sw.max(radius.nw)).min(0.5 * outer.height());
            let filled = (outer.width() * progress).max(rounded + rounded);
            let mut parts = Parts::default();
            parts.push(
                "fill",
                egui::Rect::from_min_size(outer.min, egui::vec2(filled, outer.height())),
            );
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
