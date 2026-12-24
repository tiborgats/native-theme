//! A popup's place on whole device pixels as KDE's Qt puts it on X11 (kde-more.md K558): where
//! the theme states `layout.popup_placement` `GlobalRounded`, a popup lands at the rounding of
//! its global logical position, Qt holding the window's logical position as the rounding of its
//! device position over the scale, not at the window's device origin plus the popup's rounded
//! offset in it, egui's way.

use egui::emath::TSTransform;
use egui::{Context, Id, LayerId, Pos2, Rect, Vec2};
use native_theme::PopupPlacement;

/// Qt's rounding of a logical length to a whole one, `floor(v + 0.5)`: halves up (K558).
fn qt_round(v: f32) -> f32 {
    (v + 0.5).floor()
}

/// How far, in points, a popup laid `offset` points from its window's origin on one axis, egui's
/// own offset before it rounds it, is moved so that it lands where KDE's Qt puts it on X11
/// (K558): its device place from the window's, `r(s × (r(W / s) + offset)) − W`, against
/// epaint's, the offset's device length rounded to the nearest whole pixel (egui rounds an
/// area's place so, `egui-0.38.0/src/containers/area.rs`, `round_area_position`); `window` is the
/// window's device position on that axis and `scale` the device pixels per point. 0 where the
/// two agree; one device pixel over `scale`, either way, where they do not.
pub(crate) fn shift(scale: f32, window: f32, offset: f32) -> f32 {
    let qt = qt_round(scale * (qt_round(window / scale) + offset)) - window;
    let egui = (scale * offset).round();
    (qt - egui) / scale
}

/// The key of the popups [`place_popup`] recorded in a pass of `viewport`.
fn key(viewport: egui::ViewportId) -> Id {
    Id::unique(("native-theme-egui/place", viewport))
}

/// Record for this pass that the popup drawn in `layer` is laid against `anchor`
/// ([`crate::place_popup`]).
pub(crate) fn ask(ctx: &Context, layer: LayerId, anchor: Rect) {
    let key = key(ctx.viewport_id());
    ctx.data_mut(|d| {
        let asked: &mut Vec<(LayerId, Rect)> = d.get_temp_mut_or_default(key);
        asked.retain(|(at, _)| *at != layer);
        asked.push((layer, anchor));
    });
}

/// The place egui laid a popup drawn at `drawn` at before rounding it: the side of `anchor`
/// that rounds to it on each axis, else `drawn`'s own. egui keeps the rounded place on its
/// 1/32 point grid too (`round_ui`), so the two are compared by the device pixel each lies on.
fn laid(drawn: Rect, anchor: Rect, scale: f32) -> Pos2 {
    let rounds_to = |v: f32, at: f32| (v * scale).round() == (at * scale).round();
    let pick = |at: f32, sides: [f32; 4]| {
        sides
            .into_iter()
            .find(|side| rounds_to(*side, at))
            .unwrap_or(at)
    };
    Pos2::new(
        pick(
            drawn.min.x,
            [
                anchor.left(),
                anchor.right() - drawn.width(),
                anchor.right(),
                anchor.left() - drawn.width(),
            ],
        ),
        pick(
            drawn.min.y,
            [
                anchor.bottom(),
                anchor.top() - drawn.height(),
                anchor.top(),
                anchor.bottom() - drawn.height(),
            ],
        ),
    )
}

/// Move the popups [`place_popup`] asked for this pass by [`shift`] on each axis, where
/// `placement` is [`PopupPlacement::GlobalRounded`] and egui knows the window's place on the
/// screen; the layers `placed` holds that are not moved now are set back. `placed` is left
/// holding the layers moved.
pub(crate) fn place(ctx: &Context, placement: Option<PopupPlacement>, placed: &mut Vec<LayerId>) {
    let key = key(ctx.viewport_id());
    let asked: Vec<(LayerId, Rect)> = ctx.data_mut(|d| d.remove_temp(key)).unwrap_or_default();
    let scale = ctx.pixels_per_point();
    let window = ctx
        .input(|i| i.viewport().inner_rect)
        .filter(|_| placement == Some(PopupPlacement::GlobalRounded))
        // egui gives the window's device place over its scale
        .map(|inner| Pos2::new((inner.min.x * scale).round(), (inner.min.y * scale).round()));
    let moved: Vec<(LayerId, Vec2)> = window.map_or_else(Vec::new, |window| {
        asked
            .into_iter()
            .filter_map(|(layer, anchor)| {
                let drawn = ctx.memory(|m| m.area_rect(layer.id))?;
                let at = laid(drawn, anchor, scale);
                let by = Vec2::new(shift(scale, window.x, at.x), shift(scale, window.y, at.y));
                Some((layer, by))
            })
            .collect()
    });
    for layer in placed.drain(..) {
        if !moved.iter().any(|(at, _)| *at == layer) {
            ctx.set_transform_layer(layer, TSTransform::IDENTITY);
        }
    }
    for (layer, by) in moved {
        ctx.set_transform_layer(layer, TSTransform::from_translation(by));
        placed.push(layer);
    }
}
