//! A menu's rows in the theme's look of each state: [`Item`], [`SubMenu`], [`BarTitle`],
//! [`separator`] and [`section`] (the 0.8.3 spec, E3); a context menu placed and closed as the
//! theme says ([`ContextMenu`]); and a menu taller than the window scrolled by its scrollers
//! ([`scrolled`]).
//!
//! Put them in an egui menu (`egui::MenuBar`, `egui::Popup::menu`, `Response::context_menu`)
//! whose style is the connector's `Role::Menu` modifier
//! (`MenuConfig::style(role_modifier(ui, Role::Menu, RoleVariant::Normal))`), which frames the
//! menu from `menu.panel`.

use std::time::Duration;

use native_theme_egui::convert::{to_corner_radius, to_margin};
use native_theme_egui::egui;
use native_theme_egui::egui::containers::menu::{
    MenuButton, MenuConfig, MenuState, SubMenu as EguiSubMenu, SubMenuButton, find_menu_root,
};
use native_theme_egui::native_theme::fonts::MnemonicLineHost;
use native_theme_egui::native_theme::{
    Direction, IconStated, IconStyle, MarkShape, MenuCheckStyle, MenuInteraction, PartStated,
    PartStyle, ResolvedTheme, StyleQuery, TextStated, WholePixelCentring, WidgetState,
};
use native_theme_egui::{
    Note, Role, RoleVariant, ThemeAtlas, disabled_label, linger_popup, padding_of, register_popup,
    role_modifier, stroke_color_over,
};

use crate::button::in_icon_square;
use crate::fade::outer_fade;
use crate::indicator::{Outline, line_inset, under_line};
use crate::radio_button::EGUI_DOT_DIVISOR;
use crate::{fade, keyboard, keys, look, marks, popups, reads, scope, text};

mod current;
pub(crate) mod mnemonic;
mod scroll;
mod title_place;

use current::Bar;
pub(crate) use current::{in_chain, is_row, is_view, kept_focus, view_behind};
pub use mnemonic::{AltShortcut, ShortcutPress, alt_shortcut_press, alt_shortcuts};
use mnemonic::{Keep, Marked};
pub use scroll::scrolled;

const NONE: WidgetState = WidgetState::NONE;

/// What a checkable item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    /// A check box item, checked or not.
    Box(bool),
    /// One item of an exclusive group, chosen or not.
    Radio(bool),
}

impl Check {
    /// Whether it is checked or chosen.
    fn on(self) -> bool {
        match self {
            Self::Box(on) | Self::Radio(on) => on,
        }
    }
}

/// A row of a menu: what [`Item`] and [`SubMenu`] draw.
struct Row<'a> {
    atoms: egui::Atoms<'a>,
    icon: Option<egui::Image<'a>>,
    icon_selected: Option<egui::Image<'a>>,
    icon_disabled: Option<egui::Image<'a>>,
    shortcut: Option<String>,
    check: Option<Check>,
    enabled: bool,
    /// The label written with Qt's `&` marks, where it opted in ([`Item::mnemonic`]); its text
    /// is then this, not `atoms`.
    marked: Option<Marked>,
}

impl<'a> Row<'a> {
    fn new(atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            atoms: atoms.into_atoms(),
            icon: None,
            icon_selected: None,
            icon_disabled: None,
            shortcut: None,
            check: None,
            enabled: true,
            marked: None,
        }
    }

    fn marked(label: impl Into<egui::RichText>) -> Self {
        Self {
            marked: Some(Marked::new(label)),
            ..Self::new(())
        }
    }
}

/// An item of a menu, drawn from the theme's `menu.item`, `menu.item_label`, `menu.shortcut`
/// and `menu.icon` in the state it is in.
///
/// **Tier P.** Allocated, sensed and painted here (`egui::WidgetAtom`): egui's menu entry is a
/// `Button`, padded alike on both sides (`Spacing::button_padding`), which cannot hold the
/// theme's two paddings, nor a check column the menu's items share. Its state is read from its
/// response of the previous pass, as egui reads it: `HOVER` under the pointer and while it holds
/// the focus without a press, `HOVER | PRESSED` while a pointer button is down on it, and
/// `DISABLED` while disabled; a key never shows the pressed look. The pointer and the keys share
/// one highlight: while a row has the focus a resting pointer lights none, and a moving one takes
/// the focus to the row it comes to, or away on no row. Each value the theme does not
/// state is egui's own: no fill, a hovered button's corners in the `Ui`,
/// `Spacing::button_padding`, `Spacing::interact_size`'s height, the text colour of the `Ui`.
///
/// - *Frame:* `menu.item(q)`'s fill, line and corners; its paddings are `menu.item(NONE)`'s, the
///   sides of the frame's inner margin, the line inside them, so that a line a hover brings
///   moves nothing (egui's `ButtonStyle`); as high as `menu.item(NONE).min_size[1]`; the rows
///   `menu.item(NONE).margin`'s top and bottom apart where both are stated (kde-breeze's touch),
///   the menu `Ui`'s `Spacing::item_spacing.y` otherwise, which an application sets to 0 there for
///   rows that touch.
/// - *Contents:* the icon (`menu.icon(q)`'s size and opacity), the text in `menu.item_label(q)`'s colour and
///   `menu.item_label(NONE)`'s size, in the family of the `Ui`'s `Body` slot (in a menu, the
///   `Role::Menu` cell's, whose size is the label's too), `menu.icon_text_gap` between them, and
///   the shortcut (`menu.shortcut(q)`'s colour) at the trailing edge. From right to left
///   (`ThemeContext::direction`) the row is mirrored: the check column, the icon and the text at
///   the right, the shortcut and the arrow at the left. Where [`Item::icon_selected`] gives a second picture, it stands in place of
///   the icon in every state whose label colour is another than at rest (a pressed item under
///   kde-breeze), as Breeze swaps both on one flag. In a menu one of whose items has an icon,
///   every other item keeps its room, `menu.icon(q)`'s size where the theme states it, so the
///   labels start in one column; the menu keeps in its data that it has one, as it does for a
///   checkable item.
/// - *Width:* where the theme states `menu.width_columns`, the menu's by its rule: the widest
///   item, its label measured as Qt lays it, with the rooms of the menu's icons and indicators,
///   and the widest shortcut of any item (kde-more.md K897 to K903); egui's otherwise, the widest
///   row, as where a label or a shortcut cannot be measured or a row's contents are wider.
/// - *A checkable item* ([`Item::checked`], [`Item::chosen`]): with `menu.check_style`
///   `Indicator` (or unstated) the whole box of `checkbox.indicator` with `marks.check`, or the
///   circle of `radio.indicator` and its `radio.dot`, asked with the item's own `HOVER`,
///   `PRESSED` and `DISABLED` and with `CHECKED` where checked, at once (Breeze's
///   `drawMenuItemControl` passes the item's flags and no animation); with `Mark`, `marks.check`
///   alone, where checked, in `menu.check(q)`'s colour, where unstated in the item's text's, its
///   size and pen `menu.check(q)`'s, where unstated `checkbox.checkmark(q)`'s;
///   `menu.check_shape` in place of `marks.check` where stated. In every item of a menu that has a checkable one, the indicator
///   stands `menu.check_column[0]` from the item's leading edge and the icon and text move by
///   `menu.check_column[1]`: the menu keeps in its data whether its last pass had a checkable
///   item, as an item cannot see the later ones (a popup's first pass is its invisible sizing
///   pass). Unstated, the indicator leads the row, in the middle of a room as wide as the wider
///   of a check box and a radio's circle, which every item of such a menu keeps.
///
/// Its accessibility role is `MenuItem`, `MenuItemCheckBox` where checkable and `MenuItemRadio`
/// where one of a group, with its state. A disabled item is drawn in a disabled `Ui`: it takes
/// no click and no focus. egui fades it by `Visuals::disabled_alpha`, once, a part apart for
/// which the theme states another colour or opacity than at rest, which is drawn as stated.
/// Where the theme states `menu.interaction` `QMenu`, Return on it clicks it and closes every
/// menu of its chain, and Space does nothing, as a `QMenu`'s (K577; egui clicks on both and keeps
/// the menu open), and the menu has one highlighted row the pointer and the keys share (K225);
/// where it states none, its keys and focus are egui's. Under `GtkPopoverMenu` and `NsMenu` the
/// menu has that one row too: GTK's opens at its first one (GN-27), moves it by Tab, Shift+Tab and
/// Ctrl with Down or Up as by the arrows, keeps it for the keys without its highlight where the
/// pointer leaves it, scrolls a menu longer than its window ([`scrolled`]) by Home, End and the
/// page keys, and runs a row at the release of any button pressed on it (GN-89.15 to GN-89.20); in
/// AppKit's Down and Up stay
/// at an end and a letter goes to the first row that begins with it (F2I-11). Under
/// `WinUiMenuFlyout` the pointer's highlight and the keys' focus are apart, a menu opens with the
/// focus on its first row, and Enter and Space run a row at their release (windows.md E50 to E54).
/// Under these three the open menu has the keyboard alone: a key the model does not read does
/// nothing, only Ctrl or Cmd with a letter goes on; a row run by a key closes every menu, and the
/// focus goes back to what had it. With no atlas installed it is egui's own: a `Button`, a
/// `Checkbox` or a `RadioButton`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Item<'a> {
    row: Row<'a>,
}

impl<'a> Item<'a> {
    /// An item showing `atoms`, as `egui::Button::new` takes them.
    pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            row: Row::new(atoms),
        }
    }

    /// An item showing `label` written with Qt's mnemonics: `&x` marks x, `&&` is a literal `&`
    /// (`native_theme::fonts::qt_mnemonic`, K599 to K602). It shows the text with its marks
    /// stripped. Where the theme states a mode (`typography.mnemonic_underline`), the marked
    /// characters are underlined as Breeze's Qt draws them while the mode shows the line (Alt
    /// held, always, never: K593 to K595, K613, K639), the label then shaped in pieces split at
    /// the mark, as wide as at rest (K637, K638); and in its open menu a key that types its
    /// letter, with Alt or not, triggers it and closes every menu, steps through the items
    /// sharing it, or opens a [`SubMenu::mnemonic`]'s submenu, by core's
    /// `fonts::mnemonic_in_open_menu` (K580, K591, K603 to K608, K642, K643). Where it states no
    /// mode, the marks stripped alone, no line and no key.
    pub fn mnemonic(label: impl Into<egui::RichText>) -> Self {
        Self {
            row: Row::marked(label),
        }
    }

    /// The icon before the text, in `menu.icon`'s size where the theme states one, in its own
    /// shape in the middle of that size's square, so the labels of items whose icons are no
    /// squares start where the others' do.
    pub fn icon(mut self, icon: egui::Image<'a>) -> Self {
        self.row.icon = Some(icon);
        self
    }

    /// The picture drawn in place of [`Item::icon`] where the label takes another colour than at
    /// rest: the icon loaded in the theme's selected colours, as egui's tint, which multiplies,
    /// cannot turn a dark icon light.
    pub fn icon_selected(mut self, icon: egui::Image<'a>) -> Self {
        self.row.icon_selected = Some(icon);
        self
    }

    /// The picture drawn in place of [`Item::icon`] while the item is disabled, where the theme
    /// draws the icon in the greys of its colours (`IconRenderingMode::Grayscale`):
    /// `native_theme::icons::gray_icon` of the icon's data, which egui's tint cannot make. The
    /// opacity the theme states is the item's to add, with it and without it.
    pub fn icon_disabled(mut self, icon: egui::Image<'a>) -> Self {
        self.row.icon_disabled = Some(icon);
        self
    }

    /// The keyboard shortcut shown at the trailing edge.
    pub fn shortcut(mut self, text: impl Into<String>) -> Self {
        self.row.shortcut = Some(text.into());
        self
    }

    /// A check box item, checked or not.
    pub fn checked(mut self, checked: bool) -> Self {
        self.row.check = Some(Check::Box(checked));
        self
    }

    /// One item of an exclusive group, chosen or not.
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.row.check = Some(Check::Radio(chosen));
        self
    }

    /// `false` shows the disabled item and ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.row.enabled = enabled;
        self
    }
}

impl egui::Widget for Item<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let ctx = ui.ctx().clone();
        keyboard::given(&ctx, || self.with_its_keys(ui))
    }
}

impl Item<'_> {
    /// Adds the item, its menu's keys in the input ([`keyboard::given`]).
    fn with_its_keys(self, ui: &mut egui::Ui) -> egui::Response {
        let mut response = draw(ui, self.row, false, false);
        current::let_go(&mut response);
        scroll::record(ui, response.id, response.rect, response.enabled());
        // Return runs a row and closes every menu of its chain, as a `QMenu`'s (K577); egui
        // closes a menu at a click of the pointer alone
        let by_key = response.clicked() && !response.clicked_by(egui::PointerButton::Primary);
        if by_key && (q_menu_in(ui.ctx()) || current::Model::in_ctx(ui.ctx()).is_some()) {
            ui.close();
        }
        if response.clicked_by(egui::PointerButton::Primary) {
            linger_popup(ui);
        }
        if response.has_focus() {
            current::use_rows_keys(ui.ctx());
        }
        if mnemonic::moved(ui.ctx(), response.id) {
            // the Return a mnemonic gave it goes no further
            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        }
        response
    }
}

/// An item that opens a submenu: an [`Item`]'s row with an arrow at its trailing edge, handed to
/// egui's own `containers::menu::SubMenu::show`.
///
/// **Tier C.** The arrow is `menu.submenu_arrow_shape`, `marks.arrow` where it is unstated,
/// turned to the trailing side ([`marks::shape`]), in a
/// square of `menu.submenu_arrow(q)`'s size, its pen, colour and opacity; without
/// either, egui's own triangle (`SubMenuButton::arrow_shape`), mirrored from right to
/// left. It is centred in the column `menu.arrow_column` states, `[0]` from the item's trailing
/// edge and `[1]` wide, painted in the trailing padding as the indicator is in the leading one;
/// unstated, it is the row's last content. While its submenu is open
/// the row is asked with `OPEN` (and `HOVER`: the item whose submenu shows stays highlighted),
/// but not while the submenu waits to close, as a menu has one highlighted row (K225).
/// egui opens a submenu as soon as the pointer is on its row; this one waits
/// `timings.menu_hover_open_ms` there, and opens at once for a click, a key that opens a submenu
/// (Right, Left from right to left, and Enter), or where it is open; Space and an arrow that
/// focuses its row open nothing, and Escape in it closes it alone, as a `QMenu`'s (K573, K576,
/// K578: egui opens it on both and closes every menu on Escape), where the theme states
/// `menu.interaction` `QMenu`; where it states none, the focus opens it and Escape closes every
/// menu, as egui's. Under `GtkPopoverMenu`, `NsMenu` and `WinUiMenuFlyout` an arrow that focuses
/// its row opens nothing, Right opens it and Left closes it (GN-27, F2I-11.3, windows.md E52);
/// under WinUI's Escape closes it alone too, its first row has the focus however it opened, and
/// its own row gets it back as it closes (E126). Under GTK's the pointer opens it only where the
/// theme states `timings.menu_hover_open_ms`, and else lights the row alone (GN-84.7).
/// egui closes it as soon as the pointer is on another row and does not move towards it, and keeps
/// it while the pointer is out of the menu; this one stays open `timings.menu_hover_close_ms` from
/// where the pointer left its row or the submenu, wherever it goes, until another submenu opens in
/// its place.
/// The submenu stands `menu.submenu_offset[0]` from its menu's edge (`MenuConfig::submenu_gap`,
/// which egui counts from the menu's frame) and its panel `menu.submenu_offset[1]` below the
/// item's top: egui lifts it by half its frame's margins, so the response handed over is moved
/// by the difference. From right to left it opens on the menu's left, its right edge
/// `menu.submenu_offset[0]` from the menu's left edge (K775, K913), where egui opens every
/// submenu on the right. Unstated, egui's own: its 2-point gap on the right, no waits.
#[must_use = "You should show this submenu with `SubMenu::show`"]
pub struct SubMenu<'a> {
    row: Row<'a>,
}

impl<'a> SubMenu<'a> {
    /// A submenu item showing `atoms`.
    pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            row: Row::new(atoms),
        }
    }

    /// A submenu item showing `label` written with Qt's mnemonics, as [`Item::mnemonic`]: its
    /// letter in its open menu makes it the active row and opens its submenu with its first
    /// entry active, nothing triggered (K580, K642).
    pub fn mnemonic(label: impl Into<egui::RichText>) -> Self {
        Self {
            row: Row::marked(label),
        }
    }

    /// The row, and the submenu's contents `add` where it is open.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> (egui::Response, Option<egui::InnerResponse<R>>) {
        let ctx = ui.ctx().clone();
        let add = |ui: &mut egui::Ui| keyboard::apart(&ctx, || add(ui));
        keyboard::given(&ctx, || self.with_its_keys(ui, add))
    }

    /// [`Self::show`], the keys of its menu in the input ([`keyboard::given`]).
    fn with_its_keys<R>(
        self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> (egui::Response, Option<egui::InnerResponse<R>>) {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|a| a.resolved(ui.ctx())) else {
            let atoms = match &self.row.marked {
                Some(marked) => egui::Atoms::new(marked.stripped(ui, egui::FontSelection::Default)),
                None => self.row.atoms,
            };
            return SubMenuButton::new(atoms).ui(ui, add);
        };
        let id = ui.next_auto_id();
        let open = MenuState::from_ui(ui, |state, _| {
            state.open_item == Some(EguiSubMenu::id_from_widget_id(id))
        });
        let sub = EguiSubMenu::id_from_widget_id(id);
        let closes = r.timings.menu_hover_close_ms.filter(|_| open);
        let waits = closes.is_some() && waits_to_close(ui, id, sub);
        let mut response = draw(ui, self.row, true, open && !waits);
        if !open {
            // egui closes an open submenu at a click that is not the primary button's
            current::let_go(&mut response);
        }
        scroll::record(ui, response.id, response.rect, response.enabled());
        let mut config = MenuConfig::find(ui);
        let mut handed = response.clone();
        if let Some([gap, down]) = r.menu.submenu_offset {
            config = config.submenu_gap(gap);
            let margin = egui::Frame::menu(ui.style()).total_margin().sum();
            let lift = 0.5 * margin.y;
            handed.interact_rect = handed.interact_rect.translate(egui::vec2(0.0, down + lift));
            let leftwards = (r.context.direction == Direction::Rtl)
                .then(|| leftwards(ui, handed.interact_rect, sub, margin.x, gap))
                .flatten();
            if let Some(across) = leftwards {
                handed.interact_rect = handed.interact_rect.translate(egui::vec2(across, 0.0));
            }
        }
        // where GTK's theme states no wait the pointer alone opens none: its menus slide, and the
        // row is only lit (GN-27, GN-84.7)
        let open_ms = r.timings.menu_hover_open_ms;
        let gtk = current::Model::of(r) == Some(current::Model::Gtk);
        let rested = if open_ms.is_none() && gtk {
            !on_row(ui, &response)
        } else {
            hovered_long_enough(ui, &response, open_ms)
        };
        // a click and a key that opens a submenu (Right, Left from right to left, and Return)
        // are egui's in the pass they come in; the focus the moving pointer or an arrow brings
        // opens nothing (K573: Down onto the row leaves its submenu closed), nor does another
        // key (K576: Space)
        let into = if r.context.direction == Direction::Rtl && q_menu(r) {
            egui::Key::ArrowLeft
        } else {
            egui::Key::ArrowRight
        };
        let keyed = ui.input(|i| {
            i.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key { key, pressed: true, .. }
                        if [into, egui::Key::Enter].contains(key)
                )
            })
        });
        // under egui's own model ([`lights_one_row`]) the focus opens it, as egui's submenu opens
        let stated = lights_one_row(r);
        let focused = response.has_focus() && (keyed || !stated);
        let clicked = response.clicked();
        // egui opens a closed submenu whose row the arrows have focused; with the pointer off
        // the row nothing else can open it in this pass
        let arrowed = stated && response.has_focus() && !on_row(ui, &response);
        let mut call = open || clicked || focused || (rested && !arrowed);
        let mut next = false;
        if !open {
            ui.data_mut(|d| d.remove::<Pointer>(left_key(sub)));
            next = rested && !clicked && response.enabled() && on_row(ui, &response);
            if next && !focused && close_left(ui) {
                // in the next pass, as the other may be drawn in this one
                call = false;
                ui.ctx().request_repaint();
            }
        }
        // asked before its submenu, whose first row may take it
        let on_this = response.has_focus();
        let laid = call.then(|| laid_beside(ui, &handed, sub, config.submenu_gap));
        let inner = if call {
            EguiSubMenu::new().config(config).show(ui, &handed, add)
        } else {
            None
        };
        if next && focused && close_left(ui) {
            ui.ctx().request_repaint();
        }
        if let Some(ms) = closes.filter(|_| !current::closed_by_key(ui.ctx(), sub)) {
            keep_open(ui, &response, sub, inner.as_ref().map(|i| &i.response), ms);
        }
        if open && current::Model::of(r) == Some(current::Model::WinUi) {
            current::back_from(ui, response.id, sub);
        }
        if mnemonic::moved(ui.ctx(), response.id) {
            // the Return a mnemonic gave it (K642) goes no further
            ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        }
        if on_this {
            current::use_rows_keys(ui.ctx());
        }
        if let Some((shown, laid)) = inner.as_ref().zip(laid.flatten()) {
            // on whole device pixels as KDE's Qt puts a popup on X11 (K558), from the place egui
            // lays the submenu at
            let layer = shown.response.layer_id;
            native_theme_egui::place_popup(ui.ctx(), layer, ui.layer_id(), laid);
        }
        (response, inner)
    }
}

/// How far across the row `row` (its `interact_rect`) handed to egui's `SubMenu` is moved for the
/// submenu `sub` to open on the menu's left, from right to left: egui lays a submenu only on the
/// right, its left edge half the menu frame's `margin` across and `gap` right of the row
/// (`RectAlign::RIGHT_START`, `egui-0.38.0/src/containers/menu.rs`); moved by the row's width,
/// the margin, twice the gap and the submenu's width as egui laid it in the last pass, its right
/// edge stands `gap` left of the menu's left edge, as a `QMenu`'s submenu stands over its menu's
/// left edge from right to left (kde-more.md K775 on X11, K913 under KWin Wayland). `None`, the
/// row left where it is, before egui has laid the submenu (its first pass, which egui sizes
/// unseen) and where that place would leave the window, as egui then puts the submenu where it
/// fits (a menu at the screen's edge, not measured).
fn leftwards(ui: &egui::Ui, row: egui::Rect, sub: egui::Id, margin: f32, gap: f32) -> Option<f32> {
    let width = ui.ctx().memory(|m| m.area_rect(sub))?.width();
    let left = row.left() - 0.5 * margin - gap - width;
    (left >= ui.ctx().content_rect().left()).then(|| -(row.width() + margin + gap + gap + width))
}

/// The place egui lays the submenu `sub` of the row `handed` at, before it rounds it, read before
/// it is shown: as egui's `SubMenu::show` lays it (`egui-0.38.0/src/containers/menu.rs`), against
/// the row's `interact_rect` grown by half the menu frame's margin up and down, to its right
/// from the top, `gap` and half the margin's width away, on the screen.
fn laid_beside(
    ui: &egui::Ui,
    handed: &egui::Response,
    sub: egui::Id,
    gap: f32,
) -> Option<egui::Pos2> {
    let margin = egui::Frame::menu(ui.style()).total_margin().sum();
    let mut anchor = handed.clone();
    anchor.interact_rect = anchor
        .interact_rect
        .expand2(egui::vec2(0.0, margin.y * 0.5));
    egui::Popup::from_response(&anchor)
        .id(sub)
        .kind(egui::PopupKind::Menu)
        .align(egui::RectAlign::RIGHT_START)
        .gap(margin.x * 0.5 + gap)
        .get_popup_rect()
        .map(|rect| rect.min)
}

/// Where the pointer is for an open submenu, once it has been on its row or in it, or on another
/// row of its menu.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pointer {
    /// On its row, in the submenu or in one opened from it.
    There,
    /// Elsewhere, or gone, since this time.
    Left(f64),
}

/// Where the [`Pointer`] of the open submenu `sub` is kept.
fn left_key(sub: egui::Id) -> egui::Id {
    sub.with("native_theme_egui_widgets::menu::left_since")
}

/// Whether the open submenu `sub` of the row `id`, which the pointer has been on or in, has it
/// elsewhere now: it waits to close, and its row is no longer the menu's highlighted one.
fn waits_to_close(ui: &egui::Ui, id: egui::Id, sub: egui::Id) -> bool {
    let row = ui.ctx().read_response(id);
    ui.data(|d| d.get_temp::<Pointer>(left_key(sub))).is_some()
        && !row.is_some_and(|row| on_row(ui, &row))
        && !in_submenu(ui, sub)
}

/// Closes the submenu open in the menu of `ui` where [`keep_open`] alone keeps it, for another to
/// open in its place; whether there was one.
fn close_left(ui: &egui::Ui) -> bool {
    let left = MenuState::from_ui(ui, |state, _| state.open_item)
        .and_then(|open| ui.data(|d| d.get_temp::<Pointer>(left_key(open))))
        .is_some_and(|pointer| pointer != Pointer::There);
    if left {
        MenuState::from_ui(ui, |state, _| state.open_item = None);
    }
    left
}

/// Keeps the submenu `sub`, shown in this pass as `popup`, open until `ms` milliseconds after
/// the pointer left its `row`, and closes it then wherever the pointer is, unless it comes to the
/// submenu, to one opened from it or back to the row
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K225): egui closes it on another row at
/// once, or as soon as the pointer does not move towards it, and keeps it while the pointer is
/// out of the menu. One opened by a key keeps egui's way until the pointer comes to the menu. A
/// click, a key and the end of the menu close it as egui says.
fn keep_open(
    ui: &egui::Ui,
    row: &egui::Response,
    sub: egui::Id,
    popup: Option<&egui::Response>,
    ms: u32,
) {
    let key = left_key(sub);
    let open_item = MenuState::from_ui(ui, |state, _| state.open_item);
    let popup = popup.filter(|_| {
        open_item.is_none_or(|open| open == sub)
            && !ui.will_parent_close()
            && !(open_item.is_none() && ui.input(|i| i.pointer.any_click()))
    });
    let Some(popup) = popup else {
        ui.data_mut(|d| d.remove::<Pointer>(key));
        return;
    };
    if on_row(ui, row) || in_submenu(ui, sub) {
        ui.data_mut(|d| d.insert_temp(key, Pointer::There));
        return;
    }
    let before = ui.data(|d| d.get_temp::<Pointer>(key));
    let over_menu = ui
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| ui.ctx().layer_id_at(p) == Some(ui.layer_id()));
    let target = on_screen(ui.ctx(), popup.layer_id, popup.rect);
    let towards = over_menu && ui.input(|i| i.pointer.is_moving_towards_rect(&target));
    if before.is_none() && open_item.is_some() && !towards {
        return;
    }
    let now = ui.input(|i| i.time);
    let since = match before {
        Some(Pointer::Left(since)) => since,
        Some(Pointer::There) | None => now,
    };
    ui.data_mut(|d| d.insert_temp(key, Pointer::Left(since)));
    let due = since + Duration::from_millis(u64::from(ms)).as_secs_f64();
    let stays = now < due;
    MenuState::from_ui(ui, |state, _| state.open_item = stays.then_some(sub));
    if stays {
        ui.ctx().request_repaint_after_secs((due - now) as f32);
    } else {
        ui.ctx().request_repaint();
    }
}

/// Whether the pointer is over the submenu `sub` or one opened from it: each is an area of its
/// own id.
fn in_submenu(ui: &egui::Ui, sub: egui::Id) -> bool {
    let ctx = ui.ctx();
    let Some(over) = ctx.pointer_hover_pos().and_then(|p| ctx.layer_id_at(p)) else {
        return false;
    };
    let mut open = Some(sub);
    while let Some(id) = open {
        if over.id == id {
            return true;
        }
        open = MenuState::from_id(ctx, id, |state| state.open_item);
    }
    false
}

/// Whether the pointer is on the row of `response`, its rectangle grown by half the item
/// spacing, where egui's `SubMenu::show` tests it.
fn on_row(ui: &egui::Ui, response: &egui::Response) -> bool {
    let spacing = ui.spacing().item_spacing;
    let area = response
        .rect
        .expand2(egui::vec2(0.5 * spacing.x, 0.5 * spacing.y));
    let area = on_screen(ui.ctx(), response.layer_id, area);
    ui.ctx()
        .pointer_hover_pos()
        .is_some_and(|p| area.contains(p))
}

/// `rect` of the layer `layer` where it is drawn on the screen, where the pointer is: a placed
/// menu's layer is moved (K558, `native_theme_egui::place_popup`).
fn on_screen(ctx: &egui::Context, layer: egui::LayerId, rect: egui::Rect) -> egui::Rect {
    ctx.layer_transform_to_global(layer)
        .map_or(rect, |moved| moved.mul_rect(rect))
}

/// Whether the pointer has rested on the row of `response` ([`on_row`]) for `ms` milliseconds; `true`
/// where it is not on it (egui opens nothing then) or `ms` is unstated. A wait asks egui for a
/// pass at its end.
fn hovered_long_enough(ui: &egui::Ui, response: &egui::Response, ms: Option<u32>) -> bool {
    let Some(ms) = ms else {
        return true;
    };
    let wait = Duration::from_millis(u64::from(ms)).as_secs_f64();
    let on = on_row(ui, response);
    let key = response
        .id
        .with("native_theme_egui_widgets::menu::hovered_since");
    let now = ui.input(|i| i.time);
    if !on {
        ui.data_mut(|d| d.remove::<f64>(key));
        return true;
    }
    let since = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(key, || now));
    let due = since + wait;
    if now >= due {
        true
    } else {
        ui.ctx().request_repaint_after_secs((due - now) as f32);
        false
    }
}

/// Whether `r` runs a menu and its bar as `QMenu` and `QMenuBar` (`menu.interaction` `QMenu`):
/// one highlighted row the pointer and the keys share, Home, End, the page keys, Return and
/// Escape as a `QMenu`'s, the letters in an open menu, Space and an arrow opening no submenu,
/// Return closing every menu, Left and Right round the bar's titles, a title with no entries and
/// a right press on the bar ([`Item`], [`SubMenu`], [`BarTitle`]). Where it is `None` a menu is
/// egui's own in its keys and focus, a pointer's highlight and a focus's apart, and binds no key
/// of a platform; the theme's waits (`timings.menu_hover_open_ms`, `menu_hover_close_ms`) and
/// the place and dismissal of a context menu stay their own data's. The other models are
/// [`current::Model`]'s.
fn q_menu(r: &ResolvedTheme) -> bool {
    r.menu.interaction == Some(MenuInteraction::QMenu)
}

/// Whether the rows of a menu under `r` are drawn and focused by [`current::state`], and an arrow
/// that comes to a submenu's row does not open it: under every model the theme can state (K573;
/// GN-27, F2I-11.3 and windows.md E52: Right opens it).
fn lights_one_row(r: &ResolvedTheme) -> bool {
    q_menu(r) || current::Model::of(r).is_some()
}

/// [`q_menu`] of the theme installed in `ctx`; `false` without an atlas.
fn q_menu_in(ctx: &egui::Context) -> bool {
    ThemeAtlas::from_ctx(ctx).is_some_and(|atlas| atlas.resolved(ctx).is_some_and(q_menu))
}

/// A title of a menu bar: egui's `MenuButton`, in the theme's `menu_bar.item(OPEN)` and
/// `menu_bar.item_label(OPEN)` while its menu shows.
///
/// **Tier W.** egui draws a title from the pointer alone; this one knows that its menu is open
/// before it is drawn (`Popup::is_id_open` for the id `Popup::default_response_id` gives the last
/// pass's response) and lays the open look into the scope's `inactive`, `hovered` and `active`
/// entries: each value the theme states for `OPEN`, the scope's `widgets.open` where it states
/// none. In a disabled bar the title is asked with `DISABLED`, `HOVER` too under the pointer where
/// the theme states `menu.interaction` `QMenu`, its label in `colors.disabled_text` where the
/// theme states no disabled look of it. With no atlas installed it is egui's own `MenuButton`.
///
/// Its menu opens `menu_bar.menu_offset` from the title's leading edge and its bottom, from right
/// to left its right edge counted from the title's (kde-more.md K810); where the theme states
/// none, at egui's place, under the title from its left edge.
///
/// Right on a plain row of its menu, or of a submenu in it, opens the menu of the title at its
/// right, Left on a row of the menu itself the one at its left, round the bar's ends, with the
/// first row that can be chosen in focus, as a `QMenuBar`'s; with no row in focus they go to
/// the next title alike (K575). In its menu Home and End go to the first and the last row that
/// can be chosen, Page Up and Page Down from a row too, and Return with no row in focus to the
/// first (K574, K577). On the bar's empty part a right press leaves its open menu open (K572),
/// where egui closes a menu at a click of any button. All that where the theme states
/// `menu.interaction` `QMenu`; where it states none, the bar's and its menus' keys are egui's.
/// Under `WinUiMenuFlyout` its menu opens at the press of the button; on the focused title Down,
/// Enter and Space open it, and Left and Right go to the title at that side, round the bar's
/// ends; in its open menu Right, and Left on a row of the menu itself, open the next title's,
/// except on a row that opens a submenu (windows.md E55). Under `GtkPopoverMenu` so too
/// (GN-89.22 to GN-89.24), but that a second press closes the menu, Up opens it as Down, F10 gives
/// the focus to the bar's first title, Left on a submenu's row opens the title's before it, Right
/// goes to the title after it from right to left too, and the title has the focus once its menu has
/// closed, and keeps it at Escape.
#[must_use = "You should show this title with `BarTitle::show`"]
pub struct BarTitle<'a> {
    atoms: egui::Atoms<'a>,
    marked: Option<Marked>,
}

impl<'a> BarTitle<'a> {
    /// A title showing `atoms`.
    pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self {
        Self {
            atoms: atoms.into_atoms(),
            marked: None,
        }
    }

    /// A title showing `label` written with Qt's mnemonics, as [`Item::mnemonic`]: its marks
    /// stripped; where the theme states a mode, its marked characters underlined as Breeze's Qt
    /// draws a title's line, antialiased over two rows at scale 1 (K612, K639), the label shaped
    /// in pieces and centred on the width it is drawn in (K637, K638); and Alt with its letter,
    /// while no menu of the bar is open, opens its menu (K590, K599), its first entry active
    /// where the theme states `menu.interaction` `QMenu` too (K171), else with no entry active
    /// as egui opens a menu, titles sharing the letter in turn (K605), a disabled title's doing nothing
    /// (K609), by core's `fonts::mnemonic_on_closed_bar`. Alt alone changes nothing but the line
    /// (K171, K593).
    pub fn mnemonic(label: impl Into<egui::RichText>) -> Self {
        Self {
            atoms: egui::Atoms::new(()),
            marked: Some(Marked::new(label)),
        }
    }

    /// The title's atoms in `ui` under the theme `r`: its marked label laid ([`Marked::galley`])
    /// and the galley, to underline, where it opted in; its own atoms otherwise.
    fn laid(
        self,
        ui: &egui::Ui,
        r: Option<&ResolvedTheme>,
    ) -> (
        egui::Atoms<'a>,
        Option<(Marked, std::sync::Arc<egui::Galley>)>,
    ) {
        let Some(marked) = self.marked else {
            return (self.atoms, None);
        };
        let font = egui::FontSelection::FontId(text::button_font(ui.style()));
        let Some(r) = r else {
            return (egui::Atoms::new(marked.stripped(ui, font)), None);
        };
        let shown = mnemonic::line_shown(ui, r);
        let galley = marked.galley(ui, r, font, shown, Keep::Centre);
        let atoms = egui::Atoms::new(egui::WidgetText::from(galley.clone()));
        (atoms, shown.then_some((marked, galley)))
    }

    /// The title, and its menu's contents `add` where it is open.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> (egui::Response, Option<egui::InnerResponse<R>>) {
        let ctx = ui.ctx().clone();
        let add = |ui: &mut egui::Ui| keyboard::apart(&ctx, || add(ui));
        keyboard::given(&ctx, || self.with_its_keys(ui, add))
    }

    /// [`Self::show`], the keys of an open menu in the input ([`keyboard::given`]).
    fn with_its_keys<R>(
        self,
        ui: &mut egui::Ui,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> (egui::Response, Option<egui::InnerResponse<R>>) {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|a| a.resolved(ui.ctx())) else {
            return MenuButton::new(self.laid(ui, None).0).ui(ui, add);
        };
        let mark = self.marked.as_ref().map(Marked::mark);
        let bar_rect = ui.min_rect();
        let bar_off = mnemonic::bar_off(ui);
        ui.scope(|ui| {
            let last = ui.ctx().read_response(ui.next_auto_id());
            let bar = Bar::of(ui);
            // Alt and a title's letter while every menu of the bar is closed (K171, K590)
            mnemonic::bar_keys(ui, bar);
            let (atoms, underlined) = self.laid(ui, Some(r));
            // the pointer on this title while the bar holds a title with no entries lit opens
            // this one's menu (probe Q13)
            let lit = bar.lit(ui);
            if let Some(last) = &last
                && lit.is_some_and(|(title, _)| title != last.id)
                && last.contains_pointer()
                && !bar.by_key_held(ui)
                && ui.is_enabled()
            {
                egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(last));
                // a lit title laid before this one was drawn lit in this pass
                ui.ctx()
                    .request_discard("a menu opened from a lit title with no entries");
            }
            let model = current::Model::of(r);
            let win_ui = model == Some(current::Model::WinUi);
            let gtk = model == Some(current::Model::Gtk);
            let mut shut = false;
            if let Some(last) = last.as_ref().filter(|_| (win_ui || gtk) && ui.is_enabled()) {
                let popup = egui::Popup::default_response_id(last);
                shut = gtk && popups::close_at_press(ui.ctx(), popup, last);
                if !shut {
                    popups::open_at_press(ui.ctx(), popup, last);
                }
                bar.title_keys(ui, last, false);
            }
            let open = last.as_ref().is_some_and(|last| {
                !shut && egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(last))
            });
            if open && lit.is_some() {
                bar.set_lit(ui, None);
            }
            if model.is_some() {
                current::watch(ui.ctx());
                if let Some(last) = last.as_ref().filter(|_| open) {
                    let popup = egui::Popup::default_response_id(last);
                    if gtk {
                        current::shows_of_title(ui.ctx(), popup, last.id);
                    } else {
                        let title = Some(last.id).filter(|_| win_ui);
                        current::shows(ui.ctx(), popup, |_| title);
                    }
                }
            }
            let state = title_look(ui, r, last.as_ref(), open);
            let words = r.menu_bar.item_label(state);
            let rtl = r.context.direction == Direction::Rtl;
            // Left and Right round the bar's titles and the right press on its empty part are
            // `QMenuBar`'s ([`q_menu`]), the first GTK's and WinUI's too
            let qt = q_menu(r);
            // a key held on GTK's title, as the one that ran a row of its menu, opens it once
            let keyed = last.as_ref().is_some_and(|last| gtk && last.has_focus());
            let way = last
                .map(|last| egui::Popup::default_response_id(&last))
                .filter(|_| open && (qt || win_ui || gtk))
                .and_then(|popup| Bar::way(ui, popup, rtl && qt, win_ui));
            let button = way.and_then(|_| current::on_button(ui.ctx()));
            let right = qt && open && current::right_clicked_on_bar(ui, bar_rect);
            let first = text::next_shape(ui);
            let repeats = if keyed {
                keys::take_repeats(ui.ctx())
            } else {
                Vec::new()
            };
            let (response, inner) =
                text::settled(ui, Some(&words), |ui| title_place::show(ui, atoms, r, add));
            keys::put_back(ui.ctx(), repeats);
            if let Some((marked, galley)) = &underlined {
                marked.underline(ui, r, first, galley, MnemonicLineHost::MenuBarTitle);
            }
            let popup = egui::Popup::default_response_id(&response);
            let enabled = response.enabled();
            mnemonic::lay_title(ui.ctx(), (bar.id(), bar_off), popup, mark, (enabled, true));
            if right && !egui::Popup::is_id_open(ui.ctx(), popup) {
                // a right press on the bar's empty part leaves the menu open (K572)
                egui::Popup::open_id(ui.ctx(), popup);
                ui.ctx()
                    .request_discard("a menu kept open at a right press on its bar");
            }
            bar.title(ui, (response.id, popup), response.rect, (enabled, false));
            // the Right that has opened a submenu of egui's own button goes no further (K576)
            let entered = button.is_some_and(|button| current::is_entered(ui.ctx(), button));
            if let Some(way) = way.filter(|way| !entered || *way == current::Way::Left) {
                bar.go(ui, popup, way);
            }
            if let Some(shown) = &inner {
                current::use_keys(ui.ctx());
                current::asked(ui.ctx(), popup, shown.response.layer_id);
                // on whole device pixels as KDE's Qt puts a popup on X11 (K558), from the place
                // egui lays the menu at (under the title, or as `menu_bar.menu_offset` states), read
                // after it is shown: from this pass's size, where egui's is the last pass's, so
                // on an axis where the two differ the menu stays where egui put it
                let laid = title_place::popup(&response, r).get_popup_rect();
                if let Some(laid) = laid {
                    let layer = shown.response.layer_id;
                    native_theme_egui::place_popup(ui.ctx(), layer, ui.layer_id(), laid.min);
                }
            }
            (response, inner)
        })
        .inner
    }

    /// A title whose menu holds no entries, as a `QMenu` with no actions in a `QMenuBar`
    /// (probe Q13): a click opens nothing and lights the title in the open look
    /// (`menu_bar.item(OPEN)`), which a second click, a press elsewhere, Escape and the pointer
    /// leaving leave lit; the pointer on another title of the bar then opens that one's menu.
    /// A title lit by a click takes no key: Left, Right and Escape leave it lit (K567); but where
    /// the bar holds the focus, as after Escape from a menu a key reached from another title's
    /// (K634), it takes them as a title the pointer lit from an open menu does (K635).
    /// The pointer moved onto it while another title's menu is open closes that menu and lights
    /// it, the bar taking the keys where the focus is on no widget, on a title or on a row of a
    /// menu, and was so before the menu opened, as a `QMenuBar` that holds the focus (K568: a
    /// text field focused before keeps the keys, and the title stays lit): Left opens the menu of the title before it,
    /// Right the one after, round the bar's ends, its first row in focus; Escape puts it out;
    /// Up, Down, Enter and Space do nothing. Left and Right from another title's open menu
    /// stop on it as the pointer does: they close that menu and light it, opening nothing, the
    /// bar taking the keys by the same rule, so that the next Left or Right goes on to the title
    /// beyond, and with a text field focused before the round stops on it (K575). All that where
    /// the theme states `menu.interaction` `QMenu`. Under `WinUiMenuFlyout` it takes the focus as
    /// every title, by Tab and by Left and Right, and opens nothing and is not lit, at Down,
    /// Enter, Space and a press; Left and Right from another title's open menu close that menu and
    /// leave the focus on it (windows.md E55, E116). Where it states another model or
    /// none it is [`BarTitle::show`] with an empty menu, as egui's own `MenuButton`. With no atlas
    /// installed it is egui's own `MenuButton`, its menu empty.
    pub fn empty(self, ui: &mut egui::Ui) -> egui::Response {
        let ctx = ui.ctx().clone();
        keyboard::given(&ctx, || self.empty_with_its_keys(ui))
    }

    /// [`Self::empty`], the keys of an open menu in the input ([`keyboard::given`]).
    fn empty_with_its_keys(self, ui: &mut egui::Ui) -> egui::Response {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|a| a.resolved(ui.ctx())) else {
            return MenuButton::new(self.laid(ui, None).0).ui(ui, |_| ()).0;
        };
        if current::Model::of(r) == Some(current::Model::WinUi) {
            return ui
                .scope(|ui| {
                    let last = ui.ctx().read_response(ui.next_auto_id());
                    let bar = Bar::of(ui);
                    if let Some(last) = last.as_ref().filter(|_| ui.is_enabled()) {
                        bar.title_keys(ui, last, true);
                    }
                    let (atoms, underlined) = self.laid(ui, Some(r));
                    let words = r
                        .menu_bar
                        .item_label(title_look(ui, r, last.as_ref(), false));
                    let first = text::next_shape(ui);
                    let response =
                        text::settled(ui, Some(&words), |ui| ui.add(egui::Button::new(atoms)));
                    if let Some((marked, galley)) = &underlined {
                        marked.underline(ui, r, first, galley, MnemonicLineHost::MenuBarTitle);
                    }
                    let (id, enabled) = (response.id, response.enabled());
                    bar.title(ui, (id, id), response.rect, (enabled, true));
                    response
                })
                .inner;
        }
        if !q_menu(r) {
            return self.with_its_keys(ui, |_| ()).0;
        }
        let mark = self.marked.as_ref().map(Marked::mark);
        let bar_rect = ui.min_rect();
        let bar_off = mnemonic::bar_off(ui);
        ui.scope(|ui| {
            let last = ui.ctx().read_response(ui.next_auto_id());
            let bar = Bar::of(ui);
            mnemonic::bar_keys(ui, bar);
            let (atoms, underlined) = self.laid(ui, Some(r));
            let mut lit = bar.lit(ui);
            let on = last.as_ref().is_some_and(|last| last.contains_pointer()) && ui.is_enabled();
            let onto = bar.open_menu(ui).filter(|_| on);
            if let Some(open) = onto {
                egui::Popup::close_id(ui.ctx(), open);
            }
            let this = |lit: Option<(egui::Id, bool)>| {
                lit.filter(|(title, _)| last.as_ref().is_some_and(|last| last.id == *title))
            };
            let shown = this(lit).is_some() || onto.is_some();
            let state = title_look(ui, r, last.as_ref(), shown);
            let words = r.menu_bar.item_label(state);
            let first = text::next_shape(ui);
            let response = text::settled(ui, Some(&words), |ui| ui.add(egui::Button::new(atoms)));
            if let Some((marked, galley)) = &underlined {
                marked.underline(ui, r, first, galley, MnemonicLineHost::MenuBarTitle);
            }
            mnemonic::lay_title(
                ui.ctx(),
                (bar.id(), bar_off),
                response.id,
                mark,
                (response.enabled(), false),
            );
            let takes = bar.takes_keys(ui);
            if onto.is_some() {
                lit = Some((response.id, takes));
                // a title laid before this one drew the menu closed here open in this pass
                ui.ctx()
                    .request_discard("a menu closed by the pointer onto a title with no entries");
            } else if response.clicked() {
                // a bar that holds the focus gives the keys to the title a click lights (K635)
                let keys = this(lit).is_some_and(|(_, keys)| keys) || bar.holds_focus(ui);
                lit = Some((response.id, keys));
            } else if this(lit).is_some()
                && !response.contains_pointer()
                && current::pressed_on_bar(ui, bar_rect)
            {
                lit = None;
            }
            if lit.is_some_and(|(title, keys)| title == response.id && keys && takes) {
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    lit = None;
                } else if let Some(way) = Bar::take_arrow(ui) {
                    lit = bar.go_from(ui, response.rect.center().x, way);
                }
            }
            let enabled = response.enabled();
            bar.title(
                ui,
                (response.id, response.id),
                response.rect,
                (enabled, true),
            );
            bar.set_lit(ui, lit);
            response
        })
        .inner
    }
}

/// Lays the look of a title of a menu bar, `last` its response of the pass before, into the
/// scope of `ui`: the open look where `open`, the disabled one in a disabled bar, `HOVER` too
/// under the pointer where the menus are Qt's ([`q_menu`]), its label in the theme's disabled text
/// where neither a colour nor an opacity of its own dims it (`native_theme_egui::disabled_label`);
/// and the state it asked the theme for.
fn title_look(
    ui: &mut egui::Ui,
    r: &ResolvedTheme,
    last: Option<&egui::Response>,
    open: bool,
) -> WidgetState {
    let mut state = WidgetState::NONE;
    if !ui.is_enabled() {
        state |= WidgetState::DISABLED;
        if q_menu(r) && last.is_some_and(|last| last.contains_pointer()) {
            state |= WidgetState::HOVER;
        }
    }
    if open {
        state |= WidgetState::OPEN;
    }
    if !state.is_empty() {
        let part = r.menu_bar.item(state);
        let label = if state.contains(WidgetState::DISABLED) {
            let (alpha, ground) = (ui.visuals().disabled_alpha(), ui.stack().bg_color());
            let item = |q: StyleQuery| r.menu_bar.item(q);
            disabled_label(r, state, alpha, ground, item, |q| r.menu_bar.item_label(q))
        } else {
            r.menu_bar.item_label(state)
        };
        let label = reads::text_color_of(&label);
        let w = &mut ui.visuals_mut().widgets;
        let mut entry = if open { w.open } else { w.inactive };
        lay(&mut entry, &part, label);
        (w.inactive, w.hovered, w.active) = (entry, entry, entry);
    }
    state
}

/// `part`'s fill, line and corners and the colour `text` laid over `entry`, each where stated.
fn lay(entry: &mut egui::style::WidgetVisuals, part: &PartStyle, text: Option<egui::Color32>) {
    let mut unmapped = Vec::new();
    if let Some(fill) = reads::fill(part, "menu_bar.item.fill", &mut unmapped) {
        (entry.bg_fill, entry.weak_bg_fill) = (fill, fill);
    }
    if let Some(width) = reads::stroke_width_of(part) {
        entry.bg_stroke.width = width;
    }
    if let Some(color) = reads::stroke_color_of(part) {
        entry.bg_stroke.color = color;
    }
    if let Some(radius) = reads::radius_of(part) {
        entry.corner_radius = to_corner_radius(entry.corner_radius, radius);
    }
    if let Some(text) = text {
        entry.fg_stroke.color = text;
    }
}

/// A context menu opened at the pointer by a secondary click on its target, as egui's
/// `Popup::context_menu`, where the installed theme says so as KDE's Qt opens and closes one on
/// X11: at the place `native_theme_egui::context_menu_place` gives where the theme states
/// `layout.popup_placement` `GlobalRounded` (the pointer's global logical position rounded, the
/// menu flipped or slid at the window's edges; kde-more.md K701 to K703), and closed by a press
/// outside it that reaches no widget where it states `layout.context_menu_dismissal`
/// `OutsidePressConsumed` (`native_theme_egui::consume_outside_press`, K705, K706). Elsewhere it
/// is egui's own. Its rows are the caller's ([`Item`], [`SubMenu`], [`separator`]).
///
/// egui's own `Response::context_menu` keeps egui's place and lets the press through.
///
/// The keyboard opens it where the application asks ([`ContextMenu::by_key`]), as an item view
/// does at its Menu key (the `tables` feature's `table::Look::menu_key_point`).
pub struct ContextMenu<'a> {
    target: &'a egui::Response,
    style: Option<egui::style::StyleModifier>,
    by_key: Option<egui::Pos2>,
}

impl<'a> ContextMenu<'a> {
    /// The context menu of `target`.
    pub fn new(target: &'a egui::Response) -> Self {
        Self {
            target,
            style: None,
            by_key: None,
        }
    }

    /// Opens the menu in this pass where `point` is `Some`, a key's event at that point in the
    /// window: where the theme states `layout.popup_placement` `GlobalRounded`, at the place
    /// `native_theme_egui::context_menu_place_by_key` gives for it and the pointer's last place
    /// the window saw (kde-more.md K1185, K1186), elsewhere its top left corner at `point`.
    #[must_use]
    pub fn by_key(mut self, point: Option<egui::Pos2>) -> Self {
        self.by_key = point;
        self
    }

    /// The menu's style, as `egui::Popup::style`: the connector's `Role::Menu` modifier frames
    /// it from `menu.panel`.
    #[must_use]
    pub fn style(mut self, style: impl Into<egui::style::StyleModifier>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Shows the menu while it is open, its rows laid by `add`.
    pub fn show<R>(self, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<egui::InnerResponse<R>> {
        let ctx = &self.target.ctx;
        let mut popup = egui::Popup::context_menu(self.target);
        if let Some(style) = self.style {
            popup = popup.style(style);
        }
        let id = popup.get_id();
        // where the pointer was when the menu opened, as egui's own anchor keeps it
        let key = id.with("native-theme-egui-widgets/context-pointer");
        // the point a key opened it at, and the pointer's last place the window saw then
        let by_key = id.with("native-theme-egui-widgets/context-key");
        let seen = id.with("native-theme-egui-widgets/context-seen");
        if let Some(at) = ctx.input(|i| i.pointer.latest_pos()) {
            ctx.data_mut(|d| d.insert_temp(seen, at));
        }
        if self.target.secondary_clicked()
            && let Some(at) = ctx.pointer_hover_pos()
        {
            ctx.data_mut(|d| {
                d.insert_temp(key, at);
                d.remove_temp::<(egui::Pos2, Option<egui::Pos2>)>(by_key);
            });
        } else if let Some(point) = self.by_key {
            let pointer = ctx.data(|d| d.get_temp::<egui::Pos2>(seen));
            ctx.data_mut(|d| d.insert_temp(by_key, (point, pointer)));
            popup = popup.open_memory(egui::SetOpenCommand::Bool(true));
        }
        let size = egui::AreaState::load(ctx, id).and_then(|state| state.size);
        let place = match ctx.data(|d| d.get_temp::<(egui::Pos2, Option<egui::Pos2>)>(by_key)) {
            Some((point, pointer)) => {
                native_theme_egui::context_menu_place_by_key(ctx, point, pointer, size)
                    .or(Some(point))
            }
            None => ctx
                .data(|d| d.get_temp::<egui::Pos2>(key))
                .and_then(|at| native_theme_egui::context_menu_place(ctx, at, size)),
        };
        if let Some(at) = place {
            popup = popup
                .anchor(egui::PopupAnchor::Position(at))
                .align(egui::RectAlign::BOTTOM_START)
                .align_alternatives(&[]);
        }
        if current::Model::in_ctx(ctx).is_some() {
            current::watch(ctx);
            if popup.is_open() {
                // what the menu is of did not open it: the focus stays where it was
                current::shows(ctx, id, |_| None);
            }
        }
        let add = |ui: &mut egui::Ui| keyboard::apart(ctx, || add(ui));
        let shown = keyboard::given(ctx, || popup.show(add))?;
        current::use_keys(ctx);
        current::asked(ctx, id, shown.response.layer_id);
        let rect = shown.response.rect;
        let _ = native_theme_egui::consume_outside_press(ctx, id, rect, Role::Menu);
        Some(shown)
    }
}

/// A line between groups of a menu's items: `menu.separator(NONE)`'s fill, `DISABLED`'s in a
/// disabled menu, as high as its `min_size[1]`, with its margin above and below and its inset at both ends (its left and
/// right margin). Painted here, as egui's `Separator` centres its line in its room and shrinks
/// both ends alike; a side of the margin it leaves unstated is egui's own for that side. Where
/// the theme states no fill or height, egui's own `Ui::separator`. The row after it is as far
/// from it as from an item ([`Item`]).
pub fn separator(ui: &mut egui::Ui) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|a| a.resolved(ui.ctx()));
    let response = apart(ui, r, |ui| separator_in(ui, r));
    scroll::record(ui, response.id, response.rect, false);
    response
}

/// [`separator`] under the theme `r`.
fn separator_in(ui: &mut egui::Ui, r: Option<&ResolvedTheme>) -> egui::Response {
    let enabled = ui.is_enabled();
    let Some(line) = r.and_then(|r| Line::of(r, enabled)) else {
        return ui.separator();
    };
    let height = line.top + line.width + line.bottom;
    // as egui's `Separator`: no width of its own in a sizing pass, so that a menu is as wide as
    // its items, and the room's whole width after it
    let width = if ui.is_sizing_pass() {
        0.0
    } else {
        ui.available_size_before_wrap().x
    };
    let (rect, response) = ui.allocate_at_least(egui::vec2(width, height), egui::Sense::hover());
    line.paint(
        ui,
        rect.left() + line.left,
        rect.right() - line.right,
        rect.top() + line.top,
    );
    response
}

/// The room egui's own `Separator` takes across its line, the line centred in it
/// (`egui-0.38.0/src/theme/default_style.rs`, `impl StyleProvider<SeparatorStyle> for
/// DefaultStyle`, `spacing`; `SeparatorStyle` is public only under the feature `experimental`,
/// so no runtime value reads it).
const EGUI_SEPARATOR_SPACING: f32 = 6.0;

/// How far egui's own `Separator` draws its line past each end of its room
/// (`egui-0.38.0/src/widgets/separator.rs`, `Separator::default`, `grow`).
const EGUI_SEPARATOR_GROW: f32 = 0.0;

/// A menu's separator line, as the theme states it.
#[derive(Clone, Copy, Debug)]
struct Line {
    color: egui::Color32,
    width: f32,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

impl Line {
    /// `menu.separator(NONE)`'s line, `(DISABLED)`'s in a menu disabled as a whole, not `enabled`,
    /// where the theme states its fill and height; each side of
    /// its margin as stated, and a side it leaves unstated egui's own `Separator`'s for that
    /// side alone: above and below half of its room less half the line
    /// ([`EGUI_SEPARATOR_SPACING`], none where the line is wider), at the ends its line's reach
    /// past the room ([`EGUI_SEPARATOR_GROW`]).
    fn of(r: &ResolvedTheme, enabled: bool) -> Option<Self> {
        let part = r.menu.separator(if enabled {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        });
        let mut unmapped = Vec::new();
        let color = reads::fill(&part, "menu.separator.fill", &mut unmapped)?;
        let [_, height] = part.min_size;
        let width = height.and_then(scope::length)?;
        let side = |bit: PartStated, v: f32| {
            part.stated
                .contains(bit)
                .then_some(v)
                .and_then(scope::length)
        };
        let across = (0.5 * (EGUI_SEPARATOR_SPACING - width)).max(0.0);
        let end = -EGUI_SEPARATOR_GROW;
        let m = &part.margin;
        Some(Self {
            color,
            width,
            top: side(PartStated::MARGIN_TOP, m.top).unwrap_or(across),
            right: side(PartStated::MARGIN_RIGHT, m.right).unwrap_or(end),
            bottom: side(PartStated::MARGIN_BOTTOM, m.bottom).unwrap_or(across),
            left: side(PartStated::MARGIN_LEFT, m.left).unwrap_or(end),
        })
    }

    /// The line from `left` to `right`, its top at `top`.
    fn paint(self, ui: &egui::Ui, left: f32, right: f32, top: f32) {
        let rect = egui::Rect::from_x_y_ranges(left..=right, top..=top + self.width);
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::ZERO, self.color);
    }
}

/// A heading inside a menu: `text` in `menu.section_label`'s colour and size, and the
/// separator's line after it.
///
/// Where the theme states `menu.section` (K89), the heading is the item's width and
/// `menu.section.min_height` high at least; its text stands inside `menu.section.padding`,
/// centred across the room the padding leaves, and the separator's line, its colour and width,
/// runs from `menu.section.gap` after the text's advance to the padding's trailing side, on the
/// text's middle; from right to left (`ThemeContext::direction`) the mirror image. Otherwise it
/// is egui's own heading, the text a label, egui's own `Spacing::menu_margin` from the panel's
/// sides where the panel's own padding is less, from right to left at its right, and
/// `Ui::separator` under it, the separator in the line the theme gives egui's. The text is drawn
/// in the family the atlas draws `menu.section_label` in (`ThemeAtlas::font_family`), its own face where the heading states
/// another family, weight or slant than the body's (kde-breeze's weight 700, K89) and the
/// atlas's font plan has one; its colour unstated, the weak text of `Ui::weak`. The row after it
/// is as far from it as from an item ([`Item`]).
pub fn section(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|a| a.resolved(ui.ctx()));
    let response = apart(ui, r, |ui| section_in(ui, atlas.as_ref(), r, text));
    scroll::record(ui, response.id, response.rect, false);
    response
}

/// [`section`] under the theme `r` of `atlas`.
fn section_in(
    ui: &mut egui::Ui,
    atlas: Option<&ThemeAtlas>,
    r: Option<&ResolvedTheme>,
    text: &str,
) -> egui::Response {
    let label = r.map(|r| &r.menu.section_label);
    let mut rich = egui::RichText::new(text);
    if let Some((atlas, label)) = atlas.zip(label) {
        rich = rich.family(atlas.font_family(label));
    }
    rich = match label.and_then(reads::text_color_of) {
        Some(color) => rich.color(color),
        None => rich.weak(),
    };
    if let Some(size) = label
        .filter(|l| l.stated.contains(TextStated::SIZE_PX))
        .and_then(|l| scope::length(l.size_px))
    {
        rich = rich.size(capped(atlas, size));
    }
    if let Some((r, room)) = r.and_then(|r| Some(r).zip(SectionRoom::of(r))) {
        let rtl = r.context.direction == Direction::Rtl;
        let line = Line::of(r, ui.is_enabled());
        return text::settled(ui, label, |ui| room.show(ui, rich, line, rtl));
    }
    // egui's own heading: the label, and the separator under it. The label stands
    // `Spacing::menu_margin` from the frame's edge in a menu of egui's own, of which the menu's
    // panel gives what its own margin is
    let own = egui::Style::default().spacing.menu_margin;
    let given = ui.spacing().menu_margin;
    let room = egui::Margin {
        left: own.left.saturating_sub(given.left).max(0),
        right: own.right.saturating_sub(given.right).max(0),
        ..egui::Margin::ZERO
    };
    let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
    let layout = if rtl && !ui.is_sizing_pass() {
        egui::Layout::top_down_justified(egui::Align::Max)
    } else {
        *ui.layout()
    };
    let label = egui::Label::new(rich).selectable(false);
    let heading = egui::Frame::new()
        .inner_margin(room)
        .show(ui, |ui| ui.with_layout(layout, |ui| ui.add(label)).inner);
    let _ = ui.separator();
    heading.inner
}

/// A heading's room as `menu.section` states it: the padding round the text and the line, the
/// least height, and the gap from the text's advance to the line.
#[derive(Clone, Copy, Debug)]
struct SectionRoom {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
    min_height: f32,
    gap: f32,
}

impl SectionRoom {
    /// `menu.section`, where the theme states it with every length usable.
    fn of(r: &ResolvedTheme) -> Option<Self> {
        let s = r.menu.section?;
        Some(Self {
            top: scope::length(s.padding.top)?,
            right: scope::length(s.padding.right)?,
            bottom: scope::length(s.padding.bottom)?,
            left: scope::length(s.padding.left)?,
            min_height: scope::length(s.min_height)?,
            gap: scope::length(s.gap)?,
        })
    }

    /// The heading `rich` in this room, the separator's `line` after it where the theme states
    /// one, else egui's own separator under it; mirrored where `rtl`.
    fn show(
        self,
        ui: &mut egui::Ui,
        rich: egui::RichText,
        line: Option<Line>,
        rtl: bool,
    ) -> egui::Response {
        let galley = egui::WidgetText::from(rich).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::FontSelection::Default,
        );
        let text = galley.size();
        let least = self.left + text.x + self.gap + self.right;
        // as egui's `Separator`: the text's room alone in a sizing pass, so that a menu is as
        // wide as its items, and the room's whole width after it
        let width = if ui.is_sizing_pass() {
            least
        } else {
            ui.available_size_before_wrap().x.max(least)
        };
        let height = (self.top + text.y + self.bottom).max(self.min_height);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        let inner = egui::Rect::from_min_max(
            egui::pos2(rect.left() + self.left, rect.top() + self.top),
            egui::pos2(rect.right() - self.right, rect.bottom() - self.bottom),
        );
        let middle = inner.center().y;
        let x = if rtl {
            inner.right() - text.x
        } else {
            inner.left()
        };
        let label = galley.text().to_owned();
        if ui.is_rect_visible(rect) {
            ui.painter().galley(
                egui::pos2(x, middle - 0.5 * text.y),
                galley,
                ui.visuals().text_color(),
            );
            if let Some(line) = line {
                let (left, right) = if rtl {
                    (inner.left(), x - self.gap)
                } else {
                    (x + text.x + self.gap, inner.right())
                };
                if left < right {
                    line.paint(ui, left, right, middle - 0.5 * line.width);
                }
            }
        }
        if line.is_none() {
            let _ = ui.separator();
        }
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
        response
    }
}

/// An item's line box above a text scale of 1, by the rule every stated row height takes (the
/// ledger's M9-150; the expander's `line`): `menu.item_label(NONE)`'s own `line_height` where
/// the theme states one, else its size times `typography.line_height_multiplier`, each of which
/// holds the text scale already, rounded up. `None` at a text scale of 1 or less, where the
/// stated height is the item's, and where the theme states neither.
fn line(r: &ResolvedTheme) -> Option<f32> {
    if r.context.text_scale <= 1.0 {
        return None;
    }
    let label = r.menu.item_label(WidgetState::NONE);
    if label.stated.contains(TextStated::LINE_HEIGHT) {
        return Some(label.line_height.ceil());
    }
    label
        .stated
        .contains(TextStated::SIZE_PX)
        .then(|| (label.size_px * r.typography.line_height_multiplier).ceil())
}

/// The state a row is drawn in: `DISABLED` where not `enabled`; else `HOVER` under the pointer
/// and while it holds the focus, `OPEN | HOVER` while its submenu is `open`, and `PRESSED`
/// added while a pointer button is down on it.
fn row_state(enabled: bool, pass: WidgetState, open: bool) -> WidgetState {
    if !enabled {
        return WidgetState::DISABLED;
    }
    let pressed = pass.contains(WidgetState::PRESSED);
    let hovered = pressed
        || pass.intersects(WidgetState::HOVER | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE);
    let mut state = WidgetState::NONE;
    if open {
        state = state.union(WidgetState::OPEN | WidgetState::HOVER);
    }
    if hovered {
        state = state.union(WidgetState::HOVER);
    }
    if pressed {
        state = state.union(WidgetState::PRESSED);
    }
    state
}

/// An icon style's size, where stated and finite.
fn icon_size(icon: &IconStyle) -> Option<f32> {
    icon.stated
        .contains(IconStated::SIZE)
        .then_some(icon.size)
        .and_then(scope::length)
}

/// An icon style's opacity, where stated.
fn icon_opacity(icon: &IconStyle) -> Option<f32> {
    icon.stated
        .contains(IconStated::OPACITY)
        .then_some(icon.opacity)
}

/// An icon style's pen, where stated and finite.
fn icon_pen(icon: &IconStyle) -> Option<f32> {
    icon.stated
        .contains(IconStated::STROKE_WIDTH)
        .then_some(icon.stroke_width)
        .flatten()
        .and_then(scope::length)
}

/// The side of a part's square box, `min_size[0]` where stated.
fn box_side(part: &PartStyle) -> Option<f32> {
    part.min_size[0].and_then(scope::length)
}

/// Whether a menu's last pass, or this one so far, had an item of a kind.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    pass: u64,
    this: bool,
    last: bool,
}

/// Whether the menu of `ui` has a checkable item, recording that this item is one where
/// `checkable`.
fn menu_has_checkable(ui: &egui::Ui, checkable: bool) -> bool {
    menu_has(ui, "native_theme_egui_widgets::menu::checkable", checkable)
}

/// Whether the menu of `ui` has an item with an icon, recording that this item has one where
/// `icon`.
fn menu_has_icon(ui: &egui::Ui, icon: bool) -> bool {
    menu_has(ui, "native_theme_egui_widgets::menu::icon", icon)
}

/// Whether the menu of `ui` has an item with a shortcut, recording that this item has one where
/// `shortcut`.
fn menu_has_shortcut(ui: &egui::Ui, shortcut: bool) -> bool {
    menu_has(ui, "native_theme_egui_widgets::menu::shortcut", shortcut)
}

/// Whether the menu of `ui` had an item of the kind `kind` names in its last pass or has one in
/// this pass so far, recording that this item is one where `this`.
fn menu_has(ui: &egui::Ui, kind: &'static str, this: bool) -> bool {
    let key = find_menu_root(ui).unique_id.with(kind);
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|d| {
        let mut seen: Seen = d.get_temp(key).unwrap_or_default();
        if seen.pass != pass {
            seen = Seen {
                pass,
                this: false,
                last: seen.this,
            };
        }
        seen.this |= this;
        d.insert_temp(key, seen);
        seen.this || seen.last
    })
}

/// The widest item of a menu, without what the whole menu adds to it, and its widest shortcut.
#[derive(Clone, Copy, Debug, Default)]
struct Widest {
    item: f32,
    shortcut: f32,
}

impl Widest {
    fn with(self, other: Self) -> Self {
        Self {
            item: self.item.max(other.item),
            shortcut: self.shortcut.max(other.shortcut),
        }
    }
}

/// The [`Widest`] of a menu in the pass before `pass`, none where it was not drawn in it, and in
/// `pass` so far.
#[derive(Clone, Copy, Debug, Default)]
struct Widths {
    pass: u64,
    this: Widest,
    last: Widest,
}

/// The width of a row where the theme states its menu's.
#[derive(Clone, Copy, Debug)]
struct Ruled {
    /// The least width of the row: its menu's inside the panel, by what its rows so far take.
    width: f32,
    /// The least room between its label and its shortcut, none where it has none.
    between: f32,
}

impl Ruled {
    /// The row of the menu of `ui` of a `label` and a `shortcut` in `font`, by
    /// `menu.width_columns`' rule (kde-more.md K897 to K903, K938): the widest item, each
    /// `menu.label_inset`, its label's natural width ([`text::QtWidth::Natural`]) and, where it
    /// has a shortcut, `menu.shortcut_gap` and its trailing padding, else
    /// `menu.trailing_padding_without_shortcuts`; the room of `icons` and of `checks` where the
    /// menu has one; and the widest shortcut's whole-pixel advance. What the rows after this one
    /// add is its menu's last pass's; the last row of a menu's first pass, its sizing one, knows
    /// every row. `None`, the row egui's own width, where the theme states no such rule or a part
    /// of it, or the label or the shortcut cannot be measured.
    fn of(
        ui: &egui::Ui,
        r: &ResolvedTheme,
        font: &egui::FontId,
        (label, shortcut): (&str, Option<&str>),
        (icons, checks): (bool, bool),
    ) -> Option<Self> {
        let menu = &r.menu;
        let [icon_room, check_room] = menu.width_columns?;
        let inset = menu.label_inset.and_then(scope::length)?;
        let [_, right, _, left] = padding_of(&menu.item(NONE));
        let words = text::as_qt_label(label);
        let words = text::qt_width(ui.ctx(), font, &words, text::QtWidth::Natural)?;
        let (gap, end, key) = match shortcut {
            Some(shortcut) => {
                let trailing = if r.context.direction == Direction::Rtl {
                    left
                } else {
                    right
                };
                (
                    menu.shortcut_gap.and_then(scope::length)?,
                    trailing.and_then(scope::length)?,
                    text::whole_advance(ui.ctx(), font, shortcut)?,
                )
            }
            None => (
                0.0,
                menu.trailing_padding_without_shortcuts
                    .and_then(scope::length)?,
                0.0,
            ),
        };
        let root = find_menu_root(ui)
            .unique_id
            .with("native_theme_egui_widgets::menu::widest");
        let pass = ui.ctx().cumulative_pass_nr();
        let own = Widest {
            item: inset + words + gap + end,
            shortcut: key,
        };
        let widest = ui.data_mut(|d| {
            let mut widths: Widths = d.get_temp(root).unwrap_or_default();
            if widths.pass != pass {
                let drawn = widths.pass.checked_add(1) == Some(pass);
                widths = Widths {
                    pass,
                    this: Widest::default(),
                    last: if drawn {
                        widths.this
                    } else {
                        Widest::default()
                    },
                };
            }
            widths.this = widths.this.with(own);
            d.insert_temp(root, widths);
            widths.this.with(widths.last)
        });
        let mut width = widest.item + widest.shortcut;
        if icons {
            width += scope::length(icon_room)?;
        }
        if checks {
            width += scope::length(check_room)?;
        }
        Some(Self {
            width,
            // egui lays a shortcut in whole pixels, up to one wider than its rounded advance
            between: (gap - 1.0).max(0.0),
        })
    }
}

/// A check box in the square `rect` as a checkable item's is painted, `checkbox.indicator` in
/// the state `q` with `CHECKED` where `on`, its mark the theme's: a checkable list row's box
/// ([`crate::list::CheckRow`]).
pub(crate) fn paint_check_box(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    rect: egui::Rect,
    (q, on): (WidgetState, bool),
) {
    Indicator {
        check: Check::Box(on),
        style: None,
        in_menu: false,
        color: None,
        q,
    }
    .paint(ui, r, rect);
}

/// The side of the square egui draws its own mark of `role`'s indicator in, a check box's or a
/// radio button's: their scope's `icon_width_inner`, not the menu's.
fn inner_width(ui: &egui::Ui, role: Role) -> f32 {
    let mut style = (**ui.style()).clone();
    if let Some(own) = role_modifier(ui, role, RoleVariant::Normal) {
        own.apply(&mut style);
    }
    style.spacing.icon_width_inner
}

/// The indicator of a checkable item in the item's state `q`.
#[derive(Clone, Copy)]
struct Indicator {
    check: Check,
    style: Option<MenuCheckStyle>,
    /// Whether a menu's item shows it, whose check mark may have a shape of its own.
    in_menu: bool,
    /// The colour of a mark alone (`MenuCheckStyle::Mark`); `None` for one in its box.
    color: Option<egui::Color32>,
    q: WidgetState,
}

/// The side of a mark of `styles`, the first that states a size.
fn mark_side(styles: [&IconStyle; 2]) -> Option<f32> {
    styles.into_iter().find_map(icon_size)
}

/// A check mark in the middle of `rect`: `shape`, in a square of the size and in the pen of the
/// first of `styles` that states each, in `color`, the size `rect`'s width, the pen and the
/// colour egui's own where none is given; egui's own mark (`egui/src/widgets/checkbox.rs`), as
/// wide as a check box's under this theme ([`inner_width`]), where there is no shape to draw.
pub(crate) fn check_mark(
    ui: &egui::Ui,
    rect: egui::Rect,
    shape: Option<&MarkShape>,
    styles: [&IconStyle; 2],
    color: Option<egui::Color32>,
) {
    let own = ui.visuals().widgets.inactive.fg_stroke;
    let pen = styles.into_iter().find_map(icon_pen);
    let stroke = egui::Stroke::new(pen.unwrap_or(own.width), color.unwrap_or(own.color));
    let side = mark_side(styles).unwrap_or(rect.width());
    let square = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side));
    let drawn = shape
        .filter(|m| marks::known(m))
        .and_then(|m| marks::shape(ui.ctx(), square, m, 0.0, stroke))
        .unwrap_or_else(|| {
            let side = egui::Vec2::splat(inner_width(ui, Role::Checkbox));
            let small = egui::Rect::from_center_size(rect.center(), side);
            egui::Shape::line(
                vec![
                    small.left_center(),
                    small.center_bottom(),
                    small.right_top(),
                ],
                stroke,
            )
        });
    ui.painter().add(drawn);
}

/// How wide the mark of `styles` is drawn by [`check_mark`] in a `Ui` whose indicators are
/// egui's: the stated size, else `Spacing::icon_width`.
pub(crate) fn check_side(ui: &egui::Ui, styles: [&IconStyle; 2]) -> f32 {
    mark_side(styles).unwrap_or(ui.spacing().icon_width)
}

impl Indicator {
    /// The item's state, with `CHECKED` where checked.
    fn query(&self) -> WidgetState {
        if self.check.on() {
            self.q.union(WidgetState::CHECKED)
        } else {
            self.q
        }
    }

    /// Its side: `checkbox.indicator`'s or `radio.indicator`'s size where stated (the mark's for
    /// `Mark`), else egui's `Spacing::icon_width`.
    fn side(&self, ui: &egui::Ui, r: &ResolvedTheme) -> f32 {
        let q = self.query();
        let stated = match (self.style, self.check) {
            (Some(MenuCheckStyle::Mark), _) => {
                mark_side([&r.menu.check(q), &r.checkbox.checkmark(q)])
            }
            (_, Check::Box(_)) => box_side(&r.checkbox.indicator(q)),
            (_, Check::Radio(_)) => box_side(&r.radio.indicator(q)),
        };
        stated.unwrap_or(ui.spacing().icon_width)
    }

    /// The room it leads a row in where the theme states no `menu.check_column`: as wide as the
    /// wider of a check box's and a radio's, so that the labels of a menu with both start in one
    /// column.
    fn lead(self, ui: &egui::Ui, r: &ResolvedTheme) -> egui::Vec2 {
        let on = self.check.on();
        let side = |check| Self { check, ..self }.side(ui, r);
        let width = side(Check::Box(on)).max(side(Check::Radio(on)));
        egui::vec2(width, self.side(ui, r))
    }

    /// The check mark in the box `rect`: `marks.check`, or `menu.check_shape` in its place in a
    /// menu, in `checkbox.checkmark(q)`'s size, pen and colour; one alone (`color`) in
    /// `menu.check(q)`'s size and pen where stated and in that colour ([`check_mark`]).
    fn mark(&self, ui: &egui::Ui, r: &ResolvedTheme, rect: egui::Rect) {
        let q = self.query();
        let box_s = r.checkbox.checkmark(q);
        let own = r.menu.check_shape.as_ref().filter(|_| self.in_menu);
        let shape = own.or(r.marks.check.as_ref());
        match self.color {
            Some(color) => {
                check_mark(ui, rect, shape, [&r.menu.check(q), &box_s], Some(color));
            }
            None => check_mark(ui, rect, shape, [&box_s, &box_s], reads::icon(&box_s)),
        }
    }

    /// The indicator in the square `rect`.
    fn paint(&self, ui: &egui::Ui, r: &ResolvedTheme, rect: egui::Rect) {
        let q = self.query();
        let on = self.check.on();
        if self.style == Some(MenuCheckStyle::Mark) {
            if on {
                self.mark(ui, r, rect);
            }
            return;
        }
        let mut unmapped = Vec::new();
        let own = ui.visuals().widgets.inactive;
        let (part, home) = match self.check {
            Check::Box(_) => (r.checkbox.indicator(q), "checkbox.indicator.fill"),
            Check::Radio(_) => (r.radio.indicator(q), "radio.indicator.fill"),
        };
        let fill = reads::fill(&part, home, &mut unmapped).unwrap_or(own.bg_fill);
        let stroke = egui::Stroke::new(
            reads::stroke_width_of(&part).unwrap_or(own.bg_stroke.width),
            reads::stroke_color_of(&part).unwrap_or(own.bg_stroke.color),
        );
        let painter = ui.painter();
        match self.check {
            Check::Box(_) => {
                let radius = reads::radius_of(&part)
                    .map(|v| to_corner_radius(own.corner_radius, v))
                    .unwrap_or(own.corner_radius);
                let outline = Outline::stated_box(rect, &part, radius);
                let bed = (under_line(&part), line_inset(&part));
                outline.paint_part(painter, &part, Some(fill), stroke, bed);
                if on {
                    self.mark(ui, r, rect);
                }
            }
            Check::Radio(_) => {
                let circle = Outline::Circle(rect.center(), 0.5 * rect.width());
                let bed = (under_line(&part), line_inset(&part));
                circle.paint_part(painter, &part, Some(fill), stroke, bed);
                if on {
                    let dot = r.radio.dot(q);
                    let color = reads::fill(&dot, "radio.dot.fill", &mut unmapped)
                        .unwrap_or(own.fg_stroke.color);
                    let radius = match box_side(&dot) {
                        Some(side) => 0.5 * side,
                        None => inner_width(ui, Role::Radio) / EGUI_DOT_DIVISOR,
                    };
                    painter.circle_filled(rect.center(), radius, color);
                }
            }
        }
    }
}

/// A row of a menu in the theme's look of its state, with the submenu's `arrow` where asked,
/// its submenu `open` or not.
fn draw(ui: &mut egui::Ui, row: Row<'_>, arrow: bool, open: bool) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let Some(r) = atlas.as_ref().and_then(|a| a.resolved(ui.ctx())) else {
        return stock(ui, row, arrow, open);
    };
    register_popup(ui, Role::Menu);
    let Row {
        atoms,
        icon,
        icon_selected,
        icon_disabled,
        shortcut,
        check,
        enabled,
        marked,
    } = row;
    let id = ui.next_auto_id();
    let menu_id = find_menu_root(ui).unique_id;
    let entries = (enabled && ui.is_enabled(), arrow);
    mnemonic::lay(
        ui.ctx(),
        menu_id,
        id,
        marked.as_ref().map(Marked::mark),
        entries,
    );
    // a row disabled here, in an enabled `Ui`, is drawn in a disabled scope, so that it takes no
    // click and no focus; a disabled `Ui` has disabled it already, and a second `Ui::disable`
    // would fade it twice (`egui-0.38.0/src/ui.rs`, `Ui::disable`)
    let disabled_here = !enabled && ui.is_enabled();
    let enabled = enabled && ui.is_enabled();
    let rtl = r.context.direction == Direction::Rtl;
    let model = current::Model::of(r);
    if enabled && model == Some(current::Model::AppKit) {
        let words = match &marked {
            Some(marked) => marked.shown(),
            None => atoms.text().map(String::from).unwrap_or_default(),
        };
        current::say(ui.ctx(), menu_id, id, words);
    }
    let pass = if enabled {
        look::pass_state(ui, id)
    } else {
        WidgetState::DISABLED
    };
    let pass = if lights_one_row(r) {
        current::state(ui, id, arrow, rtl, model, pass)
    } else {
        pass
    };
    let q = row_state(enabled, pass, open);
    let menu = &r.menu;
    let part = menu.item(q);
    let rest = menu.item(WidgetState::NONE);
    let label = reads::text_color_of(&menu.item_label(q));
    let label_rest = reads::text_color_of(&menu.item_label(WidgetState::NONE));
    let mut unmapped = Vec::new();
    let own_pen = ui.visuals().widgets.inactive.fg_stroke.width;
    let text_color = label.unwrap_or_else(|| ui.visuals().text_color());

    // where the theme states another colour or opacity for a disabled item, that is final: the
    // opacity `Ui::disable` multiplies by `Visuals::disabled_alpha` is given back, and a part the
    // theme dims by nothing else takes it by its colour
    let own_label = !enabled && label != label_rest;
    let own_icon = !enabled && icon_opacity(&menu.icon(q)) != icon_opacity(&menu.icon(NONE));
    // a mark alone, no box: in `menu.check`'s colour, where unstated in the item's text's
    let alone = menu.check_style == Some(MenuCheckStyle::Mark) && check.is_some_and(Check::on);
    let on = |q: WidgetState| reads::icon(&menu.check(q.union(WidgetState::CHECKED)));
    let own_check = !enabled && alone && on(q) != on(NONE);
    let own = own_label || own_icon || own_check;
    let alpha = ui.visuals().disabled_alpha();
    let undimmed = outer_fade(ui).map_or(ui.opacity(), |(_, before)| before);
    let dim = |stated: bool, color: egui::Color32| {
        if own && !stated {
            color.gamma_multiply(alpha)
        } else {
            color
        }
    };
    let text_color = dim(own_label, text_color);

    // the frame: the state's look, the resting item's paddings and height
    let padding = ui.spacing().button_padding;
    let [top, right, bottom, left] = padding_of(&rest);
    let checks = menu_has_checkable(ui, check.is_some());
    let column = menu
        .check_column
        .filter(|_| checks)
        .and_then(|[at, room]| scope::length(at).zip(scope::length(room)));
    // the label's inset in a menu without icons in place of the leading padding (K41, K89), and
    // the check column's room on the leading side: the left, from right to left the right
    let (mut left, mut right) = (left.unwrap_or(padding.x), right.unwrap_or(padding.x));
    let icons = menu_has_icon(ui, icon.is_some() || icon_selected.is_some());
    if let Some(inset) = menu.label_inset.filter(|_| !icons).and_then(scope::length) {
        if rtl {
            right = inset;
        } else {
            left = inset;
        }
    }
    // a menu none of whose items has a shortcut ends its items in
    // `menu.trailing_padding_without_shortcuts` (K873), a submenu's arrow standing in it, and by
    // the rule of `menu.width_columns` so does an item without one beside another's shortcut
    // (K897, K899); the item's trailing padding where unstated
    if let Some(room) = menu
        .trailing_padding_without_shortcuts
        .filter(|_| {
            !menu_has_shortcut(ui, shortcut.is_some())
                || (menu.width_columns.is_some() && shortcut.is_none())
        })
        .and_then(scope::length)
    {
        if rtl {
            left = room;
        } else {
            right = room;
        }
    }
    if let Some((_, room)) = column {
        if rtl {
            right += room;
        } else {
            left += room;
        }
    }
    let margin = to_margin(
        egui::Margin::from(padding),
        [top, Some(right), bottom, Some(left)],
    );
    let mut frame = egui::Frame::new().inner_margin(margin);
    let fill = reads::fill(&part, "menu.item.fill", &mut unmapped);
    if let Some(fill) = fill {
        frame = frame.fill(dim(false, fill));
    }
    // the line inside the paddings, as egui's `ButtonStyle` lays one: a line that comes with a
    // hover moves nothing (`Frame::apply_stroke_and_expansion_without_layout_shift`)
    if let Some((width, color)) = reads::stroke_width_of(&part).zip(reads::stroke_color_of(&part)) {
        let color = dim(false, stroke_color_over(&part, color, fill));
        frame = frame
            .apply_stroke_and_expansion_without_layout_shift(egui::Stroke::new(width, color), 0.0);
    }
    // unstated, a button's of this `Ui`, as egui rounds a menu's rows
    let egui_radius = ui.visuals().widgets.hovered.corner_radius;
    let radius = reads::corners(&part, "menu.item.corners", &mut unmapped)
        .map_or(egui_radius, |radius| to_corner_radius(egui_radius, radius));
    frame = frame.corner_radius(radius);
    // a stated height grown above a text scale of 1 to hold the scaled line box and the frame's
    // margins round it, as every stated row height (the ledger's M9-150)
    let [_, height] = rest.min_size;
    let height = match (height.and_then(scope::length), line(r)) {
        (Some(stated), Some(line)) => stated.max(line + frame.total_margin().sum().y),
        (Some(stated), None) => stated,
        (None, _) => ui.spacing().interact_size.y,
    };

    // the contents: indicator, icon, text, shortcut and arrow
    let mark = on(q).map_or(text_color, |color| dim(own_check, color));
    let indicated = |check| Indicator {
        check,
        style: menu.check_style,
        in_menu: true,
        color: alone.then_some(mark),
        q,
    };
    let indicator = check.map(indicated);
    let lead = egui::IdSalt::new("native_theme_egui_widgets::menu::indicator");
    // the room of what another item of the menu leads its row with and this one has not
    let kept = |width| egui::Atom {
        size: Some(egui::vec2(width, 0.0)),
        ..Default::default()
    };
    let mut contents = egui::Atoms::new(());
    match (&indicator, column) {
        (Some(indicator), None) => {
            contents.push_right(egui::Atom::custom(lead, indicator.lead(ui, r)));
        }
        (None, None) if checks => {
            contents.push_right(kept(indicated(Check::Box(false)).lead(ui, r).x));
        }
        _ => {}
    }
    let swapped = enabled && label != label_rest;
    let picture = match (icon, icon_selected) {
        (_, Some(selected)) if swapped => Some(selected),
        (icon, _) => icon,
    };
    if let Some(picture) = picture {
        let icon = menu.icon(q);
        let picture = reads::picture(picture, (icon_disabled.filter(|_| !enabled), None), &icon);
        let tint = picture.image_options().tint;
        let picture = picture.tint(dim(own_icon, tint));
        // in its own shape in the middle of its square, as a `QMenu` reserves the icon's square
        let picture = match icon_size(&icon) {
            Some(side) => in_icon_square(picture.fit_to_exact_size(egui::Vec2::splat(side)), side),
            None => egui::Atom::from(picture),
        };
        contents.push_right(picture);
    } else if let Some(side) = icon_size(&menu.icon(q)).filter(|_| icons) {
        contents.push_right(kept(side));
    }
    let font = item_font(ui, atlas.as_ref(), r);
    // a label written with marks: laid here, shaped in pieces while the line shows
    let underlined = match marked {
        Some(marked) => {
            let shown = mnemonic::line_shown(ui, r);
            let keep = if rtl { Keep::Right } else { Keep::Left };
            let font = egui::FontSelection::FontId(font.clone());
            let galley = marked.galley(ui, r, font, shown, keep);
            contents.push_right(egui::WidgetText::from(galley.clone()));
            shown.then_some((marked, galley))
        }
        None => {
            contents.extend_right(atoms);
            None
        }
    };
    // the menu's width where the theme states it (`menu.width_columns`): the room before the
    // shortcut is then stated too, in place of the gaps egui lays round what grows, and a
    // submenu's arrow in its column adds none (K900)
    let words = contents.text().map(|t| t.to_string()).unwrap_or_default();
    let ruled = Ruled::of(ui, r, &font, (&words, shortcut.as_deref()), (icons, checks));
    let trailing = shortcut.is_some() || arrow;
    if trailing {
        let mut room = egui::Atom::grow();
        if let Some(ruled) = ruled {
            let gap = menu.icon_text_gap;
            let gaps = if shortcut.is_some() { gap + gap } else { gap };
            room.size = Some(egui::vec2(ruled.between - gaps, 0.0));
        }
        contents.push_right(room);
    }
    if let Some(shortcut) = shortcut {
        let text = egui::RichText::new(shortcut);
        let color = reads::text_color_of(&menu.shortcut(q));
        let stated = color != reads::text_color_of(&menu.shortcut(NONE));
        let color = color.unwrap_or_else(|| ui.visuals().weak_text_color());
        contents.push_right(text.color(dim(stated, color)));
    }
    // the label and the shortcut, as egui's `Button::shortcut_text` reports them
    let label_text = contents.text().map(|t| t.to_string()).unwrap_or_default();
    let arrow = arrow.then(|| {
        let icon = menu.submenu_arrow(q);
        let color = reads::icon(&icon);
        let stated = color != reads::icon(&menu.submenu_arrow(NONE));
        let beside = fade::beside_label(r, q, alpha, text_color, |q| menu.submenu_arrow(q));
        Arrow {
            side: icon_size(&icon).unwrap_or(ui.spacing().icon_width),
            color: beside.or(color.map(|color| dim(stated, color))),
            width: icon_pen(&icon).unwrap_or(own_pen),
            mark: menu
                .submenu_arrow_shape
                .clone()
                .or_else(|| r.marks.arrow.clone())
                .filter(marks::known),
            rtl,
        }
    });
    // the arrow in its column, painted in the trailing padding as the indicator is in the
    // leading one (`menu.arrow_column`, K43); unstated, the row's last content
    let arrow_column = menu
        .arrow_column
        .and_then(|[at, width]| scope::length(at).zip(scope::length(width)));
    if let (Some(arrow), None) = (arrow.clone(), arrow_column) {
        contents.push_right(egui::Atom::paint(
            egui::Vec2::splat(arrow.side),
            move |ui: &egui::Ui, args: egui::AtomPaintArgs| {
                arrow.paint(ui, args.rect, args.fallback_text_color);
            },
        ));
    }
    // from right to left the row is mirrored: indicator, icon and text from the right edge,
    // shortcut and arrow at the left
    if rtl {
        contents.reverse();
    }

    let shown = apart(ui, Some(r), |ui| {
        ui.add_enabled_ui(!disabled_here, |ui| {
            if own {
                ui.set_opacity(undimmed);
            }
            let mut contents = egui::WidgetAtom::new(contents);
            if rtl && !trailing {
                // nothing grows between the text and a shortcut to push the row's contents to
                // its far end: they stand at the right as a row's with a shortcut do
                let down = ui.layout().vertical_align();
                contents = contents.align2(egui::Align2([egui::Align::Max, down]));
            }
            let contents = contents
                .id(id)
                .sense(egui::Sense::click())
                .frame(frame)
                .fallback_font(font)
                .fallback_text_color(text_color)
                .gap(menu.icon_text_gap)
                .min_size(egui::vec2(0.0, height));
            let contents = match ruled {
                Some(ruled) => contents.min_size(egui::vec2(ruled.width, height)),
                None => contents,
            };
            let words = menu.item_label(q);
            // where the theme states `menu.label_centring` `OddPixelBelow`, the line's top on a
            // whole point, a half the lower one (K181's `centerRect`), in the room the item as
            // laid leaves less its top padding at each end: egui's middle of the paddings moved
            // down by half the bottom padding's excess over the top one, so `padding.top +
            // floor((H - 2 * padding.top - L) / 2)`; elsewhere egui's middle
            let whole = menu.label_centring == Some(WholePixelCentring::OddPixelBelow);
            let excess = 0.5 * (f32::from(margin.bottom) - f32::from(margin.top));
            let middle = |own: f32| match text::line_height(&words).filter(|_| whole) {
                Some(high) => (own - 0.5 * high + excess).floor() + 0.5 * high,
                None => own,
            };
            let first = text::next_shape(ui);
            let (shown, _) = text::settled_round(ui, Some(&words), middle, |ui| contents.show(ui));
            if let Some((marked, galley)) = &underlined {
                marked.underline(ui, r, first, galley, MnemonicLineHost::MenuEntry);
            }
            let rect = shown.response.rect;
            if let Some(indicator) = &indicator {
                let side = indicator.side(ui, r);
                let at = match column {
                    Some((at, _)) => {
                        let x = if rtl {
                            rect.right() - at - 0.5 * side
                        } else {
                            rect.left() + at + 0.5 * side
                        };
                        Some(egui::Rect::from_center_size(
                            egui::pos2(x, rect.center().y),
                            egui::Vec2::splat(side),
                        ))
                    }
                    None => shown.rect(lead).map(|room| {
                        egui::Rect::from_center_size(room.center(), egui::Vec2::splat(side))
                    }),
                };
                if let Some(at) = at {
                    indicator.paint(ui, r, at);
                }
            }
            if let (Some(arrow), Some((at, width))) = (&arrow, arrow_column) {
                let x = if rtl {
                    rect.left() + at + 0.5 * width
                } else {
                    rect.right() - at - 0.5 * width
                };
                let square = egui::Rect::from_center_size(
                    egui::pos2(x, rect.center().y),
                    egui::Vec2::splat(arrow.side),
                );
                arrow.paint(ui, square, text_color);
            }
            shown
        })
        .inner
    });
    let response = shown.response.clone();
    let role = match check {
        None => egui::Role::MenuItem,
        Some(Check::Box(_)) => egui::Role::MenuItemCheckBox,
        Some(Check::Radio(_)) => egui::Role::MenuItemRadio,
    };
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(role, enabled, &label_text);
        info.selected = check.map(Check::on);
        info
    });
    response
}

/// A submenu's arrow in a row's state: `menu.submenu_arrow_shape`, else `marks.arrow`, turned to
/// the trailing side, else egui's triangle.
#[derive(Clone)]
struct Arrow {
    /// `menu.submenu_arrow(q)`'s size, else egui's `Spacing::icon_width`.
    side: f32,
    /// Its colour and opacity, where stated.
    color: Option<egui::Color32>,
    /// Its pen, else egui's.
    width: f32,
    mark: Option<MarkShape>,
    /// Whether the theme reads from right to left: the arrow points left.
    rtl: bool,
}

impl Arrow {
    /// The arrow in the square `rect`, in `fallback` where the theme states no colour.
    fn paint(&self, ui: &egui::Ui, rect: egui::Rect, fallback: egui::Color32) {
        let turn = if self.rtl {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        let color = self.color.unwrap_or(fallback);
        let stroke = egui::Stroke::new(self.width, color);
        let shape = self
            .mark
            .as_ref()
            .and_then(|m| marks::shape(ui.ctx(), rect, m, turn, stroke))
            .unwrap_or_else(|| {
                let shape = SubMenuButton::arrow_shape(rect, color);
                if self.rtl {
                    mirrored(shape, rect)
                } else {
                    shape
                }
            });
        ui.painter().add(shape);
    }
}

/// `shape` mirrored left to right about the middle of `rect`: egui's triangle, which points
/// right.
fn mirrored(shape: egui::Shape, rect: egui::Rect) -> egui::Shape {
    let mut shape = shape;
    let middle = rect.center().x;
    if let egui::Shape::Path(path) = &mut shape {
        for p in &mut path.points {
            p.x = middle + middle - p.x;
        }
    }
    shape
}

/// An item's text font: `menu.item_label(NONE)`'s size where stated, lowered to the atlas's
/// `text_size_cap`, else the `Body` slot of the `Ui`'s style (in a menu, the `Role::Menu`
/// cell's); in the family the atlas draws `menu.item_label(NONE)` in
/// (`ThemeAtlas::font_family`), the `Body` slot's with no atlas.
fn item_font(ui: &egui::Ui, atlas: Option<&ThemeAtlas>, r: &ResolvedTheme) -> egui::FontId {
    let body = egui::TextStyle::Body.resolve(ui.style());
    let label = r.menu.item_label(WidgetState::NONE);
    let size = label
        .stated
        .contains(TextStated::SIZE_PX)
        .then_some(label.size_px)
        .and_then(scope::length)
        .filter(|s| *s > 0.0)
        .map_or(body.size, |size| capped(atlas, size));
    let family = atlas.map_or(body.family, |atlas| atlas.font_family(&label));
    egui::FontId::new(size, family)
}

/// A stated text `size` lowered to `atlas`'s `text_size_cap`, where it has one.
fn capped(atlas: Option<&ThemeAtlas>, size: f32) -> f32 {
    atlas
        .and_then(ThemeAtlas::text_size_cap)
        .map_or(size, |cap| size.min(cap))
}

/// `add`, a row of a menu ([`Item`], [`separator`], [`section`]), with the room after it the
/// room between two rows of the theme `r`: `menu.item(NONE).margin`'s top and bottom, where it
/// states both (kde-breeze's rows touch: QMenu lays each item right below the one before,
/// `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K41, K89), in place of egui's
/// `Spacing::item_spacing.y`, which `ui` puts after each widget when it allocates it; egui's
/// otherwise.
fn apart<R>(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let Some(between) = r.and_then(row_spacing) else {
        return add(ui);
    };
    let own = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = between;
    let out = add(ui);
    ui.spacing_mut().item_spacing.y = own;
    out
}

/// The room between two rows of a menu of the theme `r`, which [`Item`], [`separator`] and
/// [`section`] put after their row: `menu.item(NONE).margin`'s top and bottom, where it states
/// both; `None` otherwise, where the rows keep the `Ui`'s `Spacing::item_spacing.y`: egui's own,
/// no value of the theme's, unless the application sets it in the menu, to 0 for rows that
/// touch. For an application's own rows in a menu, to stand as far apart as these.
#[must_use]
pub fn row_spacing(r: &ResolvedTheme) -> Option<f32> {
    vertical_margin(&r.menu.item(WidgetState::NONE))
}

/// The room between two rows: `part`'s margin below and above, where it states both.
fn vertical_margin(part: &PartStyle) -> Option<f32> {
    let side = |bit: PartStated, v: f32| {
        part.stated
            .contains(bit)
            .then_some(v)
            .and_then(scope::length)
    };
    let m = &part.margin;
    Some(side(PartStated::MARGIN_TOP, m.top)? + side(PartStated::MARGIN_BOTTOM, m.bottom)?)
}

/// A row as egui's own: a `Button`, a `Checkbox` or a `RadioButton`, with the submenu's arrow
/// and its open look where asked; a marked label egui's own text, its marks stripped.
fn stock(ui: &mut egui::Ui, row: Row<'_>, arrow: bool, open: bool) -> egui::Response {
    let Row {
        mut atoms,
        icon,
        shortcut,
        check,
        enabled,
        marked,
        ..
    } = row;
    if let Some(marked) = &marked {
        atoms = egui::Atoms::new(marked.stripped(ui, egui::FontSelection::Default));
    }
    if let Some(icon) = icon {
        atoms.push_left(icon);
    }
    match check {
        Some(Check::Box(mut on)) => ui.add_enabled(enabled, egui::Checkbox::new(&mut on, atoms)),
        Some(Check::Radio(on)) => ui.add_enabled(enabled, egui::RadioButton::new(on, atoms)),
        None => {
            let mut button = egui::Button::new(atoms);
            if let Some(shortcut) = shortcut {
                button = button.shortcut_text(shortcut);
            }
            if arrow {
                button = button.right_text(SubMenuButton::arrow_atom(None));
            }
            ui.scope(|ui| {
                if open {
                    let w = &mut ui.visuals_mut().widgets;
                    w.inactive = w.open;
                }
                ui.add_enabled(enabled, button)
            })
            .inner
        }
    }
}

/// The fills the menu's items read of the theme `r` that egui cannot paint, each a
/// [`Note::Unmapped`] at its home: `menu.item`'s at rest, hovered, pressed and disabled.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    for q in [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::HOVER | WidgetState::PRESSED,
        WidgetState::DISABLED,
    ] {
        let _ = reads::fill(&r.menu.item(q), "menu.item.fill", unmapped);
    }
}
