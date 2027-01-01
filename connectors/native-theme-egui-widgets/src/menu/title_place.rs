//! Where a bar title's menu opens against its title (`menu_bar.menu_offset`).

use native_theme_egui::egui::containers::menu::{
    MenuButton, MenuConfig, find_menu_root, is_in_menu,
};
use native_theme_egui::egui::{self, Id, Widget as _};
use native_theme_egui::native_theme::{Direction, ResolvedTheme};

/// How far from the place egui gives it, its left edge at its title's and its top at the title's
/// bottom, the theme lays a title's menu, and the alignment it counts from: from right to left
/// the menu's right edge at the title's. `None` where the theme states none, or egui's own.
fn stated(r: &ResolvedTheme) -> Option<(egui::Vec2, egui::RectAlign)> {
    let [x, y] = r.menu_bar.menu_offset?;
    let rtl = r.context.direction == Direction::Rtl;
    let (offset, align) = if rtl {
        (egui::vec2(-x, y), egui::RectAlign::BOTTOM_END)
    } else {
        (egui::vec2(x, y), egui::RectAlign::BOTTOM_START)
    };
    (offset.is_finite() && (rtl || offset != egui::Vec2::ZERO)).then_some((offset, align))
}

/// The popup of the menu of the title `title`, at the place the theme `r` states; else
/// `egui::Popup::menu`'s.
pub(super) fn popup(title: &egui::Response, r: &ResolvedTheme) -> egui::Popup<'static> {
    let popup = egui::Popup::menu(title);
    match stated(r).zip(popup.get_anchor_rect()) {
        Some(((offset, align), anchor)) => popup.anchor(anchor.translate(offset)).align(align),
        None => popup,
    }
}

/// The id of the `egui::MenuBar` `ui` is directly in, if any.
fn bar_of(ui: &egui::Ui) -> Option<Id> {
    let root = find_menu_root(ui);
    let tagged = root.info.tags.contains(MenuConfig::MENU_CONFIG_TAG);
    (tagged && !is_in_menu(ui)).then_some(root.unique_id)
}

/// The title showing `atoms` and, while it is open, its menu of `add`, as egui's `MenuButton`
/// shows the two; the menu at the place the theme states, which that takes none of.
pub(super) fn show<R>(
    ui: &mut egui::Ui,
    atoms: egui::Atoms<'_>,
    r: &ResolvedTheme,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (egui::Response, Option<egui::InnerResponse<R>>) {
    if stated(r).is_none() {
        return MenuButton::new(atoms).ui(ui, add);
    }
    let response = egui::Button::new(atoms).ui(ui);
    let bar = MenuConfig::find(ui);
    let config = MenuConfig::new()
        .close_behavior(bar.close_behavior)
        .style(bar.style)
        .submenu_gap(bar.submenu_gap);
    let mut menu = popup(&response, r);
    // the bar's open menu, which egui keeps at this id: the pointer on another title opens that
    // one's (`egui-0.38.0/src/containers/menu.rs`, `MenuButton::ui`)
    let this = menu.get_id();
    let open = bar_of(ui).map(|bar| bar.with("egui_menu_bar_open_menu"));
    if let Some(open) = open
        && response.hovered()
        && !response.clicked()
    {
        let other = ui.data(|d| d.get_temp::<Id>(open));
        if other.is_some_and(|other| other != this && egui::Popup::is_id_open(ui.ctx(), other)) {
            menu = menu.open_memory(Some(egui::SetOpenCommand::Bool(true)));
        }
    }
    let inner = menu
        .close_behavior(config.close_behavior)
        .style(config.style.clone())
        .info(
            egui::UiStackInfo::new(egui::UiKind::Menu)
                .with_tag_value(MenuConfig::MENU_CONFIG_TAG, config),
        )
        .show(add);
    if let Some(open) = open
        && inner.is_some()
    {
        ui.data_mut(|d| d.insert_temp(open, this));
    }
    (response, inner)
}
