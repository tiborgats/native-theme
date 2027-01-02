//! The focus rings as the install plugin paints them: each there and gone at once, or coming and
//! going along the transitions its theme states (`FocusIndicator::transition`, its
//! `exit_transition`), its edges from as far outside as it states (`FocusIndicator::travel`).

use egui::{Context, CornerRadius, Id, Pos2, Rect, StrokeKind, Vec2};

use crate::vectors::{less, sum};
use crate::{Motion, fade_from};

/// A ring laid on the focused widget.
#[derive(Clone, Copy, Debug)]
pub(super) struct Laid {
    /// The widget, and its upper left corner where the ring was laid.
    pub(super) widget: (Id, Pos2),
    /// Whether it is the one round the whole control beside its indicator's.
    pub(super) whole: bool,
    /// Its inner edge.
    pub(super) rect: Rect,
    pub(super) corners: CornerRadius,
    pub(super) stroke: egui::Stroke,
    pub(super) inner: Option<egui::Stroke>,
    /// How far past the widget's shown rect it may be painted.
    pub(super) reach: Vec2,
    /// Whether it may stand where the widget's parent is shown too.
    pub(super) in_parent: bool,
    /// Where what it goes round is shown, in place of the widget and its parent: a row, a control
    /// the widget is a part of.
    pub(super) shown: Option<Rect>,
    /// How far outside their place its outer and its inner edge begin as it comes.
    pub(super) travel: [f32; 2],
    /// How it comes; `None`: at once.
    pub(super) motion: Option<Motion>,
    /// How it goes; `None`: at once.
    pub(super) exit: Option<Motion>,
}

impl Laid {
    /// What its progress is kept under.
    fn id(&self) -> Id {
        self.widget
            .0
            .with(("native_theme_egui::focus_ring", self.whole))
    }

    /// How far outside their place its outer and its inner edge stand at `share` of its way in.
    fn travelled(&self, share: f32) -> [f32; 2] {
        self.travel.map(|by| by * (1.0 - share).max(0.0))
    }

    /// Where the ring whose inner edge is `rect` may be painted, round an item or a control shown in
    /// `shown`: past it by its `reach` at each side the item stands within, and not at one that cuts
    /// it. `None` where nothing of the item is shown.
    fn clip_in(&self, rect: Rect, shown: Rect, reach: Vec2) -> Option<Rect> {
        let item = rect.shrink2(less(self.reach, Vec2::splat(self.stroke.width)));
        if !item.intersect(shown).is_positive() {
            return None;
        }
        let Vec2 { x, y } = reach.max(Vec2::ZERO);
        // half a point: what rounding a place to egui's grid and to pixels moves it by at most
        let past = |over: f32, reach: f32| if over <= 0.5 { reach } else { 0.0 };
        Some(Rect::from_min_max(
            egui::pos2(
                shown.min.x - past(shown.min.x - item.min.x, x),
                shown.min.y - past(shown.min.y - item.min.y, y),
            ),
            egui::pos2(
                shown.max.x + past(item.max.x - shown.max.x, x),
                shown.max.y + past(item.max.y - shown.max.y, y),
            ),
        ))
    }

    /// Paints it at `share` of its opacity and of its way in, moved with its widget since it was
    /// laid: its outer and its inner edge as far outside as they have still to come, the line
    /// between them, and none where the inner one stands outside the outer. Whether its widget is
    /// there in this pass: else nothing is painted. A widget that can take no focus is another one,
    /// which egui gave the same automatic id as it stands in the place of the first.
    fn paint(&self, ctx: &Context, share: f32) -> bool {
        let (id, from) = self.widget;
        let found = ctx.viewport(|viewport| {
            let widgets = &viewport.this_pass.widgets;
            let widget = widgets.get(id).copied()?;
            if !widget.sense.is_focusable() {
                return None;
            }
            let parent = widgets.get(widget.parent_id).filter(|_| self.in_parent);
            Some((widget, parent.map(|parent| parent.interact_rect)))
        });
        let Some((widget, parent)) = found else {
            return false;
        };
        let shown = match (self.shown, parent) {
            (Some(shown), _) => shown,
            (None, Some(parent)) => widget.interact_rect.union(parent),
            (None, None) => widget.interact_rect,
        };
        let by = egui::vec2(widget.rect.min.x - from.x, widget.rect.min.y - from.y);
        let rect = self.rect.translate(by);
        let [outer, inner] = self.travelled(share);
        let reach = sum(self.reach, Vec2::splat(outer));
        let clip = match self.shown {
            Some(shown) => self.clip_in(rect, shown, reach),
            None => Some(shown.expand2(reach.max(Vec2::ZERO))),
        };
        let Some(clip) = clip else {
            return true; // scrolled out of its view
        };
        let mut painter = ctx.layer_painter(widget.layer_id).with_clip_rect(clip);
        if share < 1.0 {
            painter.set_opacity(share);
        }
        let corners = if inner > 0.0 {
            super::grow(self.corners, inner, rect)
        } else {
            self.corners
        };
        let rect = rect.expand(inner);
        let stroke = egui::Stroke {
            width: (self.stroke.width + outer - inner).max(0.0),
            ..self.stroke
        };
        painter.rect_stroke(rect, corners, stroke, StrokeKind::Outside);
        // the second ring inside the first, its outer edge the first's inner edge
        if let Some(inner) = self.inner {
            painter.rect_stroke(rect, corners, inner, StrokeKind::Inside);
        }
        true
    }
}

/// The rings of a viewport that come or go by a motion of theirs, as the last pass painted them.
#[derive(Debug, Default)]
pub(super) struct Rings(Vec<Laid>);

impl Rings {
    /// Whether none is kept.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The end of a pass that shows the rings `laid`: paints them, and those of the last pass that
    /// are no longer shown, on their way out. While one is on its way the next frame is asked for
    /// ([`fade_from`]). One whose widget is gone is gone with it.
    pub(super) fn end_pass(&mut self, ctx: &Context, laid: Vec<Laid>) {
        let mut before = std::mem::take(&mut self.0);
        before.retain(|kept| laid.iter().all(|now| now.id() != kept.id()));
        let leaving = before.into_iter().map(|ring| (ring, 0.0));
        for (ring, end) in leaving.chain(laid.into_iter().map(|ring| (ring, 1.0))) {
            if ring.motion.is_none() && ring.exit.is_none() {
                ring.paint(ctx, end);
                continue;
            }
            let motion = if end == 0.0 { ring.exit } else { ring.motion };
            // one that comes sets off from nothing
            let share = fade_from(ctx, ring.id(), 0.0_f32, end, motion);
            if end == 0.0 && share <= 0.0 {
                continue;
            }
            if ring.paint(ctx, share.clamp(0.0, 1.0)) {
                self.0.push(ring);
            }
        }
    }
}
