//! The busy bar whose fill moves as the theme states (`progress_bar.indeterminate_motion`).

use std::time::Duration;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, IndeterminateMotion, ProgressBarWidget, ResolvedTheme as NtResolvedTheme,
    WidgetState,
};
use native_theme_egui::{Note, Role};

use crate::indicator::{Outline, line_inset, under_line};
use crate::parts::Parts;
use crate::{reads, scope};

use super::{AsOne, BUSY_FILL_HOME, Bar, OwnBusy, groove, least_fill, least_width, shown};

/// The home of the motion.
const HOME: &str = "progress_bar.indeterminate_motion";

/// What the busy bar reads of a theme that states how its fill moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moving {
    /// The state the bar's parts are asked in.
    state: WidgetState,
    /// The fill's colour; `None`, a determinate bar's.
    fill: Option<egui::Color32>,
    /// The colours of a disabled bar that take no fade.
    own: OwnBusy,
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
            own: if enabled {
                OwnBusy::default()
            } else {
                OwnBusy::of(r, None)
            },
        }
    }
}

/// Whether the stated motion can be drawn: with a period of 0, which stands still as the stripes
/// do, or one its pieces are known in.
fn drawable(bar: &ProgressBarWidget) -> bool {
    bar.indeterminate_motion.is_some()
        && (bar.indeterminate_period_ms == Some(0)
            || bar.indeterminate_spans(Duration::ZERO).is_some())
}

/// [`Moving`]'s notes for `r`: the fill's, and one at the motion where it cannot be drawn.
pub(super) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    if r.progress_bar.indeterminate_motion.is_none() {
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
    let bare = matches!(
        r.progress_bar.indeterminate_motion,
        Some(IndeterminateMotion::Segments(_))
    ) && reads::fill(&track, HOME, &mut Vec::new())
        .is_none_or(|fill| fill == egui::Color32::TRANSPARENT);
    let own = look.own;
    let under = if bare {
        as_one.map(AsOne::faded)
    } else {
        groove(ui, rect, as_one, (bar, &track, own))
    };
    let time = ui.input(|i| i.time);
    let elapsed = Duration::try_from_secs_f64(time).unwrap_or_default();
    let moved = (!still)
        .then(|| r.progress_bar.indeterminate_spans(elapsed))
        .flatten();
    if moved.is_some() {
        ask(ui.ctx(), &r.progress_bar, elapsed);
    }
    let fill = look.fill.unwrap_or(ui.visuals().selection.bg_fill);
    let part = r.progress_bar.fill(look.state);
    let line = match bar.fill_line {
        Some((width, color)) => {
            let on_fill = under.map(|under| under.on((fill, own.first)));
            egui::Stroke::new(width, shown(on_fill, (color, own.fill_line)))
        }
        None => egui::Stroke::NONE,
    };
    let fill = shown(under, (fill, own.first));
    let painter = ui.painter();
    let whole = RoundBox::of(painter, rect, bar.radius_in(rect));
    // a segment goes on past the bar's end, which cuts it; the other motions stop there
    let goes_on = moved.is_some()
        && matches!(
            r.progress_bar.indeterminate_motion,
            Some(IndeterminateMotion::Segments(_))
        )
        && rect.width() > 0.0;
    // and is as long as it is, however little of it is in the bar
    let least = if goes_on {
        0.0
    } else {
        least_fill(&part, rect.width())
    };
    for [from, to] in moved.unwrap_or_else(|| vec![[0.0, 1.0]]) {
        let past = |cut: bool| {
            if cut && goes_on { rect.height() } else { 0.0 }
        };
        let (at_start, at_end) = (from <= 0.0, to >= 1.0);
        let (mut from, mut to) = (
            rect.width() * from - past(at_start),
            rect.width() * to + past(at_end),
        );
        if at_start {
            to = to.max(from + least);
        } else if at_end {
            from = from.min(to - least);
        }
        if from >= to {
            continue;
        }
        let along = if r.context.direction == Direction::Rtl {
            rect.right() - to..=rect.right() - from
        } else {
            rect.left() + from..=rect.left() + to
        };
        let piece = egui::Rect::from_x_y_ranges(along, rect.y_range());
        let radius = reads::radius(&part, Some(piece.width()), Some(piece.height()))
            .filter(|radius| radius.is_finite())
            .unwrap_or_else(|| bar.radius_in(rect));
        let cut = RoundBox::of(painter, piece, radius)
            .zip(whole)
            .and_then(|(piece, whole)| piece.cut_to(whole));
        if let Some(points) = cut {
            // none where the piece is thinner than egui lays
            if matches!(points.as_slice(), [_, _, _, ..]) {
                let line = egui::epaint::PathStroke::from(line).inside();
                painter.add(egui::Shape::convex_polygon(points, fill, line));
            }
            continue;
        }
        Outline::Box(piece, radius.into()).paint_at(
            painter,
            Some(fill),
            line,
            (under_line(&part), line_inset(&part)),
        );
    }
}

/// How far apart two places of an outline may be and count as one: half the grid egui lays
/// rectangles on.
const ONE_PLACE: f32 = 0.5 * egui::emath::GUI_ROUNDING;

/// The straight pieces a quarter circle is drawn in where a piece is cut to the bar.
const ARC_PIECES: u8 = 8;

/// A box with four like corners, as egui lays it.
#[derive(Clone, Copy, Debug)]
struct RoundBox {
    rect: egui::Rect,
    /// At most half the shorter side.
    radius: f32,
}

impl RoundBox {
    fn of(painter: &egui::Painter, rect: egui::Rect, radius: f32) -> Option<Self> {
        let outline = Outline::Box(rect, radius.into()).snapped(painter);
        let (rect, corners) = outline.radii()?;
        let most = 0.5 * rect.width().min(rect.height());
        Some(Self {
            rect,
            radius: corners.nw.min(most),
        })
    }

    /// Half its height at `x`.
    fn half_height(self, x: f32) -> f32 {
        let from_end = (x - self.rect.left()).min(self.rect.right() - x);
        let in_corner = (self.radius - from_end).clamp(0.0, self.radius.max(0.0));
        let arc = (self.radius * self.radius - in_corner * in_corner).sqrt();
        0.5 * self.rect.height() - self.radius + arc
    }

    /// Where its height changes: along the arcs at its two ends.
    fn places(self) -> impl Iterator<Item = f32> {
        (0..=ARC_PIECES).flat_map(move |piece| {
            let turned = std::f32::consts::FRAC_PI_2 * f32::from(piece) / f32::from(ARC_PIECES);
            let from_end = self.radius * (1.0 - turned.cos());
            [self.rect.left() + from_end, self.rect.right() - from_end]
        })
    }

    /// The part of this piece of a bar that lies in the outline of the `whole` one, clockwise;
    /// `None` where no part of it lies outside. Near the bar's round ends a piece shorter than
    /// the bar is high would stand out of it.
    fn cut_to(self, whole: Self) -> Option<Vec<egui::Pos2>> {
        let from = self.rect.left().max(whole.rect.left());
        let to = self.rect.right().min(whole.rect.right());
        let mut places: Vec<f32> = self
            .places()
            .chain(whole.places())
            .filter(|x| (from..=to).contains(x))
            .chain([from, to])
            .collect();
        places.sort_by(f32::total_cmp);
        places.dedup_by(|x, before| *x - *before <= ONE_PLACE);
        let past = self.rect.left() < from || self.rect.right() > to;
        let out = |x: &f32| self.half_height(*x) > whole.half_height(*x) + ONE_PLACE;
        if !past && !places.iter().any(out) {
            return None;
        }
        let middle = whole.rect.center().y;
        let edge = places.into_iter().map(|x| {
            let half = self.half_height(x).min(whole.half_height(x)).max(0.0);
            (x, half)
        });
        let above = edge.clone().map(|(x, half)| egui::pos2(x, middle - half));
        // one point where the two edges meet
        let below = edge
            .rev()
            .filter(|(_, half)| *half > ONE_PLACE)
            .map(|(x, half)| egui::pos2(x, middle + half));
        Some(above.chain(below).collect())
    }
}

/// Asks `ctx` for the bar's next frame, `elapsed` after the start: the very next one, or, where
/// no segment is under way, the one in which the next starts.
fn ask(ctx: &egui::Context, bar: &ProgressBarWidget, elapsed: Duration) {
    let seconds = |ms: u32| Duration::from_millis(u64::from(ms)).as_secs_f64();
    if let (Some(IndeterminateMotion::Segments(segments)), Some(period)) = (
        &bar.indeterminate_motion,
        bar.indeterminate_period_ms.map(seconds),
    ) {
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
