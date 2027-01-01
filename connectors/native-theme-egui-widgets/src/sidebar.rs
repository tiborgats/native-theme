//! The rows of a side bar: a list of pages or places beside an application's content (the 0.8.3
//! spec, E22; `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K167).

use std::sync::Arc;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, IconStated, PartStated, ResolvedTheme, SidebarInteraction, SidebarWidget,
    StyleQuery, TextStated, TextStyle, UiTimings, WidgetState,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Role, ThemeAtlas, disabled_label, focus_by_key, focus_item_moved,
    padding_of, register_focus_container, text_color_of,
};

use crate::highlight::Highlight;
use crate::indicator::{inset, item_focus_shapes};
use crate::part_rings::{self, ViewRing};
use crate::row_walk::Walk;
use crate::{fade, menu, popups, reads, scope, small_parts, text, views};

mod walked;

/// Every state a side bar's item is asked for ([`row_state`]), for [`noted`]: at rest, under the
/// pointer, pressed or both; selected or not, in a side bar with the focus or without it, the
/// selected row also with the focus a key gave the side bar; and disabled, selected or not.
fn asked() -> impl Iterator<Item = WidgetState> {
    let pointer = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::HOVER.union(WidgetState::PRESSED),
    ];
    let row = [
        WidgetState::NONE,
        WidgetState::UNFOCUSED_VIEW,
        WidgetState::SELECTED,
        WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW),
        WidgetState::SELECTED.union(WidgetState::FOCUS_VISIBLE),
    ];
    pointer
        .into_iter()
        .flat_map(move |p| row.into_iter().map(move |q| p.union(q)))
        .chain([
            WidgetState::DISABLED,
            WidgetState::DISABLED.union(WidgetState::SELECTED),
        ])
}

/// An item of a [`Sidebar`].
#[derive(Clone, Debug)]
pub struct SidebarItem<'a> {
    text: String,
    icon: Option<egui::Image<'a>>,
    image_tint_follows_icon_color: bool,
    selected: bool,
}

impl<'a> SidebarItem<'a> {
    /// An item showing `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            image_tint_follows_icon_color: false,
            selected: false,
        }
    }

    /// The icon before the text, in `sidebar.item_icon`'s size where the theme states one, its
    /// colour as egui's tint where it states one, and at its opacity.
    #[must_use]
    pub fn icon(mut self, icon: egui::Image<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the icon takes the colour the row letters its text in at its state as its tint
    /// where the theme states none for the icon (`sidebar.item_icon`), as a
    /// [`Button`](crate::button::Button::image_tint_follows_icon_color)'s takes its label's: a
    /// selected row's icon is then in the selected text's colour. Off by default, as there:
    /// egui's tint multiplies, so switch it on only for an icon of one colour loaded white (the
    /// connector's `icons::custom_icon_to_image_in(ctx, provider, key, Color32::WHITE)`).
    #[must_use]
    pub fn image_tint_follows_icon_color(mut self, follows: bool) -> Self {
        self.image_tint_follows_icon_color = follows;
        self
    }

    /// Whether this is the page the application shows.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// What a [`Sidebar`] holds, in order.
#[derive(Clone, Debug)]
enum Entry<'a> {
    Item(SidebarItem<'a>),
    Section(String),
}

/// What a [`Sidebar`] answers; a field added later is not a breaking change.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SidebarResponse {
    /// The item chosen in this pass, by its place among the items (the sections not counted): one
    /// a button went down on (left, right or middle, at the press), one an assistive technology
    /// clicked, or one Up, Down, Home or End moved to (none where it cannot move), or the current
    /// one at Space or Ctrl+Space where it is not shown selected; none at the Ctrl+Space or
    /// Ctrl+click that deselects the selected item, its press or its release, nor at a Space on
    /// the selected one, nor at a
    /// double click's second press, which chooses nothing (K504, K447; [`Sidebar`]). Where the
    /// theme states no `sidebar.interaction`, an item a left press went down on or an assistive
    /// technology clicked, and no key's.
    pub chosen: Option<usize>,
    /// The current item, where Enter or Return was pressed on it in this pass, by its place as
    /// [`Self::chosen`]: it is activated, and nothing is chosen or deselected (kde-more.md
    /// K360: KDE's page list emits `activated` and changes neither its selection nor its page);
    /// the key is left in egui's input for what stands round the side bar, as KDE's goes on to
    /// its dialog's default button (K364). Where the theme states `GtkListBox`, the item Space,
    /// Ctrl+Space or Enter selected, and the one clicked, the selected one again too (GN-89.13,
    /// GN-89.14), told as [`Self::chosen`] as well.
    pub activated: Option<usize>,
    /// The item a double click's second press went down on in this pass, by its place as
    /// [`Self::chosen`], and its button, as KDE's page list tells `doubleClicked` (K552):
    /// the second press of the same button on the same item, less than the
    /// theme's double-click interval after the first and within its double-click distance of
    /// it on each axis (kde-breeze's 5 points, K505, K541, K542), with no press of another button between (K537), the first no double
    /// click's second itself; a right or a middle one too, which chooses nothing either and
    /// leaves the wait the first press started running. egui's own `Response::double_clicked` keeps egui's rule.
    /// Where the theme states no `sidebar.interaction`, the item egui tells a double click of,
    /// at the second click's release.
    pub double_clicked: Option<(usize, egui::PointerButton)>,
    /// The point, in points in the window, at which the Menu key pressed in this pass on the
    /// focused side bar asks for its context menu, as KDE's list sends it
    /// ([`views::menu_key_point`]; kde-more.md K1218 to K1221): the centre of the current
    /// item's row as Qt's `QRect::center` gives it, wherever it lies, the view not scrolled to
    /// it; with no current item, `(width / 2, (height − 1) / 2)` of the side bar's view, rounded
    /// down; none at Shift+F10. An application opens its menu there
    /// ([`ContextMenu::by_key`](crate::menu::ContextMenu::by_key)). Where the theme states
    /// `sidebar.interaction` `KPageView`; `None` in every other pass.
    pub menu_key: Option<egui::Pos2>,
    /// The item whose context menu is asked for in this pass, by its place as [`Self::chosen`],
    /// and the point in the window to open it at, which
    /// [`ContextMenu::by_key`](crate::menu::ContextMenu::by_key) takes, where the theme states
    /// `sidebar.interaction` `GtkListBox`: the one a secondary press went down on, at the
    /// pointer, which selects nothing; or at the press of the Menu key or Shift+F10 on the
    /// focused side bar the selected one, its row's middle (the place not measured), also where
    /// Ctrl moved the focus to another (gnome-rows.md GN-89.14). `None` in every other pass.
    pub menu_item: Option<(usize, egui::Pos2)>,
    /// The whole side bar, which holds the keyboard focus.
    pub response: egui::Response,
}

/// The rows of a side bar.
///
/// **Tier P.** egui has no list of items that takes the focus as one: its `selectable_label` is
/// a button, as wide as its text, with the button's padding. These rows are allocated, sensed and
/// painted here. The widget draws the rows alone: the side bar's fill, line and padding are its
/// panel's, which egui draws of the connector's `Surface::Panel` frame, so put it in one; a
/// resizable panel lights its line under the pointer, as egui's resize handle, so a side bar's
/// panel that keeps its line in every state is not resizable:
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::{NativeThemeUiExt as _, PanelSide, Surface, egui};
/// use native_theme_egui_widgets::sidebar::{Sidebar, SidebarItem};
///
/// fn pages(ui: &mut egui::Ui, shown: &mut usize) {
///     let frame = ui.native_frame(Surface::Panel(PanelSide::Left));
///     egui::Panel::left("pages").resizable(false).frame(frame).show(ui, |ui| {
///         let mut bar = Sidebar::new("pages").section("Settings");
///         for (i, name) in ["General", "Network"].into_iter().enumerate() {
///             bar = bar.item(SidebarItem::new(name).selected(i == *shown));
///         }
///         if let Some(chosen) = bar.show(ui).chosen {
///             *shown = chosen;
///         }
///     });
/// }
/// ```
///
/// - *A row* is as wide as the `Ui`; `sidebar.item`'s margin lies round its fill, its padding
///   between the fill and the contents, which are as high as the larger of the text's line box
///   and the icon (with an icon `sidebar.icon_room` more), the whole at least the resting item's
///   least height; the rows are `sidebar.item_gap` apart. The fill, line and corners are
///   `sidebar.item(q)`'s, the text `sidebar.item_label(q)`'s, in `q` `SELECTED`, `HOVER`,
///   `PRESSED`, `FOCUS_VISIBLE` (the selected row of a side bar a key focused) and
///   `UNFOCUSED_VIEW` while the side bar or its window lacks the focus; in a disabled `Ui`
///   `DISABLED`, and `SELECTED` with it, the text in the theme's disabled text where nothing dims
///   it (`native_theme_egui::disabled_label`); a chosen item keeps its selected label where the
///   disabled text could hardly be read on its fill (as on the macOS presets' accent fills). Its
///   height is the resting item's in every state. A
///   margin, a least height or an icon room the theme leaves unstated adds nothing; an unstated
///   padding is egui's `button_padding`, an unstated gap egui's `item_spacing`.
/// - *The icon* stands `sidebar.icon_inset` from the fill's leading edge (the padding where
///   unstated), in `sidebar.item_icon`'s size (egui's `icon_width` where unstated), the text
///   `sidebar.icon_text_gap` after it (egui's `icon_spacing` where unstated); its colour is
///   `sidebar.item_icon(q)`'s, where unstated its own, or the text's
///   ([`SidebarItem::image_tint_follows_icon_color`]). From right to left
///   (`ThemeContext::direction`) the row is mirrored.
/// - *A section* ([`Sidebar::section`]) is a heading in `sidebar.section_header`, else in the
///   resting item's text style, each at `DISABLED` in a disabled `Ui`; it takes no pointer and is never chosen.
/// - *Two models.* The keys, presses and deselection below are KDE's page list's, run where the
///   theme states `sidebar.interaction` `KPageView` (kde-breeze). Where it states none, and
///   without an atlas, the side bar is press-only: a left press on an item answers it as chosen,
///   an assistive technology's click too; egui's Tab reaches the side bar as one stop, which no
///   press takes the focus for; no key acts on its items; its double click is egui's, of any of
///   the three buttons, told at the second click's release
///   ([`SidebarResponse::double_clicked`]); nothing is deselected, no press starts a wait, and
///   no item is kept current from pass to pass: the current item is the selected one.
/// - *GTK's and AppKit's* (`sidebar.interaction` `GtkListBox`, an `AdwSidebar`'s, GN-83.19,
///   GN-89.13, GN-89.14; `NsOutlineView`, F2I-3) are two more. Under both the side bar
///   is one Tab stop and the left button alone chooses, which gives the focus: GTK's at its
///   release (GN-29), an item shown in part then shown whole at once (GN-83.22); AppKit's at
///   its press (MAC-57.22), such an item shown whole after the theme's
///   time (MAC-48.1). Under every model but KDE's `sidebar.selects_at_press` says so before the
///   model does: `false` (macOS 27, MAC-57.22) draws the held item as at rest and chooses it at
///   the release over it. GTK's: Up, Down, Home, End and the page keys select the item they go to,
///   Ctrl moves the focus alone, and past an end Down, Up and the page keys give the focus to the
///   control after the side bar or before it and leave the selection; Enter, Return, Space and
///   Ctrl+Space select the item with the focus and activate it, as a click does
///   ([`SidebarResponse::activated`]); Tab goes to the selected item; the secondary button, the
///   Menu key and Shift+F10 ask for an item's menu ([`SidebarResponse::menu_item`]). AppKit's: Up
///   and Down select, End shows the last item and leaves the selection, typed letters select the
///   first item that begins with them. Not measured under AppKit's: a move past an end, which
///   stays here. The rest of this list is KDE's model.
/// - *WinUI's* (`sidebar.interaction` `WinUiNavigationView`, windows.md E45 to E49) too is one Tab
///   stop: Up, Down, Home and End move the focus alone and stay at the ends, Enter and Space
///   answer the item with the focus as chosen, not again while held, and the left button at its
///   release, which gives the focus.
/// - *Keys:* the side bar is one Tab stop. Up, Down, Home and End move from the current item and
///   answer the item they reach as chosen; Space chooses the current item where it is not shown
///   selected and changes nothing where it is; Enter and Return answer the current item as
///   activated ([`SidebarResponse::activated`]) and change nothing else, as KDE's page list
///   (kde-more.md K360), the key left for a dialog's default button round it (K364); with
///   none current,
///   Up and Down reach the first; a key that cannot move, Up or Home on the first item, Down or
///   End on the last, changes nothing, as in KDE's page list (K301); Ctrl+Space as below. The
///   current item is the selected one, else, where the application took the selection away, the
///   one current before, or the one last pressed or chosen. The focus ring goes round the
///   current item where `sidebar.item` states one, shown where a key gave the side bar the focus
///   or moved the item, and round the side bar where `sidebar.container` does, each its own, none
///   where the part states none; where neither says anything, the theme's ring surrounds the side
///   bar.
/// - *Presses:* a press of the left, the right or the middle button on an item answers it as
///   chosen and gives the side bar the focus in the pass the button goes down in, as KDE's page
///   list changes its page at the press (K466, K467); the release adds nothing; a double click's
///   second press, of any of the three buttons, chooses nothing, the current item kept where a
///   key moved it since the first press too (K504, K447; probes Q11, Q13), and is told in
///   [`SidebarResponse::double_clicked`]. A press and its release in one pass (a tap) are a
///   press; an assistive technology's click chooses as a press does. A press on the side bar
///   where no item lies, a section's heading or the room between and under the items, gives it
///   the focus and changes nothing else (K538, K539).
/// - *Shown whole:* a press on an item the view shows in part scrolls nothing; the theme's
///   `timings.row_reveal_wait_ms()` after it the view scrolls the least that shows the current
///   item whole (K466, K503). A double click's second press, a key the side bar receives or a
///   scroll of the view itself, on either axis, ends that wait with no scroll; a scroll of an
///   area round the view does not (K465, K779, K1065). The side bar scrolls in its own view
///   ([`Sidebar::view`]), whose bar, pressed, gives it the focus where the theme states KDE's
///   page list (K212).
/// - *The current item* not selected, while the side bar holds the focus in an active window, is
///   ringed by `sidebar.item_focus` asked with the item's flags and `FOCUSED`, `FOCUS_VISIBLE`
///   too where a key gave the focus: its fill and line round the item's rectangle, from the
///   text's leading margin and padding on in an item with an icon, inset by its margin and
///   rounded by its corners (kde-more.md K278: under kde-breeze dark a 1 px #23262a line; in
///   light none shows).
/// - *Deselected:* Ctrl+Space, or a Ctrl+click on the current item, where it is the selected
///   one, deselects it as KDE's page list does (kde-more.md K278), the click at its release on
///   the item, its press changing nothing, as a view that selects one item (K447; K554),
///   a double click's second press and its release nothing: it stays
///   current and is drawn
///   without `SELECTED`, so ringed as above, and nothing is chosen, the application's page kept;
///   the side bar keeps that itself, the item still selected in the application's terms. The
///   next key that chooses (Space, a second Ctrl+Space too; not Enter or Return, which activate
///   it, K360), the next press on an item (a Ctrl+press too; but a double click's second press,
///   which chooses nothing, K504, K447), or the application choosing another item selects
///   again; a key that cannot move leaves it deselected (K301).
///
/// AccessKit sees a list of list items, each selected or not. Where the theme states neither
/// `sidebar.item` nor `sidebar.container`, or no atlas is installed, each row is egui's own
/// selectable `Button` (in the `Role::Sidebar` scope), its model as above; so too where the theme
/// states one of the lengths above as no finite length, which [`crate::fills_unmapped`] notes.
#[derive(Clone, Debug)]
#[must_use = "You should show this side bar with `Sidebar::show`"]
pub struct Sidebar<'a> {
    id_salt: egui::IdSalt,
    entries: Vec<Entry<'a>>,
    view: Option<egui::ScrollArea>,
}

impl<'a> Sidebar<'a> {
    /// An empty side bar; `id_salt` tells it from another in the same `Ui`.
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            entries: Vec::new(),
            view: None,
        }
    }

    /// The scroll area the side bar shows its rows in, its view: `egui::ScrollArea::vertical()`
    /// unless set. The side bar gives it its own id and shows it with the theme's scroll bars
    /// (`NativeThemeUiExt::native_scroll`).
    pub fn view(mut self, area: egui::ScrollArea) -> Self {
        self.view = Some(area);
        self
    }

    /// Adds `item` after what the side bar holds.
    pub fn item(mut self, item: SidebarItem<'a>) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    /// Adds a heading over the items that follow.
    pub fn section(mut self, text: impl Into<String>) -> Self {
        self.entries.push(Entry::Section(text.into()));
        self
    }

    /// Draws the side bar's rows in its view ([`Sidebar::view`]).
    pub fn show(mut self, ui: &mut egui::Ui) -> SidebarResponse {
        let id = ui.make_persistent_id(self.id_salt);
        let area = self
            .view
            .take()
            .unwrap_or_else(egui::ScrollArea::vertical)
            .id_salt(id.with("view"));
        // its bar drawn focused while the side bar has the focus, as of the last pass; in a row
        // that wraps, the view wrapped by its widest row with its text on one line where an
        // atlas is installed, as egui leaves its own area without one
        let focused = ui.memory(|m| m.has_focus(id)) || kept_by(ui.ctx(), id).is_some();
        let lay = |ui: &mut egui::Ui| {
            let fade = scope::stated_edge_fade(ui);
            let scrolled = ui.native_scroll(area, focused, |ui| self.rows(ui, id));
            ui.spacing_mut().scroll.fade = fade;
            scrolled
        };
        let scrolled = if ThemeAtlas::from_ctx(ui.ctx()).is_some() {
            scope::in_row(ui, scope::Room::Line, |ui| {
                let scrolled = lay(ui);
                let (_, _, _, widest) = &scrolled.inner;
                let widest = *widest;
                (scrolled, widest)
            })
        } else {
            lay(ui)
        };
        let (shown, mut wait, qt, _) = scrolled.inner;
        if qt || wait.end.is_some() {
            let pixel = 1.0 / ui.ctx().pixels_per_point();
            wait.scrolled(scrolled.state.clamped_offset(), pixel);
        }
        if qt {
            // a press on the view's bar gives the side bar the focus, as on KDE (K212)
            native_theme_egui::scroll_bar_focuses_view(ui, scrolled.id, shown.response.id);
        }
        ui.data_mut(|d| d.insert_temp(id.with("wait"), wait));
        shown
    }

    /// The items' texts, in their order.
    fn texts(&self) -> Vec<String> {
        let items = self.entries.iter().filter_map(|entry| match entry {
            Entry::Item(item) => Some(item.text.clone()),
            Entry::Section(_) => None,
        });
        items.collect()
    }

    /// The rows, laid in the view's `Ui`, `id` the side bar's: its answer, its wait as this pass
    /// leaves it but for the view's scroll ([`Wait::scrolled`]), whether it runs KDE's page
    /// list's model, and its widest row's width with its text on one line.
    fn rows(self, ui: &mut egui::Ui, id: egui::Id) -> (SidebarResponse, Wait, bool, f32) {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let r = atlas.as_ref().and_then(|a| a.resolved(ui.ctx()));
        // KDE's page list's model where the theme states it ([`page_view`]), or GTK's, AppKit's
        // or WinUI's ([`Walk`]); else press-only
        let qt = r.is_some_and(page_view);
        let model = r.and_then(Walk::of_sidebar);
        let at_press = r.and_then(|r| r.sidebar.selects_at_press);
        let selected: Vec<bool> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) => Some(item.selected),
                Entry::Section(_) => None,
            })
            .collect();
        // the current item, the one the keys act on: the selected item, as a page list's
        // current item is (kde-more.md K278), else the one current before, which an application
        // that takes the selection away leaves current; press-only, the selected item alone
        let current_id = id.with("current");
        let kept = ui
            .data(|d| d.get_temp::<Option<usize>>(current_id))
            .flatten()
            .filter(|_| qt || model.is_some());
        let chosen = selected.iter().position(|s| *s);
        let kept = if model == Some(Walk::WinUiPane) && chosen.is_none() {
            walked::entered(ui, id, kept, selected.len())
        } else {
            kept
        };
        // under GTK's model Ctrl moves the focus off the selected item (GN-83.19), under WinUI's
        // every key that moves (E45), and it stays there while the side bar has it
        let apart = matches!(model, Some(Walk::GtkPane | Walk::WinUiPane))
            && ui.memory(|m| m.has_focus(id));
        let current = if apart {
            kept.or(chosen)
        } else {
            chosen.or(kept)
        };
        let current = current.filter(|&at| at < selected.len());
        // the selected item the user deselected (Ctrl+Space, a Ctrl+click on it), kept current
        // and drawn unselected while the application's page stays, until the next key or press
        // chooses, or the application chooses another item (kde-more.md K278)
        let deselected_id = id.with("deselected");
        let mut deselected = ui
            .data(|d| d.get_temp::<Option<usize>>(deselected_id))
            .flatten()
            .filter(|&at| Some(at) == chosen);
        // a press on an item scrolls nothing; the double-click interval and 100 ms after it
        // (`timings.row_reveal_wait_ms()`, counted from the press, each press on an item
        // starting it anew; K503) the side bar scrolls the least that shows the item current then whole,
        // as a list's does, KDE's page list too (kde-more.md K303, K348; K466); a double
        // click's second press, a key the side bar receives or a scroll of its view, not of an
        // area round it, ends the wait with no scroll (K362, K363; K465; K779 and K1065 for
        // KDE's page list)
        let wait_id = id.with("wait");
        let mut wait: Wait = ui.data(|d| d.get_temp(wait_id)).unwrap_or_default();
        let timings = r.map(|r| r.timings).unwrap_or_default();
        let reveal = views::reveal_wait(&timings).filter(|_| qt || model == Some(Walk::AppKit));
        let now = ui.input(|i| i.time);
        // a menu or another popup open over the side bar has the keys
        let behind = (qt || model.is_some())
            && ui.is_enabled()
            && ui.memory(|m| m.has_focus(id))
            && popups::have_keys_of(ui, id);
        // Tab, the focus leaving the side bar, ends none (K779); a lone Shift does
        let keyed = ui.memory(|m| m.has_focus(id))
            && !behind
            && ui.input(|i| {
                i.events.iter().any(|e| {
                    matches!(e, egui::Event::Key { key, pressed: true, .. } if *key != egui::Key::Tab)
                })
            });
        if keyed {
            wait.end = None;
        }
        let waited = wait.end.is_some_and(|end| now >= end);
        if waited {
            wait.end = None;
        }
        let page_id = id.with("page");
        let page = ui
            .data(|d| d.get_temp::<usize>(page_id))
            .unwrap_or_default();
        let keys = if qt && !behind {
            walk(ui, id, &selected, (current, page))
        } else {
            Keys::default()
        };
        let walks = model.map_or_else(walked::Keys::default, |walk| {
            let texts = self.texts();
            walked::take(ui, (id, behind), walk, (current, page), &texts)
        });
        let current = walks.current.or(current);
        let mut moved = keys
            .chosen
            .or(walks.chosen.filter(|&at| Some(at) != chosen));
        // shown selected: the application's selected item, unless the user deselected it
        let shown_selected = current.is_some() && current == chosen && deselected.is_none();
        if keys.ctrl_space && moved.is_none() {
            if shown_selected {
                deselected = current;
            } else {
                moved = current;
            }
        }
        // Space selects the current item where it is not shown selected, and changes nothing
        // where it is; Enter and Return answer it as activated and change nothing else
        // (kde-more.md K360)
        if keys.space && moved.is_none() && !shown_selected {
            moved = current;
        }
        let activated = current
            .filter(|_| keys.enter && moved.is_none())
            .or(walks.activated.filter(|&at| Some(at) != chosen));
        if moved.is_some() {
            deselected = None;
        }
        let mut bar = self;
        let items = bar.entries.iter_mut().filter_map(|entry| match entry {
            Entry::Item(item) => Some(item),
            Entry::Section(_) => None,
        });
        for (at, item) in items.enumerate() {
            item.selected &= deselected != Some(at);
        }
        // a key's item is shown in the key's own frame, as KDE's view paints it in the first frame
        // after the key (kde-more.md K569)
        let frame = ui.ctx().cumulative_frame_nr();
        let keyed_id = id.with("keyed");
        let reached = moved.or(walks.shown);
        if let Some(item) = reached {
            ui.data_mut(|d| d.insert_temp(keyed_id, (item, frame)));
        }
        let shown = Shown {
            item: reached.or(current.filter(|_| waited)),
            by_key: reached.is_some(),
            asked: ui
                .data(|d| d.get_temp::<(usize, u64)>(keyed_id))
                .filter(|&(_, at)| at == frame && reached.is_none())
                .map(|(item, _)| item),
        };
        let lengths = r.filter(|r| drawn(r)).map(Lengths::of);
        // the view's `Ui` is no wrapping row: [`Sidebar::show`] wraps the view by `widest`
        let (laid, widest) = match (atlas.as_ref(), r, lengths) {
            (Some(atlas), Some(r), Some(Ok(lengths))) => {
                let outer = fade::outer_fade(ui);
                // its rows one under another, also in a row, in a vertical child
                scope::open_in_line(ui, Role::Sidebar, true, |ui| {
                    let metrics = Metrics::of(ui, &lengths, r, outer);
                    let at = (shown, current);
                    let laid = ui.vertical(|ui| bar.painted(ui, id, (atlas, r), &metrics, at));
                    let widest = metrics.widest.get();
                    ((laid.inner, widest), widest)
                })
            }
            (_, Some(_), _) => scope::open_in_line(ui, Role::Sidebar, true, |ui| {
                // egui's own rows, as wide as their contents
                let (laid, widest) = ui.vertical(|ui| bar.stock(ui, shown)).inner;
                ((laid, widest), widest)
            }),
            (_, None, _) => bar.stock(ui, shown),
        };
        let rect = laid.rect();
        ui.data_mut(|d| d.insert_temp(page_id, laid.page(ui.clip_rect().height())));
        if qt {
            wait.after(ui, &laid, &timings, reveal);
        } else {
            wait.doubled = laid.doubled;
            if let Some(walk) = model {
                let chosen = walked::chosen(at_press, model, &laid);
                walked::start(ui, &mut wait, walk, (chosen, reveal));
            }
        }
        // a press of any button on an item chooses it and takes the focus at once, as KDE's page
        // list changes its page at the press, the release adding nothing (K466, K467); egui
        // takes the focus from a widget at a click it does not hover, as the side bar's own
        // response under its rows, so the click's end on an item keeps it; a double click's
        // second press chooses nothing, leaves the current item where it is, where a key moved
        // it since the first too, and toggles nothing (K504, K447); where a key took the
        // focus elsewhere while the button was held, the release leaves it there
        let held = ui.memory(|m| m.has_focus(id));
        // the Menu key on the focused side bar: its context menu at the current item's centre,
        // or the view's middle with none, the view being the part of the side bar shown
        // (kde-more.md K1218 to K1220)
        let menu_key = (qt && held && !behind && views::menu_key_taken(ui.ctx())).then(|| {
            let current = moved.or(current).and_then(|at| laid.items.get(at).copied());
            let view = rect.intersect(ui.clip_rect());
            views::menu_key_point(view, current, view.min)
        });
        // under GTK's model the secondary button asks for the menu of the item pressed, at the
        // press, and the Menu key and Shift+F10 for the selected item's, wherever the focus is
        // (GN-89.14)
        let gtk = model == Some(Walk::GtkPane);
        let menu_item = if !gtk || popups::open_over(ui) {
            None
        } else if let Some(pressed) = laid.secondary {
            let at = ui.input(|i| i.pointer.interact_pos());
            at.map(|at| (pressed, at))
        } else if held && let Some(at) = chosen {
            let item = laid.items.get(at).map(|rect| (at, rect.center()));
            item.filter(|_| views::menu_keys_pressed(ui.ctx()))
        } else {
            None
        };
        let response = ui.interact(rect, id, egui::Sense::focusable_noninteractive());
        let kept = laid.released.is_some() && held;
        // a press on the side bar where no item lies, a section's heading or the room between
        // and under the items, gives it the focus and changes nothing else (K538, K539)
        let empty = laid.pressed.is_none()
            && ui.input(|i| i.pointer.any_pressed())
            && ui.rect_contains_pointer(rect);
        if qt && (laid.pressed.or(laid.accessed).is_some() || kept || empty) {
            response.request_focus();
        }
        // an assistive technology's click, with no press behind it, chooses as a press does
        // a double click's second press of any button chooses nothing, as KDE's view tells no
        // press at a right or a middle double-click press either (K552); under egui's own model
        // every left press chooses, or its release where the theme says so
        let pressed = if qt {
            laid.pressed.filter(|_| wait.doubled.is_none())
        } else {
            walked::chosen(at_press, model, &laid)
        };
        let pressed = pressed.or(laid.accessed);
        // under GTK's and AppKit's models the press that chooses gives the focus, which egui
        // takes from the side bar at the click's end
        if model.is_some() && (pressed.is_some() || held && laid.released.is_some()) {
            response.request_focus();
        }
        // a Ctrl+press on the selected current item changes nothing, and its release on the
        // same item deselects it, the page kept, as a view that selects one item does (K447;
        // K554); a double click's second press and its release
        // nothing; another press chooses, and selects again
        let ctrl_id = id.with("ctrl press");
        let mut ctrl_press = ui
            .data(|d| d.get_temp::<Option<usize>>(ctrl_id))
            .flatten()
            .filter(|_| laid.pressed.is_none() && moved.is_none());
        let mut pressed = pressed;
        let ctrl = ui.input(|i| i.modifiers.ctrl);
        if qt && ctrl && pressed.is_some() && pressed == current && current == chosen {
            if deselected.is_none() {
                ctrl_press = pressed;
                pressed = None;
            }
            ui.ctx().request_repaint();
        }
        if ctrl_press.is_some() && laid.released == ctrl_press {
            deselected = ctrl_press;
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.pointer.any_released()) {
            ctrl_press = None;
        }
        ui.data_mut(|d| d.insert_temp(ctrl_id, ctrl_press));
        if pressed.is_some() {
            deselected = None;
        }
        ui.data_mut(|d| d.insert_temp(deselected_id, deselected));
        let current = pressed.or(moved).or(current);
        ui.data_mut(|d| d.insert_temp(current_id, current));
        if (qt || model.is_some()) && response.has_focus() {
            let arrows = egui::EventFilter {
                vertical_arrows: true,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
        }
        if let Some(r) = r {
            let s = &r.sidebar;
            let view = ui.clip_rect();
            let ring = ViewRing::of(|state| s.item(state), |state| s.container(state));
            if let Some(ring) = ring {
                let item = current.and_then(|at| laid.items.get(at).copied());
                let rest = s.item(WidgetState::NONE);
                ring.tell(ui.ctx(), id, item.map(|item| (inset(item, &rest), view)));
            }
            if part_rings::states_focus(|state| s.container(state)) {
                register_focus_container(ui.ctx(), id, rect, view);
            }
            // the ring of the current item: shown where a key moved it, and no more after a press
            if matches!(ring, Some(ViewRing::Item(_))) && model.is_some() {
                if laid.pressed.is_some() {
                    focus_item_moved(ui.ctx(), id, false);
                } else if reached.is_some() {
                    focus_item_moved(ui.ctx(), id, true);
                }
            }
        }
        let _ = ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(egui::accesskit::Role::List);
        });
        let shown = SidebarResponse {
            chosen: pressed.or(moved),
            // a click activates its item too under GTK's model, the selected one again (GN-89.14)
            activated: activated.or(pressed.filter(|_| gtk)),
            double_clicked: wait.doubled,
            menu_key,
            menu_item,
            response,
        };
        (shown, wait, qt, widest)
    }

    /// The rows in the theme `r`, laid by `metrics`, the item `shown` scrolled into view, the
    /// `current` one ringed where it is not selected.
    fn painted(
        self,
        ui: &mut egui::Ui,
        id: egui::Id,
        (atlas, r): (&ThemeAtlas, &ResolvedTheme),
        metrics: &Metrics,
        (shown, current): (Shown, Option<usize>),
    ) -> Laid {
        let ctx = ui.ctx();
        let active = ctx.input(|i| i.focused);
        let focused = active && ctx.memory(|m| m.has_focus(id));
        // a menu open over the side bar has egui's focus, and it is drawn with its own
        let under_menu = kept_by(ctx, id).filter(|_| active && !focused);
        let view = View {
            focused: focused || under_menu.is_some(),
            by_key: under_menu.unwrap_or_else(|| focused && focus_by_key(ctx, id)),
            held_at_rest: !page_view(r) && r.sidebar.selects_at_press == Some(false),
        };
        let spacing = ui.spacing().item_spacing.y;
        let gap = metrics.gap;
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut laid = Laid {
            shown,
            ..Laid::default()
        };
        let mut index: usize = 0;
        for (n, entry) in self.entries.into_iter().enumerate() {
            if n > 0 {
                ui.add_space(gap);
            }
            match entry {
                Entry::Section(words) => {
                    let rect = metrics.section(ui, (atlas, r), &words);
                    laid.add(rect);
                }
                Entry::Item(item) => {
                    let ring = current == Some(index);
                    let at = (view, ring);
                    let response = metrics.item(ui, (atlas, r), id.with(index), item, at);
                    let animation = ui.style().scroll_animation;
                    laid.item(index, &response, (ui.clip_rect(), spacing, animation));
                    index = index.saturating_add(1);
                }
            }
        }
        ui.spacing_mut().item_spacing.y = spacing;
        laid.end(ui);
        laid
    }

    /// The rows as egui's own selectable `Button`s and its `Label` in the heading's place, the
    /// item `shown` scrolled into view, and the widest row's width with its text on one line
    /// (egui's `Response::intrinsic_size`), which the room the rows were laid in does not change.
    fn stock(self, ui: &mut egui::Ui, shown: Shown) -> (Laid, f32) {
        let mut laid = Laid {
            shown,
            ..Laid::default()
        };
        let mut index: usize = 0;
        let mut widest: f32 = 0.0;
        let mut whole = |response: &egui::Response| {
            let width = response
                .intrinsic_size()
                .map_or(response.rect.width(), |size| size.x);
            widest = widest.max(width);
        };
        for entry in self.entries {
            match entry {
                Entry::Section(words) => {
                    let response = ui.label(words);
                    whole(&response);
                    laid.add(response.rect);
                }
                Entry::Item(item) => {
                    let mut atoms = egui::Atoms::new(item.text.clone());
                    if let Some(icon) = item.icon {
                        atoms.push_left(icon);
                    }
                    let row = egui::Button::selectable(item.selected, atoms)
                        .image_tint_follows_text_color(item.image_tint_follows_icon_color);
                    // the side bar is the Tab stop, not its rows
                    let response = ui.add(row.sense(egui::Sense::CLICK));
                    speak(&response, &item.text, item.selected);
                    whole(&response);
                    let within = (
                        ui.clip_rect(),
                        ui.spacing().item_spacing.y,
                        ui.style().scroll_animation,
                    );
                    laid.item(index, &response, within);
                    index = index.saturating_add(1);
                }
            }
        }
        laid.end(ui);
        (laid, widest)
    }
}

/// The wait a press on a side bar's item starts ([`Sidebar::show`]), kept from pass to pass.
#[derive(Clone, Copy, Debug, Default)]
struct Wait {
    /// When it ends, in egui's time (`InputState::time`).
    end: Option<f64>,
    /// The presses the side bar has seen, paired as Qt pairs them ([`views::Presses`]).
    presses: views::Presses,
    /// The item a double click's second press of any button went down on this pass, and the
    /// button ([`SidebarResponse::double_clicked`]).
    doubled: Option<(usize, egui::PointerButton)>,
    /// The view's scroll offset at the end of the pass of the press that started the wait
    /// ([`Wait::scrolled`]), `None` in that pass until its end.
    offset: Option<egui::Vec2>,
}

impl Wait {
    /// After the rows `laid`: a press of any button on an item starts the wait anew, ending
    /// `reveal` after the press ([`views::reveal_at`]), but a left double click's second
    /// ([`views::Presses::double_on`], paired by the theme's `timings`) ends it with no scroll
    /// (K465), and a right or a middle one's leaves the first's running (K552). The view's own
    /// scroll is read at the pass's end ([`Wait::scrolled`]).
    fn after(&mut self, ui: &egui::Ui, laid: &Laid, timings: &UiTimings, reveal: Option<f64>) {
        self.presses.take(ui.ctx(), timings);
        let (now, press) = ui.input(|i| (i.time, i.pointer.press_start_time().unwrap_or(i.time)));
        self.doubled = None;
        if let Some(index) = laid.pressed {
            self.presses.on(index);
            let button = self.presses.double_on(index);
            self.doubled = button.map(|button| (index, button));
            let second = button == Some(egui::PointerButton::Primary);
            if button.is_none() || second {
                self.end = reveal
                    .filter(|_| !second)
                    .map(|wait| views::reveal_at(press, wait));
                self.offset = None;
            }
        }
        if let Some(end) = self.end {
            ui.ctx()
                .request_repaint_after_secs((end - now).max(0.0) as f32);
        }
    }

    /// At the pass's end, `offset` the side bar's view's scroll offset as egui keeps it, within
    /// its range (`scroll_area::State::clamped_offset`: a rubber band past an end scrolls
    /// nothing): kept in the pass that started the wait; in a later pass a
    /// change from it of `pixel` (a device pixel) or more on either axis, a scroll of the view
    /// itself, ends the wait. A scroll of an area round the view, a move of the view by the
    /// layout round it or by the window, and a wheel step that moves nothing change no offset,
    /// and end none, as only the view's own scroll ends KDE's (kde-more.md K1065).
    fn scrolled(&mut self, offset: egui::Vec2, pixel: f32) {
        let Some(at_press) = self.offset else {
            self.offset = Some(offset);
            return;
        };
        let moved = |now: f32, then: f32| (now - then).abs() >= pixel;
        if moved(offset.x, at_press.x) || moved(offset.y, at_press.y) {
            self.end = None;
        }
    }
}

/// What a pass laid of a side bar's rows.
#[derive(Debug, Default)]
struct Laid {
    /// The rows' rectangle, sections too.
    rect: Option<egui::Rect>,
    /// The item a click of any button ended on in this pass.
    released: Option<usize>,
    /// The item a press of any button went down on in this pass.
    pressed: Option<usize>,
    /// The item a press of the left button went down on in this pass.
    primary: Option<usize>,
    /// The item a press of the secondary button went down on in this pass.
    secondary: Option<usize>,
    /// The item a click of the left button ended on in this pass.
    clicked: Option<usize>,
    /// The item egui tells a double click of in this pass (`Response::double_clicked_by`), and
    /// its button: the side bar's double click where the theme states no Qt model.
    doubled: Option<(usize, egui::PointerButton)>,
    /// The item clicked in this pass with no pointer press behind it: an assistive technology's
    /// click (AccessKit's `Click`).
    accessed: Option<usize>,
    /// Each item's rectangle, in their order.
    items: Vec<egui::Rect>,
    /// The item this pass scrolls into view.
    shown: Shown,
}

/// The item a pass of a side bar scrolls into view, and the one a key moved to in an earlier
/// pass of its frame: a key's item is shown in the key's own frame, as KDE's view paints it in
/// the first frame after the key (kde-more.md K569).
#[derive(Clone, Copy, Debug, Default)]
struct Shown {
    /// The item a key moved to in this pass or the wait's end shows.
    item: Option<usize>,
    /// Whether a key moved to it: its scroll is made at once, and the pass laid again where it
    /// asks for one.
    by_key: bool,
    /// The item a key moved to in an earlier pass of this frame. egui's scroll area lays its
    /// content before it takes the scroll the pass before asked (egui 0.38.0
    /// `src/containers/scroll_area.rs`, `ScrollArea::begin`), unless the application made it
    /// `animated(false)`: a pass that lays it out of view is laid again too, its scroll asked once.
    asked: Option<usize>,
}

impl Laid {
    /// A row at `rect`.
    fn add(&mut self, rect: egui::Rect) {
        self.rect = Some(self.rect.map_or(rect, |all| all.union(rect)));
    }

    /// The item `index`, answered by `response`, scrolled into view where it is the one shown
    /// ([`Shown`]), `within` the view it is clipped to, its scroll area's `item_spacing.y` and
    /// the style's scroll animation. A press and its
    /// release in one pass (a tap, a click on a slow frame) are a press as well: egui sees the
    /// click, not the button held on the item.
    fn item(
        &mut self,
        index: usize,
        response: &egui::Response,
        within: (egui::Rect, f32, egui::style::ScrollAnimation),
    ) {
        let clicked =
            response.clicked() || response.secondary_clicked() || response.middle_clicked();
        if clicked {
            self.released = Some(index);
        }
        let went_down = response.ctx.input(|i| i.pointer.any_pressed());
        if went_down && (response.is_pointer_button_down_on() || clicked) {
            self.pressed = Some(index);
            let primary = response.ctx.input(|i| i.pointer.primary_pressed());
            if primary {
                self.primary = Some(index);
            }
            if response.ctx.input(|i| i.pointer.secondary_pressed()) {
                self.secondary = Some(index);
            }
        }
        use egui::PointerButton::{Middle, Primary, Secondary};
        let doubled = [Primary, Secondary, Middle]
            .into_iter()
            .find(|&button| response.double_clicked_by(button));
        if let Some(button) = doubled {
            self.doubled = Some((index, button));
        }
        if response.clicked() && !response.clicked_by(egui::PointerButton::Primary) {
            self.accessed = Some(index);
        }
        if response.clicked_by(egui::PointerButton::Primary) {
            self.clicked = Some(index);
        }
        let (view, spacing, animation) = within;
        let rect = response.rect;
        // an item taller than the view with its top at the view's top (K540)
        let taller = rect.height() > view.height();
        let half = 0.5 / response.ctx.pixels_per_point();
        let out = if taller {
            (rect.top() - view.top()).abs() >= half
        } else {
            rect.top() < view.top() || rect.bottom() > view.bottom()
        };
        let shown = self.shown;
        if shown.item == Some(index) {
            let animation = if shown.by_key {
                egui::style::ScrollAnimation::none()
            } else {
                animation
            };
            if taller {
                views::scroll_to_row(response, rect, view, (spacing, animation));
            } else {
                response.scroll_to_me_animation(None, animation);
            }
        }
        let by_key = shown.by_key && shown.item == Some(index);
        if out && (by_key || shown.asked == Some(index)) {
            let ctx = &response.ctx;
            ctx.request_discard("a side bar's key scrolls to an item out of view");
        }
        self.items.push(response.rect);
        self.add(response.rect);
    }

    /// No row laid: an empty rectangle at the cursor.
    fn end(&mut self, ui: &egui::Ui) {
        if self.rect.is_none() {
            self.rect = Some(egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::ZERO));
        }
    }

    /// The rows' rectangle.
    fn rect(&self) -> egui::Rect {
        self.rect.unwrap_or(egui::Rect::NOTHING)
    }

    /// How many items a page moves over in a view `view` high, as KDE's page list: the items it
    /// holds whole, a stride their first's height and the gap under it, less one (kde-more.md
    /// K275 (3); K469: 5 of rows 26 in 161, 1 of rows 60 in 161); none where it holds one
    /// whole and a part of the next (K506, K507: nothing moves), one where it holds less
    /// than one whole or exactly one (K506, K507); with one item, one.
    fn page(&self, view: f32) -> usize {
        match (self.items.first(), self.items.get(1)) {
            (Some(a), Some(b)) if b.top() > a.top() => {
                let stride = b.top() - a.top();
                let gap = stride - a.height();
                let whole = ((view + gap + egui::emath::GUI_ROUNDING) / stride).floor() as usize;
                let part = view + gap - whole as f32 * stride > egui::emath::GUI_ROUNDING;
                match whole {
                    0 => 1,
                    1 if part => 0,
                    1 => 1,
                    _ => whole.saturating_sub(1),
                }
            }
            _ => self.items.len().max(1),
        }
    }
}

/// Whether `r` runs a side bar as KDE's page list (`sidebar.interaction` `KPageView`): its keys,
/// its current item, the pairing of presses at Qt's two levels, a press of any button choosing
/// and taking the focus, Ctrl's deselection and the wait a press starts ([`Sidebar`]). Where it
/// is `None` the side bar is press-only: a left press on an item chooses it, egui's focus
/// reaches the side bar as one stop, its double click is egui's, and it binds no key, timer or
/// pairing rule of a platform.
fn page_view(r: &ResolvedTheme) -> bool {
    r.sidebar.interaction == Some(SidebarInteraction::KPageView)
}

/// Whether the theme `r` states anything of a side bar's rows or their container.
fn drawn(r: &ResolvedTheme) -> bool {
    let none = PartStated::default();
    r.sidebar.item(WidgetState::NONE).stated != none
        || r.sidebar.container(WidgetState::NONE).stated != none
}

/// Whether a key gave the side bar `id` the focus it keeps while a `QMenu` is open over it
/// (kde-more.md K1300); `None` where none is.
fn kept_by(ctx: &egui::Context, id: egui::Id) -> Option<bool> {
    let (view, by_key) = menu::kept_focus(ctx)?;
    (view == id).then_some(by_key)
}

/// The item the keys of this pass choose in the side bar `id`, `selected` telling which are,
/// moving from the `current` one: `None` where it has no focus or no such key was pressed, and
/// for a key that cannot move, Up or Home on the first item, Down or End on the last, which
/// changes nothing (kde-more.md K301: KDE's page list keeps such an item unselected after
/// Ctrl+Space); Page Down and Page Up, with Ctrl too, `page` items further, as far as the last
/// and the first (K469); and whether Ctrl+Space, Space and Enter were pressed. The keys are
/// used, but Enter.
fn walk(
    ui: &egui::Ui,
    id: egui::Id,
    selected: &[bool],
    (current, page): (Option<usize>, usize),
) -> Keys {
    let mut keys = Keys::default();
    if !ui.is_enabled() || !ui.memory(|m| m.has_focus(id)) || selected.is_empty() {
        return keys;
    }
    let last = selected.len().saturating_sub(1);
    let mut at = current;
    // the index of the first item, no theme value: Up and Down go to it while none is selected
    let first = 0;
    let (up, down, page_up, page_down) = match at {
        Some(at) => (
            at.saturating_sub(1),
            at.saturating_add(1).min(last),
            at.saturating_sub(page),
            at.saturating_add(page).min(last),
        ),
        None => (first, first, first, first),
    };
    let mut chosen = None;
    keys.ctrl_space = ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::Space));
    ui.input_mut(|i| {
        for (key, to) in [
            (egui::Key::PageUp, page_up),
            (egui::Key::PageDown, page_down),
        ] {
            let paged = i.consume_key(egui::Modifiers::NONE, key)
                || i.consume_key(egui::Modifiers::CTRL, key);
            if paged && at != Some(to) {
                at = Some(to);
                chosen = at;
            }
        }
        let mut pressed = |key| i.consume_key(egui::Modifiers::NONE, key);
        for (key, to) in [
            (egui::Key::ArrowUp, up),
            (egui::Key::ArrowDown, down),
            (egui::Key::Home, first),
            (egui::Key::End, last),
        ] {
            if pressed(key) && at != Some(to) {
                at = Some(to);
                chosen = at;
            }
        }
        keys.space = pressed(egui::Key::Space);
        // Enter and Return are left in the input: KDE's page list activates its item and lets
        // the key go on to the dialog round it, whose default button takes it
        // (kde-more.md K364)
        keys.enter = i.key_pressed(egui::Key::Enter) && i.modifiers.is_none();
    });
    keys.chosen = chosen;
    keys
}

/// What the keys of a pass did in a side bar ([`walk`]).
#[derive(Clone, Copy, Debug, Default)]
struct Keys {
    /// The item an arrow, Home or End moved to.
    chosen: Option<usize>,
    /// Whether Ctrl+Space was pressed.
    ctrl_space: bool,
    /// Whether Space was pressed, without Ctrl.
    space: bool,
    /// Whether Enter or Return was pressed.
    enter: bool,
}

/// A length of the side bar where the theme states it: `Ok(None)` where it states none, and
/// `Err(home)` where it states one egui cannot take, not finite.
fn stated_length(v: Option<f32>, home: &'static str) -> Result<Option<f32>, &'static str> {
    match v {
        None => Ok(None),
        Some(v) => scope::length(v).map(Some).ok_or(home),
    }
}

/// A length on each side of a box.
#[derive(Clone, Copy, Debug)]
struct Sides<T> {
    top: T,
    right: T,
    bottom: T,
    left: T,
}

impl<T> Sides<T> {
    fn map<U>(self, f: impl Fn(T) -> U) -> Sides<U> {
        Sides {
            top: f(self.top),
            right: f(self.right),
            bottom: f(self.bottom),
            left: f(self.left),
        }
    }
}

/// The lengths of the theme a side bar's rows are laid by, each `None` where unstated.
struct Lengths {
    /// Round the resting item's fill.
    margin: Sides<Option<f32>>,
    /// From the resting item's fill to its contents.
    padding: Sides<Option<f32>>,
    /// The resting item's least height, its margin not counted.
    least: Option<f32>,
    icon_size: Option<f32>,
    icon_room: Option<f32>,
    icon_inset: Option<f32>,
    icon_text_gap: Option<f32>,
    item_gap: Option<f32>,
}

impl Lengths {
    /// The lengths of the theme `r`, or the home of the first it states as no finite length.
    fn of(r: &ResolvedTheme) -> Result<Self, &'static str> {
        let s = &r.sidebar;
        let part = s.item(WidgetState::NONE);
        let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
        let m = &part.margin;
        let [pt, pr, pb, pl] = padding_of(&part);
        let icon = s.item_icon(WidgetState::NONE);
        let icon_size = icon.stated.contains(IconStated::SIZE).then_some(icon.size);
        Ok(Self {
            margin: Sides {
                top: stated_length(
                    side(PartStated::MARGIN_TOP, m.top),
                    "sidebar.item(NONE).margin.top",
                )?,
                right: stated_length(
                    side(PartStated::MARGIN_RIGHT, m.right),
                    "sidebar.item(NONE).margin.right",
                )?,
                bottom: stated_length(
                    side(PartStated::MARGIN_BOTTOM, m.bottom),
                    "sidebar.item(NONE).margin.bottom",
                )?,
                left: stated_length(
                    side(PartStated::MARGIN_LEFT, m.left),
                    "sidebar.item(NONE).margin.left",
                )?,
            },
            padding: Sides {
                top: stated_length(pt, "sidebar.item(NONE).padding.top")?,
                right: stated_length(pr, "sidebar.item(NONE).padding.right")?,
                bottom: stated_length(pb, "sidebar.item(NONE).padding.bottom")?,
                left: stated_length(pl, "sidebar.item(NONE).padding.left")?,
            },
            least: stated_length(part.min_size[1], "sidebar.item(NONE).min_size[1]")?,
            icon_size: stated_length(icon_size, "sidebar.item_icon(NONE).size")?,
            icon_room: stated_length(s.icon_room, "sidebar.icon_room")?,
            icon_inset: stated_length(s.icon_inset, "sidebar.icon_inset")?,
            icon_text_gap: stated_length(s.icon_text_gap, "sidebar.icon_text_gap")?,
            item_gap: stated_length(s.item_gap, "sidebar.item_gap")?,
        })
    }
}

/// The side bar's view in this pass: whether it holds the keyboard focus in an active window, and
/// whether that focus followed a key.
#[derive(Clone, Copy, Debug)]
struct View {
    focused: bool,
    by_key: bool,
    /// Whether a held row is drawn as at rest (`sidebar.selects_at_press` `false`).
    held_at_rest: bool,
}

/// What every row of a side bar is laid by: the resting item's.
struct Metrics {
    /// Round the fill.
    margin: Sides<f32>,
    /// From the fill to the contents.
    padding: Sides<f32>,
    /// The resting item's least height, its margin not counted.
    least: f32,
    icon_size: f32,
    icon_room: f32,
    /// From the fill's leading edge, where stated.
    icon_inset: Option<f32>,
    icon_text_gap: f32,
    /// Between two rows.
    gap: f32,
    rtl: bool,
    /// The widest row's least width laid so far: its contents with each text on one line, not
    /// cut short, and its paddings and margins.
    widest: std::cell::Cell<f32>,
    /// The fade of the side bar's disabled `Ui` ([`fade::outer_fade`]), taken back from an item's
    /// label and from its icon, each where the theme states it a disabled look of its own, or
    /// where it fades with the item's fill as one ([`fade::on_fill`]).
    fade: Option<(f32, f32)>,
}

impl Metrics {
    /// `lengths` in `ui`: an unstated margin, least height or icon room adds nothing; an unstated
    /// padding, icon size, icon gap or gap between rows is egui's own. `fade` is the
    /// calling `Ui`'s.
    fn of(ui: &egui::Ui, lengths: &Lengths, r: &ResolvedTheme, fade: Option<(f32, f32)>) -> Self {
        let own = ui.spacing();
        let p = lengths.padding;
        Self {
            margin: lengths.margin.map(Option::unwrap_or_default),
            padding: Sides {
                top: p.top.unwrap_or(own.button_padding.y),
                right: p.right.unwrap_or(own.button_padding.x),
                bottom: p.bottom.unwrap_or(own.button_padding.y),
                left: p.left.unwrap_or(own.button_padding.x),
            },
            least: lengths.least.unwrap_or_default(),
            icon_size: lengths.icon_size.unwrap_or(own.icon_width),
            icon_room: lengths.icon_room.unwrap_or_default(),
            icon_inset: lengths.icon_inset,
            icon_text_gap: lengths.icon_text_gap.unwrap_or(own.icon_spacing),
            gap: lengths.item_gap.unwrap_or(own.item_spacing.y),
            rtl: r.context.direction == Direction::Rtl,
            widest: std::cell::Cell::new(0.0),
            fade,
        }
    }

    /// A row's place, as wide as the `Ui`, its contents `height` high and at least `width` wide,
    /// and its fill's rectangle; the row's least width, its contents `whole` wide, kept in
    /// [`Metrics::widest`].
    fn place(
        &self,
        ui: &mut egui::Ui,
        (width, whole): (f32, f32),
        height: f32,
    ) -> (egui::Rect, egui::Rect) {
        let sides = |m: &Sides<f32>| m.left + m.right;
        let needs = sides(&self.margin) + sides(&self.padding) + whole;
        self.widest.set(self.widest.get().max(needs));
        let Sides {
            top: mt,
            right: mr,
            bottom: mb,
            left: ml,
        } = self.margin;
        let Sides {
            top: pt,
            right: pr,
            bottom: pb,
            left: pl,
        } = self.padding;
        let inner = (pt + height + pb).max(self.least);
        let least = ml + pl + width + pr + mr;
        let wide = if ui.is_sizing_pass() {
            least
        } else {
            ui.available_width().max(least)
        };
        let (_, rect) = ui.allocate_space(egui::vec2(wide, mt + inner + mb));
        let fill = egui::Rect::from_min_max(
            egui::pos2(rect.min.x + ml, rect.min.y + mt),
            egui::pos2(rect.max.x - mr, rect.max.y - mb),
        );
        (rect, fill)
    }

    /// `galley` in `style` from `lead` after the fill's leading edge, centred in the contents'
    /// height.
    fn letter(
        &self,
        ui: &egui::Ui,
        (fill, lead): (egui::Rect, f32),
        galley: Arc<egui::Galley>,
        style: &TextStyle,
    ) {
        let width = galley.size().x;
        let x = if self.rtl {
            fill.right() - lead - width
        } else {
            fill.left() + lead
        };
        let y = text::centred(ui.ctx(), &galley, self.middle(fill), Some(style));
        let color = ui.visuals().text_color();
        ui.painter().galley(egui::pos2(x, y), galley, color);
    }

    /// The middle of the contents' height in `fill`.
    fn middle(&self, fill: egui::Rect) -> f32 {
        let p = self.padding;
        0.5 * (fill.top() + p.top + fill.bottom() - p.bottom)
    }

    /// The fill's leading padding, and its trailing one.
    fn ends(&self) -> (f32, f32) {
        let p = self.padding;
        if self.rtl {
            (p.right, p.left)
        } else {
            (p.left, p.right)
        }
    }

    /// A section's heading.
    fn section(
        &self,
        ui: &mut egui::Ui,
        (atlas, r): (&ThemeAtlas, &ResolvedTheme),
        words: &str,
    ) -> egui::Rect {
        let s = &r.sidebar;
        let of_item = s.section_header(WidgetState::NONE).stated == TextStated::default();
        let header = |q: StyleQuery| match of_item {
            true => s.item_label(q),
            false => s.section_header(q),
        };
        let enabled = ui.is_enabled();
        let state = if enabled {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        };
        let (alpha, ground) = (ui.visuals().disabled_alpha(), ui.stack().bg_color());
        let style = disabled_label(r, state, alpha, ground, |q| s.item(q), header);
        let (lead, trail) = self.ends();
        let m = self.margin;
        let room = (ui.available_width() - m.left - m.right - lead - trail).max(0.0);
        let rich = text::rich(ui, atlas, &style, words);
        let whole = text::line(ui, rich.clone(), f32::INFINITY).size().x;
        let galley = text::line(ui, rich, room);
        let size = galley.size();
        let (rect, fill) = self.place(ui, (size.x, whole), size.y);
        let own = !enabled && fade::own_disabled_label(state, |q| header(q.into())).is_some();
        fade::unfaded(ui, self.fade.filter(|_| own), |ui| {
            self.letter(ui, (fill, lead), galley, &style);
        });
        let response = ui.interact(rect, ui.next_auto_id(), egui::Sense::hover());
        ui.skip_ahead_auto_ids(1);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, enabled, words));
        rect
    }

    /// The item `item`, the row `id` in the side bar's `view`, the current one where `current`.
    fn item(
        &self,
        ui: &mut egui::Ui,
        (atlas, r): (&ThemeAtlas, &ResolvedTheme),
        id: egui::Id,
        item: SidebarItem<'_>,
        (view, current): (View, bool),
    ) -> egui::Response {
        let q = row_state(ui, id, item.selected, view);
        let s = &r.sidebar;
        let side = item.icon.as_ref().map(|_| self.icon_size);
        let (lead, trail) = self.ends();
        let inset = self.icon_inset.unwrap_or(lead);
        let from = side.map_or(lead, |side| inset + side + self.icon_text_gap);
        let m = self.margin;
        let room = (ui.available_width() - m.left - m.right - from - trail).max(0.0);
        let (alpha, ground) = (ui.visuals().disabled_alpha(), ui.stack().bg_color());
        let style = disabled_label(r, q, alpha, ground, |q| s.item(q), |q| s.item_label(q));
        let rich = text::rich(ui, atlas, &style, &*item.text);
        let whole = text::line(ui, rich.clone(), f32::INFINITY).size().x;
        let galley = text::line(ui, rich, room);
        let size = galley.size();
        let height = side.map_or(size.y, |side| size.y.max(side) + self.icon_room);
        let (rect, fill) = self.place(ui, (from - lead + size.x, from - lead + whole), height);
        let response = ui.interact(rect, id, egui::Sense::CLICK);
        if ui.is_rect_visible(rect) {
            let square = Highlight {
                fill: None,
                line: egui::Stroke::NONE,
                corners: egui::CornerRadius::ZERO,
                under_line: 0.0,
            };
            let part = s.item(q);
            Highlight::of_at(Some(&part), square, "sidebar.item.fill", &mut Vec::new())
                .paint_part(ui, fill, &part);
            small_parts::paint_bar(ui, self.fade, fill, (q, self.rtl), |q| {
                s.selection_indicator(q)
            });
            // the current item of a side bar with the focus in an active window, not selected:
            // `sidebar.item_focus` asked with its flags and `FOCUSED`, `FOCUS_VISIBLE` too where
            // a key gave the focus, round its box, the item's rectangle from the text's leading
            // margin and padding on, the icon outside it (kde-more.md K278)
            if current && view.focused && ui.is_enabled() && !item.selected {
                let mut flags = WidgetState::FOCUSED;
                if view.by_key {
                    flags = flags.union(WidgetState::FOCUS_VISIBLE);
                }
                let after = from - lead;
                let mut boxed = rect;
                if self.rtl {
                    boxed.max.x -= after;
                } else {
                    boxed.min.x += after;
                }
                let part = s.item_focus(q.union(flags));
                let home = "sidebar.item_focus(FOCUSED).fill";
                let ring = item_focus_shapes(ui.painter(), &part, boxed, home);
                ui.painter().extend(ring);
            }
            let first = text::next_shape(ui);
            // a label or an icon in one colour that is dimmed with an opaque fill fades with it
            // as one
            let own_fill = fade::own_disabled(q, |q| item_fill(s, q)).is_some();
            let under = item_fill(s, q).filter(|_| !own_fill);
            let on_item = |mark| {
                let ((alpha, _), fill) = self.fade.zip(under)?;
                fade::on_fill(fade::ground_of(r, ground), fill, mark, alpha)
            };
            let ink = text_color_of(&style).unwrap_or(ui.visuals().text_color());
            let own_label = fade::own_disabled_label(q, |q| s.item_label(q)).is_some();
            let label = on_item(ink).filter(|_| !own_label);
            let mut picture = None;
            if let Some((icon, side)) = item.icon.zip(side) {
                let x = if self.rtl {
                    fill.right() - inset - 0.5 * side
                } else {
                    fill.left() + inset + 0.5 * side
                };
                let at = egui::Rect::from_center_size(
                    egui::pos2(x, self.middle(fill)),
                    egui::Vec2::splat(side),
                );
                let look = s.item_icon(q);
                let lettered = reads::icon(&look).is_none() && item.image_tint_follows_icon_color;
                let tint = if lettered {
                    // the colour the text is painted in ([`text::rich`], [`Metrics::letter`])
                    let color = reads::icon_ink_or(&look, ink);
                    Some(reads::at_icon_opacity(color, &look))
                } else {
                    reads::icon(&look)
                };
                let icon = match tint {
                    Some(tint) => icon.tint(tint),
                    None => reads::picture(icon, (None, None), &look),
                };
                let own = fade::own_disabled_icon(q, |q| s.item_icon(q)) || lettered && own_label;
                picture = tint.filter(|_| !own).and_then(on_item);
                fade::unfaded(ui, self.fade.filter(|_| own), |ui| icon.paint_at(ui, at));
            }
            fade::unfaded(ui, self.fade.filter(|_| own_label), |ui| {
                self.letter(ui, (fill, from), galley, &style);
            });
            if let Some((_, before)) = self.fade {
                let faded = (ui.opacity(), before);
                fade::lift(ui.painter(), first, faded, label, picture.as_slice());
            }
        }
        speak(&response, &item.text, item.selected);
        response
    }
}

/// The state the row `id` is drawn in, `selected` or not, in the side bar's `view`: `HOVER` under
/// the pointer and `PRESSED` while a pointer button is down on it, as its previous response says,
/// but where the theme chooses at the release alone ([`View::held_at_rest`]);
/// `SELECTED`, with `FOCUS_VISIBLE` where a key focused the side bar; `UNFOCUSED_VIEW` while the
/// side bar or its window lacks the focus. In a disabled `Ui` `DISABLED`, and `SELECTED` with it.
fn row_state(ui: &egui::Ui, id: egui::Id, selected: bool, view: View) -> WidgetState {
    // a row takes no focus: the side bar does
    let mut q = crate::look::pass_state(ui, id);
    if view.held_at_rest {
        q = q.difference(WidgetState::PRESSED);
    }
    if selected {
        q = q.union(WidgetState::SELECTED);
    }
    if !ui.is_enabled() {
        return q;
    }
    if selected && view.by_key {
        q = q.union(WidgetState::FOCUS_VISIBLE);
    }
    if !view.focused {
        q = q.union(WidgetState::UNFOCUSED_VIEW);
    }
    q
}

/// The fill `sidebar.item` states at `q`, where egui can paint it.
fn item_fill(s: &SidebarWidget, q: WidgetState) -> Option<egui::Color32> {
    reads::fill_of(&s.item(q), "sidebar.item.fill")
        .ok()
        .flatten()
}

/// A row's AccessKit node: a list item, selected or not.
fn speak(response: &egui::Response, words: &str, selected: bool) {
    let disabled = !response.enabled();
    let _ = response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::ListItem);
        node.set_label(words);
        node.set_selected(selected);
        if disabled {
            node.set_disabled();
        }
    });
}

/// What the side bar's rows read of the theme `r` that egui cannot paint or take, each a
/// [`Note::Unmapped`] at its home: a fill of gradients alone, and a length stated as no finite
/// length, where the rows are egui's own.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    for q in asked() {
        let _ = reads::fill(&r.sidebar.item(q), "sidebar.item.fill", unmapped);
    }
    if let Err(home) = Lengths::of(r) {
        unmapped.push(Note::unmapped(home));
    }
}

#[cfg(test)]
mod tests {
    use super::{Wait, egui};

    /// K1065: the view's own offset, kept at the end of the pass that started the wait, ends it
    /// once it has moved a device pixel on either axis, across as down (at 2 a device pixel is
    /// half a point), and not by less.
    #[test]
    fn the_views_offset_moved_a_device_pixel_on_either_axis_ends_the_wait() {
        let pixel = 0.5;
        for (moved, ends) in [
            (egui::vec2(0.5, 0.0), true),
            (egui::vec2(0.0, 0.5), true),
            (egui::vec2(-0.5, 0.0), true),
            (egui::vec2(0.25, 0.25), false),
            (egui::Vec2::ZERO, false),
        ] {
            let mut wait = Wait {
                end: Some(1.0),
                ..Wait::default()
            };
            let at_press = egui::vec2(10.0, 20.0);
            wait.scrolled(at_press, pixel);
            assert_eq!(wait.end, Some(1.0), "{moved:?}: the press's own pass");
            wait.scrolled(at_press + moved, pixel);
            assert_eq!(wait.end.is_none(), ends, "{moved:?}");
        }
    }
}
