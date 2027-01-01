//! egui's own `ProgressBar` in a progress bar's scope: `ProgressBar::animate(true)` turns an arc
//! in the end of the filled part, which no theme states and which is a stray dot in a thin bar. It
//! is a shape of its own, taken away once the scope's contents are added; the fill goes on
//! pulsing.

use egui::layers::ShapeIdx;
use egui::{Color32, Rect, Shape, Ui};

/// The points of egui's arc (egui 0.38.1 `src/widgets/progress_bar.rs`, `ProgressBar::ui`).
const ARC_POINTS: usize = 20;

/// The width of its line.
const ARC_WIDTH: f32 = 2.0;

/// What half the bar's height is more than its radius.
const ARC_INSET: f32 = 2.0;

/// How far two lengths egui computed apart may lie and still be one, in points.
const SAME: f32 = 0.01;

/// The progress bars a progress bar's scope holds, from before its contents are added
/// ([`OwnProgress::begin`]) to after ([`OwnProgress::finish`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct OwnProgress {
    first: ShapeIdx,
}

impl OwnProgress {
    pub(crate) fn begin(ui: &Ui) -> Self {
        let layer = ui.layer_id();
        Self {
            first: ui.ctx().graphics_mut(|g| g.entry(layer).next_idx()),
        }
    }

    /// Takes away the arcs in the bars `ui`'s contents added, the widgets on its layer from the
    /// `laid`th on.
    pub(crate) fn finish(self, ui: &Ui, laid: usize) {
        let (ctx, layer) = (ui.ctx(), ui.layer_id());
        let bars: Vec<Rect> = ctx.viewport(|v| {
            let all = v.this_pass.widgets.get_layer(layer);
            all.skip(laid).map(|w| w.rect).collect()
        });
        ctx.graphics_mut(|g| {
            let list = g.entry(layer);
            for at in self.first.0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(at), |clipped| {
                    if bars.iter().any(|bar| is_arc(&clipped.shape, *bar)) {
                        clipped.shape = Shape::Noop;
                    }
                });
            }
        });
    }
}

/// Whether `shape` is the arc egui turns in `bar`: its line, no wider nor higher than its circle,
/// whose middle is on the bar's.
fn is_arc(shape: &Shape, bar: Rect) -> bool {
    let Shape::Path(path) = shape else {
        return false;
    };
    if path.closed
        || path.fill != Color32::TRANSPARENT
        || path.points.len() != ARC_POINTS
        || path.stroke.width != ARC_WIDTH
    {
        return false;
    }
    let radius = (bar.height() / 2.0 - ARC_INSET).abs() + SAME;
    let (place, middle) = (Rect::from_points(&path.points), bar.center().y);
    place.width() <= radius + radius
        && place.top() >= middle - radius
        && place.bottom() <= middle + radius
        && place.left() >= bar.left() - SAME
        && place.right() <= bar.right() + SAME
}
