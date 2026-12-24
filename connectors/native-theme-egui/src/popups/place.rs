//! A popup's place on whole device pixels as KDE's Qt puts it on X11 (kde-more.md K558): where
//! the theme states `layout.popup_placement` `GlobalRounded`, a popup lands at the rounding of
//! its global logical position, Qt holding the window's logical position as the rounding of its
//! device position over the scale, not at the window's device origin plus the popup's rounded
//! offset in it, egui's way.

use egui::emath::TSTransform;
use egui::{Context, LayerId, Pos2, Rect, Vec2};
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
#[cfg(test)]
pub(crate) fn shift(scale: f32, window: f32, offset: f32) -> f32 {
    moved_by(scale, window, offset, offset)
}

/// How far, in points, a popup egui laid at `laid` points on one axis is moved to land where
/// KDE's Qt puts it on X11 (K558), its own offset `offset`, `laid` less the move of the layer it
/// was opened from: from egui's place, the rounding of `laid`, to Qt's, of `offset`.
fn moved_by(scale: f32, window: f32, offset: f32, laid: f32) -> f32 {
    let qt = qt_round(scale * (qt_round(window / scale) + offset)) - window;
    let egui = (scale * laid).round();
    (qt - egui) / scale
}

/// What a popup was laid at, as [`crate::place_popup`] recorded it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asked {
    layer: LayerId,
    /// egui's place for it before it rounds it, in points in the window.
    laid: Pos2,
    /// How far the layer it was opened from is moved.
    from: Vec2,
}

/// Record for this pass that the popup drawn in `layer` is laid at `laid`, opened from the layer
/// `from` ([`crate::place_popup`]), in the install plugin's entry of the pass, which an earlier
/// pass's record leaves.
pub(crate) fn ask(ctx: &Context, layer: LayerId, from: LayerId, laid: Pos2) {
    // egui holds no transform for a layer that is not moved
    let from = ctx
        .layer_transform_to_global(from)
        .map_or(Vec2::ZERO, |moved| moved.translation);
    crate::plugin::with_entry(ctx, |entry| {
        entry.placing.retain(|at| at.layer != layer);
        entry.placing.push(Asked { layer, laid, from });
    });
}

/// How far `asked` is moved, on each axis where egui drew it at the rounding of the place it was
/// laid at: an axis on which egui moved it, to keep it on the screen, keeps egui's place.
fn by(asked: Asked, drawn: Rect, scale: f32, window: Pos2) -> Vec2 {
    let axis = |laid: f32, from: f32, drawn: f32, window: f32| {
        if (scale * laid).round() == (scale * drawn).round() {
            moved_by(scale, window, laid - from, laid)
        } else {
            0.0
        }
    };
    let Asked { laid, from, .. } = asked;
    Vec2::new(
        axis(laid.x, from.x, drawn.min.x, window.x),
        axis(laid.y, from.y, drawn.min.y, window.y),
    )
}

/// Move the popups `asked` this pass ([`crate::place_popup`]) on each axis by [`by`], where
/// `placement` is [`PopupPlacement::GlobalRounded`] and egui knows the window's place on the
/// screen; the layers `placed` holds that are not moved now are set back, but for those in
/// `leaving`, whose picture fades out in the layer where it stood (`Popups::end_pass`). `placed`
/// is left holding the layers moved and those kept so.
pub(crate) fn place(
    ctx: &Context,
    (placement, asked): (Option<PopupPlacement>, Vec<Asked>),
    placed: &mut Vec<LayerId>,
    leaving: &[LayerId],
) {
    let scale = ctx.pixels_per_point();
    let window = ctx
        .input(|i| i.viewport().inner_rect)
        .filter(|_| placement == Some(PopupPlacement::GlobalRounded))
        // egui gives the window's device place over its scale
        .map(|inner| Pos2::new((inner.min.x * scale).round(), (inner.min.y * scale).round()));
    let moved: Vec<(LayerId, Vec2)> = window.map_or_else(Vec::new, |window| {
        asked
            .into_iter()
            .filter_map(|asked| {
                let drawn = ctx.memory(|m| m.area_rect(asked.layer.id))?;
                Some((asked.layer, by(asked, drawn, scale, window)))
            })
            .collect()
    });
    let before = std::mem::take(placed);
    for layer in before {
        if moved.iter().any(|(at, _)| *at == layer) {
            continue;
        }
        if leaving.contains(&layer) {
            placed.push(layer);
        } else {
            ctx.set_transform_layer(layer, TSTransform::IDENTITY);
        }
    }
    for (layer, by) in moved {
        ctx.set_transform_layer(layer, TSTransform::from_translation(by));
        placed.push(layer);
    }
}
