//! The focus rings as the install plugin paints them: each at once, or coming and going along the
//! transition its theme states (`FocusIndicator::transition`).

use egui::{Context, CornerRadius, Id, Pos2, Rect, StrokeKind, Vec2};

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
    /// How it comes and goes; `None`: at once.
    pub(super) motion: Option<Motion>,
}

impl Laid {
    /// What its progress is kept under.
    fn id(&self) -> Id {
        self.widget
            .0
            .with(("native_theme_egui::focus_ring", self.whole))
    }

    /// Paints it at `share` of its opacity, moved with its widget since it was laid. Whether its
    /// widget is there in this pass: else nothing is painted.
    fn paint(&self, ctx: &Context, share: f32) -> bool {
        let (id, from) = self.widget;
        let found = ctx.viewport(|viewport| {
            let widgets = &viewport.this_pass.widgets;
            let widget = widgets.get(id).copied()?;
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
        let mut painter = ctx
            .layer_painter(widget.layer_id)
            .with_clip_rect(shown.expand2(self.reach.max(Vec2::ZERO)));
        if share < 1.0 {
            painter.set_opacity(share);
        }
        painter.rect_stroke(rect, self.corners, self.stroke, StrokeKind::Outside);
        // the second ring inside the first, its outer edge the first's inner edge
        if let Some(inner) = self.inner {
            painter.rect_stroke(rect, self.corners, inner, StrokeKind::Inside);
        }
        true
    }
}

/// The rings of a viewport that come or go by a motion, as the last pass painted them.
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
            if ring.motion.is_none() {
                ring.paint(ctx, end);
                continue;
            }
            // one that comes sets off from nothing
            let share = fade_from(ctx, ring.id(), 0.0_f32, end, ring.motion);
            if end == 0.0 && share <= 0.0 {
                continue;
            }
            if ring.paint(ctx, share.clamp(0.0, 1.0)) {
                self.0.push(ring);
            }
        }
    }
}
