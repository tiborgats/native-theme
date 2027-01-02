//! Which popups are open. egui's memory holds the one popup it opened itself
//! (egui-0.38.0 `src/memory/mod.rs`, `Memory::any_popup_open`); the popups a widget of this crate
//! keeps open on its own, the date picker's calendar and what opens over it, are entered here.

use native_theme_egui::egui;

/// `f` with this crate's open popups of the viewport, each with the pass that last showed it,
/// less those no longer shown, and this pass.
fn with<R>(ctx: &egui::Context, f: impl FnOnce(&mut Vec<(egui::Id, u64)>, u64) -> R) -> R {
    let key = egui::Id::unique(("native-theme-popups", ctx.viewport_id()));
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let open = d.get_temp_mut_or_default::<Vec<(egui::Id, u64)>>(key);
        open.retain(|(_, shown)| shown.saturating_add(1) >= pass);
        f(open, pass)
    })
}

/// Whether a popup is open, egui's or one of this crate's. Asked before the widgets that may
/// close it are shown, it tells whether this pass's keys and presses are a popup's.
pub(crate) fn any_open(ctx: &egui::Context) -> bool {
    egui::Popup::is_any_open(ctx) || with(ctx, |open, _| !open.is_empty())
}

/// Whether the widget `id` lies in a popup of egui's, a menu, a submenu or a list, as this pass or the
/// one before laid it.
pub(crate) fn inside(ctx: &egui::Context, id: egui::Id) -> bool {
    ctx.viewport(|viewport| {
        [&viewport.this_pass, &viewport.prev_pass]
            .into_iter()
            .any(|pass| {
                let popup = pass.widgets.get(id).map(|widget| widget.layer_id.id);
                let mut layers = pass.layers.values();
                popup.is_some_and(|popup| layers.any(|layer| layer.open_popups.contains(&popup)))
            })
    })
}

/// The widget `id` as this pass laid it, else the one before.
pub(crate) fn laid(ctx: &egui::Context, id: egui::Id) -> Option<egui::WidgetRect> {
    ctx.viewport(|viewport| {
        let mut passes = [&viewport.this_pass, &viewport.prev_pass].into_iter();
        passes.find_map(|pass| pass.widgets.get(id).copied())
    })
}

/// The layer the widget `id` lies in ([`laid`]): in a popup, the popup's, whose id is that one's.
pub(crate) fn layer_of(ctx: &egui::Context, id: egui::Id) -> Option<egui::LayerId> {
    laid(ctx, id).map(|widget| widget.layer_id)
}

/// Whether the popup `id` is one [`any_open`] counts, and not one the application holds open.
pub(crate) fn is_held(ctx: &egui::Context, id: egui::Id) -> bool {
    egui::Popup::is_id_open(ctx, id)
        || with(ctx, |open, _| open.iter().any(|(popup, _)| *popup == id))
}

/// Where the pass is kept that last showed the popup `id` as no menu ([`no_menu`]).
fn no_menu_key(id: egui::Id) -> egui::Id {
    id.with("native_theme_egui_widgets::popups::no menu")
}

/// Says that the popup `id`, shown in this pass, is no menu, but a popover, a calendar or a list: its
/// buttons have egui's keys, not a `QMenu`'s, and the application hears its own. egui tells a popup's
/// kind to its contents alone (egui-0.38.1 `src/containers/popup.rs`, `Popup::show`).
pub(crate) fn no_menu(ctx: &egui::Context, id: egui::Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(no_menu_key(id), pass));
}

/// Whether the popup `id`, shown in this pass or the one before, may be a menu ([`no_menu`]).
pub(crate) fn may_be_a_menu(ctx: &egui::Context, id: egui::Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let shown = ctx.data(|d| d.get_temp::<u64>(no_menu_key(id)));
    shown.is_none_or(|shown| shown.saturating_add(1) < pass)
}

/// Whether `ui` lies in a popup.
pub(crate) fn in_one(ui: &egui::Ui) -> bool {
    let popup = [Some(egui::UiKind::Popup), Some(egui::UiKind::Menu)];
    ui.stack().iter().any(|stack| popup.contains(&stack.kind()))
}

/// Whether a popup is open over what stands in `ui`, which then lies in none itself: this pass's
/// keys are the popup's.
pub(crate) fn open_over(ui: &egui::Ui) -> bool {
    any_open(ui.ctx()) && !in_one(ui)
}

/// Whether this pass's keys are a popup's, open over the view in `ui` whose widget `holder` has the
/// focus. The view then acts on none of them, whichever they are, and leaves those in the input; a
/// menu has them while the focus stays with the view, which has them again once the popup is closed
/// ([`crate::menu::view_behind`]; kde-more.md K643, K1300; GN-27, GN-84.8). The one place a list, a
/// table and a side bar ask it, before they take a key.
pub(crate) fn have_keys_of(ui: &egui::Ui, holder: egui::Id) -> bool {
    let over = open_over(ui);
    if over {
        crate::menu::view_behind(ui.ctx(), holder);
    }
    over
}

/// Forgets under `key`, where a press `began`, one whose release the button was not laid for.
fn begin_press(ctx: &egui::Context, key: egui::Id, began: bool) {
    if began {
        ctx.data_mut(|d| d.remove::<bool>(key));
    }
}

/// Opens the popup `popup` of the button egui laid as `last` in the pass the left button goes
/// down on it, and keeps it open at that button's release, a click, at which egui turns it over;
/// asked before the button is laid. Where a press closed it the click opens nothing.
pub(crate) fn open_at_press(ctx: &egui::Context, popup: egui::Id, last: &egui::Response) {
    let key = popup.with("native_theme_egui_widgets::popups::opened at a press");
    let open = egui::Popup::is_id_open(ctx, popup);
    let clicked = last.clicked_by(egui::PointerButton::Primary);
    let (pressed, released) =
        ctx.input(|i| (i.pointer.primary_pressed(), i.pointer.any_released()));
    begin_press(ctx, key, pressed && !released);
    if !open && pressed && !clicked && last.is_pointer_button_down_on() {
        egui::Popup::open_id(ctx, popup);
        ctx.data_mut(|d| d.insert_temp(key, true));
    } else if released {
        let by_press = ctx.data_mut(|d| d.remove_temp::<bool>(key)).is_some();
        if by_press && open && clicked {
            // egui turns the popup over at the click: shut here, it opens again
            egui::Popup::close_id(ctx, popup);
            // and a button drawn by whether it is open is drawn shut in this pass
            ctx.request_discard("a popup kept open at the release of its press");
        }
    }
}

/// Closes the popup `popup` of the button egui laid as `last` in the pass the left button goes down
/// on it, and keeps it closed at that button's release, a click, at which egui turns it over; asked
/// before the button is laid. Whether it did either: the button is drawn with its popup shut then,
/// also in the pass of the click, in which the popup is open until egui turns it over.
pub(crate) fn close_at_press(ctx: &egui::Context, popup: egui::Id, last: &egui::Response) -> bool {
    let key = popup.with("native_theme_egui_widgets::popups::closed at a press");
    let open = egui::Popup::is_id_open(ctx, popup);
    let (pressed, released) =
        ctx.input(|i| (i.pointer.primary_pressed(), i.pointer.any_released()));
    begin_press(ctx, key, pressed && !released);
    let clicked = last.clicked_by(egui::PointerButton::Primary);
    if open && pressed && !clicked && last.is_pointer_button_down_on() {
        egui::Popup::close_id(ctx, popup);
        ctx.data_mut(|d| d.insert_temp(key, true));
        return true;
    }
    let by_press = released && ctx.data_mut(|d| d.remove_temp::<bool>(key)).is_some();
    if by_press && !open && clicked {
        egui::Popup::open_id(ctx, popup);
        return true;
    }
    false
}

/// The popup `id` is `open` after this pass, or closed in it.
#[cfg(feature = "datepicker")]
pub(crate) fn set(ctx: &egui::Context, id: egui::Id, is_open: bool) {
    with(ctx, |open, pass| {
        open.retain(|(popup, _)| *popup != id);
        if is_open {
            open.push((id, pass));
        }
    });
}
