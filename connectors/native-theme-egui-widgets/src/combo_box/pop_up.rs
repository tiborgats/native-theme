//! The drop-down under the models of GTK, AppKit and WinUI (`combo_box.interaction` `GtkDropDown`,
//! [`gtk`], `NsPopUpButton`, F2I-5, and `WinUiComboBox`, [`win_ui`]): what its keys and
//! its press do where they are not egui's `ComboBox`'s. Space opens the closed drop-down under
//! each, and GTK's and WinUI's Enter and their click too, as egui's do. The open list has the
//! keyboard alone ([`keyboard`]).

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui::{self, Event, Key};
use native_theme_egui::native_theme::{ComboBoxInteraction, ResolvedTheme};

use super::{gtk, opening, win_ui};
use crate::keyboard;

/// Whose drop-down it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PopUp {
    Gtk,
    AppKit,
    WinUi,
}

/// The keys left to egui's input while an open list moves the focus among its rows itself, which
/// tells their press from a repeat ([`key_events`]).
const ROW_KEYS: &[Key] = &[Key::Enter, Key::Space];

/// The keys left to an open list whose rows egui moves the focus among, and to AppKit's.
const LIST_KEYS: &[Key] = &[
    Key::ArrowDown,
    Key::ArrowUp,
    Key::Enter,
    Key::Space,
    Key::Escape,
];

/// The keys of WinUI's list that writes its row into the field it belongs to
/// ([`win_ui::field_open`]).
const WRITE_KEYS: &[Key] = &[
    Key::ArrowDown,
    Key::ArrowUp,
    Key::PageDown,
    Key::PageUp,
    Key::F4,
    Key::Enter,
    Key::Tab,
    Key::Escape,
];

impl PopUp {
    /// The model `r` states; `None` under Qt's and where it states none.
    pub(super) fn of(r: &ResolvedTheme) -> Option<Self> {
        match r.combo_box.interaction? {
            ComboBoxInteraction::GtkDropDown => Some(Self::Gtk),
            ComboBoxInteraction::NsPopUpButton => Some(Self::AppKit),
            ComboBoxInteraction::WinUiComboBox => Some(Self::WinUi),
            _ => None,
        }
    }

    /// [`PopUp::of`] the theme installed in `ctx`.
    pub(super) fn in_ctx(ctx: &egui::Context) -> Option<Self> {
        ThemeAtlas::from_ctx(ctx).and_then(|atlas| Self::of(atlas.resolved(ctx)?))
    }

    /// Whether a key of this pass opens the focused, closed drop-down: AppKit's Down, with
    /// Option too (F2I-5.1), and WinUI's ([`win_ui::opens`]), used, egui's move of its focus by
    /// them called off. GTK's opens by Space and Return alone, and its Up and Down move the focus,
    /// as egui's do (GN-86.1).
    pub(super) fn opens(self, ctx: &egui::Context) -> bool {
        match self {
            Self::Gtk => false,
            Self::WinUi => win_ui::opens(ctx, false),
            Self::AppKit => {
                let down = taken(ctx, |key, held| {
                    key == Key::ArrowDown && !held.ctrl && !held.command && !held.shift
                });
                if down {
                    ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
                }
                down
            }
        }
    }

    /// Opens the list `popup` of the drop-down whose button egui laid as `last` at the left
    /// button's press on it under AppKit's model (MENUS-5.1, [`crate::popups::open_at_press`]).
    pub(super) fn press(self, ctx: &egui::Context, popup: egui::Id, last: Option<&egui::Response>) {
        if let Some(last) = last.filter(|_| self == Self::AppKit) {
            crate::popups::open_at_press(ctx, popup, last);
        }
    }

    /// The list `list` of the drop-down `id` is drawn in this pass and has the keyboard in the
    /// next. The focus is in the list, or on the drop-down that keeps it for the rows, whoever
    /// had it as a click opened the list. `knows` where the drop-down knows its rows and moves
    /// the focus of GTK's and WinUI's list among them itself.
    pub(super) fn own_keyboard(self, list: &egui::Ui, id: egui::Id, knows: bool) {
        focus_in(list, id);
        let keys = if self != Self::AppKit && knows {
            ROW_KEYS
        } else {
            LIST_KEYS
        };
        keyboard::own(list.ctx(), list.layer_id(), Some(id), keys);
    }

    /// [`Self::own_keyboard`] for the `list` of an editable drop-down, whose field `id` has its
    /// own keys too: of the others none but the list's is heard (GN-86.4).
    pub(super) fn own_beside(self, list: &egui::Ui, id: egui::Id) {
        focus_in(list, id);
        let keys = if self == Self::WinUi {
            WRITE_KEYS
        } else {
            LIST_KEYS
        };
        keyboard::own_beside(list.ctx(), list.layer_id(), id, keys);
    }

    /// The closed drop-down `id` keeps the focus at Escape, which goes on, under GTK's and WinUI's
    /// models (GN-86.1, windows.md E56), where egui takes it away; asked in each pass it has it.
    pub(super) fn keep_focus(self, ctx: &egui::Context, id: egui::Id) {
        if self != Self::AppKit {
            let escape = egui::EventFilter {
                escape: true,
                ..Default::default()
            };
            ctx.memory_mut(|m| m.set_focus_lock_filter(id, escape));
        }
    }

    /// What the drop-down `id` does as its open list closed in this pass: the focus the list had
    /// comes back to it, and the Escape that closed it is used, so that it closes nothing round
    /// it; held on, under WinUI's model it does nothing until its release (E120).
    pub(super) fn closed(self, ctx: &egui::Context, id: egui::Id) {
        let popup = super::popup_id(id);
        win_ui::forget(ctx, popup);
        gtk::forget(ctx, popup);
        let inside = |held: egui::Id| {
            ctx.read_response(held)
                .is_some_and(|r| r.layer_id.id == popup)
        };
        if ctx.memory(|m| m.focused()).is_none_or(inside) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        let by_escape = taken(ctx, |key, held| key == Key::Escape && held.is_none());
        if by_escape && self == Self::WinUi {
            keyboard::use_up(ctx, id, Key::Escape);
        }
    }
}

/// Gives the focus to the drop-down `id` of the open `list` where neither has it, nor the arrow of
/// an editable one.
fn focus_in(list: &egui::Ui, id: egui::Id) {
    let (ctx, layer) = (list.ctx(), list.layer_id());
    let inside = |held: egui::Id| ctx.read_response(held).is_some_and(|r| r.layer_id == layer);
    let held = ctx.memory(|m| m.focused());
    if !held.is_some_and(|held| held == id || held == super::edit::arrow_of(id) || inside(held)) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
}

/// Takes this pass's presses of the keys `take` answers `true` for; whether there was one.
pub(super) fn taken(ctx: &egui::Context, take: impl Fn(Key, egui::Modifiers) -> bool) -> bool {
    ctx.input_mut(|i| {
        let before = i.events.len();
        i.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key { key, pressed: true, modifiers, .. } if take(*key, *modifiers)
            )
        });
        i.events.len() < before
    })
}

/// Whether a key of this pass opens the list of an editable drop-down that is closed and has the
/// focus under AppKit's model: Down, used; with Option it does nothing (F2I-5.2).
pub(super) fn field_opens(ctx: &egui::Context) -> bool {
    let _ = taken(ctx, |key, held| key == Key::ArrowDown && held.alt);
    taken(ctx, |key, held| key == Key::ArrowDown && !held.any())
}

/// The keys pressed and the text typed in this pass, in their order, for an open list that moves
/// the focus among its rows itself, none of it left to egui: a popup's that has the keyboard, and
/// those a pass before it had it left in the input. A modifier alone and a shortcut go on.
pub(super) fn key_events(ctx: &egui::Context) -> Vec<Event> {
    keyboard::heard(ctx, |event| !keyboard::goes_on(event, &[]))
}

/// How many of the `rows` of an open list are whole in view.
pub(super) fn whole_rows(ui: &egui::Ui, rows: &[egui::Response]) -> usize {
    rows.iter().filter(|row| is_whole(ui, row)).count()
}

/// Whether `row` of the open list `ui` is in is whole in view, a row on the view's edge within half
/// a point.
pub(super) fn is_whole(ui: &egui::Ui, row: &egui::Response) -> bool {
    let view = ui.clip_rect().y_range();
    row.rect.top() >= view.min - 0.5 && row.rect.bottom() <= view.max + 0.5
}

/// Gives the focus to the row `at` of the `rows` of the open list `ui` is in, and brings it into
/// view ([`bring`]).
pub(super) fn show_row(
    ui: &egui::Ui,
    rows: &[egui::Response],
    (at, shown): (Option<usize>, Option<usize>),
) {
    let row = at.and_then(|at| rows.get(at));
    if let Some(row) = row.filter(|row| !row.has_focus()) {
        row.request_focus();
    }
    bring(ui, rows, (at, shown));
}

/// Brings the row `at` of the `rows` of the open list `ui` is in into view as the list opens, and
/// where it is not the one `shown` last.
pub(super) fn bring(
    ui: &egui::Ui,
    rows: &[egui::Response],
    (at, shown): (Option<usize>, Option<usize>),
) {
    let asks = at != shown || opening::phase(ui) != opening::Phase::Open;
    if let Some(row) = at.and_then(|at| rows.get(at)).filter(|_| asks) {
        opening::bring(ui, row);
    }
}
