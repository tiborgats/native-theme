//! The one highlighted row of a menu, which the pointer and the keys share ([`state`]), and the
//! way of the keys from a menu of a bar to the next ([`Bar`]), as KDE's menus have them: the row
//! under the pointer highlighted at once (kde-more.md K225), Up and Down moving the active entry
//! (K573), Right and Left round the bar's titles, each new menu's first entry active (K171,
//! K575); the keys go on from the row the pointer lit (K1058). egui
//! highlights a row for the pointer and one for the focus, and its Left and Right leave no menu
//! of a bar (egui-0.38.0 `src/containers/menu.rs`, `MenuState::handle_keyboard`).

use native_theme_egui::egui::containers::menu::{
    MenuState, SubMenu as EguiSubMenu, find_menu_root,
};
use native_theme_egui::egui::{self, Id, Key, LayerId};
use native_theme_egui::native_theme::WidgetState;

use super::mnemonic::{self, MenuMove};
use crate::{keyboard, popups};

mod behind;
mod buttons;
mod gtk;
mod walked;

pub(super) use behind::{asked, shows, shows_of_title, watch};
pub(crate) use behind::{is_view, kept_focus, view_behind};
pub(super) use buttons::{is_entered, on_button};
pub(super) use gtk::let_go;
pub(super) use walked::{Model, back_from, say, use_keys, use_rows_keys};

/// A row of a menu, as the last two passes drew it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    row: Id,
    /// The menu it is in, by its popup's id.
    menu: Id,
    /// Whether it opens a submenu.
    submenu: bool,
}

/// The rows of menus and the titles of bars of a pass and of the one before: what the keys of a
/// menu may move between, where the pointer may take the focus from.
#[derive(Clone, Debug, Default)]
struct Drawn {
    pass: u64,
    rows: Vec<Row>,
    last_rows: Vec<Row>,
    titles: Vec<Id>,
    last_titles: Vec<Id>,
    /// Whether the pass drew a row that cannot be chosen, which is not among the rows.
    disabled: bool,
}

impl Drawn {
    fn key() -> Id {
        Id::unique("native_theme_egui_widgets::menu::drawn")
    }

    /// Adds to the record of the pass `pass`, the one before kept.
    fn add(ctx: &egui::Context, pass: u64, add: impl FnOnce(&mut Self)) {
        ctx.data_mut(|d| {
            let drawn = d.get_temp_mut_or_default::<Self>(Self::key());
            if drawn.pass != pass {
                drawn.pass = pass;
                drawn.last_rows = std::mem::take(&mut drawn.rows);
                drawn.last_titles = std::mem::take(&mut drawn.titles);
                drawn.disabled = false;
            }
            add(drawn);
        });
    }

    fn of(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp::<Self>(Self::key()))
            .unwrap_or_default()
    }

    /// The row `id`, as this pass drew it, else the one before.
    fn row(&self, id: Id) -> Option<Row> {
        self.rows
            .iter()
            .chain(&self.last_rows)
            .find(|row| row.row == id)
            .copied()
    }

    /// The row under the pointer, as this pass or the one before drew it.
    fn lit(&self, ctx: &egui::Context) -> Option<Row> {
        let mut rows = self.rows.iter().chain(&self.last_rows);
        let under_pointer = |row: &&Row| ctx.read_response(row.row).is_some_and(|r| r.hovered());
        rows.find(under_pointer).copied()
    }

    /// Whether a row of a menu was drawn in this pass or the one before.
    fn shown(&self, ctx: &egui::Context) -> bool {
        let drew = self.disabled || !self.rows.is_empty();
        drew && self.pass.saturating_add(1) >= ctx.cumulative_pass_nr()
    }

    /// Whether a row of `menu` is among them, of this pass or the one before.
    fn has_rows(&self, menu: Id) -> bool {
        let mut rows = self.rows.iter().chain(&self.last_rows);
        rows.any(|row| row.menu == menu)
    }

    /// Whether `menu` is the menu of a title of a bar of this pass or the one before.
    fn in_a_bar(&self, menu: Id) -> bool {
        let mut titles = self.titles.iter().chain(&self.last_titles);
        titles.any(|title| title.with("popup") == menu)
    }

    /// Whether `id` is a title of a bar of this pass or the one before.
    fn title(&self, id: Id) -> bool {
        self.titles
            .iter()
            .chain(&self.last_titles)
            .any(|t| *t == id)
    }
}

/// Whether `id` is a row of a menu that can be chosen, of this pass or the one before.
pub(crate) fn is_row(ctx: &egui::Context, id: Id) -> bool {
    Drawn::of(ctx).row(id).is_some()
}

/// The menus opened one from another from `menu` on, `menu` first; each once.
pub(super) fn chain(ctx: &egui::Context, menu: Id) -> Vec<Id> {
    let mut menus = Vec::new();
    let mut open = Some(menu);
    while let Some(at) = open.filter(|at| !menus.contains(at)) {
        menus.push(at);
        open = MenuState::from_id(ctx, at, |state| state.open_item);
    }
    menus
}

/// The menu the submenu `sub` opened from and its button there, a row of this crate or a button of
/// egui's own, as this pass or the one before laid it; `None` for a menu that is no submenu.
fn submenu_opener(ctx: &egui::Context, sub: Id) -> Option<(Id, Id)> {
    ctx.viewport(|viewport| {
        [&viewport.this_pass, &viewport.prev_pass]
            .into_iter()
            .flat_map(|pass| pass.widgets.layers())
            .flat_map(|(layer, widgets)| widgets.iter().map(move |widget| (layer.id, widget.id)))
            .find(|(_, button)| EguiSubMenu::id_from_widget_id(*button) == sub)
    })
}

/// The menu the submenus down to `menu` opened from; `menu` itself where it is none.
fn root(ctx: &egui::Context, menu: Id) -> Id {
    let mut menus = vec![menu];
    let mut at = menu;
    while let Some((above, _)) = submenu_opener(ctx, at).filter(|(above, _)| !menus.contains(above))
    {
        menus.push(above);
        at = above;
    }
    at
}

/// Whether `layer` is a menu of `menus`, or of a chain with one: the focus in any other popup is
/// behind them.
pub(crate) fn in_chain(ctx: &egui::Context, layer: LayerId, menus: &[LayerId]) -> bool {
    if menus.contains(&layer) {
        return true;
    }
    let first = root(ctx, layer.id);
    menus.iter().any(|menu| root(ctx, menu.id) == first)
}

/// Closes the submenu `sub` alone by a key, the button it opened from taking the focus (K578); `false`
/// where it is no submenu, and where the pointer lies on that button, one of egui's own, at which egui
/// would open it again.
fn close_alone(ctx: &egui::Context, sub: Id) -> bool {
    let Some((menu, button)) = submenu_opener(ctx, sub) else {
        return false;
    };
    let at = ctx.input(|i| i.pointer.hover_pos());
    let pointed = ctx
        .read_response(button)
        .zip(at)
        .is_some_and(|(button, at)| button.rect.contains(at));
    if pointed && !is_row(ctx, button) {
        return false;
    }
    let now = ctx.cumulative_pass_nr();
    MenuState::from_id(ctx, menu, |state| state.open_item = None);
    ctx.data_mut(|d| d.insert_temp(closed_key(sub), now));
    ctx.memory_mut(|m| m.request_focus(button));
    ctx.request_repaint();
    true
}

/// A menu a key opened, whose first row takes the focus as it shows.
#[derive(Clone, Copy, Debug)]
enum Opened {
    /// A title's menu, by its popup's id.
    Title(Id),
    /// The submenu `sub` of the menu `of`.
    Submenu { sub: Id, of: Id },
}

impl Opened {
    fn menu(self) -> Id {
        match self {
            Self::Title(menu) | Self::Submenu { sub: menu, .. } => menu,
        }
    }

    /// Whether egui holds the menu open: a title's by the window's popup, which egui drops at the
    /// end of a pass that did not show it, a submenu by the open item of the menu it is in.
    fn is_open(self, ctx: &egui::Context) -> bool {
        match self {
            Self::Title(menu) => egui::Popup::is_id_open(ctx, menu),
            Self::Submenu { sub, of } => {
                MenuState::from_id(ctx, of, |state| state.open_item) == Some(sub)
            }
        }
    }

    /// Where the menu the window of `ctx` waits for is kept.
    fn key(ctx: &egui::Context) -> Id {
        Id::unique(("native_theme_egui_widgets::menu::first", ctx.viewport_id()))
    }

    /// Waits for the menu to show ([`first`]), as long as it is open ([`OpenMenus`]).
    fn wait(self, ctx: &egui::Context) {
        let _ = ctx.plugin_or_default::<OpenMenus>();
        let key = Self::key(ctx);
        ctx.data_mut(|d| d.insert_temp(key, self));
    }
}

/// The plugin that ends the wait for a menu a key opened ([`Opened`]) at the end of the first
/// pass the menu is no longer open in, so that the same menu opened by the pointer later takes no
/// focus. A menu may draw nothing in the passes between its opening and its first drawing, which
/// the menu's own code does not see. It follows what has the focus behind a menu too
/// ([`behind`]), and reads the keys of a menu of egui's own buttons ([`buttons`]). Registered by the
/// first menu a key opens, and by [`watch`].
#[derive(Debug, Default)]
struct OpenMenus;

impl egui::Plugin for OpenMenus {
    fn debug_name(&self) -> &'static str {
        "native-theme-egui-widgets::open menus"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        behind::begin(ui.ctx());
        buttons::keys(ui.ctx());
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        behind::end(ctx);
        buttons::own_keyboard(ctx);
        let key = Opened::key(ctx);
        let waited = ctx.data(|d| d.get_temp::<Opened>(key));
        if waited.is_some_and(|opened| !opened.is_open(ctx)) {
            ctx.data_mut(|d| d.remove::<Opened>(key));
        }
    }
}

/// The pass whose Left and Right were given to egui the other way round.
fn swapped_key() -> Id {
    Id::unique("native_theme_egui_widgets::menu::swapped")
}

/// The state the row `id` of the menu of `ui`, of a `submenu` or not, is drawn in this pass,
/// where its own is `state`, from right to left where `rtl`. A menu has one highlighted row
/// (QMenu's current action, K225). While the focus is in the menu or in one opened from it the
/// resting pointer highlights none; moving, it takes the focus to the row it comes to wherever no
/// other widget has it (no widget, a row of a menu or a title of a bar), and away where it is on
/// no row of the menu. A text field keeps the focus while the pointer is in a menu that acts on
/// it, and the pointer's row is highlighted then. From right to left the focused row gives egui
/// Left as Right and Right as Left, so that Left opens a submenu and Right closes it (K246).
///
/// `model` says whose menu it is where it is not Qt's: GTK's and AppKit's have the one row too,
/// which the pointer's move carries along (GN-84.7, MENUS-4.7); where it leaves the row for no
/// other, AppKit's has none, and GTK's keeps it unlit for the keys ([`gtk::look`]); WinUI's pointer
/// lights a row and moves no focus ([`walked::look`]). Each has its own keys ([`walked::keys`]),
/// and leaves the focus to a text field alone ([`walked::free`]).
pub(super) fn state(
    ui: &egui::Ui,
    id: Id,
    submenu: bool,
    rtl: bool,
    model: Option<Model>,
    state: WidgetState,
) -> WidgetState {
    let ctx = ui.ctx();
    let menu = find_menu_root(ui).unique_id;
    let now = ctx.cumulative_pass_nr();
    let focus = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let qt = model.is_none() && super::q_menu_in(ctx);
    if qt {
        own_keyboard(ui);
    }
    if state.contains(WidgetState::DISABLED) {
        Drawn::add(ctx, now, |drawn| drawn.disabled = true);
        if qt && !ui.is_sizing_pass() && first_time(ctx, menu, now) {
            menu_keys(ui, menu, rtl);
        }
        return state;
    }
    Drawn::add(ctx, now, |drawn| {
        drawn.rows.push(Row {
            row: id,
            menu,
            submenu,
        });
    });
    if model.is_some() {
        walked::own_keyboard(ui);
    }
    if !ui.is_sizing_pass() {
        let asked = first_time(ctx, menu, now);
        match model {
            None if asked => menu_keys(ui, menu, rtl),
            Some(model) if asked => walked::keys(ui, menu, model),
            _ => {}
        }
        if model.is_none() && ui.memory(|m| m.has_focus(id)) && pressed(ui, Key::Space) {
            // QMenu's Space activates nothing (K576, K577); egui clicks a focused row on it
            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Space));
        }
    }
    if !ui.is_sizing_pass() {
        let opened = model.is_some_and(|model| walked::opened(ui, (menu, id), model, now));
        if first(ctx, menu) || opened {
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }
    if model == Some(Model::WinUi) {
        return walked::look(ctx, id, state);
    }
    let hovered = state.contains(WidgetState::HOVER);
    let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    if state.intersects(focus) {
        if model == Some(Model::Gtk) {
            return gtk::look(ui, id, state);
        }
        if rtl && model.is_none() {
            swap_sides(ui, now);
        }
        if moved && !hovered && pointer_in(ui) {
            ctx.memory_mut(|m| m.surrender_focus(id));
            return state.difference(focus);
        }
        return state;
    }
    if !hovered {
        return state;
    }
    if moved {
        if model.map_or_else(|| keys_free(ui), |_| walked::free(ui)) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        return state;
    }
    if focus_from(ui, menu) {
        return state.difference(WidgetState::HOVER);
    }
    state
}

/// Gives the open `QMenu` of `ui` the window's keyboard, a row of it drawn, one that cannot be chosen
/// too. The widget behind it that has the focus, a text field or any other, gets no key (kde-more.md
/// K1300): it keeps the focus until a key takes it to a row, and has it back at the menu's end, as a
/// view does ([`behind::view_behind`]). One in a popup that stays open as long, as a calendar over
/// which its month menu opens, is none of that: the end of the popups would come too late for it.
/// Rows in what is no menu, as the dates under a calendar, leave the keys to what has the focus.
fn own_keyboard(ui: &egui::Ui) {
    let ctx = ui.ctx();
    if !popups::may_be_a_menu(ctx, ui.layer_id().id) {
        return;
    }
    keyboard::own_all(ctx, ui.layer_id(), Q_MENU_KEYS);
    let Some(focused) = ui.memory(|m| m.focused()) else {
        return;
    };
    let drawn = Drawn::of(ctx);
    let of_a_menu = drawn.title(focused) || drawn.row(focused).is_some();
    if of_a_menu || is_view(ctx, focused) || !popups::any_open(ctx) {
        return;
    }
    let Some(layer) = popups::layer_of(ctx, focused) else {
        return;
    };
    if !popups::is_held(ctx, layer.id) && !in_chain(ctx, layer, &[ui.layer_id()]) {
        view_behind(ctx, focused);
    }
}

/// The keys a `QMenu` reads ([`menu_keys`]) and its bar ([`Bar::way`]), which are in the input while
/// its rows and its title are laid alone ([`keyboard::given`]): egui clicks the focused row by them.
/// Tab is the month menu's of a calendar. The letters of its mnemonics are kept for it, and neither
/// the widget behind it nor the application gets a key (kde-more.md K1300).
const Q_MENU_KEYS: &[Key] = &[
    Key::Tab,
    Key::ArrowDown,
    Key::ArrowUp,
    Key::ArrowLeft,
    Key::ArrowRight,
    Key::Home,
    Key::End,
    Key::PageDown,
    Key::PageUp,
    Key::Enter,
    Key::Escape,
];

/// Where the menus whose keys a pass has taken are kept.
fn handled_key() -> Id {
    Id::unique("native_theme_egui_widgets::menu::handled")
}

/// Whether the keys of `menu` are not yet taken in the pass `now`; asked once a pass for it.
fn first_time(ctx: &egui::Context, menu: Id, now: u64) -> bool {
    ctx.data_mut(|d| {
        let handled = d.get_temp_mut_or_default::<(u64, Vec<Id>)>(handled_key());
        if handled.0 != now {
            *handled = (now, Vec::new());
        }
        let first_time = !handled.1.contains(&menu);
        if first_time {
            handled.1.push(menu);
        }
        first_time
    })
}

/// The keys of a `QMenu` that egui's menus lack, taken once a pass for `menu` by its first row
/// ([`first_time`]), before any of its rows meets the pass's input; the rows
/// are the pass before's that can be chosen (probe Q15). Home and End move the focus to its first and its last row,
/// where a row of it has the focus or none has and no submenu of it is open (K574); Page Up and
/// Page Down do so only from a row of it (K574: menus shorter than a page). Return with no row in
/// focus puts the focus on the first and runs nothing (K577). Escape in a submenu with no submenu
/// of its own open closes it alone, its row in the menu below keeping the focus (K578: egui
/// closes every menu of the chain); one of egui's own buttons alone too, for which the last menu with
/// rows of this crate reads the key.
///
/// Over a widget that has kept the focus ([`behind::view_behind`]) the keys
/// are the menu's all the same (K643): they go on from the row the pointer lights (K1058), from
/// none as with no widget in focus, and the row they reach takes the focus until the menu closes.
fn menu_keys(ui: &egui::Ui, menu: Id, rtl: bool) {
    let ctx = ui.ctx();
    let drawn = Drawn::of(ctx);
    let rows: Vec<Id> = drawn
        .last_rows
        .iter()
        .filter(|row| row.menu == menu)
        .map(|row| row.row)
        .collect();
    let held = ui.memory(|m| m.focused());
    let view = held.is_some_and(|id| behind::is_view(ctx, id));
    let under_pointer = |row: &Id| ctx.read_response(*row).is_some_and(|row| row.hovered());
    let lit = rows.iter().position(|row| view && under_pointer(row));
    let lit_row = lit.and_then(|at| rows.get(at)).copied();
    // what these do egui does on the focused row alone
    let acts = |row: &Id| {
        let sides = || pressed(ui, Key::ArrowLeft) || pressed(ui, Key::ArrowRight);
        pressed(ui, Key::Enter) || drawn.row(*row).is_some_and(|row| row.submenu) && sides()
    };
    if let Some(row) = lit_row.filter(acts) {
        ctx.memory_mut(|m| m.request_focus(row));
    }
    let focused = lit_row.or(held);
    let on_row = focused.is_some_and(|id| rows.contains(&id));
    let deepest = MenuState::from_id(ctx, menu, |state| state.open_item).is_none();
    let free = deepest && !on_row && (view || focused.is_none_or(|id| drawn.title(id)));
    let (first, last) = (rows.first().copied(), rows.last().copied());
    // egui's way back from a row goes to what the menu opened from, and a `QMenu` no bar has does
    // nothing (K576)
    let back = if rtl { Key::ArrowRight } else { Key::ArrowLeft };
    if super::q_menu_in(ctx)
        && on_row
        && pressed(ui, back)
        && submenu_opener(ctx, menu).is_none()
        && !drawn.in_a_bar(menu)
    {
        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, back));
        ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        return;
    }
    let to = if view && (on_row || free) && pressed(ui, Key::ArrowDown) {
        let next = lit.and_then(|at| rows.get(at.saturating_add(1)));
        Some((Key::ArrowDown, next.copied().or(first)))
    } else if view && (on_row || free) && pressed(ui, Key::ArrowUp) {
        let next = lit.and_then(|at| rows.get(at.checked_sub(1)?));
        Some((Key::ArrowUp, next.copied().or(last)))
    } else if pressed(ui, Key::Home) && (on_row || free) {
        Some((Key::Home, first))
    } else if pressed(ui, Key::End) && (on_row || free) {
        Some((Key::End, last))
    } else if pressed(ui, Key::PageUp) && on_row {
        Some((Key::PageUp, first))
    } else if pressed(ui, Key::PageDown) && on_row {
        Some((Key::PageDown, last))
    } else if pressed(ui, Key::Enter) && free {
        Some((Key::Enter, first))
    } else if pressed(ui, Key::ArrowDown) && on_row && focused == last && super::q_menu_in(ctx) {
        // a `QMenu`'s Down on its last row goes round to the first, Up on its first to the
        // last (kde-more.md K573, K1005), where egui's move of the focus stops
        Some((Key::ArrowDown, first))
    } else if pressed(ui, Key::ArrowUp) && on_row && focused == first && super::q_menu_in(ctx) {
        Some((Key::ArrowUp, last))
    } else {
        None
    };
    if let Some((key, row)) = to {
        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        if let Some(row) = row {
            ctx.memory_mut(|m| {
                m.request_focus(row);
                m.move_focus(egui::FocusDirection::None);
            });
        }
        return;
    }
    let active = focused.filter(|id| rows.contains(id));
    if deepest && walked::mnemonics(ui, menu, active, &keyboard::dropped(ctx)) {
        return;
    }
    if !pressed(ui, Key::Escape) {
        return;
    }
    // a submenu of egui's own buttons has no row that reads the key
    let menus = chain(ctx, menu);
    let mut below = menus.iter().skip(1);
    if !below.any(|menu| drawn.has_rows(*menu)) {
        close_submenu(ui, menus.last().copied().unwrap_or(menu));
    }
}

/// Closes `menu`, the one of `ui` or a submenu opened from that, at this pass's Escape: alone where it
/// is a submenu, the key used ([`close_alone`]); any other `QMenu` with the menus it is opened from, as
/// egui, which reads the key once the menu is laid, where that is the application's
/// (`egui::Popup::show`).
fn close_submenu(ui: &egui::Ui, menu: Id) {
    let ctx = ui.ctx();
    if close_alone(ctx, menu) {
        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
    } else if super::q_menu_in(ctx) && popups::in_one(ui) {
        ui.close();
    }
}

/// A press of Enter.
fn enter() -> egui::Event {
    egui::Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Carries out what a mnemonic does in the open menu `menu`: the row it triggers takes
/// the focus and Return, which egui clicks it on, and every menu closes as a row's key click
/// closes them ([`super::Item`]); the submenu row it opens takes the focus and Return, which opens
/// its submenu, its first row to take the focus (K642); the row it makes active takes the focus.
fn mnemonic_moves(ui: &egui::Ui, moved: MenuMove, menu: Id) {
    let ctx = ui.ctx();
    let (row, entered) = match moved {
        MenuMove::Nothing => return,
        MenuMove::Activate(row) => (row, false),
        MenuMove::Trigger(row) => (row, true),
        MenuMove::OpenSubmenu(row) => {
            let sub = EguiSubMenu::id_from_widget_id(row);
            Opened::Submenu { sub, of: menu }.wait(ctx);
            (row, true)
        }
    };
    ctx.memory_mut(|m| m.request_focus(row));
    if entered {
        mnemonic::set_moved(ctx, row);
        ui.input_mut(|i| i.events.push(enter()));
    }
    ctx.request_repaint();
}

/// Where the pass Escape closed the submenu `sub` in is kept.
fn closed_key(sub: Id) -> Id {
    sub.with("native_theme_egui_widgets::menu::closed_by_key")
}

/// Whether Escape closed the submenu `sub` in this pass ([`menu_keys`]): it is not held open
/// for the pointer then.
pub(super) fn closed_by_key(ctx: &egui::Context, sub: Id) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(closed_key(sub))) == Some(now)
}

/// Whether the primary button is pressed in this pass on the part of the bar at `bar` no title
/// covers, as the titles were drawn in this pass or the one before: a left press there puts out
/// a lit title with no entries, a right press does not (K570, K571).
pub(super) fn pressed_on_bar(ui: &egui::Ui, bar: egui::Rect) -> bool {
    ui.input(|i| {
        i.pointer
            .press_origin()
            .filter(|_| i.pointer.primary_pressed())
    })
    .is_some_and(|at| on_bar(ui, bar, at))
}

/// Whether the secondary button clicked in this pass on the part of the bar at `bar` no title
/// covers, and no other button clicked: egui closes an open menu at it, which a right press
/// there leaves open (K572).
pub(super) fn right_clicked_on_bar(ui: &egui::Ui, bar: egui::Rect) -> bool {
    ui.input(|i| {
        let pointer = &i.pointer;
        let right = pointer.button_clicked(egui::PointerButton::Secondary)
            && !pointer.button_clicked(egui::PointerButton::Primary)
            && !pointer.button_clicked(egui::PointerButton::Middle);
        pointer.interact_pos().filter(|_| right)
    })
    .is_some_and(|at| on_bar(ui, bar, at))
}

/// Whether `at` is on the bar at `bar` and on none of its titles, as they were drawn in this
/// pass or the one before.
fn on_bar(ui: &egui::Ui, bar: egui::Rect, at: egui::Pos2) -> bool {
    let drawn = Drawn::of(ui.ctx());
    let on_title = drawn
        .titles
        .iter()
        .chain(&drawn.last_titles)
        .filter_map(|id| ui.ctx().read_response(*id))
        .any(|title| title.rect.contains(at));
    bar.contains(at) && !on_title
}

/// Whether no widget has the focus but a row of a menu or a title of a bar.
fn keys_free(ui: &egui::Ui) -> bool {
    let Some(focused) = ui.memory(|m| m.focused()) else {
        return true;
    };
    let drawn = Drawn::of(ui.ctx());
    drawn.row(focused).is_some() || drawn.title(focused)
}

/// Whether the focus is on a row of `menu` or of a menu opened from it.
fn focus_from(ui: &egui::Ui, menu: Id) -> bool {
    focused_row(ui).is_some_and(|row| chain(ui.ctx(), menu).contains(&row.menu))
}

/// Gives egui this pass's Left as Right and Right as Left, once a pass: egui opens a submenu on
/// Right and goes back on Left (`SubMenu`, `MenuState::handle_keyboard`), which from right to
/// left QMenu does the other way round.
fn swap_sides(ui: &egui::Ui, now: u64) {
    if ui.data(|d| d.get_temp::<u64>(swapped_key())) == Some(now) {
        return;
    }
    ui.data_mut(|d| d.insert_temp(swapped_key(), now));
    let [left, right] = [Key::ArrowLeft, Key::ArrowRight].map(|key| pressed(ui, key));
    let to = match (left, right) {
        (true, false) => egui::FocusDirection::Right,
        (false, true) => egui::FocusDirection::Left,
        _ => return,
    };
    ui.memory_mut(|m| m.move_focus(to));
}

/// Whether `key` is pressed in this pass without a modifier.
fn pressed(ui: &egui::Ui, key: Key) -> bool {
    ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key { key: k, pressed: true, modifiers, .. }
                    if *k == key && !modifiers.any()
            )
        })
    })
}

/// Whether the first row of `menu`, which shows in this pass, is to take the focus, as a key
/// opened the menu ([`Opened`]); asked once.
fn first(ctx: &egui::Context, menu: Id) -> bool {
    let key = Opened::key(ctx);
    ctx.data_mut(|d| {
        let waited = d.get_temp::<Opened>(key);
        let shows = waited.is_some_and(|opened| opened.menu() == menu);
        if shows {
            d.remove::<Opened>(key);
        }
        shows
    })
}

/// The row of a menu that has the focus, as this pass or the one before drew it.
fn focused_row(ui: &egui::Ui) -> Option<Row> {
    let focused = ui.memory(|m| m.focused())?;
    Drawn::of(ui.ctx()).row(focused)
}

/// Whether the pointer, which has moved in this pass, is or was in the menu of `ui`.
fn pointer_in(ui: &egui::Ui) -> bool {
    let (at, delta) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.delta()));
    at.is_some_and(|at| {
        [at, egui::pos2(at.x - delta.x, at.y - delta.y)]
            .into_iter()
            .any(|at| ui.ctx().layer_id_at(at) == Some(ui.layer_id()))
    })
}

/// The way of the keys along the titles of a bar.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bar {
    id: Id,
}

/// A title of a bar: its menu's popup, or the title's own id where it has no entries
/// ([`BarTitle::empty`]); where its middle is across; and whether it has no entries.
///
/// [`BarTitle::empty`]: super::BarTitle::empty
type Place = (Id, f32, bool);

/// The title at `place`, of this pass or the one before.
fn title_of(ctx: &egui::Context, (at, _, empty): Place) -> Option<Id> {
    let drawn = Drawn::of(ctx);
    let mut titles = drawn.titles.iter().chain(&drawn.last_titles);
    let title = titles.find(|id| id.with("popup") == at).copied();
    title.or(empty.then_some(at))
}

/// The titles of a bar that can be opened or lit, of a pass and of the one before.
#[derive(Clone, Debug, Default)]
struct Titles {
    pass: u64,
    this: Vec<Place>,
    last: Vec<Place>,
}

/// Where Left or Right goes from the open menu of a title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Left,
    Right,
}

impl Bar {
    /// The bar whose titles `ui` adds. After a key has opened a menu of it, a pointer that rests
    /// on another title opens none: egui opens the menu of the title under the pointer while
    /// another of the bar is open, which it knows by a value kept at the id
    /// `egui_menu_bar_open_menu` of the bar.
    pub(super) fn of(ui: &egui::Ui) -> Self {
        let id = find_menu_root(ui).unique_id;
        let bar = Self { id };
        let moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_click());
        ui.data_mut(|d| {
            if moved {
                d.remove::<bool>(bar.by_key());
            } else if d.get_temp::<bool>(bar.by_key()).is_some() {
                d.remove::<Id>(id.with("egui_menu_bar_open_menu"));
            }
        });
        // QMenuBar's focus (K568, K571, K572); under egui's own model a click on a title keeps
        // the focus egui gives it
        if super::q_menu_in(ui.ctx()) {
            bar.give_focus_back(ui);
            bar.keep_focus_before(ui);
            bar.hold_focus(ui);
        }
        bar
    }

    /// Where it is kept that a key has gone from a menu or a lit title of the bar to the next
    /// since the last press of a pointer button.
    fn walked_key(self) -> Id {
        self.id.with("native_theme_egui_widgets::menu::walked")
    }

    /// Where it is kept that the bar holds the focus with no menu open ([`Bar::holds_focus`]).
    fn focused_key(self) -> Id {
        self.id.with("native_theme_egui_widgets::menu::focused")
    }

    /// Whether the bar holds the focus as a `QMenuBar` does after Escape has closed a menu that a
    /// key reached from another title of it (K634): it holds it, no title lit and no menu open,
    /// until a widget that is no title of a bar and no row of a menu takes the focus.
    pub(super) fn holds_focus(self, ui: &egui::Ui) -> bool {
        ui.data(|d| d.get_temp::<bool>(self.focused_key()))
            .unwrap_or(false)
    }

    /// Keeps whether the bar holds the focus ([`Bar::holds_focus`]): from the Escape that closes
    /// a menu of it, no submenu of that menu open, which a key reached from another title's menu
    /// or a lit title since the last press of a pointer button, where the bar takes the keys
    /// ([`Bar::takes_keys`]: the focus on no widget before), as a `QMenuBar` keeps the focus then
    /// (K634; after Escape from a menu a click opened, no key between, it does not, K633); until
    /// another widget takes the focus. While it holds it with no menu open and no title lit, a
    /// further Escape stops at the bar, taken from the pass's input, and changes nothing (K634,
    /// probe QW); Left, Right, Return, Enter and Down open nothing and go on (K634), as Alt alone
    /// (K171).
    fn hold_focus(self, ui: &egui::Ui) {
        let drawn = Drawn::of(ui.ctx());
        let ours = |id: Id| drawn.title(id) || drawn.row(id).is_some();
        if ui.memory(|m| m.focused()).is_some_and(|id| !ours(id)) {
            ui.data_mut(|d| {
                d.remove::<bool>(self.focused_key());
                d.remove::<bool>(self.walked_key());
            });
            return;
        }
        if ui.input(|i| i.pointer.any_pressed()) {
            ui.data_mut(|d| d.remove::<bool>(self.walked_key()));
        }
        if !ui.input(|i| i.key_pressed(Key::Escape)) {
            return;
        }
        match self.shown_menu(ui) {
            Some(popup) => {
                let walked = ui
                    .data(|d| d.get_temp::<bool>(self.walked_key()))
                    .unwrap_or(false);
                let submenu = MenuState::from_id(ui.ctx(), popup, |state| state.open_item);
                if walked && submenu.is_none() && self.takes_keys(ui) {
                    ui.data_mut(|d| d.insert_temp(self.focused_key(), true));
                }
            }
            None if self.lit(ui).is_none() && self.holds_focus(ui) => {
                ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
            }
            None => {}
        }
    }

    /// The menu of the bar open as the pass before drew its titles: egui's open menu of the bar,
    /// else one a key opened, for which egui keeps none ([`Bar::of`]).
    fn shown_menu(self, ui: &egui::Ui) -> Option<Id> {
        self.open_menu(ui).or_else(|| {
            self.titles(ui, Way::Right)
                .into_iter()
                .map(|(popup, ..)| popup)
                .find(|&popup| egui::Popup::is_id_open(ui.ctx(), popup))
        })
    }

    /// Where it is kept that a key has opened a menu.
    fn by_key(self) -> Id {
        self.id.with("native_theme_egui_widgets::menu::by_key")
    }

    /// The title with no entries the bar holds lit ([`BarTitle::empty`]), and whether the
    /// pointer came onto it from an open menu, which gives the bar the keys (probe Q13).
    ///
    /// [`BarTitle::empty`]: super::BarTitle::empty
    pub(super) fn lit(self, ui: &egui::Ui) -> Option<(Id, bool)> {
        ui.data(|d| d.get_temp::<(Id, bool)>(self.lit_id()))
    }

    /// Keeps `lit` as the bar's lit title, none where `None`.
    pub(super) fn set_lit(self, ui: &egui::Ui, lit: Option<(Id, bool)>) {
        ui.data_mut(|d| match lit {
            Some(lit) => {
                d.insert_temp(self.lit_id(), lit);
            }
            None => {
                d.remove::<(Id, bool)>(self.lit_id());
            }
        });
    }

    fn lit_id(self) -> Id {
        self.id.with("native_theme_egui_widgets::menu::lit")
    }

    /// The bar's open menu, as egui keeps it at the id `egui_menu_bar_open_menu` of the bar.
    pub(super) fn open_menu(self, ui: &egui::Ui) -> Option<Id> {
        let open = ui.data(|d| d.get_temp::<Id>(self.id.with("egui_menu_bar_open_menu")));
        open.filter(|&popup| egui::Popup::is_id_open(ui.ctx(), popup))
    }

    /// Where a key of this pass goes from the menu `popup`, which is open and not yet drawn, from
    /// right to left where `rtl`. The way into a submenu is Right, from right to left Left
    /// (K246): it goes to the next menu unless the row of a submenu has the focus, at any depth;
    /// the other way from a row of the menu itself. With the focus on a title of a bar, or on
    /// nothing, both go where no submenu is open. Over a widget that has kept
    /// the focus ([`behind::view_behind`]) they go so from the row the pointer lights, and as from
    /// nothing where it lights none (K575). From a button of egui's own over such a widget they go as
    /// from a row; whether Right opens a submenu of it shows only once it is laid ([`is_entered`]).
    /// `None` for any other focus, as a text field's in the menu. Where the keys `stay` at the row of
    /// a submenu neither leaves it (windows.md E52, E55).
    pub(super) fn way(ui: &egui::Ui, popup: Id, rtl: bool, stay: bool) -> Option<Way> {
        let ctx = ui.ctx();
        let way = if pressed(ui, Key::ArrowRight) {
            Way::Right
        } else if pressed(ui, Key::ArrowLeft) {
            Way::Left
        } else {
            return None;
        };
        if let Some((menu, _)) = on_button(ctx) {
            // egui opens a submenu by Right from right to left too
            let goes = match way {
                Way::Right => chain(ctx, popup).contains(&menu),
                Way::Left => menu == popup,
            };
            return goes.then_some(way);
        }
        let into = if rtl { Way::Left } else { Way::Right };
        let drawn = Drawn::of(ctx);
        let focused = ui.memory(|m| m.focused());
        let view = focused.is_some_and(|id| behind::is_view(ctx, id));
        let row = if view {
            drawn.lit(ctx)
        } else {
            focused_row(ui)
        };
        let none = view || focused.is_none_or(|id| drawn.title(id));
        let goes = if row.is_none() && none {
            MenuState::from_id(ctx, popup, |state| state.open_item).is_none()
        } else {
            let row = row?;
            // the way into a submenu from any depth, the other from the menu itself
            let depth = if way == into {
                chain(ctx, popup).contains(&row.menu)
            } else {
                row.menu == popup
            };
            depth && !(row.submenu && (stay || way == into))
        };
        goes.then_some(way)
    }

    /// Says that the title `id`, whose menu is `popup` (the title's own id where it has no
    /// entries, `empty`), is at `rect` in this pass, and can be opened or lit where `enabled`.
    pub(super) fn title(
        self,
        ui: &egui::Ui,
        (id, popup): (Id, Id),
        rect: egui::Rect,
        (enabled, empty): (bool, bool),
    ) {
        let pass = ui.ctx().cumulative_pass_nr();
        Drawn::add(ui.ctx(), pass, |drawn| drawn.titles.push(id));
        ui.data_mut(|d| {
            let titles = d.get_temp_mut_or_default::<Titles>(self.id);
            if titles.pass != pass {
                titles.pass = pass;
                titles.last = std::mem::take(&mut titles.this);
            }
            if enabled {
                titles.this.push((popup, rect.center().x, empty));
            }
        });
    }

    /// The titles of the bar that can be opened or lit, as the pass before drew them, from the
    /// left, from the right on the side of `way` Left. Under GTK's model Right goes from a title to
    /// the one after it, from right to left too, where that one stands at its left (GN-89.18).
    fn titles(self, ui: &egui::Ui, way: Way) -> Vec<Place> {
        let mut titles = ui
            .data(|d| d.get_temp::<Titles>(self.id))
            .unwrap_or_default()
            .last;
        if Model::in_ctx(ui.ctx()) != Some(Model::Gtk) {
            titles.sort_by(|(_, a, _), (_, b, _)| a.total_cmp(b));
        }
        if way == Way::Left {
            titles.reverse();
        }
        titles
    }

    /// Goes from the open menu `popup` to the title next to it on the side of `way`, round the
    /// end: opens its menu, its first row to take the focus, or, where it has no entries,
    /// closes `popup` and lights it, the bar taking the keys by [`Bar::takes_keys`] (K575); the
    /// key taken from the pass's input, so that the menu it opens, laid after it in the same
    /// pass, does not go on with it. Under WinUI's model the title takes the focus, one with no
    /// entries keeps it with nothing open, and the menu of any other gives it back to its own
    /// title (windows.md E116).
    pub(super) fn go(self, ui: &egui::Ui, popup: Id, way: Way) {
        let key = match way {
            Way::Left => Key::ArrowLeft,
            Way::Right => Key::ArrowRight,
        };
        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        ui.data_mut(|d| d.insert_temp(self.walked_key(), true));
        let titles = self.titles(ui, way);
        let after = titles.iter().skip_while(|(id, ..)| *id != popup).nth(1);
        let Some(&next) = after.or(titles.first()).filter(|(id, ..)| *id != popup) else {
            return;
        };
        if Model::in_ctx(ui.ctx()) == Some(Model::WinUi) {
            behind::to_titles(ui.ctx());
            let (title, _, empty) = next;
            if empty {
                egui::Popup::close_id(ui.ctx(), popup);
                self.focus(ui, title);
                // the menu was drawn open in this pass, before the key reached it
                ui.ctx()
                    .request_discard("a menu closed by a key onto a title with no entries");
                return;
            }
        }
        if let Some(lit) = self.arrive(ui, next) {
            // the focus leaves the closed menu's row, as it leaves a closed `QMenu`, and goes
            // nowhere else: egui would move it by the arrow at the pass's end
            let row = focused_row(ui);
            ui.memory_mut(|m| {
                m.move_focus(egui::FocusDirection::None);
                if let Some(row) = row {
                    m.surrender_focus(row.row);
                }
            });
            egui::Popup::close_id(ui.ctx(), popup);
            self.set_lit(ui, Some(lit));
            // the menu was drawn open in this pass, before the key reached it
            ui.ctx()
                .request_discard("a menu closed by a key onto a title with no entries");
        }
    }

    /// Goes from the lit title with no entries at the place `at` across to the title next to it
    /// on the side of `way`, round the end, as [`Bar::go`]: Left and Right from a lit title
    /// with no entries ([`BarTitle::empty`], probe Q14). The title it lights, where the next
    /// one has no entries too.
    ///
    /// [`BarTitle::empty`]: super::BarTitle::empty
    pub(super) fn go_from(self, ui: &egui::Ui, at: f32, way: Way) -> Option<(Id, bool)> {
        ui.data_mut(|d| d.insert_temp(self.walked_key(), true));
        let titles = self.titles(ui, way);
        let beyond = |x: f32| if way == Way::Right { x > at } else { x < at };
        let next = titles
            .iter()
            .find(|(_, x, _)| beyond(*x))
            .or(titles.first());
        next.and_then(|&next| self.arrive(ui, next))
    }

    /// Opens the menu of the title `place`, its first row to take the focus; where it has no
    /// entries, opens nothing and gives it lit, with whether the bar takes the keys
    /// ([`Bar::takes_keys`]). A pointer that rests on another title opens nothing then, until it
    /// moves.
    fn arrive(self, ui: &egui::Ui, (id, _, empty): Place) -> Option<(Id, bool)> {
        if !empty {
            self.open(ui, id);
            return None;
        }
        ui.data_mut(|d| d.insert_temp(self.by_key(), true));
        Some((id, self.takes_keys(ui)))
    }

    /// Whether a key has lit a title or opened a menu of the bar and the pointer has not moved
    /// since.
    pub(super) fn by_key_held(self, ui: &egui::Ui) -> bool {
        ui.data(|d| d.get_temp::<bool>(self.by_key())).is_some()
    }

    /// The bar's id, its menu root's.
    pub(super) fn id(self) -> Id {
        self.id
    }

    /// Opens the menu `popup` of the bar from a key, its first row to take the focus.
    pub(super) fn open(self, ui: &egui::Ui, popup: Id) {
        let ctx = ui.ctx();
        egui::Popup::open_id(ctx, popup);
        ui.data_mut(|d| d.insert_temp(self.by_key(), true));
        Opened::Title(popup).wait(ctx);
        ctx.request_repaint();
    }

    /// Whether a key of this pass reaches the bar: where the focus is on no widget, on a title
    /// of a bar or on a row of a menu, and was so before a menu of the bar opened, as a
    /// `QMenuBar` that holds the focus (K568: a line edit focused before keeps every key, where
    /// egui takes its focus at the click on a title).
    pub(super) fn takes_keys(self, ui: &egui::Ui) -> bool {
        let drawn = Drawn::of(ui.ctx());
        let ours = |id: Id| drawn.title(id) || drawn.row(id).is_some();
        let before = ui
            .data(|d| d.get_temp::<Option<Id>>(self.before_key()))
            .flatten();
        ui.memory(|m| m.focused()).is_none_or(ours) && before.is_none_or(ours)
    }

    /// Where the focus held while no menu of the bar is open and no title lit is kept.
    fn before_key(self) -> Id {
        self.id.with("native_theme_egui_widgets::menu::before")
    }

    /// Keeps the focus of this pass as the one held before a menu of the bar opened, where none
    /// is open and no title lit; not in a pass a button is released in or held down in, where
    /// egui takes a text field's focus at a click on a title (at the release, or at the press
    /// under `SurrenderFocusOn::Presses`); and not where a row of a menu has the focus, which a
    /// menu a key opened holds while egui keeps no open menu for the bar.
    fn keep_focus_before(self, ui: &egui::Ui) {
        let pointer = ui.input(|i| i.pointer.any_released() || i.pointer.any_down());
        let in_menu = focused_row(ui).is_some();
        if !pointer && !in_menu && self.open_menu(ui).is_none() && self.lit(ui).is_none() {
            let focused = ui.memory(|m| m.focused());
            ui.data_mut(|d| d.insert_temp(self.before_key(), focused));
        }
    }

    /// Gives the focus back to the widget that held it before a menu of the bar opened, one that
    /// is no title of a bar and no row of a menu (a text field), where no widget, or a title or a
    /// row (the row clicked), holds it now, once no menu of the bar is open while a title is lit
    /// or was in the pass before, or a menu
    /// was open: KDE's bar leaves the focus on the line edit through the click on a title, while
    /// the menu it opens takes the keys, and after the menu closes or a title stays lit (K568,
    /// K571, K572), where egui takes it at the click.
    fn give_focus_back(self, ui: &egui::Ui) {
        let round_key = self.id.with("native_theme_egui_widgets::menu::round");
        let open = self.open_menu(ui).is_some();
        let lit = self.lit(ui).is_some();
        let was = ui.data(|d| d.get_temp::<bool>(round_key)).unwrap_or(false);
        // not in a pass a button is released in or held down in, where egui takes the focus of
        // a widget the click is not on, after the bar is laid
        let pointer = ui.input(|i| i.pointer.any_released() || i.pointer.any_down());
        ui.data_mut(|d| d.insert_temp(round_key, open || lit || was && pointer));
        if open || pointer || !(lit || was) {
            return;
        }
        let drawn = Drawn::of(ui.ctx());
        let ours = |id: Id| drawn.title(id) || drawn.row(id).is_some();
        let before = ui
            .data(|d| d.get_temp::<Option<Id>>(self.before_key()))
            .flatten()
            .filter(|&id| !ours(id));
        if let Some(before) = before
            && ui.memory(|m| m.focused()).is_none_or(ours)
        {
            ui.memory_mut(|m| m.request_focus(before));
        }
    }

    /// The keys of a title of GTK's and WinUI's closed bar, `title` its response of the pass
    /// before, where it has the focus: Down opens its menu, as egui opens it at Enter and Space,
    /// and nothing where it has no entries (`empty`); Left and Right give the focus to the title at
    /// that side, one with no entries too, round the bar's ends (windows.md E55, E116). Under GTK's
    /// Up opens it too and Escape leaves the title the focus (GN-89.23, GN-89.24); and where no
    /// title has it F10 gives it to the bar's first, whichever title asks (GN-89.22).
    pub(super) fn title_keys(self, ui: &egui::Ui, title: &egui::Response, empty: bool) {
        let ctx = ui.ctx();
        if crate::popups::any_open(ctx) {
            return;
        }
        let gtk = Model::in_ctx(ctx) == Some(Model::Gtk);
        if gtk && pressed(ui, Key::F10) {
            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F10));
            let focused = ui.memory(|m| m.focused());
            let on_title = focused.is_some_and(|id| Drawn::of(ctx).title(id));
            let first = self.titles(ui, Way::Right).first().copied();
            if let Some(first) = first.filter(|_| !on_title).and_then(|at| title_of(ctx, at)) {
                self.focus(ui, first);
            }
            return;
        }
        if !title.has_focus() {
            return;
        }
        if gtk {
            let escape = egui::EventFilter {
                escape: true,
                ..Default::default()
            };
            ctx.memory_mut(|m| m.set_focus_lock_filter(title.id, escape));
        }
        let place = if empty {
            title.id
        } else {
            egui::Popup::default_response_id(title)
        };
        let opens = if pressed(ui, Key::ArrowDown) {
            Some(Key::ArrowDown)
        } else {
            Some(Key::ArrowUp).filter(|up| gtk && pressed(ui, *up))
        };
        if let Some(key) = opens {
            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            if !empty {
                self.open(ui, place);
            }
        } else if let Some(way) = Self::take_arrow(ui) {
            let titles = self.titles(ui, way);
            let after = titles.iter().skip_while(|(id, ..)| *id != place).nth(1);
            let next = after.or(titles.first()).copied();
            match next.and_then(|next| title_of(ctx, next)) {
                Some(next) => self.focus(ui, next),
                None => ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None)),
            }
        }
    }

    /// Gives the focus to the title `title` of GTK's or WinUI's bar at a key, which egui moves it
    /// by no more; a pointer that rests on another title opens nothing then, until it moves.
    fn focus(self, ui: &egui::Ui, title: Id) {
        ui.data_mut(|d| d.insert_temp(self.by_key(), true));
        ui.memory_mut(|m| {
            m.move_focus(egui::FocusDirection::None);
            m.request_focus(title);
        });
        ui.ctx().request_repaint();
    }

    /// Left or Right of this pass, with no modifier, taken from the pass's input, so that the
    /// menu it opens, laid after it in the same pass, does not take it again ([`Bar::way`]).
    pub(super) fn take_arrow(ui: &egui::Ui) -> Option<Way> {
        let way = if pressed(ui, Key::ArrowRight) {
            (Way::Right, Key::ArrowRight)
        } else if pressed(ui, Key::ArrowLeft) {
            (Way::Left, Key::ArrowLeft)
        } else {
            return None;
        };
        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, way.1));
        Some(way.0)
    }
}
