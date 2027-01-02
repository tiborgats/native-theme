//! A context menu opened at the pointer as KDE's Qt opens and closes it on X11 (kde-more.md K701
//! to K706): its place, where the theme states `layout.popup_placement` `GlobalRounded`
//! ([`crate::context_menu_place`]), and a press outside it, where the theme states
//! `layout.context_menu_dismissal` `OutsidePressConsumed` ([`crate::consume_outside_press`]),
//! which closes the open list of GNOME's editable combo box too (gnome-rows.md GN-92.24).

use egui::{Context, Id, LayerId, Order, PointerButton, Pos2, Rect, Vec2, ViewportId};
use native_theme::{ComboBoxInteraction, ContextMenuDismissal, Direction, PopupPlacement};

use crate::{Role, ThemeAtlas};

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
    let rtl = placed_rtl(ctx)?;
    let across = if rtl { Way::FlipsAfter } else { Way::Slides };
    place_from(ctx, pointer, size, across)
}

/// Whether the installed theme reads from right to left, where it states
/// `layout.popup_placement` `GlobalRounded`; `None` where it states another or none.
fn placed_rtl(ctx: &Context) -> Option<bool> {
    let atlas = ThemeAtlas::from_ctx(ctx)?;
    let r = atlas.resolved(ctx)?;
    if r.layout.popup_placement != Some(PopupPlacement::GlobalRounded) {
        return None;
    }
    Some(r.context.direction == Direction::Rtl)
}

/// How far from the point a context-menu key opens a menu at the pointer's last place may lie
/// for the menu to stand before the pointer right to left, in logical pixels: from 3 left or
/// above to 2 right or below (kde-more.md K1186).
const KEY_POINTER_BOX: (f32, f32) = (-3.0, 2.0);

/// [`crate::context_menu_place_by_key`].
pub(crate) fn place_by_key(
    ctx: &Context,
    point: Pos2,
    pointer: Option<Pos2>,
    size: Option<Vec2>,
) -> Option<Pos2> {
    let rtl = placed_rtl(ctx)?;
    let (low, high) = KEY_POINTER_BOX;
    let near = |pointer: Pos2| {
        let (dx, dy) = (pointer.x - point.x, pointer.y - point.y);
        (low..=high).contains(&dx) && (low..=high).contains(&dy)
    };
    match pointer.filter(|&pointer| rtl && near(pointer)) {
        Some(pointer) => {
            let before = place_from(ctx, pointer, size, Way::FlipsAfter)?;
            let below = place_from(ctx, point, size, Way::Slides)?;
            Some(Pos2::new(before.x, below.y))
        }
        None => place_from(ctx, point, size, Way::Slides),
    }
}

/// Where a context menu opened at `pointer` stands, `across` its way across.
fn place_from(ctx: &Context, pointer: Pos2, size: Option<Vec2>, across: Way) -> Option<Pos2> {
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
/// `viewport`, for the input of the next: each menu and the rects a press may fall in without
/// closing it.
fn open_key(viewport: ViewportId) -> Id {
    Id::unique(("native-theme-egui/context-open", viewport))
}

/// The key of the buttons whose press closed a context menu, whose release is used up too.
fn held_key(viewport: ViewportId) -> Id {
    Id::unique(("native-theme-egui/context-held", viewport))
}

/// The key of the context menus a press outside closed, which the next pass of `viewport`
/// closes ([`close_closed`]).
fn closed_key(viewport: ViewportId) -> Id {
    Id::unique(("native-theme-egui/context-closed", viewport))
}

/// [`crate::consume_outside_press`]: where the theme states it of a popup of `role`, record the
/// menu `popup` drawn in `rect` (points in the window) for the next pass's input; whether it was.
/// A press keeps the menu open in its rect and in those of the popup layers drawn above the
/// menu's own that are shown (its submenus), each as egui's layer transform moves it, all read
/// in this pass, the viewport's own; not in a layer below the menu's, a modal dialog's the menu
/// was opened in among them (K706).
pub(crate) fn consume(ctx: &Context, popup: Id, rect: Rect, role: Role) -> bool {
    let consumes = ThemeAtlas::from_ctx(ctx).is_some_and(|atlas| {
        atlas.resolved(ctx).is_some_and(|r| match role {
            Role::ComboBoxList => r.combo_box.interaction == Some(ComboBoxInteraction::GtkDropDown),
            _ => {
                r.layout.context_menu_dismissal == Some(ContextMenuDismissal::OutsidePressConsumed)
            }
        })
    });
    if !consumes {
        return false;
    }
    // closed by a press outside where no `on_begin_pass` closed it ([`close_closed`])
    let viewport = ctx.viewport_id();
    let closed = ctx
        .data(|d| d.get_temp::<Vec<Id>>(closed_key(viewport)))
        .is_some_and(|menus| menus.contains(&popup));
    if closed {
        close_closed(ctx);
        return true;
    }
    let (own, above): (Option<LayerId>, Vec<(LayerId, Rect)>) = ctx.memory(|m| {
        let shown = m.areas().visible_layer_ids();
        let mut layers = m.layer_ids().skip_while(|layer| layer.id != popup);
        let own = layers.next();
        let above = layers
            .filter(|layer| layer.order == Order::Foreground && shown.contains(layer))
            .filter_map(|layer| m.area_rect(layer.id).map(|rect| (layer, rect)))
            .collect();
        (own, above)
    });
    let global = |layer: LayerId, rect: Rect| {
        ctx.layer_transform_to_global(layer)
            .map_or(rect, |to| to.mul_rect(rect))
    };
    let mut rects = vec![own.map_or(rect, |layer| global(layer, rect))];
    rects.extend(above.into_iter().map(|(layer, rect)| global(layer, rect)));
    let key = open_key(ctx.viewport_id());
    ctx.data_mut(|d| {
        let open: &mut Vec<Open> = d.get_temp_mut_or_default(key);
        open.retain(|open| open.popup != popup);
        open.push(Open {
            popup,
            rects,
            list: role == Role::ComboBoxList,
        });
    });
    true
}

/// A popup [`consume`] recorded.
#[derive(Clone)]
struct Open {
    popup: Id,
    /// Where a press keeps it open.
    rects: Vec<Rect>,
    /// It is a combo box's list, beside which the primary button's press alone, a finger's as
    /// such a one, is used up.
    list: bool,
}

/// Before a pass of `input`'s window: a press outside each context menu recorded in the
/// window's last pass ([`consume`]), in none of the rects it recorded, is taken out of the
/// input, its release too, so no widget gets it, and the menus are closed at the start of the
/// window's pass ([`close_closed`]): egui's memory still belongs to the last pass's window here.
/// A second press of a button whose release was used up means that release was lost, so the
/// next release is the second press's own. Beside a combo box's list alone another button than
/// the primary one closes it and stays in the input. Returns whether a press was taken out.
pub(crate) fn take_outside_press(ctx: &Context, input: &mut egui::RawInput) -> bool {
    let viewport = input.viewport_id;
    let open: Vec<Open> = ctx
        .data_mut(|d| d.remove_temp(open_key(viewport)))
        .unwrap_or_default();
    let held_key = held_key(viewport);
    let mut held: Vec<PointerButton> = ctx
        .data_mut(|d| d.remove_temp(held_key))
        .unwrap_or_default();
    let lists = open.iter().all(|open| open.list);
    let (mut closed, mut used_up) = (false, false);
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
        held.retain(|b| b != button);
        let outside = !closed
            && !open.is_empty()
            && open
                .iter()
                .all(|open| open.rects.iter().all(|rect| !rect.contains(*pos)));
        closed |= outside;
        let used = outside && (!lists || *button == PointerButton::Primary);
        if used {
            used_up = true;
            held.push(*button);
        }
        !used
    });
    if closed {
        let menus: Vec<Id> = open.iter().map(|open| open.popup).collect();
        ctx.data_mut(|d| d.insert_temp(closed_key(viewport), menus));
    }
    if !held.is_empty() {
        ctx.data_mut(|d| d.insert_temp(held_key, held));
    }
    used_up
}

/// At the start of a pass of `ctx`'s window, inside it: close the context menus a press outside
/// closed before it ([`take_outside_press`]), so none is shown in the pass.
pub(crate) fn close_closed(ctx: &Context) {
    let key = closed_key(ctx.viewport_id());
    let menus: Option<Vec<Id>> = ctx.data_mut(|d| d.remove_temp(key));
    for popup in menus.into_iter().flatten() {
        egui::Popup::close_id(ctx, popup);
    }
}
