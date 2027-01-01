//! The busy bar whose fill moves as the theme states (`progress_bar.busy_motion`).

use std::time::Duration;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    BusyMotion, Direction, ProgressBarWidget, ResolvedTheme as NtResolvedTheme, WidgetState,
};
use native_theme_egui::{Note, Role};

use crate::indicator::{Outline, line_inset, under_line};
use crate::parts::Parts;
use crate::{reads, scope};

use super::{AsOne, BUSY_FILL_HOME, Bar, groove, least_width};

/// The home of the motion.
const HOME: &str = "progress_bar.busy_motion";

/// What the busy bar reads of a theme that states how its fill moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moving {
    /// The state the bar's parts are asked in.
    state: WidgetState,
    /// The fill's colour; `None`, a determinate bar's.
    fill: Option<egui::Color32>,
}

impl Moving {
    /// The busy bar `r` states, `enabled` or not; `None` where it states no motion of the fill,
    /// or one that cannot be drawn.
    pub(super) fn of(r: &NtResolvedTheme, enabled: bool) -> Option<Self> {
        drawable(&r.progress_bar).then(|| Self::read(r, enabled, &mut Vec::new()))
    }

    fn read(r: &NtResolvedTheme, enabled: bool, unmapped: &mut Vec<Note>) -> Self {
        let state = if enabled {
            WidgetState::INDETERMINATE
        } else {
            WidgetState::INDETERMINATE | WidgetState::DISABLED
        };
        Self {
            state,
            fill: reads::fill(&r.progress_bar.fill(state), BUSY_FILL_HOME, unmapped),
        }
    }
}

/// Whether the stated motion can be drawn: with a period of 0, which stands still as the stripes
/// do, or one its pieces are known in.
fn drawable(bar: &ProgressBarWidget) -> bool {
    bar.busy_motion.is_some()
        && (bar.indeterminate_period_ms == Some(0) || bar.busy_spans(Duration::ZERO).is_some())
}

/// [`Moving`]'s notes for `r`: the fill's, and one at the motion where it cannot be drawn.
pub(super) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    if r.progress_bar.busy_motion.is_none() {
        return;
    }
    for enabled in [true, false] {
        let _ = Moving::read(r, enabled, unmapped);
    }
    if !drawable(&r.progress_bar) {
        unmapped.push(Note::unmapped(HOME));
    }
}

/// The busy bar under `r`, filled whole while it is `still`.
pub(super) fn bar(
    ui: &mut egui::Ui,
    r: &NtResolvedTheme,
    (look, still): (Moving, bool),
    desired_width: Option<f32>,
    backdrop: Option<egui::Color32>,
) -> egui::Response {
    let bar = Bar::at(r, look.state);
    let least = least_width(desired_width, bar.min_width);
    let as_one = AsOne::of(ui, r, backdrop);
    scope::open_in_line(ui, Role::ProgressBar, true, |ui| {
        if let Some(as_one) = as_one {
            ui.set_opacity(as_one.before);
        }
        let width = desired_width.unwrap_or_else(|| ui.available_size_before_wrap().x.max(least));
        let size = egui::vec2(width, ui.spacing().interact_size.y);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::new(egui::Role::ProgressIndicator));
        let mut parts = Parts::default();
        parts.push("fill", rect);
        parts.store(ui.ctx(), response.id);
        if ui.is_rect_visible(rect) {
            paint(ui, r, (look, still), (&bar, as_one), rect);
        }
        (response, least)
    })
}

/// Paints the bar at `rect`, and asks for its next frame while it moves.
fn paint(
    ui: &egui::Ui,
    r: &NtResolvedTheme,
    (look, still): (Moving, bool),
    (bar, as_one): (&Bar, Option<AsOne>),
    rect: egui::Rect,
) {
    let track = r.progress_bar.track(look.state);
    let bare = matches!(r.progress_bar.busy_motion, Some(BusyMotion::Segments(_)))
        && reads::fill(&track, HOME, &mut Vec::new())
            .is_none_or(|fill| fill == egui::Color32::TRANSPARENT);
    let ground = (!bare).then(|| groove(ui, rect, as_one, (bar, &track)));
    let under = ground.as_slice();
    let time = ui.input(|i| i.time);
    let elapsed = Duration::try_from_secs_f64(time).unwrap_or_default();
    let moved = (!still)
        .then(|| r.progress_bar.busy_spans(elapsed))
        .flatten();
    if moved.is_some() {
        ask(ui.ctx(), &r.progress_bar, elapsed);
    }
    let fill = look.fill.unwrap_or(ui.visuals().selection.bg_fill);
    let part = r.progress_bar.fill(look.state);
    let line = match bar.fill_line {
        Some((width, color)) => {
            let under = [under, &[fill]].concat();
            egui::Stroke::new(width, AsOne::shown(as_one, &under, color))
        }
        None => egui::Stroke::NONE,
    };
    let fill = AsOne::shown(as_one, under, fill);
    for [from, to] in moved.unwrap_or_else(|| vec![[0.0, 1.0]]) {
        let [from, to] = [from, to].map(|share| rect.width() * share);
        let along = if r.context.direction == Direction::Rtl {
            rect.right() - to..=rect.right() - from
        } else {
            rect.left() + from..=rect.left() + to
        };
        let piece = egui::Rect::from_x_y_ranges(along, rect.y_range());
        let radius = reads::radius(&part, Some(piece.width()), Some(piece.height()))
            .filter(|radius| radius.is_finite())
            .unwrap_or_else(|| bar.radius_in(rect));
        Outline::Box(piece, radius.into()).paint_at(
            ui.painter(),
            Some(fill),
            line,
            (under_line(&part), line_inset(&part)),
        );
    }
}

/// Asks `ctx` for the bar's next frame, `elapsed` after the start: the very next one, or, where
/// no segment is under way, the one in which the next starts.
fn ask(ctx: &egui::Context, bar: &ProgressBarWidget, elapsed: Duration) {
    let seconds = |ms: u32| Duration::from_millis(u64::from(ms)).as_secs_f64();
    if let (Some(BusyMotion::Segments(segments)), Some(period)) =
        (&bar.busy_motion, bar.indeterminate_period_ms.map(seconds))
    {
        let at = elapsed.as_secs_f64().rem_euclid(period);
        let under_way = segments
            .iter()
            .any(|s| (seconds(s.start_ms)..seconds(s.end_ms)).contains(&at));
        let next = segments
            .iter()
            .map(|s| (seconds(s.start_ms) - at).rem_euclid(period))
            .reduce(f64::min);
        if let Some(next) = next.filter(|_| !under_way) {
            ctx.request_repaint_after_secs(next as f32);
            return;
        }
    }
    ctx.request_repaint();
}
