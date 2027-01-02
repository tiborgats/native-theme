//! The leading icon of a row of a drop-down's open list
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K993, K1282).

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    IconStated, IconStyle, ListQuery, ResolvedTheme as NtResolvedTheme, WidgetState,
};

use crate::scope;

/// The icon's look in a row at `state`, the properties a row is drawn by: its size, opacity,
/// colour and rendering mode are `combo_box.item_icon(state)`'s where it states them, else
/// `list.item_icon(state)`'s, the size `list.icon_size`.
pub(super) fn look(r: &NtResolvedTheme, state: WidgetState) -> IconStyle {
    let own = r.combo_box.item_icon(state);
    let mut icon = r.list.item_icon(ListQuery::new(state));
    if let Some(size) = r.list.icon_size {
        icon.size = size;
        icon.stated |= IconStated::SIZE;
    }
    let has = |bit| own.stated.contains(bit);
    if has(IconStated::SIZE) {
        icon.size = own.size;
    }
    if has(IconStated::OPACITY) {
        icon.opacity = own.opacity;
    }
    if has(IconStated::COLOR) {
        icon.color = own.color;
    }
    if has(IconStated::RENDERING_MODE) {
        icon.rendering_mode = own.rendering_mode;
    }
    icon.stated |= own.stated;
    icon
}

/// The stated side of a row's icon.
fn side(r: &NtResolvedTheme) -> Option<f32> {
    let icon = look(r, WidgetState::NONE);
    let stated = icon.stated.contains(IconStated::SIZE);
    stated.then_some(icon.size).and_then(scope::length)
}

/// The height of the content of a row whose text's line is `line` and whose icon is `icon` high:
/// the larger of the two and, where the theme states it, `combo_box.item_icon_room`.
pub(super) fn content_height(r: &NtResolvedTheme, line: f32, icon: f32) -> f32 {
    let high = line.max(icon);
    match r.combo_box.item_icon_room.and_then(scope::length) {
        Some(room) => high + room,
        None => high,
    }
}

/// Whether `image` takes what room it is given, egui's default fit, and so has no size of the
/// application's.
fn fills_its_room(image: &egui::Image<'_>) -> bool {
    let source = Some(egui::Vec2::splat(1.0));
    let within = |room: f32| image.calc_size(egui::Vec2::splat(room), source);
    within(1.0) != within(0.5)
}

/// Lays the icon that `atoms`, a row's content in reading order, starts with, as far as the
/// theme states it: in the theme's size where the application gave it none, in its own shape in
/// the middle of that square; in a box as high as the content of a row with an icon
/// ([`content_height`], the text's line `line` high); and `combo_box.item_icon_text_gap`, else
/// `list.icon_text_gap`, before what follows it, which is egui's one gap between all the atoms
/// of the row. A row without an icon before a text is left as it is.
pub(super) fn lay(ui: &mut egui::Ui, r: &NtResolvedTheme, atoms: &mut egui::Atoms<'_>, line: f32) {
    let Some(egui::AtomKind::Image(image)) = atoms.first().map(|atom| &atom.kind) else {
        return;
    };
    if atoms.iter_texts().next().is_none() {
        return;
    }
    let size = side(r).filter(|_| fills_its_room(image));
    let high = match size {
        Some(side) => Some(side),
        None if r.combo_box.item_icon_room.is_some() => image
            .load_and_calc_size(ui, ui.available_size())
            .map(|size| size.y),
        None => None,
    };
    let gap = r.combo_box.item_icon_text_gap.or(r.list.icon_text_gap);
    if let Some(gap) = gap.and_then(scope::length) {
        ui.spacing_mut().icon_spacing = gap;
    }
    let Some(high) = high else {
        return;
    };
    let Some(first) = atoms.first_mut() else {
        return;
    };
    let mut icon = std::mem::take(first);
    let mut room = egui::vec2(0.0, content_height(r, line, high));
    if let (Some(side), egui::AtomKind::Image(image)) = (size, &mut icon.kind) {
        *image = image.clone().fit_to_exact_size(egui::Vec2::splat(side));
        room.x = side;
    }
    let boxed = egui::ContainerAtom::new(icon)
        .min_size(room)
        .align2(egui::Align2::CENTER_CENTER);
    *first = egui::Atom::container(boxed);
}
