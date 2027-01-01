//! The drop-down under the models of GTK and AppKit (`combo_box.interaction` `GtkDropDown`, GN-28
//! and GN-83.6, and `NsPopUpButton`, F2I-5): what its keys and its press do where they are not
//! egui's `ComboBox`'s. Space opens the closed drop-down under both, and GTK's Enter and its
//! click too, as egui's do.

use native_theme_egui::ThemeAtlas;
use native_theme_egui::egui::{self, Key, PointerButton};
use native_theme_egui::native_theme::{ComboBoxInteraction, ResolvedTheme};

use super::items::row_has_focus;

/// Whose drop-down it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PopUp {
    Gtk,
    AppKit,
}

impl PopUp {
    /// The model `r` states; `None` under Qt's and where it states none.
    pub(super) fn of(r: &ResolvedTheme) -> Option<Self> {
        match r.combo_box.interaction? {
            ComboBoxInteraction::GtkDropDown => Some(Self::Gtk),
            ComboBoxInteraction::NsPopUpButton => Some(Self::AppKit),
            _ => None,
        }
    }

    /// [`PopUp::of`] the theme installed in `ctx`.
    pub(super) fn in_ctx(ctx: &egui::Context) -> Option<Self> {
        ThemeAtlas::from_ctx(ctx).and_then(|atlas| Self::of(atlas.resolved(ctx)?))
    }

    /// Whether a key of this pass opens the focused, closed drop-down: AppKit's Down, with
    /// Option too (F2I-5.1). GTK's Down, with Alt too, and Up do nothing (GN-28, GN-83.6). Those
    /// keys are used, and egui's move of its focus by them is called off.
    pub(super) fn opens(self, ctx: &egui::Context) -> bool {
        let down = taken(ctx, |key, held| {
            key == Key::ArrowDown && !held.ctrl && !held.command && !held.shift
        });
        let up = self == Self::Gtk && taken(ctx, |key, held| key == Key::ArrowUp && !held.any());
        if down || up {
            ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        }
        down && self == Self::AppKit
    }

    /// Opens the list `popup` of the drop-down whose button egui laid as `last` in the pass the
    /// left button goes down on it under AppKit's model (MENUS-5.1), and keeps it open at that
    /// button's release, a click, at which egui turns it over. `open`: whether it was open as the
    /// pass began.
    pub(super) fn press(
        self,
        ctx: &egui::Context,
        popup: egui::Id,
        last: Option<&egui::Response>,
        open: bool,
    ) {
        let Some(last) = last.filter(|_| self == Self::AppKit) else {
            return;
        };
        let key = popup.with("native_theme_egui_widgets::combo_box::pressed open");
        let clicked = last.clicked_by(PointerButton::Primary);
        let (pressed, released) =
            ctx.input(|i| (i.pointer.primary_pressed(), i.pointer.any_released()));
        if !open && pressed && !clicked && last.is_pointer_button_down_on() {
            egui::Popup::open_id(ctx, popup);
            ctx.data_mut(|d| d.insert_temp(key, true));
        } else if released {
            let by_press = ctx.data_mut(|d| d.remove_temp::<bool>(key)).is_some();
            if by_press && open && clicked {
                // egui's `ComboBox` turns the list over at the click: shut here, it opens again
                egui::Popup::close_id(ctx, popup);
                // and draws its button shut in this pass
                ctx.request_discard("a drop-down's list kept open at the release of its press");
            }
        }
    }
}

/// Takes this pass's presses of the keys `take` answers `true` for; whether there was one.
fn taken(ctx: &egui::Context, take: impl Fn(Key, egui::Modifiers) -> bool) -> bool {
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

/// Where the row of the open list `popup` last under the pointer is kept.
fn under_key(popup: egui::Id) -> egui::Id {
    popup.with("native_theme_egui_widgets::combo_box::under the pointer")
}

/// Keeps `row`, which answered `response`, as the one last under the pointer where it is under it.
pub(super) fn under_pointer(row: usize, response: &egui::Response) {
    if response.hovered() {
        let key = under_key(response.layer_id.id);
        response.ctx.data_mut(|d| d.insert_temp(key, row));
    }
}

/// The row of `len` Enter chooses in this pass in the open list `popup` under GTK's model: the
/// one last under the pointer, though the pointer has left the list (GN-28), the key used.
/// `None` where the pointer was on none, and where an arrow gave a row egui's focus, whose Enter
/// is egui's.
pub(super) fn entered(ctx: &egui::Context, popup: egui::Id, len: usize) -> Option<usize> {
    let row = ctx
        .data(|d| d.get_temp::<usize>(under_key(popup)))
        .filter(|row| *row < len && !row_has_focus(ctx, popup))?;
    taken(ctx, |key, held| key == Key::Enter && !held.any()).then_some(row)
}

/// Forgets the row last under the pointer in the list `popup`, which is closed.
pub(super) fn forget(ctx: &egui::Context, popup: egui::Id) {
    ctx.data_mut(|d| d.remove::<usize>(under_key(popup)));
}
