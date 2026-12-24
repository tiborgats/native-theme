//! A context menu opened at the pointer as KDE's Qt opens and closes it on X11 (kde-more.md K701
//! to K706): its place, where the theme states `layout.popup_placement` `GlobalRounded`
//! ([`crate::context_menu_place`]), and a press outside it, where the theme states
//! `layout.context_menu_dismissal` `OutsidePressConsumed` ([`crate::consume_outside_press`]).

use egui::{Context, Id, Order, PointerButton, Pos2, Rect, Vec2, ViewportId};
use native_theme::{ContextMenuDismissal, Direction, PopupPlacement};

use crate::ThemeAtlas;

/// Qt's rounding of a logical length to a whole one, `floor(v + 0.5)`: halves up.
fn qt_round(v: f32) -> f32 {
    (v + 0.5).floor()
}

/// How a context menu stands to the pointer on one axis ([`place`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// After the pointer, slid back from the window's end edge (left to right across).
    Slides,
    /// After the pointer, flipped before it at the window's end edge (down).
    FlipsBefore,
    /// Before the pointer, flipped after it at the window's start edge (right to left across).
    FlipsAfter,
}

/// [`crate::context_menu_place`].
pub(crate) fn place(ctx: &Context, pointer: Pos2, size: Option<Vec2>) -> Option<Pos2> {
    let atlas = ThemeAtlas::from_ctx(ctx)?;
    let r = atlas.resolved(ctx)?;
    if r.layout.popup_placement != Some(PopupPlacement::GlobalRounded) {
        return None;
    }
    let rtl = r.context.direction == Direction::Rtl;
    let scale = ctx.pixels_per_point();
    let inner = ctx.input(|i| i.viewport().inner_rect)?;
    // the window's device place, which egui gives over its scale
    let window = Pos2::new((inner.min.x * scale).round(), (inner.min.y * scale).round());
    let room = ctx.content_rect();
    let axis = |(pointer, window): (f32, f32), (start, end): (f32, f32), extent, way| {
        let origin = window / scale;
        // the pointer's global logical position, rounded (K701)
        let g = qt_round(origin + pointer);
        let (first, last) = (origin + start, origin + end);
        let at = match (extent, way) {
            (None, _) => g,
            (Some(extent), Way::Slides) if g + extent > last => last - extent,
            (Some(extent), Way::FlipsBefore) if g + extent > last => g - extent,
            (Some(extent), Way::FlipsAfter) if g - extent >= first => g - extent,
            (Some(_), _) => g,
        };
        // its device place on the screen, rounded, less the window's (`GlobalRounded`)
        (qt_round(scale * at) - window) / scale
    };
    let across = if rtl { Way::FlipsAfter } else { Way::Slides };
    Some(Pos2::new(
        axis(
            (pointer.x, window.x),
            (room.min.x, room.max.x),
            size.map(|s| s.x),
            across,
        ),
        axis(
            (pointer.y, window.y),
            (room.min.y, room.max.y),
            size.map(|s| s.y),
            Way::FlipsBefore,
        ),
    ))
}

/// The key of the context menus [`crate::consume_outside_press`] recorded in a pass of
/// `viewport`, for the input of the next.
fn open_key(viewport: ViewportId) -> Id {
    Id::unique(("native-theme-egui/context-open", viewport))
}

/// The key of the buttons whose press closed a context menu, whose release is used up too.
fn held_key(viewport: ViewportId) -> Id {
    Id::unique(("native-theme-egui/context-held", viewport))
}

/// [`crate::consume_outside_press`]: where the theme states `OutsidePressConsumed`, record the
/// menu `popup` drawn in `rect` (points in the window) for the next pass's input; whether it was.
pub(crate) fn consume(ctx: &Context, popup: Id, rect: Rect) -> bool {
    let dismissal = ThemeAtlas::from_ctx(ctx).and_then(|atlas| {
        atlas
            .resolved(ctx)
            .and_then(|r| r.layout.context_menu_dismissal)
    });
    if dismissal != Some(ContextMenuDismissal::OutsidePressConsumed) {
        return false;
    }
    let key = open_key(ctx.viewport_id());
    ctx.data_mut(|d| {
        let open: &mut Vec<(Id, Rect)> = d.get_temp_mut_or_default(key);
        open.retain(|(id, _)| *id != popup);
        open.push((popup, rect));
    });
    true
}

/// Before a pass of `input`'s window: a press outside each context menu recorded in the last
/// pass ([`consume`]), on no popup's layer, closes the menus and is taken out of the input, its
/// release too, so no widget gets it.
pub(crate) fn take_outside_press(ctx: &Context, input: &mut egui::RawInput) {
    let viewport = input.viewport_id;
    let open: Vec<(Id, Rect)> = ctx
        .data_mut(|d| d.remove_temp(open_key(viewport)))
        .unwrap_or_default();
    let held_key = held_key(viewport);
    let mut held: Vec<PointerButton> = ctx
        .data_mut(|d| d.remove_temp(held_key))
        .unwrap_or_default();
    let mut closed = false;
    input.events.retain(|event| {
        let egui::Event::PointerButton {
            pos,
            button,
            pressed,
            ..
        } = event
        else {
            return true;
        };
        if !pressed {
            let kept = !held.contains(button);
            held.retain(|b| b != button);
            return kept;
        }
        let on_popup = ctx
            .layer_id_at(*pos)
            .is_some_and(|layer| layer.order == Order::Foreground);
        let outside = !closed
            && !open.is_empty()
            && !on_popup
            && open.iter().all(|(_, rect)| !rect.contains(*pos));
        if outside {
            closed = true;
            held.push(*button);
        }
        !outside
    });
    if closed {
        for (popup, _) in &open {
            egui::Popup::close_id(ctx, *popup);
        }
    }
    if !held.is_empty() {
        ctx.data_mut(|d| d.insert_temp(held_key, held));
    }
}
