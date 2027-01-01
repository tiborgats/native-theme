//! [`Dialog`]: egui's modal in the theme's three areas, with its way in and out, and
//! [`buttons`], its button row (the 0.8.3 spec, E16; kde-more.md K62, K63, K66, K67, K135, K136,
//! K189, K255).

use std::borrow::Cow;
use std::hash::{Hash, Hasher as _};

use native_theme_egui::convert::{clamp_length, to_margin, u8_from_f32_saturating};
use native_theme_egui::egui;
use native_theme_egui::egui::AtomExt as _;
use native_theme_egui::icons::{
    IconContext, IconKey, custom_icon_to_image, custom_icon_to_image_in,
};
use native_theme_egui::native_theme::{
    DialogAreaLinePlacement, DialogButtonAlign, DialogButtonOrder, DialogButtonRole,
    DialogButtonShares, DialogDefaultButton, DialogEntranceStyle, DialogInteraction,
    DialogTextAlign, DialogTitlePlacement, Direction, Edges, IconStated, IconStyle,
    OverlayDialogPlacement, PartStated, ResolvedTheme, Stroke, TextStated, WidgetState,
};
use native_theme_egui::{
    IconProvider, IconRole, IconSet, Motion, NativeThemeUiExt as _, Note, Role, RoleVariant,
    Surface, ThemeAtlas, dialog_scale, draw_layer_scaled_at, fade, icon_size,
};

use crate::button::{Button, ButtonKind, in_icon_square, tool_margin};
use crate::indicator::Outline;
use crate::{keys, popups, reads, scope, small_parts, text};

mod content;
pub(crate) mod row_button;
mod shares;
mod stack;
mod width;

use shares::Shares;
use width::{Needs, Width};

/// A modal dialog in the window: a title, a body that scrolls where the window leaves it no
/// room, and a footer for its buttons ([`buttons`]).
///
/// **Tier C.** egui's `Modal`, centred over the window, behind it `colors.scrim`, in
/// `dialog.panel`'s frame; where the theme states `layout.overlay_dialog_placement`
/// `RoundedHalfUp`, on whole points, half the room the window as it holds it leaves on each axis
/// (its logical size rounded, K408), the half rounded up, as Kirigami places it (kde-more.md
/// K269, K412), drawn there at a fractional scale where egui lays the area on the nearest device
/// pixel; elsewhere egui's own centring, which stands on the half point at scale 2. Where the
/// theme states both `dialog.header_padding` and
/// `dialog.footer_padding`, each area has its own padding, the header's and the footer's from the
/// panel's outer edge, the panel's line inside them on their end and sides, where
/// `dialog.header_footer_from_outer_edge` is `Some(true)`, as Kirigami lays them (kde-more.md
/// K255), else from the line's inner edge,
/// the body `dialog.panel`'s, its lower side above the footer's upper one, and without a title
/// or a footer at least that area's outer side there (`DialogWidget::content_padding`); else one
/// `dialog.panel` padding goes round the whole. The title is in `dialog.title`, cut off with an
/// ellipsis `dialog.title_close_gap` before the close button where the theme states it (K833),
/// else egui's item spacing before it; after it stands the close button, a tool button in
/// `toolbar.button(NONE).margin`,
/// where `dialog.close_button` is `Some(true)` and the dialog has an [`Self::on_close`]; a title
/// beside it is centred in the button's box, where the theme states `dialog.title_placement`
/// `RoundedHalfUp` on whole points with the odd point above, as Kirigami's (K269), elsewhere by
/// egui's own centring. While the body scrolls, `dialog.area_line` is drawn under the header
/// and above the footer; where `dialog.area_line_placement` is `FooterOverMore`, above the footer
/// alone, while more of the body lies below; where it is `FooterAlways`, above the footer alone,
/// always, in a row of its own over the footer's fill. Over the footer's line its colour runs out
/// upwards in `dialog.area_line_shade`, where the theme states that.
///
/// **Size.** `dialog.panel`'s least and greatest size, and at most the window less
/// `dialog.window_margin` on each side. With `dialog.width_from_content` `Some(true)` it is as
/// wide as its widest area needs, the title, the body and the [`buttons`]: laid out once in
/// egui's sizing pass in the widest room the window allows, as it opens, and while it is open in
/// the frame the scale, the theme or the key ([`Self::width_key`]) changes in, once the window
/// has come to leave it more room, and where the body's bar comes or goes with the window's
/// height; not while a button of the pointer is down or a popup is open, but after it. In between
/// it keeps that width, grows in the same frame for what does not fit in it, a title, a button, a
/// text that does not wrap, and does not get narrower; a text that got longer wraps. What takes
/// all the room it finds in a sizing pass too, a field of infinite width say, makes it as wide as
/// it may be. In such a frame the body and the footer run twice
/// (`egui::Context::request_discard`).
/// Else it is egui's `Area`, which starts at `spacing.default_area_size`.
///
/// **Coming and going.** Call it every pass with [`Self::open`], as `egui::Window::open`: it
/// comes in by `dialog.entrance` over `dialog.entrance_transition`, its opacity over
/// `dialog.entrance_fade_transition` where the theme states that, its scrim's with it or over
/// `dialog.scrim_transition` where the theme states that, and leaves the same way back
/// over `dialog.exit_transition`, its scrim's opacity with its own, and [`Self::show`] answers
/// `None` from the pass it is gone. While it leaves it takes no click, no key and no focus, and
/// neither does the window under it, which gets back the focus it had when the dialog opened once
/// the dialog is gone; where one dialog takes another's place, once the last of them is.
/// Under `ScaleFade` it grows from `dialog.entrance_scale` of its size about its middle, past its
/// size where the curve overshoots, its scrim as large as ever; where the theme states no such
/// scale it fades alone. Under less motion than full it is there, and gone, at once. A dialog
/// called only while it is open has no way out.
///
/// **Closing.** With [`Self::on_close`], Escape, a click outside the panel (its release),
/// `Ui::close` in an area and the close button call it, and the program then passes `false` to
/// [`Self::open`]. Without one the dialog is closed by the program alone. While a popup is open
/// in the dialog, Escape and a click outside close the popup only.
///
/// **Focus.** Where the theme states `dialog.interaction` `QDialog` (K234, K932), as it opens
/// its first widget that takes the focus gets it, the default button where that widget is a push
/// button, unless the program has given the focus to another; the close button is in the Tab
/// order, the last to get it; with the focus on a push button ([`Button`] but for
/// [`ButtonKind::Tool`]) Right and Down move it to the next widget of the Tab order and Left and
/// Up to the one before, going round, Left and Right swapped right to left (K959). Under
/// `KirigamiDialog` (kde-breeze; K234, K377) the focus is on the dialog itself as it first
/// opens, on none of its widgets; as a dialog of the same id opens again, on the close button
/// or the body's widget that had it at the close, on the accept button of [`buttons`] where a
/// footer button had it, and on the dialog itself where the footer holds no such button or
/// nothing had it (K939, K1011); Tab goes to the footer's buttons from the leading side, then to the close
/// button, then to the body, and round again, Shift+Tab the other way (K943, K958); with the focus
/// on a footer button Left and Right step the footer's current button, which is its first at
/// every opening and which Tab does not move, by one toward that side, with no going round, and
/// no other arrow moves the focus (K958, K964). The dialog then takes Tab and Shift+Tab from
/// every widget in it, but for a text field that keeps Tab for itself
/// (`egui::TextEdit::lock_focus`), in which a field of many lines types a tab, as Kirigami's
/// `TextArea` keeps Tab, while Shift+Tab leaves it (K943); a field of many lines without it
/// gives Tab up, as egui's own field does. After a click on [`crate::links::text_link`] in the
/// body the focus is on the accept button of [`buttons`] (K990). Under
/// either the focus the window had when the dialog opened is given back once it is gone (K934,
/// K234).
///
/// **Enter.** Under `QDialog` alone, in a dialog Enter clicks the push button ([`Button`] but for
/// [`ButtonKind::Tool`]) that has the focus. An Enter that no widget takes, from a check box or a
/// field of one line say, presses the default button ([`Self::default_button`]), if the dialog
/// has one; Ctrl+Enter (Command+Enter on a Mac) presses it too from a text field of one line or
/// of many, which adds no line, as KDE's dialog accepts through its default button's shortcut
/// (K585, K586). From a widget that is no field, Shift+, Alt+ and Ctrl+Enter press nothing, and
/// an auto-repeated Enter presses as its first press does (K1062). The press of an Enter that
/// opened the dialog, also again on its way out, does neither; each auto-repeat of an Enter held
/// since before goes to the widget that has the focus in the dialog, as KDE's dialog takes it
/// (K966): a push button is clicked, egui's own widgets take it as a press, and where nothing
/// takes it the default button is pressed. egui has one key for Return and the keypad's Enter,
/// so the keypad's goes by Return's rule, where KDE's dialog presses the default button at
/// Shift+ and Alt+keypad Enter (K1062).
///
/// Under `KirigamiDialog` Enter and Return press no button (K234, K377): a focused button is
/// pressed by Space at its release.
///
/// Where the theme states no `dialog.interaction`, and with no atlas installed, its keys and
/// focus are egui's `Modal`'s: it takes no focus at the open and gives none back at the close,
/// and binds no key but egui's own Escape; with no atlas the title is in egui's heading style.
#[must_use = "You should call `.show(..)`"]
pub struct Dialog<'a> {
    id: egui::Id,
    title: Option<String>,
    open: bool,
    on_close: Option<Box<dyn FnOnce() + 'a>>,
    close_label: Cow<'a, str>,
    default: Option<Choice>,
    scroll_body: bool,
    width_key: Option<u64>,
    frame: Option<egui::Frame>,
}

/// What a dialog keeps of its last pass.
#[derive(Clone, Debug)]
struct Kept {
    pass: u64,
    footer: Footer,
    /// Whether the close button was under the pointer.
    close_hot: bool,
    /// Whether the texts are centred by what the body holds: nothing (`StartWithBody`), or no
    /// control and few lines (`StartWithContent`).
    centred: bool,
    leaving: bool,
    /// Whether one of its widgets is still to get the focus, as it has just opened.
    unfocused: bool,
    /// The default button Enter was pressed for, which is clicked in this pass.
    press: Option<egui::Id>,
    /// Whether a popup was open when a pointer button last went down.
    popup_pressed: bool,
    /// Whether one last went down on the panel as drawn at another size than its own, past which
    /// its entrance may overshoot.
    panel_pressed: bool,
    width: Width,
    /// The footer's place in the last pass, where it held anything.
    foot: Option<egui::Rect>,
    /// The close button of the last pass.
    close: Option<egui::Id>,
    /// Under `KirigamiDialog`, the footer's current button, counted from the leading side, which
    /// Left and Right step from and Tab leaves alone: the first at every opening (K964).
    current: usize,
    /// The widget that had the focus at the end of its last open pass, a pass with Escape left
    /// out, as egui takes the focus away at Escape before the dialog closes
    /// (`Focus::begin_pass`).
    focus_at: Option<egui::Id>,
}

impl Kept {
    fn new(pass: u64) -> Self {
        Self {
            pass,
            footer: Footer::Unknown,
            close_hot: false,
            centred: false,
            leaving: false,
            unfocused: true,
            press: None,
            popup_pressed: false,
            panel_pressed: false,
            width: Width::default(),
            foot: None,
            close: None,
            current: 0,
            focus_at: None,
        }
    }
}

/// The tag a dialog gives its `Ui`s, for the buttons in them.
const WITHIN: &str = "native-theme-dialog";

/// The dialog a widget is in.
#[derive(Clone, Copy, Debug)]
struct Within {
    key: egui::Id,
    /// Whether it takes Enter as Qt Widgets' `QDialog` (`dialog.interaction` `QDialog`, K234):
    /// not in the pass it opens in, whose Enter may have opened it, nor while it leaves, nor
    /// under another rule or none, where Enter presses no button of it.
    keys: bool,
    /// Whether it keeps Qt Widgets' rules (`dialog.interaction` `QDialog`).
    qdialog: bool,
    /// Whether it keeps Kirigami's rules (`dialog.interaction` `KirigamiDialog`).
    kirigami: bool,
    leaving: bool,
    default: Option<Choice>,
}

impl Within {
    fn of(ui: &egui::Ui) -> Option<Self> {
        ui.stack()
            .iter()
            .find_map(|stack| stack.tags().get_downcast::<Self>(WITHIN).copied())
    }

    /// Where the default button of a pass is kept.
    fn default_key(key: egui::Id) -> egui::Id {
        key.with("default")
    }

    /// Where the first push button of a pass is kept.
    fn push_key(key: egui::Id) -> egui::Id {
        key.with("push")
    }

    /// Where the [`ButtonRow`] of a pass is kept.
    fn row_key(key: egui::Id) -> egui::Id {
        key.with("row")
    }

    /// Where every push button of a pass is kept.
    fn pushes_key(key: egui::Id) -> egui::Id {
        key.with("pushes")
    }

    /// Where the accept button of [`buttons`] is kept, with its pass.
    fn accept_key(key: egui::Id) -> egui::Id {
        key.with("accept")
    }

    /// Where what gets the focus as the dialog opens again is kept.
    fn reopen_key(key: egui::Id) -> egui::Id {
        key.with("reopen")
    }
}

/// Where the [`buttons`] of a dialog were laid out from, as if there were no room to spare, and
/// how wide and high they are.
#[derive(Clone, Copy, Debug, Default)]
struct ButtonRow {
    from: f32,
    width: f32,
    height: f32,
}

/// Whether a push button in `ui` is in a dialog that takes keys: Enter clicks it there (K177).
pub(crate) fn takes_enter(ui: &egui::Ui) -> bool {
    Within::of(ui).is_some_and(|within| within.keys)
}

/// Whether `ui` is in a dialog that leaves: what is open over it goes.
#[cfg(feature = "datepicker")]
pub(crate) fn leaves(ui: &egui::Ui) -> bool {
    Within::of(ui).is_some_and(|within| within.leaving)
}

/// Whether `ui` is in a dialog that keeps Qt Widgets' rules (`dialog.interaction` `QDialog`) and
/// does not leave.
pub(crate) fn in_qdialog(ui: &egui::Ui) -> bool {
    Within::of(ui).is_some_and(|within| within.qdialog && !within.leaving)
}

/// The accept button of [`buttons`] in the dialog `ui` is in, where it keeps Kirigami's rules
/// (`dialog.interaction` `KirigamiDialog`), which takes the focus after a click on a link inside
/// a text there, as Kirigami's focus is on OK after a click on a link in a `Text` (kde-more.md
/// K990). Elsewhere, and in a dialog that leaves, `None`.
pub(crate) fn accept_after_link(ui: &egui::Ui) -> Option<egui::Id> {
    let within = Within::of(ui).filter(|within| within.kirigami && !within.leaving)?;
    let ctx = ui.ctx();
    let pass = ctx.cumulative_pass_nr();
    let accept = ctx.data(|d| d.get_temp::<(u64, egui::Id)>(Within::accept_key(within.key)));
    accept
        .filter(|(at, _)| at.saturating_add(1) >= pass)
        .map(|(_, button)| button)
}

/// Keeps for the dialog `button` is in, where it is enabled and no tool button, the first push
/// button of the pass and the first of the default kind, which is the one Enter presses there,
/// and every push button of the pass, which the arrows move the focus from under `QDialog`.
pub(crate) fn keep_button(ui: &egui::Ui, kind: ButtonKind, button: &egui::Response) {
    if kind == ButtonKind::Tool || !button.enabled() {
        return;
    }
    let Some(within) = Within::of(ui) else {
        return;
    };
    let pass = ui.ctx().cumulative_pass_nr();
    let default = (kind == ButtonKind::Default).then(|| Within::default_key(within.key));
    ui.ctx().data_mut(|d| {
        for key in default.into_iter().chain([Within::push_key(within.key)]) {
            let first = d.get_temp::<(u64, egui::Id)>(key);
            if first.is_none_or(|(at, _)| at != pass) {
                d.insert_temp(key, (pass, button.id));
            }
        }
        let pushes = Within::pushes_key(within.key);
        let mut all = d
            .get_temp::<(u64, Vec<egui::Id>)>(pushes)
            .filter(|(at, _)| *at == pass)
            .unwrap_or_else(|| (pass, Vec::new()));
        all.1.push(button.id);
        d.insert_temp(pushes, all);
    });
}

/// The push buttons [`keep_button`] kept for the dialog `key` in the pass before this one.
fn last_pushes(ctx: &egui::Context, key: egui::Id) -> Vec<egui::Id> {
    let pass = ctx.cumulative_pass_nr();
    let kept = ctx.data(|d| d.get_temp::<(u64, Vec<egui::Id>)>(Within::pushes_key(key)));
    kept.filter(|(at, _)| at.saturating_add(1) == pass)
        .map(|(_, pushes)| pushes)
        .unwrap_or_default()
}

/// Under `KirigamiDialog`, what gets the focus as the dialog `key`, laid out in `layer` and
/// closing now, opens again (kde-more.md K939, K1011): the close button or the body's widget
/// that had it at the close; for a footer button the accept button of [`buttons`], where the
/// footer holds one, else none; none where nothing had it. None is the dialog itself.
fn reopen_target(
    ctx: &egui::Context,
    (key, layer): (egui::Id, egui::LayerId),
    kept: &Kept,
) -> Option<egui::Id> {
    let focus = kept.focus_at?;
    if Some(focus) == kept.close {
        return Some(focus);
    }
    let stops = last_stops(ctx, layer);
    let (_, rect) = stops.iter().find(|(id, _)| *id == focus)?;
    if !kept.foot.is_some_and(|foot| foot.contains(rect.center())) {
        return Some(focus);
    }
    let pass = ctx.cumulative_pass_nr();
    let accept = ctx.data(|d| d.get_temp::<(u64, egui::Id)>(Within::accept_key(key)));
    accept
        .filter(|(at, _)| at.saturating_add(1) >= pass)
        .map(|(_, id)| id)
}

/// The last of this pass's presses of Tab, of Shift+Tab (`true` with it) or of an arrow, each
/// with no other modifier, as egui moves the focus by the last of them (`Focus::begin_pass`).
fn last_move(ctx: &egui::Context) -> Option<(egui::Key, bool)> {
    use egui::Key as K;
    ctx.input(|i| {
        i.events.iter().rev().find_map(|event| match event {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => match key {
                K::Tab if !modifiers.any() => Some((*key, false)),
                K::Tab if modifiers.shift_only() => Some((*key, true)),
                K::ArrowUp | K::ArrowDown | K::ArrowLeft | K::ArrowRight if !modifiers.any() => {
                    Some((*key, false))
                }
                _ => None,
            },
            _ => None,
        })
    })
}

/// The widgets laid out in `layer` in the pass before this one that take the focus, enabled, in
/// the order they were laid out, each with its place.
fn last_stops(ctx: &egui::Context, layer: egui::LayerId) -> Vec<(egui::Id, egui::Rect)> {
    ctx.viewport(|v| {
        let mut stops: Vec<(egui::Id, egui::Rect)> = Vec::new();
        for w in v.prev_pass.widgets.get_layer(layer) {
            if w.enabled && w.sense.is_focusable() && !stops.iter().any(|(id, _)| *id == w.id) {
                stops.push((w.id, w.rect));
            }
        }
        stops
    })
}

/// Kirigami's keys in the dialog laid out in `layer` (`dialog.interaction` `KirigamiDialog`),
/// from what `kept` keeps of its last pass, in place of egui's focus moves of this pass:
///
/// - Tab goes to the footer's buttons from the leading side, row by row, then to the title's
///   close button, then to the body's widgets in the order they are laid out, and round again;
///   Shift+Tab the other way; from the dialog itself, with no widget focused, Tab to the first
///   and Shift+Tab to the last (kde-more.md K943; right to left the same order, K958);
/// - with the focus on a footer button, Left and Right step the footer's current button by one
///   toward that side on the screen, with no going round, and focus it; at the end nothing
///   moves; Tab leaves the current button alone (K958, K964);
/// - every other arrow, and every arrow with the focus elsewhere, moves no focus (K958, K964); a
///   widget that takes the arrows itself, a field, still does.
///
/// Tab and Shift+Tab are used, but for a Tab with the focus in a text field: the field may keep
/// it, as Kirigami's `TextArea` types a tab (K943), so it is held, egui's own move stopped, for
/// [`HeldTab::after_body`]. Shift+Tab leaves every field, one that keeps Tab too.
fn kirigami_keys(
    ctx: &egui::Context,
    layer: egui::LayerId,
    kept: &mut Kept,
    rtl: bool,
) -> Option<HeldTab> {
    let (key, back) = last_move(ctx)?;
    let stops = last_stops(ctx, layer);
    let in_foot = |id: egui::Id, rect: egui::Rect| {
        Some(id) != kept.close && kept.foot.is_some_and(|foot| foot.contains(rect.center()))
    };
    let footing: Vec<(egui::Id, egui::Rect)> = stops
        .iter()
        .copied()
        .filter(|(id, rect)| in_foot(*id, *rect))
        .collect();
    // from the leading side, row by row: a row is the count of buttons above it
    let mut ranked: Vec<(usize, f32, egui::Id)> = footing
        .iter()
        .map(|(id, rect)| {
            let row = footing
                .iter()
                .filter(|(_, other)| other.bottom() <= rect.top())
                .count();
            let across = if rtl {
                -rect.center().x
            } else {
                rect.center().x
            };
            (row, across, *id)
        })
        .collect();
    ranked.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let footer: Vec<egui::Id> = ranked.into_iter().map(|(_, _, id)| id).collect();
    let focused = ctx.memory(|m| m.focused());
    if key == egui::Key::Tab {
        let close = kept
            .close
            .filter(|close| stops.iter().any(|(id, _)| id == close));
        let mut order = footer.clone();
        order.extend(close);
        for (id, _) in &stops {
            if !order.contains(id) {
                order.push(*id);
            }
        }
        let at = focused.and_then(|focused| order.iter().position(|id| *id == focused));
        let target = match (at, back) {
            (Some(at), false) => order.get(at.saturating_add(1)).or(order.first()),
            (Some(at), true) => at
                .checked_sub(1)
                .and_then(|before| order.get(before))
                .or(order.last()),
            (None, false) => order.first(),
            (None, true) => order.last(),
        }
        .copied();
        // a view that keeps Tab, both ways, takes it in the body: the dialog's round takes the
        // focus out of it only where the view leaves the key (kde-more.md K1099)
        if let Some(view) = focused.filter(|focused| keeps_tab(ctx, *focused)) {
            return Some(HeldTab {
                field: view,
                cursor: None,
                target,
                view: true,
            });
        }
        let field =
            focused.filter(|focused| !back && egui::TextEdit::load_state(ctx, *focused).is_some());
        if let Some(field) = field {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            return Some(HeldTab {
                field,
                cursor: cursor_of(ctx, field),
                target,
                view: false,
            });
        }
        tab_to(ctx, target);
        return None;
    }
    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
    if !focused.is_some_and(|focused| footer.contains(&focused)) {
        return None;
    }
    let forward = match key {
        egui::Key::ArrowRight => !rtl,
        egui::Key::ArrowLeft => rtl,
        _ => return None,
    };
    let to = if forward {
        kept.current.checked_add(1).filter(|to| *to < footer.len())
    } else {
        kept.current.checked_sub(1)
    };
    if let Some((to, button)) = to.and_then(|to| Some((to, *footer.get(to)?))) {
        kept.current = to;
        ctx.memory_mut(|m| m.request_focus(button));
    }
    None
}

/// The key `keep_tab` records under (with the `tables` feature).
fn keeps_tab_key() -> egui::Id {
    egui::Id::unique("native_theme_egui_widgets::dialog::keeps_tab")
}

/// Record, for the next pass, that `holder`, which holds the focus in a view that takes Tab and
/// Shift+Tab itself (a table under `list.interaction` `QtItemView`, K271), keeps them: a dialog
/// under `KirigamiDialog` leaves the keys to it and moves the focus on only where the view leaves
/// them (kde-more.md K1099).
#[cfg(feature = "tables")]
pub(crate) fn keep_tab(ctx: &egui::Context, holder: egui::Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(keeps_tab_key(), Some((pass, holder))));
}

/// Whether `focused` was recorded by `keep_tab` in the last pass or this one.
fn keeps_tab(ctx: &egui::Context, focused: egui::Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<Option<(u64, egui::Id)>>(keeps_tab_key()))
        .flatten()
        .is_some_and(|(at, holder)| holder == focused && at.saturating_add(1) >= pass)
}

/// Uses this pass's Tab and Shift+Tab and gives the focus to `target`, egui's own move stopped.
fn tab_to(ctx: &egui::Context, target: Option<egui::Id>) {
    ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab));
    ctx.memory_mut(|m| {
        m.move_focus(egui::FocusDirection::None);
        if let Some(target) = target {
            m.request_focus(target);
        }
    });
}

/// The cursor egui keeps for the text field `id`, where it has one.
fn cursor_of(ctx: &egui::Context, id: egui::Id) -> Option<egui::text::CCursorRange> {
    egui::TextEdit::load_state(ctx, id).and_then(|state| state.cursor.char_range())
}

/// A Tab under `KirigamiDialog` with the focus in a text field, held until the dialog's body has
/// been laid out: a field that keeps Tab for itself (`egui::TextEdit::lock_focus`) has typed it
/// there by then, as Kirigami's `TextArea` keeps Tab and types a tab (kde-more.md K943), and a
/// field that does not, a field of one line among them, gives it up to the dialog's Tab order.
#[derive(Clone, Copy, Debug)]
struct HeldTab {
    field: egui::Id,
    /// The field's cursor before the body was laid out.
    cursor: Option<egui::text::CCursorRange>,
    /// Where the Tab gives the focus, where the field does not keep it.
    target: Option<egui::Id>,
    /// Whether the focus is in a view that keeps Tab (`keep_tab`), not a text field.
    view: bool,
}

impl HeldTab {
    /// After the body: where the field's cursor has not moved, the field typed no tab, and the
    /// Tab gives the focus to the target; else the field keeps the focus and the Tab is its own.
    /// A field that had no cursor before the body (focused after its last layout) counts as
    /// unmoved: egui stores one for every focused field it lays, a tab typed or not. A view
    /// keeps the Tab where it took the key out of the pass's input.
    fn after_body(self, ctx: &egui::Context) {
        let moved = if self.view {
            last_move(ctx).is_none_or(|(key, _)| key != egui::Key::Tab)
        } else {
            self.cursor
                .is_some_and(|before| cursor_of(ctx, self.field) != Some(before))
        };
        if !moved {
            tab_to(ctx, self.target);
            ctx.request_repaint();
        }
    }
}

/// Qt Widgets' arrows in the dialog `key` (`dialog.interaction` `QDialog`): with the focus on a
/// push button of it ([`keep_button`]) Right and Down move the focus to the next widget of the
/// Tab order, Left and Up to the one before, going round, as Tab and Shift+Tab do; right to left
/// Left and Right swap, Up and Down do not (kde-more.md K959). Elsewhere the arrows are egui's.
fn qdialog_arrows(ctx: &egui::Context, key: egui::Id, rtl: bool) {
    let Some((arrow, _)) = last_move(ctx) else {
        return;
    };
    let pushes = last_pushes(ctx, key);
    if !ctx
        .memory(|m| m.focused())
        .is_some_and(|focused| pushes.contains(&focused))
    {
        return;
    }
    let next = match arrow {
        egui::Key::ArrowDown => true,
        egui::Key::ArrowUp => false,
        egui::Key::ArrowRight => !rtl,
        egui::Key::ArrowLeft => rtl,
        _ => return,
    };
    let to = if next {
        egui::FocusDirection::Next
    } else {
        egui::FocusDirection::Previous
    };
    ctx.memory_mut(|m| m.move_focus(to));
}

/// The button [`keep_button`] has kept at `key` in this pass.
fn kept_button(ctx: &egui::Context, key: egui::Id) -> Option<egui::Id> {
    let (at, button) = ctx.data(|d| d.get_temp::<(u64, egui::Id)>(key))?;
    (at == ctx.cumulative_pass_nr()).then_some(button)
}

/// What gets the focus in dialog `key`, laid out in `layer`, as it opens: its first widget that
/// takes one, the `default` button where that is a push button, and the `close` button where
/// there is no other.
fn first_stop(
    ctx: &egui::Context,
    (key, layer): (egui::Id, egui::LayerId),
    default: Option<egui::Id>,
    close: Option<egui::Id>,
) -> Option<egui::Id> {
    let first = ctx.viewport(|v| {
        let mut widgets = v.this_pass.widgets.get_layer(layer);
        let stops =
            |w: &&egui::WidgetRect| w.enabled && w.sense.is_focusable() && Some(w.id) != close;
        widgets.find(stops).map(|w| w.id)
    });
    let push = kept_button(ctx, Within::push_key(key));
    let accepting = default.filter(|_| first.is_some() && first == push);
    accepting.or(first).or(close)
}

/// What the last pass knows of the footer.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Footer {
    /// No pass has laid it out.
    Unknown,
    /// It adds nothing.
    None,
    /// Its height, its padding with it.
    High(f32),
}

/// `rect` in `color` at its foot, running out into nothing at its top.
fn runs_out(rect: egui::Rect, color: egui::Color32) -> egui::Mesh {
    let (begins, ends) = (
        (rect.left_top(), egui::Color32::TRANSPARENT),
        (rect.right_bottom(), color),
    );
    // its two triangles
    let vertices = [
        begins,
        (rect.right_top(), egui::Color32::TRANSPARENT),
        ends,
        begins,
        ends,
        (rect.left_bottom(), color),
    ];
    let mut mesh = egui::Mesh::default();
    for (index, (place, color)) in (0..).zip(vertices) {
        mesh.colored_vertex(place, color);
        mesh.indices.push(index);
    }
    mesh
}

/// What the dialog's areas take of the theme.
#[derive(Clone, Copy, Debug, Default)]
struct Areas {
    header: egui::Margin,
    /// The body's between a header and a footer.
    body: egui::Margin,
    /// The body's in a dialog with neither; each end of it stands where that end's area is missing.
    alone: egui::Margin,
    footer: egui::Margin,
    /// Whether each area has a padding of its own.
    split: bool,
    line: Option<egui::Stroke>,
    /// Which lines that is and when they are drawn, `dialog.area_line_placement`.
    lines: Option<DialogAreaLinePlacement>,
    /// How far above the footer's line its colour runs out, `dialog.area_line_shade`.
    shade: Option<f32>,
    close: bool,
    rtl: bool,
    /// Where the title and the body's text stand, `dialog.text_align`.
    text: Option<DialogTextAlign>,
}

impl Areas {
    /// The areas of `r`'s dialog in a panel whose frame's line is `line` wide.
    fn of(r: &ResolvedTheme, line: f32) -> Self {
        let d = &r.dialog;
        let area_line = match d.area_line.as_ref().map(Stroke::prevailing) {
            Some(Stroke::Uniform { width, color, .. }) => {
                scope::length(width).map(|width| egui::Stroke::new(width, reads::to_color32(color)))
            }
            _ => None,
        };
        let always = d.area_line_placement == Some(DialogAreaLinePlacement::FooterAlways);
        // the row of a line that always stands
        let under_line = |footer: egui::Margin| match area_line.filter(|_| always) {
            Some(line) => {
                let top = clamp_length(footer.topf() + line.width);
                to_margin(footer, [Some(top), None, None, None])
            }
            None => footer,
        };
        let one = Self {
            footer: under_line(egui::Margin::ZERO),
            line: area_line,
            lines: d.area_line_placement,
            shade: d.area_line_shade.and_then(scope::length),
            close: d.close_button == Some(true),
            rtl: r.context.direction == Direction::Rtl,
            text: d.text_align,
            ..Self::default()
        };
        let Some((header, footer)) = d.header_padding.zip(d.footer_padding) else {
            return one;
        };
        let margin = |p: Edges| {
            let sides = [p.top, p.right, p.bottom, p.left];
            to_margin(egui::Margin::ZERO, sides.map(Some))
        };
        let body =
            |header, footer| to_margin(egui::Margin::ZERO, d.content_padding(header, footer));
        let (mut header, mut footer) = (margin(header), margin(footer));
        if d.header_footer_from_outer_edge == Some(true) {
            header = from_outer_edge(header, line, End::Top);
            footer = from_outer_edge(footer, line, End::Bottom);
        }
        Self {
            header,
            body: body(true, true),
            alone: body(false, false),
            footer: under_line(footer),
            split: true,
            ..one
        }
    }
}

/// The end of the panel an area stands at, the header's or the footer's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Top,
    Bottom,
}

/// The padding of an area at the panel's `end` counted from the panel's outer edge, the panel's
/// line of `width` inside it on that end and the two sides, as Kirigami lays a
/// dialog's header and footer (kde-more.md K255: the close button's box 8 below the outer top and
/// 8 in from the outer end edge, the footer's buttons' boxes 8 above the outer bottom and 8 in
/// from the outer trailing edge), where egui lays the areas inside the frame's line: each of those
/// sides less the line, at least none.
fn from_outer_edge(padding: egui::Margin, width: f32, end: End) -> egui::Margin {
    let less = |side: i8| Some(clamp_length(f32::from(side) - width));
    let (above, below) = match end {
        End::Top => (less(padding.top), None),
        End::Bottom => (None, less(padding.bottom)),
    };
    to_margin(
        padding,
        [above, less(padding.right), below, less(padding.left)],
    )
}

/// How the dialog enters and leaves: the distance it rises, its rise's or growth's motion, its
/// opacity's and its scrim's as it enters, and the one all leave by; `None` where the theme
/// states no way in.
#[derive(Clone, Copy, Debug)]
struct Way {
    rise: Option<f32>,
    entrance: Option<Motion>,
    fade: Option<Motion>,
    scrim: Option<Motion>,
    exit: Option<Motion>,
}

impl Way {
    fn of(r: &ResolvedTheme) -> Option<Self> {
        let d = &r.dialog;
        let rise = match d.entrance? {
            DialogEntranceStyle::FadeRise => d.entrance_distance.and_then(scope::length),
            DialogEntranceStyle::Fade | DialogEntranceStyle::ScaleFade => None,
            _ => return None,
        };
        // one whose timing draws no curve is noted by `crate::fills_unmapped`
        let motion = |transition, home| Motion::of(r, transition, home).ok().flatten();
        let fades = d.entrance_fade_transition.or(d.entrance_transition);
        Some(Self {
            rise,
            entrance: motion(d.entrance_transition, "dialog.entrance_transition"),
            fade: motion(fades, "dialog.entrance_fade_transition"),
            scrim: motion(d.scrim_transition.or(fades), "dialog.scrim_transition"),
            exit: motion(d.exit_transition, "dialog.exit_transition"),
        })
    }
}

/// A [`Note::Unmapped`] at `dialog.entrance_scale` where a dialog of `r` is to grow from a size
/// that is none, for [`crate::fills_unmapped`]: it then fades alone.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let grows = r.dialog.entrance == Some(DialogEntranceStyle::ScaleFade);
    if grows && r.dialog.entrance_scale.is_some() && dialog_scale(r, 1.0).is_none() {
        unmapped.push(Note::unmapped("dialog.entrance_scale"));
    }
    row_button::noted(r, unmapped);
}

/// The least and the greatest size of the panel, outside its line: `dialog.panel`'s, the
/// greatest at most the window less `dialog.window_margin`.
fn sizes(ctx: &egui::Context, r: Option<&ResolvedTheme>) -> (Least, egui::Vec2) {
    let mut room = ctx.content_rect();
    let Some(d) = r.map(|r| &r.dialog) else {
        return (Least::default(), room.size());
    };
    if let Some(margin) = d.window_margin.and_then(scope::length) {
        room = room.shrink(margin);
    }
    let mut most = room.size().max(egui::Vec2::ZERO);
    let [wide, high] = d.panel.max_size.map(|side| side.and_then(scope::length));
    if let Some(wide) = wide {
        most.x = most.x.min(wide);
    }
    if let Some(high) = high {
        most.y = most.y.min(high);
    }
    let [wide, high] = d.panel.min_size.map(|side| side.and_then(scope::length));
    (Least { wide, high }, most)
}

/// The least size of the panel, outside its line, where stated.
#[derive(Clone, Copy, Debug, Default)]
struct Least {
    wide: Option<f32>,
    high: Option<f32>,
}

impl<'a> Dialog<'a> {
    /// A dialog answering with `id`, open unless [`Self::open`] says otherwise.
    pub fn new(id: egui::Id) -> Self {
        Self {
            id,
            title: None,
            open: true,
            on_close: None,
            close_label: Cow::Borrowed("Close"),
            default: None,
            scroll_body: true,
            width_key: None,
            frame: None,
        }
    }

    /// The title, also the dialog's name to assistive technology.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Whether the dialog is open; call [`Self::show`] every pass, closed too, so that it can
    /// leave.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Lets the user close the dialog: called in the pass they do.
    pub fn on_close(mut self, on_close: impl FnOnce() + 'a) -> Self {
        self.on_close = Some(Box::new(on_close));
        self
    }

    /// The close button's name to assistive technology; "Close" unless set.
    pub fn close_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.close_label = label.into();
        self
    }

    /// Which of the two [`buttons`] is the dialog's default button: drawn as
    /// [`ButtonKind::Default`], and pressed by an Enter that no widget takes. None is unless
    /// set; any other [`Button`] of that kind in the dialog is its default button too.
    pub fn default_button(mut self, choice: Choice) -> Self {
        self.default = Some(choice);
        self
    }

    /// `false` for a body that keeps to the room it has (`Ui::available_height`) and scrolls a
    /// part of itself, such as a list under a search field: the dialog then does not scroll it.
    /// `true` unless set.
    pub fn scroll_body(mut self, scroll: bool) -> Self {
        self.scroll_body = scroll;
        self
    }

    /// Has an open dialog as wide as its content measured again in the frame `key` changes in,
    /// before it is drawn: for content that changes its width while the dialog is open, so that
    /// it is as wide as the new content needs, wider or narrower. Each change costs the frame a
    /// second pass, and from the third such frame in a row on a debug build paints egui's "PERF
    /// WARNING": give a key that changes rarely, for a text that counts its number of digits, not
    /// the number, or none and `Label::extend`. None unless set.
    pub fn width_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.width_key = Some(hasher.finish());
        self
    }

    /// The panel's frame in place of `dialog.panel`'s, as `egui::Modal::frame`. Its inner margin
    /// is not used where each area has its own padding.
    pub fn frame(mut self, frame: egui::Frame) -> Self {
        self.frame = Some(frame);
        self
    }

    /// Shows the dialog, `body` between its title and `footer`, which may add nothing; `None`
    /// while it is closed and gone. Under a theme a dialog closed with no exit motion is laid
    /// out once more, unseen, in the pass it is closed in, after its focus is given up, so that
    /// a field in it sees the focus leave and sets what was typed (kde-more.md K270), and is
    /// gone from the next.
    pub fn show<R, F>(
        self,
        ctx: &egui::Context,
        body: impl FnOnce(&mut egui::Ui) -> R,
        footer: impl FnOnce(&mut egui::Ui) -> F,
    ) -> Option<egui::ModalResponse<(R, F)>> {
        let atlas = ThemeAtlas::from_ctx(ctx);
        let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ctx));
        let (key, pass) = (
            self.id.with(("native-theme-dialog", ctx.viewport_id())),
            ctx.cumulative_pass_nr(),
        );
        let opacity_key = key.with("opacity");
        let scrim_key = key.with("scrim");
        let layer = egui::Modal::default_area(self.id).layer();
        let last = ctx
            .data(|d| d.get_temp::<Kept>(key))
            .filter(|kept| kept.pass.saturating_add(1) >= pass);
        let fresh = last.is_none();
        // the focus taken at the open and given back at the close only where the theme states
        // the dialog's rules (`dialog.interaction`: K934 for `QDialog`, K234 for
        // `KirigamiDialog`); unstated, egui's `Modal`, which moves no focus
        let rules = r.and_then(|r| r.dialog.interaction);
        let themed = rules.is_some();
        // Qt Widgets' Enter and Return: the default button, a line field's Shift+Enter (K234,
        // K586)
        let qdialog = rules == Some(DialogInteraction::QDialog);
        let kirigami_rules = rules == Some(DialogInteraction::KirigamiDialog);
        if fresh && !self.open {
            if themed {
                stack::give_back(ctx, key);
            }
            return None;
        }
        let mut kept = last.unwrap_or_else(|| {
            if themed {
                stack::opened(ctx, key, layer);
            }
            // it comes from nothing
            let _: f32 = fade(ctx, key, 0.0, None);
            let _: f32 = fade(ctx, opacity_key, 0.0, None);
            let _: f32 = fade(ctx, scrim_key, 0.0, None);
            Kept::new(pass)
        });
        kept.pass = pass;
        stack::shown(ctx, key, !self.open);
        let way = r.and_then(Way::of);
        let (end, motions) = if self.open {
            (1.0, way.map(|way| [way.entrance, way.fade, way.scrim]))
        } else {
            (0.0, way.map(|way| [way.exit; 3]))
        };
        let [moves, fades, dims] = motions.unwrap_or_default();
        // past its ends where the curve overshoots them
        let gone = fade(ctx, key, end, moves);
        let opacity = fade(ctx, opacity_key, end, fades).clamp(0.0, 1.0);
        let dimmed = fade(ctx, scrim_key, end, dims).clamp(0.0, 1.0);
        // gone where it and its scrim have faded out, but under a theme not in the pass it leaves in: that one
        // lays it out unseen once, after its focus is given up, so a field in it sees the focus
        // leave and sets what was typed, as KDE's spin box does as its dialog closes
        // (kde-more.md K270); egui's own modal goes at once
        let seen = opacity.max(dimmed) > 0.0;
        if !self.open && !seen && (kept.leaving || r.is_none()) {
            ctx.data_mut(|d| d.remove::<Kept>(key));
            if themed {
                stack::give_up_focus(ctx, layer);
                stack::give_back(ctx, key);
            }
            return None;
        }
        if !self.open && !kept.leaving {
            if kirigami_rules {
                let back = reopen_target(ctx, (key, layer), &kept);
                ctx.data_mut(|d| d.insert_temp(Within::reopen_key(key), back));
            }
            stack::give_up_focus(ctx, layer);
            if !seen {
                // the pass that takes it away
                ctx.request_repaint();
            }
            if ctx.memory(|m| m.top_modal_layer()) == Some(layer) {
                // what is open over a dialog was opened in it
                egui::Popup::close_all(ctx);
            }
        }
        let opened = self.open && (fresh || kept.leaving);
        // opened again on its way out, it has given the focus up
        kept.unfocused |= opened;
        if opened {
            // Kirigami's footer starts from its first button at every opening (K964)
            kept.current = 0;
        }
        kept.leaving = !self.open;
        if let Some(button) = kept.press.take().filter(|_| self.open) {
            ctx.input_mut(|i| i.events.push(click_on(button)));
        }
        // the dialog's own Tab order and arrows, from its last pass, before its widgets meet
        // egui's moves of this pass; not while a popup over it has the keys
        let on_top = ctx.memory(|m| m.top_modal_layer()) == Some(layer);
        let mut held_tab = None;
        if self.open && !opened && on_top && !popups::any_open(ctx) {
            let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
            if kirigami_rules {
                held_tab = kirigami_keys(ctx, layer, &mut kept, rtl);
            } else if qdialog {
                qdialog_arrows(ctx, key, rtl);
            }
        }

        // a field of one line keeps the focus at Shift+Enter, as KDE's line edit (K586)
        let shift_enter_field = keys::field_at_shift_enter(ctx).filter(|_| self.open && qdialog);
        let (least, most) = sizes(ctx, r);
        let from_content = r.is_some_and(|r| r.dialog.width_from_content == Some(true));
        let sizing = from_content && fresh;
        let basis =
            from_content.then(|| width::Basis::now(ctx, atlas.as_ref(), most, self.width_key));
        let due = |basis: &width::Basis| kept.width.due(ctx, basis);
        let again = self.open && !fresh && basis.as_ref().is_some_and(due);
        if again {
            ctx.request_discard("a dialog's width is measured again");
        }
        let natural = kept.width.wide.filter(|_| from_content);
        let wide = natural.map(|wide| wide.min(most.x));
        let mut first = most;
        if !from_content {
            first.x = first.x.min(ctx.global_style().spacing.default_area_size.x);
        }
        let within = Within {
            key,
            keys: self.open && !opened && qdialog,
            qdialog,
            kirigami: kirigami_rules,
            leaving: !self.open,
            default: self.default,
        };
        let mut area = egui::Modal::default_area(self.id)
            .info(egui::UiStackInfo::new(egui::UiKind::Modal).with_tag_value(WITHIN, within))
            .fade_in(false)
            .default_size(first)
            .sizing_pass(sizing);
        let before = egui::AreaState::load(ctx, self.id).and_then(|state| state.size);
        let rounded_half_up = r.is_some_and(|r| {
            r.layout.overlay_dialog_placement == Some(OverlayDialogPlacement::RoundedHalfUp)
        });
        // Kirigami's place for the panel, in whole points
        let mut kirigami = None;
        if let Some(before) = before.filter(|_| rounded_half_up || wide.is_some()) {
            // egui centres an area by the size of the last pass in its room, on the half point an
            // odd spare room leaves, rounded to the device pixel; Kirigami's panel stands on whole
            // points in its overlay, the window's size as the window holds it, the half rounded
            // up (`OverlayDialogPlacement::RoundedHalfUp`, K412); either as wide as this pass
            // lays it
            let room = ctx.content_rect().size();
            // the window's device size over the scale, its logical size rounded (K408)
            let held = |room: f32| (room + 0.5).floor();
            // on one axis: from where egui centres the last pass's size to the panel's place
            let by = |room: f32, size: f32, before: f32| {
                if rounded_half_up {
                    half_up(held(room) - size) - 0.5 * (room - before)
                } else {
                    0.5 * (before - size)
                }
            };
            let size = egui::vec2(wide.unwrap_or(before.x), before.y);
            let by = egui::vec2(by(room.x, size.x, before.x), by(room.y, size.y, before.y));
            if rounded_half_up {
                let at = |room: f32, size: f32| half_up(held(room) - size);
                kirigami = Some(egui::pos2(at(room.x, size.x), at(room.y, size.y)));
            }
            area = area.anchor(egui::Align2::CENTER_CENTER, by);
            if wide.is_some() {
                area = area.constrain(false);
            }
        }
        if let Some(title) = &self.title {
            area = area.accessible_name(title.clone());
        }
        let mut modal = egui::Modal::new(self.id)
            .area(area)
            .frame(egui::Frame::NONE);
        if let Some(scrim) = r.and_then(|r| r.colors.scrim) {
            modal.backdrop_color = reads::to_color32(scrim);
        }
        modal.backdrop_color = modal.backdrop_color.gamma_multiply(dimmed);
        // `Modal::show` paints the scrim into the dialog's own layer first
        let painted = ctx.graphics(|g| g.get(layer).map(|list| list.next_idx().0));
        let from = egui::layers::ShapeIdx(painted.unwrap_or_default().saturating_add(1));

        let Self {
            title,
            open,
            on_close,
            close_label,
            scroll_body,
            frame,
            ..
        } = self;
        let close = on_close.is_some().then_some(close_label.as_ref());
        let mut close_button = None;
        let popup_open = popups::any_open(ctx);
        let mut response = modal.show(ctx, |ui| {
            let frame = frame.unwrap_or_else(|| ui.native_frame(Surface::Dialog));
            let mut panel = Panel {
                key,
                areas: r.map_or_else(Areas::default, |r| Areas::of(r, frame.stroke.width)),
                least,
                most,
                across: scroll_body && (!from_content || (!sizing && wide == Some(most.x))),
                basis,
                scroll_body,
                kept: &mut kept,
                title: title.as_deref(),
                close,
                close_button: &mut close_button,
                row: r.and_then(|r| small_parts::fill(&r.dialog.button_row)),
                under_row: None,
            };
            let mut place = egui::UiBuilder::new();
            if again {
                // not `Area::sizing_pass`, whose `Ui` takes no focus and no key
                let room = egui::Rect::from_min_size(ui.max_rect().min, most);
                place = place.sizing_pass().max_rect(room);
            } else if let Some(wide) = wide {
                let room = egui::vec2(wide, most.y);
                place = place.max_rect(egui::Rect::from_min_size(ui.max_rect().min, room));
            }
            let (shown, grown) = ui
                .scope_builder(place, |ui| panel.show(ui, frame, body, footer))
                .inner;
            if !open {
                // over everything in the panel: a dialog that leaves is a picture of itself
                let cover = key.with("leaving");
                let sense = egui::Sense::CLICK | egui::Sense::DRAG;
                let _ = ui.interact(shown.response.rect, cover, sense);
            }
            if again || (grown && ui.ctx().will_discard()) {
                width::keep_places(ui);
            }
            (shown.inner, shown.response.rect)
        });
        if let Some(held_tab) = held_tab {
            held_tab.after_body(ctx);
        }
        response.any_popup_open = popup_open;
        if from_content && popup_open && !popups::any_open(ctx) {
            // a measure may have waited for it
            ctx.request_repaint();
        }
        // egui lays the area on the device pixel nearest Kirigami's place; at a fractional scale
        // Kirigami's lies between two, its line on a pixel it covers partly and its fill from
        // the device column `ceil(s × (x + 1))` (K412): the panel is moved there as drawn
        let ppp = ctx.pixels_per_point();
        let laid = response.inner.1.min;
        // half a device pixel, and half the 1/32 point egui lays a `Ui`'s rectangle on
        // (`GuiRounding::round_ui`); a panel egui moved further (into the window) keeps its place
        let near = 0.5 / ppp + 0.5 * egui::emath::GUI_ROUNDING;
        let sub_pixel = |by: f32| if by.abs() <= near { by } else { 0.0 };
        let off_pixel = match kirigami {
            Some(at) => egui::vec2(sub_pixel(at.x - laid.x), sub_pixel(at.y - laid.y)),
            None => egui::Vec2::ZERO,
        };
        let size = (way.is_some() && gone != 1.0)
            .then(|| dialog_scale(r?, gone))
            .flatten()
            .map(|scale| (response.inner.1.center(), scale));
        let drawn = size.map(|(middle, scale)| {
            let laid = response.inner.1.size();
            egui::Rect::from_center_size(middle, egui::vec2(laid.x * scale, laid.y * scale))
        });
        let rise = way.and_then(|way| way.rise).filter(|_| gone < 1.0);
        if opacity < 1.0 || off_pixel != egui::Vec2::ZERO || size.is_some() || rise.is_some() {
            let offset = rise.map_or(egui::Vec2::ZERO, |rise| {
                egui::vec2(0.0, (1.0 - gone.max(0.0)) * rise)
            });
            let offset = egui::vec2(offset.x + off_pixel.x, offset.y + off_pixel.y);
            draw_layer_scaled_at(ctx, (layer, from), opacity, offset, size);
        }
        if ctx.input(|i| i.pointer.any_pressed()) {
            kept.popup_pressed = response.any_popup_open;
            let at = ctx.input(|i| i.pointer.interact_pos());
            kept.panel_pressed = drawn.zip(at).is_some_and(|(drawn, at)| drawn.contains(at));
        }
        if open {
            keys::keep_field_at_shift_enter(ctx, shift_enter_field);
            let default = kept_button(ctx, Within::default_key(key));
            if kept.unfocused && themed {
                if response.is_top_modal && !sizing {
                    kept.unfocused = false;
                    let close = close_button.map(|(id, _)| id);
                    // Qt Widgets' first stop (K234, K932); Kirigami's focus is on the dialog
                    // itself, on none of its controls, at the first opening (K234, K377), and at
                    // a later one where the last close left it (K939, K1011)
                    let stop = if kirigami_rules {
                        let back = Within::reopen_key(key);
                        ctx.data(|d| d.get_temp::<Option<egui::Id>>(back)).flatten()
                    } else {
                        first_stop(ctx, (key, layer), default, close)
                    };
                    if ctx.memory(|m| m.focused()).is_none()
                        && let Some(stop) = stop
                    {
                        ctx.memory_mut(|m| m.request_focus(stop));
                        ctx.request_repaint();
                    }
                } else if fresh {
                    // egui knows the top dialog a pass late
                    ctx.request_repaint();
                }
            }
            // what has the focus, for the next opening (K939, K1011); not in a pass of Escape,
            // whose focus egui has taken away before the dialog closes (`Focus::begin_pass`)
            if !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                kept.focus_at = ctx.memory(|m| m.focused());
            }
            // a list that closed in this pass may let its Enter pass on
            let closed_on_enter = || keys::lets_enter_pass(ctx) && !popups::any_open(ctx);
            let alone = response.is_top_modal && (!response.any_popup_open || closed_on_enter());
            if let Some(button) = default.filter(|_| within.keys && alone)
                && keys::take_enter(ctx)
            {
                // in the next pass, as a widget after the button may have had the key
                kept.press = Some(button);
                ctx.request_repaint();
            }
        } else {
            // whatever its content asked for, a picture takes no keys
            stack::give_up_focus(ctx, layer);
        }
        let held = kept.popup_pressed || kept.panel_pressed;
        kept.close = close_button.map(|(id, _)| id);
        ctx.data_mut(|d| d.insert_temp(key, kept));
        if open
            && let Some(on_close) = on_close
            && (close_button.is_some_and(|(_, clicked)| clicked) || closes(&response, held))
        {
            on_close();
        }
        let (inner, panel) = response.inner;
        response.response.rect = panel;
        Some(egui::ModalResponse {
            response: response.response,
            backdrop_response: response.backdrop_response,
            inner,
            is_top_modal: response.is_top_modal,
            any_popup_open: response.any_popup_open,
        })
    }
}

/// The dialog's panel in one pass: its frame with the three areas in it.
struct Panel<'a> {
    key: egui::Id,
    areas: Areas,
    least: Least,
    most: egui::Vec2,
    /// Whether the body scrolls sideways: only where the panel is as wide as it may be.
    across: bool,
    /// What its width is measured in, where it is as wide as its content.
    basis: Option<width::Basis>,
    scroll_body: bool,
    kept: &'a mut Kept,
    title: Option<&'a str>,
    /// The close button's name, in a dialog the user can close.
    close: Option<&'a str>,
    /// The close button of this pass, and whether it was clicked.
    close_button: &'a mut Option<(egui::Id, bool)>,
    /// `dialog.button_row`'s fill, where stated.
    row: Option<egui::Color32>,
    /// The place under the footer's widgets where that fill is drawn, and the footer's top, in a
    /// pass with a footer.
    under_row: Option<(egui::layers::ShapeIdx, f32)>,
}

impl Panel<'_> {
    /// Fills the button row of the panel `frame` drew in `panel` as the theme states it
    /// ([`Self::row`]): from the footer's top to the panel's lower edge, as wide as the panel,
    /// within its line and its corners.
    fn fill_row(&self, ui: &egui::Ui, frame: &egui::Frame, panel: egui::Rect) {
        let Some((fill, (at, top))) = self.row.zip(self.under_row) else {
            return;
        };
        let line = frame.stroke.width;
        let inside = (panel - frame.outer_margin).shrink(line);
        let corners = frame.corner_radius - u8_from_f32_saturating(line);
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let resolved = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        // the panel's corners alone, in the curve it states
        let curve = resolved.map(|r| {
            let mut curve = r.dialog.panel.clone();
            let drawn = PartStated::FILL.union(PartStated::STROKE);
            curve.stated = curve.stated.difference(drawn);
            curve
        });
        let painter = ui.painter();
        let curved = curve.and_then(|curve| {
            let outline = Outline::Box(inside, corners);
            outline.part_shape(painter, &curve, Some(fill), egui::Stroke::NONE)
        });
        let plain = || egui::Shape::rect_filled(inside, corners, fill);
        let rows = inside.intersect(egui::Rect::everything_below(top));
        let painter = painter.with_clip_rect(rows);
        painter.set(at, curved.unwrap_or_else(plain));
    }

    /// The panel, and whether the frame is drawn again as something stands out of it.
    fn show<R, F>(
        &mut self,
        ui: &mut egui::Ui,
        mut frame: egui::Frame,
        body: impl FnOnce(&mut egui::Ui) -> R,
        footer: impl FnOnce(&mut egui::Ui) -> F,
    ) -> (egui::InnerResponse<(R, F)>, bool) {
        if self.areas.split {
            frame.inner_margin = egui::Margin::ZERO;
        }
        let chrome = frame.total_margin().sum();
        let most = egui::vec2(
            clamp_length(self.most.x - chrome.x),
            clamp_length(self.most.y - chrome.y),
        );
        let Least { wide, high } = self.least;
        let mut grown = false;
        let shown = frame.show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(most.x));
            ui.set_max_height(most.y);
            if let Some(wide) = wide {
                ui.set_min_width(clamp_length(wide - chrome.x).min(most.x));
            }
            let high = high.map(|high| clamp_length(high - chrome.y).min(most.y));
            ui.native_set_style(Role::Dialog, RoleVariant::Normal);
            // of its own in every pass, so that its widgets keep their ids
            let room = ui.available_rect_before_wrap();
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(room));
            let stays = self.basis.is_some()
                && !ui.is_sizing_pass()
                && (self.kept.leaving || ui.input(|i| i.pointer.any_down()));
            if stays {
                let mut clip = inner.clip_rect();
                let margin = frame.inner_margin;
                clip.set_left(clip.left().max(room.left() - margin.leftf()));
                clip.set_right(clip.right().min(room.right() + margin.rightf()));
                inner.set_clip_rect(clip);
            }
            let (answer, needs) = self.areas(&mut inner, (high, most.y), body, footer);
            let mut taken = inner.min_rect();
            if stays {
                // what stands out of it widens the panel later, or not at all
                taken.set_right(taken.right().min(room.right()));
                taken.set_left(taken.left().max(room.left()));
            }
            ui.advance_cursor_after_rect(taken);
            let needs = Needs {
                wide: needs.wide + chrome.x,
                ..needs
            };
            let width = &mut self.kept.width;
            match &self.basis {
                Some(basis) if ui.is_sizing_pass() => {
                    width.measured(needs, wide.unwrap_or_default(), basis);
                }
                Some(basis) if !self.kept.leaving => {
                    grown = width.grow(ui, needs.wide, basis);
                    width.bar(ui.ctx(), needs.over, basis);
                }
                _ => {}
            }
            answer
        });
        self.fill_row(ui, &frame, shown.response.rect);
        (shown, grown)
    }

    /// The three areas one under another, at least and at most as `high` as given; what they
    /// answer, and what they need.
    fn areas<R, F>(
        &mut self,
        ui: &mut egui::Ui,
        (least, most): (Option<f32>, f32),
        body: impl FnOnce(&mut egui::Ui) -> R,
        footer: impl FnOnce(&mut egui::Ui) -> F,
    ) -> ((R, F), Needs) {
        let areas = self.areas;
        let gaps = ui.spacing().item_spacing;
        // areas of their own paddings lie one against another
        let gap = if areas.split { 0.0 } else { gaps.y };
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.min_rect().top();
        let across = ui.max_rect().x_range();
        let (header, title_wide) = self.header(ui, gaps).unzip();
        if header.is_some() {
            ui.add_space(gap);
        }

        let mut body_margin = areas.body;
        if header.is_none() {
            body_margin.top = areas.alone.top;
        }
        // a footer that adds nothing has no padding, and the body then ends the dialog
        let has_footer = self.kept.footer != Footer::None;
        if !has_footer {
            body_margin.bottom = areas.alone.bottom;
        }
        let below = match self.kept.footer {
            Footer::High(height) => Some(height + gap),
            Footer::None | Footer::Unknown => None,
        };
        let above = ui.cursor().top() - top;
        let room = below.map_or(most - above, |below| most - above - below);
        // sideways only for content that cannot be as narrow as the window leaves it
        let area = egui::ScrollArea::new([self.across, self.scroll_body])
            .id_salt(self.key)
            .max_height(clamp_length(room))
            .min_scrolled_width(0.0)
            .min_scrolled_height(0.0)
            .auto_shrink([false, true]);
        let fade = scope::stated_edge_fade(ui);
        let centred = self.kept.centred;
        let by_content = matches!(areas.text, Some(DialogTextAlign::StartWithContent { .. }));
        // the body is no view that takes the focus itself
        let scrolled = ui.native_scroll(area, false, |ui| {
            ui.spacing_mut().scroll.fade = fade;
            ui.spacing_mut().item_spacing = gaps;
            let padded = egui::Frame::NONE.inner_margin(body_margin);
            let shown = padded.show(ui, |ui| {
                let room = ui.max_rect().width();
                // from right to left the body is mirrored: its widgets stand at the right (K246),
                // once the pass that measures them has given the panel its width; in a layout of
                // its own in every pass, so that its widgets keep their ids
                let align = if ui.is_sizing_pass() {
                    egui::Align::Min
                } else if areas.text == Some(DialogTextAlign::Center) || (by_content && centred) {
                    egui::Align::Center
                } else if areas.rtl {
                    egui::Align::Max
                } else {
                    egui::Align::Min
                };
                let layout = egui::Layout::top_down(align);
                let first = text::next_shape(ui);
                let body = ui.with_layout(layout, body);
                let centred = match areas.text {
                    Some(DialogTextAlign::StartWithBody) => {
                        Some(body.response.rect.height() <= 0.0)
                    }
                    other => content::leads(ui, first, other).map(|leads| !leads),
                };
                (room, body.inner, centred)
            });
            let (room, answer, centred) = shown.inner;
            let drawn = shown.response.rect;
            let needs = drawn.width();
            let beyond = needs - body_margin.sum().x - room;
            (answer, needs, beyond, centred, drawn.bottom())
        });
        ui.spacing_mut().scroll.fade = fade;
        let scrolls = scrolled.content_size.y > scrolled.inner_rect.height();
        let (answer, mut needs, beyond, now, body_end) = scrolled.inner;
        // a body scrolled past some of its text, which is not painted then, stays as it was
        let passed_by = by_content && scrolls && !centred;
        if let Some(now) = now.filter(|now| *now != centred && !passed_by) {
            self.kept.centred = now;
            ui.ctx()
                .request_discard("a dialog's texts stand by what it holds");
            ui.ctx().request_repaint();
        }
        let body_bottom = ui.cursor().top();
        if let Some(least) = least {
            let used = body_bottom - top;
            let left = below.map_or(least - used, |below| least - used - below);
            if left > 0.0 {
                ui.add_space(left);
            }
        }
        let mut footer_margin = egui::Margin::ZERO;
        if has_footer {
            ui.add_space(gap);
            footer_margin = areas.footer;
        }
        // not where a body that stands out would have it
        let place = egui::Rect::from_x_y_ranges(across, ui.available_rect_before_wrap().y_range());
        let place = egui::UiBuilder::new().max_rect(place);
        let foot_room = across.span() - footer_margin.sum().x;
        let under_row = (self.row).map(|_| ui.painter().add(egui::Shape::Noop));
        let foot = ui.scope_builder(place, |ui| {
            let padded = egui::Frame::NONE.inner_margin(footer_margin);
            padded.show(ui, |ui| {
                ui.spacing_mut().item_spacing = gaps;
                let answer = footer(ui);
                (answer, ui.min_size())
            })
        });
        let foot = foot.inner;
        let foot_rect = foot.response.rect;
        let (footer, foot_size) = foot.inner;
        let has_footer = foot_size.y > 0.0;
        self.under_row = (under_row.filter(|_| has_footer)).map(|at| (at, foot_rect.top()));
        let row = Within::row_key(self.key);
        let row = ui.ctx().data_mut(|d| d.remove_temp::<ButtonRow>(row));
        let foot_left = foot_rect.left() + footer_margin.leftf();
        let sizing = ui.is_sizing_pass();
        // the buttons stand at the far end, whatever room is left beside them
        let row_wide = |row: ButtonRow| row.from - foot_left + row.width;
        let foot_wide = match row {
            Some(row) if row.height >= foot_size.y => row_wide(row),
            // what follows them on their line is pushed out of any panel
            Some(row) if !sizing => row_wide(row).max(foot_size.x.min(foot_room)),
            _ => foot_size.x,
        } + footer_margin.sum().x;
        self.kept.footer = if has_footer {
            Footer::High(foot_rect.height())
        } else {
            Footer::None
        };
        self.kept.foot = has_footer.then_some(foot_rect);
        // in the first pass the body's room is not known yet
        let high = above + scrolled.content_size.y + (foot_rect.bottom() - body_bottom);
        // what fills the body follows the bar while it comes in
        let stands_out = beyond >= 0.5 / ui.pixels_per_point();
        let over = self.scroll_body && high > most;
        if over && (sizing || stands_out) {
            needs += ui.spacing().scroll.allocated_width();
        }
        let needs = title_wide.map_or(needs, |title| needs.max(title));
        let wide = needs.max(foot_wide);
        let drawn = match areas.lines {
            Some(DialogAreaLinePlacement::FooterAlways) => true,
            // as the body is painted in this pass, before what the wheel or the bar moved it by;
            // under half a device pixel below the edge is none
            Some(DialogAreaLinePlacement::FooterOverMore) => {
                self.scroll_body
                    && body_end - scrolled.inner_rect.bottom() >= 0.5 / ui.pixels_per_point()
            }
            _ => self.scroll_body && scrolled.content_size.y > scrolled.inner_rect.height(),
        };
        if let Some(line) = areas.line.filter(|_| drawn) {
            // over the footer's first rows, or on the last ones above it (gnome-rows.md GN-92.11)
            let (under, rise) = match areas.lines {
                Some(DialogAreaLinePlacement::FooterAlways) => (None, 0.0),
                Some(DialogAreaLinePlacement::FooterOverMore) => (None, line.width),
                _ => (header.map(|header| header.bottom() - line.width), 0.0),
            };
            let above = has_footer.then_some(foot_rect.top() - rise);
            for top in under.into_iter().chain(above) {
                let rows = top..=top + line.width;
                let rect = egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), rows);
                ui.painter().rect_filled(rect, 0.0, line.color);
            }
            if let Some((top, shade)) = above.zip(areas.shade) {
                let rows = top - shade..=top;
                let over = egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), rows);
                ui.painter().add(runs_out(over, line.color));
            }
        }
        ((answer, footer), Needs { wide, over })
    }

    /// The header in its padding, where the dialog has a title or a close button; its place and
    /// the width it needs.
    fn header(&mut self, ui: &mut egui::Ui, gaps: egui::Vec2) -> Option<(egui::Rect, f32)> {
        let close = self.close.filter(|_| self.areas.close);
        if self.title.is_none() && close.is_none() {
            return None;
        }
        let padded = egui::Frame::NONE.inner_margin(self.areas.header);
        let shown = padded.show(ui, |ui| {
            ui.spacing_mut().item_spacing = gaps;
            let close = close.map(|name| (self.kept.close_hot, name));
            let centred = match self.areas.text {
                Some(DialogTextAlign::Center) => true,
                Some(DialogTextAlign::StartWithBody | DialogTextAlign::StartWithContent { .. }) => {
                    self.kept.centred
                }
                _ => false,
            };
            let centred = centred && !ui.is_sizing_pass();
            title_line(ui, self.title, close, (self.areas.rtl, centred))
        });
        let (close, natural) = shown.inner;
        if let Some(close) = close {
            self.kept.close_hot = close.hovered() || close.is_pointer_button_down_on();
            *self.close_button = Some((close.id, close.clicked()));
        }
        let natural = natural + self.areas.header.sum().x;
        Some((shown.response.rect, natural))
    }
}

/// `egui::ModalResponse::should_close`, but for a click outside the panel while a popup is open,
/// and for one `held`: a popup was open when it went down, which it closes alone, or it went down
/// on the panel drawn larger than it is laid ([`Kept::panel_pressed`]).
fn closes<R>(modal: &egui::ModalResponse<R>, held: bool) -> bool {
    let outside = modal.backdrop_response.clicked() && !modal.any_popup_open && !held;
    let escape = || {
        let ctx = &modal.response.ctx;
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    };
    outside
        || modal.response.should_close()
        || (modal.is_top_modal && !modal.any_popup_open && escape())
}

/// The event that clicks `button`, whatever has the focus.
fn click_on(button: egui::Id) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: button.accesskit_id(),
        data: None,
    })
}

/// Half of the room `spare` a box leaves, a whole number of points, the half rounded up, so the
/// odd point goes before the box (above it, or left of it), never on the half: as Kirigami
/// centres its dialog in its window and a title beside the close button (kde-more.md K269, JS
/// `Math.round`: −0.5 gives 0, 0.5 gives 1).
pub(crate) fn half_up(spare: f32) -> f32 {
    (0.5 * spare + 0.5).floor()
}

/// `title` in `dialog.title`: its size (the dialog cell's heading), face, colour and line.
/// The label, its height and its width uncut.
fn title_label(ui: &egui::Ui, title: &str) -> (egui::Label, f32, f32) {
    let mut text = egui::RichText::new(title);
    let mut font = egui::TextStyle::Heading.resolve(ui.style());
    let mut stated = None;
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    if let Some(atlas) = &atlas
        && let Some(r) = atlas.resolved(ui.ctx())
    {
        let own = &r.dialog.title;
        font.family = atlas.font_family(own);
        if let Some(color) = reads::text_color_of(own) {
            text = text.color(color);
        }
        if own.stated.contains(TextStated::LINE_HEIGHT) {
            stated = scope::length(own.line_height).filter(|line| *line > 0.0);
        }
    }
    let height = stated.unwrap_or_else(|| ui.ctx().fonts_mut(|f| f.row_height(&font)));
    let text = text.font(font.clone()).line_height(stated);
    let extend = Some(egui::TextWrapMode::Extend);
    let galley = egui::WidgetText::from(text.clone()).into_galley(ui, extend, f32::INFINITY, font);
    let width = galley.size().x;
    let label = egui::Label::new(text).selectable(false).truncate();
    (label, height, width)
}

/// The title and, at the end of its line, the close button, whether it was under the pointer and
/// its name; the button's answer, and the width the line needs. Where `centred` the title stands
/// in the middle of the line, less the close button's box and the room before it.
fn title_line(
    ui: &mut egui::Ui,
    title: Option<&str>,
    close: Option<(bool, &str)>,
    (rtl, centred): (bool, bool),
) -> (Option<egui::Response>, f32) {
    let title = title.map(|title| title_label(ui, title));
    let from_left = egui::Layout::left_to_right(egui::Align::Center);
    let from_right = egui::Layout::right_to_left(egui::Align::Center);
    let (from_start, from_end) = if rtl {
        (from_right, from_left)
    } else {
        (from_left, from_right)
    };
    // as high as the higher of the two; a button taller than a control's least height grows it
    let mut row = egui::vec2(ui.available_width(), 0.0);
    if close.is_some() {
        row.y = ui.spacing().interact_size.y;
    }
    let title = title.map(|(label, height, width)| {
        row.y = row.y.max(height);
        (label, height, width)
    });
    ui.allocate_ui_with_layout(row, from_end, |ui| {
        // the room between the title's end and the close button's box where the theme states
        // it (K833: 4, the title cut there), else egui's item spacing: egui spaces the title
        // from the button by this line's spacing, the button laid inside at its own
        let stated_gap = ThemeAtlas::from_ctx(ui.ctx()).and_then(|atlas| {
            atlas
                .resolved(ui.ctx())
                .and_then(|r| r.dialog.title_close_gap)
                .and_then(scope::length)
        });
        let close = close.map(|(hot, name)| match stated_gap {
            Some(gap) => {
                let own_spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.x = gap;
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing = own_spacing;
                    close_button(ui, hot, name)
                })
                .inner
            }
            None => close_button(ui, hot, name),
        });
        // the line as high as the close button's box makes it
        let high = ui.min_rect().height().max(row.y);
        let title = title.map(|(title, height, width)| {
            // the room before a centred title, in a line that leaves some
            let lead = |ui: &mut egui::Ui| {
                let free = ui.available_width() - width;
                if centred && free > 0.0 {
                    ui.add_space(0.5 * free);
                }
            };
            let atlas = ThemeAtlas::from_ctx(ui.ctx());
            let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
            let rounded_half_up = r.as_ref().is_some_and(|r| {
                r.dialog.title_placement == Some(DialogTitlePlacement::RoundedHalfUp)
            });
            // where the theme states `dialog.title_placement` `RoundedHalfUp`, on the line's top
            // and half the room it leaves below that, the odd point above, a whole point at every
            // scale (kde-more.md K255, K269: Kirigami's title 25 high beside the 34 of the close
            // button's box stands 5 below its top), where egui's centring puts it on the half;
            // elsewhere egui's own centring down the line; the casts saturate
            let above = half_up(high - height).max(0.0);
            let cross = if rounded_half_up {
                egui::Align::Min
            } else {
                egui::Align::Center
            };
            let start = egui::Layout::from_main_dir_and_cross_align(from_start.main_dir, cross);
            let add = |ui: &mut egui::Ui| {
                if !rounded_half_up {
                    let line = egui::vec2(ui.available_width(), high);
                    let add = |ui: &mut egui::Ui| {
                        lead(ui);
                        ui.add(title)
                    };
                    return ui.allocate_ui_with_layout(line, start, add).inner;
                }
                ui.with_layout(start, |ui| {
                    lead(ui);
                    let room = egui::Margin {
                        top: above as i8,
                        ..egui::Margin::ZERO
                    };
                    egui::Frame::NONE
                        .inner_margin(room)
                        .show(ui, |ui| ui.add(title))
                        .inner
                })
                .inner
            };
            let shown = text::settled(ui, r.map(|r| &r.dialog.title), add);
            shown.intrinsic_size().unwrap_or(shown.rect.size()).x
        });
        let button = close.as_ref().map(|(_, wide)| *wide);
        let close = close.map(|(close, _)| close);
        let gap = button.zip(title).map(|_| ui.spacing().item_spacing.x);
        let natural = button.into_iter().chain(gap).chain(title).sum();
        (close, natural)
    })
    .inner
}

/// The flat tool button that closes a dialog (K136), in the Tab order whatever a tool bar's
/// buttons are: `window-close-symbolic` at rest,
/// `window-close` while it is `hot`, of a freedesktop icon theme that has them, else the icon
/// set's `IconRole::WindowClose` in both, else a cross as egui's `Window` closes by. A tool button
/// in its margin (kde-more.md K255: Kirigami's close button is K149's 34 x 34 tool button box),
/// its content the icon's side, the tool button icon's, the image or the cross, whether the image
/// has loaded yet or not, the image in its own shape in the middle of that square
/// ([`in_icon_square`]). The button's answer, and the width of its box, the margin with it.
fn close_button(ui: &mut egui::Ui, hot: bool, name: &str) -> (egui::Response, f32) {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    // the margin `Button` lays a tool button in; one egui cannot lay out is none there too
    let margin = (atlas.as_ref())
        .and_then(|atlas| atlas.resolved(ui.ctx()))
        .and_then(|r| tool_margin(r).ok())
        .unwrap_or(egui::Margin::ZERO);
    let shown = atlas.as_ref().and_then(|atlas| {
        let r = atlas.resolved(ui.ctx())?;
        let (named, state) = if hot {
            (Named("window-close"), WidgetState::HOVER)
        } else {
            (Named("window-close-symbolic"), WidgetState::NONE)
        };
        let size = match stated_size(&r.toolbar.button_icon(WidgetState::NONE)) {
            Some(size) => size,
            None => icon_size(r, IconContext::Toolbar).unwrap_or(ui.spacing().icon_width),
        };
        let color = reads::icon_ink_or(&r.toolbar.button_icon(state), ui.visuals().text_color());
        let look = (size, color);
        let (role, set) = (IconRole::WindowClose, atlas.icon_set());
        let image = load(ui, atlas, &named, IconKey::name(named.0, set), look)
            .or_else(|| load(ui, atlas, &role, IconKey::role(role, set), look));
        Some((image, size))
    });
    let crossed = !matches!(shown, Some((Some(_), _)));
    let button = match shown {
        // in its own shape in the middle of its square, unstretched
        Some((Some(image), side)) => Button::new(in_icon_square(image, side)),
        Some((None, side)) => Button::new(egui::Atom::default().atom_size(egui::Vec2::splat(side))),
        None => Button::new(()).min_size(egui::Vec2::splat(ui.spacing().interact_size.y)),
    };
    let response = ui.add(button.kind(ButtonKind::Tool).tab_stop());
    if crossed {
        let pen = ui.style().interact(&response).fg_stroke;
        let side = egui::Vec2::splat(ui.spacing().icon_width_inner);
        let cross = egui::Rect::from_center_size(response.rect.center(), side);
        let painter = ui.painter();
        painter.line_segment([cross.left_top(), cross.right_bottom()], pen);
        painter.line_segment([cross.right_top(), cross.left_bottom()], pen);
    }
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    let wide = response.rect.width() + margin.sum().x;
    (response, wide)
}

/// An icon by its freedesktop name alone: in another icon set it is none, as no other stands for
/// it.
#[derive(Debug)]
pub(crate) struct Named(pub(crate) &'static str);

impl IconProvider for Named {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        (set == IconSet::Freedesktop).then_some(self.0)
    }

    fn icon_svg(&self, _set: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// `icon` of the atlas's icon set and theme, `size` points a side, in `color` where it is of one
/// colour.
pub(crate) fn load(
    ui: &egui::Ui,
    atlas: &ThemeAtlas,
    icon: &dyn IconProvider,
    key: IconKey,
    (size, color): (f32, egui::Color32),
) -> Option<egui::Image<'static>> {
    let mut key = key.size(size).tint(color);
    if let Some(theme) = atlas.icon_theme(ui.ctx().theme()) {
        key = key.icon_theme(theme);
    }
    let image = custom_icon_to_image(ui.ctx(), icon, &key)?;
    Some(image.fit_to_exact_size(egui::Vec2::splat(size)))
}

pub(crate) fn stated_size(icon: &IconStyle) -> Option<f32> {
    let stated = icon.stated.contains(IconStated::SIZE);
    stated.then_some(icon.size).and_then(scope::length)
}

/// Which of a dialog's two [`buttons`] was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The button that does what the dialog asks about: OK.
    Accept,
    /// The button that does not: Cancel.
    Reject,
}

/// A dialog's button row, for the footer of a [`Dialog`]: `accept` and `reject`, push buttons at
/// the right end of `ui` in `dialog.button_order`, `dialog.button_gap` between them, at the left
/// end and mirrored right to left; the one pressed in this pass. Where the theme states no order,
/// `accept` stands left of `reject`. Without room for both beside each other they stand in a row
/// each, the same gap between the rows, but where the theme states `dialog.button_row_stacks`
/// `false` (kde-breeze, K833), which keeps them in one row.
///
/// Where the theme states `dialog.button_row_shares` `Equal`, each is as wide as an equal share of
/// the row; one that needs more has what it needs, and those after it share the rest; more buttons than `dialog.button_row_max` stand in a column, each
/// as wide as the row, the accepting one on top and the rejecting one last; a column of either
/// kind has `dialog.button_stack_gap` between its buttons, where stated, and one of three or more
/// `dialog.button_stack_cancel_gap` before the rejecting one, where stated. What `dialog.button`
/// states stands in place of `button.body`'s in every state.
///
/// With `dialog.button_icons` `Some(true)` they carry the freedesktop icons `dialog-ok` and
/// `dialog-cancel` (K67) in `button.icon`'s size and its colour of the button's state: an icon
/// drawn in one colour, a Breeze icon among them, is loaded white and tinted by the button
/// ([`Button::image_tint_follows_icon_color`]), another drawn in its own colours, untinted; an
/// icon set or theme without them gives them none. The one [`Dialog::default_button`] names is the dialog's default button. In a
/// dialog that leaves, none answers.
pub fn buttons(
    ui: &mut egui::Ui,
    accept: impl Into<egui::WidgetText>,
    reject: impl Into<egui::WidgetText>,
) -> Option<Choice> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    let icon = |name: &'static str| {
        let atlas = atlas.as_ref()?;
        let r = r.filter(|r| r.dialog.button_icons == Some(true))?;
        let icon = r.button.icon(WidgetState::NONE);
        let size = stated_size(&icon).unwrap_or(ui.spacing().icon_width);
        let mut key = IconKey::name(name, atlas.icon_set()).size(size);
        if let Some(theme) = atlas.icon_theme(ui.ctx().theme()) {
            key = key.icon_theme(theme);
        }
        let white = egui::Color32::WHITE;
        if let Some(image) = custom_icon_to_image_in(ui.ctx(), &Named(name), &key, white) {
            return Some((image.fit_to_exact_size(egui::Vec2::splat(size)), true));
        }
        let color = reads::icon_ink_or(&icon, ui.visuals().text_color());
        let key = IconKey::name(name, atlas.icon_set());
        load(ui, atlas, &Named(name), key, (size, color)).map(|image| (image, false))
    };
    let default = Within::of(ui).and_then(|within| within.default);
    let laid = |choice: Choice, text: egui::WidgetText, icon| Laid {
        text,
        icon,
        default: default == Some(choice),
        accepting: choice == Choice::Accept,
        rejecting: choice == Choice::Reject,
        narrows: true,
        place: match choice {
            Choice::Accept => (shares::rank(DialogButtonRole::Accept), 0),
            Choice::Reject => (shares::rank(DialogButtonRole::Reject), 1),
        },
    };
    let mut row = vec![
        (
            Choice::Accept,
            laid(Choice::Accept, accept.into(), icon("dialog-ok")),
        ),
        (
            Choice::Reject,
            laid(Choice::Reject, reject.into(), icon("dialog-cancel")),
        ),
    ];
    if r.is_some_and(|r| r.dialog.button_order == Some(DialogButtonOrder::PrimaryRight)) {
        row.reverse();
    }
    lay_row(ui, r, row).0
}

/// What [`role_buttons`] laid in a pass.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoleRow {
    /// The index in the buttons given of the one pressed in this pass.
    pub pressed: Option<usize>,
    /// Each button's frame, by its index in the buttons given; `Rect::NOTHING` for one not laid.
    pub frames: Vec<egui::Rect>,
}

/// A button of a dialog's row of roles ([`role_buttons`]): its role, which gives its place
/// where the theme states the roles' order, and its label.
#[derive(Clone, Debug)]
pub struct DialogButton {
    role: DialogButtonRole,
    text: egui::WidgetText,
    default: bool,
}

impl DialogButton {
    /// A button of `role` showing `text`.
    pub fn new(role: DialogButtonRole, text: impl Into<egui::WidgetText>) -> Self {
        Self {
            role,
            text: text.into(),
            default: false,
        }
    }

    /// Whether the button is the dialog's default one where the theme states no default button
    /// (`dialog.default_button` unstated); the first one marked is.
    pub fn default_where_unstated(mut self, default: bool) -> Self {
        self.default = default;
        self
    }
}

/// A dialog's button row by the buttons' roles, for the footer of a [`Dialog`], laid as
/// [`buttons`] lays its two: push buttons in the order `dialog.button_places` gives where it
/// places every one (kde-breeze's Help, Reset, Yes, No, the accepting buttons, Apply, Discard,
/// the rejecting ones and the application's own actions last; kde-more.md K66, K375, K378), else
/// in the order of `buttons`, `dialog.button_gap` apart, at the end `dialog.button_align` names,
/// the trailing one where it names none; the index in `buttons` of the one pressed in this pass
/// and each button's frame ([`RoleRow`]). The default button, drawn as [`ButtonKind::Default`]: none where the theme states none
/// (`dialog.default_button`, kde-breeze's, K377); where it names a role, the first of `buttons`
/// of that role, none where none is (K374); where it states none, the first one the application
/// marks ([`DialogButton::default_where_unstated`]). In a dialog that leaves, none answers.
pub fn role_buttons(ui: &mut egui::Ui, buttons: &[DialogButton]) -> RoleRow {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    let roles: Vec<DialogButtonRole> = buttons.iter().map(|button| button.role).collect();
    let order = r
        .and_then(|r| r.dialog.button_places(&roles))
        .map(|places| places.main)
        .filter(|main| main.len() == buttons.len())
        .unwrap_or_else(|| (0..buttons.len()).collect());
    let marked = || buttons.iter().position(|button| button.default);
    let default = match r.and_then(|r| r.dialog.default_button) {
        Some(DialogDefaultButton::None) => None,
        Some(DialogDefaultButton::Role(role)) => {
            buttons.iter().position(|button| button.role == role)
        }
        _ => marked(),
    };
    let accepting = roles
        .iter()
        .position(|role| *role == DialogButtonRole::Accept);
    let row = order
        .into_iter()
        .filter_map(|index| {
            let button = buttons.get(index)?;
            let laid = Laid {
                text: button.text.clone(),
                icon: None,
                default: default == Some(index),
                accepting: accepting == Some(index),
                rejecting: button.role == DialogButtonRole::Reject,
                narrows: button.role != DialogButtonRole::Action,
                place: (shares::rank(button.role), index),
            };
            Some((index, laid))
        })
        .collect();
    let (pressed, laid) = lay_row(ui, r, row);
    let mut frames = vec![egui::Rect::NOTHING; buttons.len()];
    for (index, frame) in laid {
        if let Some(at) = frames.get_mut(index) {
            *at = frame;
        }
    }
    RoleRow { pressed, frames }
}

/// A button of a dialog's row as [`lay_row`] lays it.
struct Laid {
    text: egui::WidgetText,
    /// Its icon, and whether the button tints it ([`Button::image_tint_follows_icon_color`]).
    icon: Option<(egui::Image<'static>, bool)>,
    default: bool,
    /// Whether a Kirigami dialog's footer gives it the focus as it opens again.
    accepting: bool,
    /// Whether a column has a space of its own before it (`dialog.button_stack_cancel_gap`).
    rejecting: bool,
    /// Whether it narrows to its share of the footer (`dialog.button_row_shares`): a standard
    /// button does, an action of the application's own does not (K1070).
    narrows: bool,
    /// Its place in a column that a count of buttons makes (`dialog.button_row_max`), from the
    /// top: by its role, then in the application's order.
    place: (i8, usize),
}

/// What a row keeps of each button's box for its next pass: the margin round the frame is in it,
/// which the footer's padding and the gap reach (K261).
#[derive(Clone, Copy, Debug)]
struct KeptButton {
    /// Its width as it lays itself, unwrapped, as a stacked row wraps its labels.
    own: f32,
    margin: f32,
    /// Its label's width in the button's font.
    label: f32,
}

impl KeptButton {
    /// With a label or a font changed since, its label now `label` wide: as much wider or
    /// narrower, never under the theme's `least` width of a frame; `None` where that width hides
    /// how much room its label before left. A change under `tiny` is none.
    fn labelled(self, label: f32, least: f32, tiny: f32) -> Option<Self> {
        let (by, least) = (label - self.label, least + self.margin);
        if by.abs() < tiny {
            return Some(self);
        }
        let own = if self.own > least + tiny {
            (self.own + by).max(least)
        } else if by < 0.0 {
            self.own
        } else {
            return None;
        };
        Some(Self { own, label, ..self })
    }

    /// Whether the button is cut to `share`. Qt's widths are whole, egui's are not: in a row
    /// that fits (`fits`), a button less than a point wider than its share keeps its own width.
    fn is_cut(self, share: f32, fits: bool) -> bool {
        if fits {
            self.own >= share + 1.0
        } else {
            self.own > share
        }
    }
}

/// Lays `row`, each button with its tag, from the row's leading end to its trailing end in the
/// reading direction, as [`buttons`] describes, at the end `dialog.button_align` names, the
/// trailing one where it names none; the tag of the one pressed in this pass, and each button's
/// frame with its tag.
fn lay_row<T: Copy>(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    mut row: Vec<(T, Laid)>,
) -> (Option<T>, Vec<(T, egui::Rect)>) {
    let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
    if shares::is_column(r, row.len()) {
        row.sort_by_key(|(_, laid)| laid.place);
    } else if rtl {
        row.reverse();
    }
    // where the row stands across the room it leaves: from the left as laid, so mirrored right
    // to left (K375, K376); the equal shares of fewer buttons than shares at the trailing end
    let align = r.and_then(|r| r.dialog.button_align);
    let equal = Shares::of(r, row.len(), 0.0).is_some();
    let trailing = match align.filter(|_| !equal) {
        Some(DialogButtonAlign::Start) => false,
        Some(DialogButtonAlign::Center) => {
            return lay_row_at(ui, r, row, egui::Align::Center);
        }
        _ => true,
    };
    let align = if trailing != rtl {
        egui::Align::Max
    } else {
        egui::Align::Min
    };
    lay_row_at(ui, r, row, align)
}

/// [`lay_row`] with the row, laid from the left, at `align` of the room.
fn lay_row_at<T: Copy>(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    row: Vec<(T, Laid)>,
    align: egui::Align,
) -> (Option<T>, Vec<(T, egui::Rect)>) {
    let key = ui.unique_id().with("native-theme-dialog-buttons");
    let before = ui.ctx().data(|d| d.get_temp::<f32>(key));
    let sizing = ui.is_sizing_pass();
    let within = Within::of(ui);
    let gap = r.and_then(|r| scope::length(r.dialog.button_gap));
    let gap = gap.unwrap_or(ui.spacing().item_spacing.x);
    let pixel = 1.0 / ui.pixels_per_point();
    let room = ui.available_width() + 0.5 * pixel;
    // as wide as its buttons would lay themselves, in the pass before
    let natural_key = key.with("natural");
    let natural = ui.ctx().data(|d| d.get_temp::<f32>(natural_key));
    // a theme whose dialogs never stack their buttons keeps them in one row (K833)
    let may_stack = r.and_then(|r| r.dialog.button_row_stacks) != Some(false);
    let column = shares::is_column(r, row.len());
    let stacked = column || (may_stack && !sizing && natural.is_some_and(|natural| natural > room));
    let stack_gap = r.and_then(|r| r.dialog.button_stack_gap);
    let stack_gap = stack_gap.and_then(scope::length).unwrap_or(gap);
    let cancel_gap = shares::cancel_gap(r, row.len()).filter(|_| stacked);
    let shared = Shares::of(r, row.len(), gap);
    let mut size = ui.available_size_before_wrap();
    size.y = ui.spacing().interact_size.y;
    // each label's own width in the button's font, read every pass: what moves the width its
    // button has without the share while the share holds that width still
    let labels: Vec<f32> = row
        .iter()
        .map(|(_, laid)| {
            let font = egui::FontSelection::FontId(crate::text::button_font(ui.style()));
            let wrap = Some(egui::TextWrapMode::Extend);
            let galley = laid.text.clone().into_galley(ui, wrap, f32::INFINITY, font);
            galley.size().x
        })
        .collect();
    let least = r
        .and_then(|r| scope::length(row_button::rest(r).min_size[0]?))
        .unwrap_or_default();
    let kept: Vec<Option<KeptButton>> = labels
        .iter()
        .enumerate()
        .map(|(n, label)| {
            let kept = ui
                .ctx()
                .data(|d| d.get_temp::<KeptButton>(key.with(("own", n))));
            kept?.labelled(*label, least, 0.5 * pixel)
        })
        .collect();
    // where the theme shares a footer's room, each standard button is at most an equal share,
    // floored, at every width of the dialog, the room a narrower one leaves to no other
    // (K1070); not where an action of the application's own stands in the row, which never
    // narrows (a mix not measured), not while the dialog measures the width of its content, nor
    // in the pass in which a row that fitted no longer does, which widens the dialog where it may
    let gaps = gap * f32::from(u16::try_from(row.len().saturating_sub(1)).unwrap_or(u16::MAX));
    let owns: Option<f32> = kept.iter().map(|kept| kept.map(|kept| kept.own)).sum();
    let wanted = owns.map(|owns| owns + gaps);
    let fits = wanted.is_some_and(|wanted| wanted <= room);
    let shares = !sizing
        && !stacked
        && r.and_then(|r| r.dialog.button_row_shares) == Some(DialogButtonShares::EqualUpToNatural)
        && row.iter().all(|(_, laid)| laid.narrows);
    let share = u16::try_from(row.len())
        .ok()
        .filter(|count| *count > 0 && shares && wanted.is_some())
        .filter(|_| fits || natural.is_some_and(|natural| natural > room))
        .map(|count| clamp_length((size.x - gaps) / f32::from(count)).floor());
    // the widths the row gives its buttons, from the left: in a column, and in a stacked row of
    // equal shares, each the row's
    let own: Option<Vec<f32>> = kept.iter().map(|kept| kept.map(|kept| kept.own)).collect();
    let given = own.filter(|_| !sizing).and_then(|mut own| {
        if column || (stacked && shared.is_some()) {
            return Some(vec![size.x; own.len()]);
        }
        // the shares go to the buttons as they are read
        let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
        if rtl {
            own.reverse();
        }
        let mut widths = shared?.widths(&own, size.x, fits);
        if rtl {
            widths.reverse();
        }
        Some(widths)
    });
    // the row's width, by which it is placed
    let placed = match share {
        _ if given.is_some() => given.as_ref().map(|given| given.iter().sum::<f32>() + gaps),
        Some(share) => {
            let boxes = kept.iter().flatten().map(|kept| {
                if kept.is_cut(share, fits) {
                    share
                } else {
                    kept.own
                }
            });
            Some(boxes.sum::<f32>() + gaps)
        }
        None => before,
    };
    let layout = if stacked {
        egui::Layout::top_down(align)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    let shown = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(gap, stack_gap);
        let from = ui.max_rect().left();
        if let Some(width) = placed
            && !stacked
            && !sizing
        {
            let free = clamp_length(ui.available_width() - width);
            match align {
                egui::Align::Min => {}
                egui::Align::Center => ui.add_space(0.5 * free),
                egui::Align::Max => ui.add_space(free),
            }
        }
        let (mut choice, mut width, mut natural) = (None, 0.0, 0.0);
        let mut widest = 0.0_f32;
        let mut accepting = true;
        let mut frames = Vec::with_capacity(row.len());
        for (n, (((this, laid), kept), label)) in row.into_iter().zip(kept).zip(labels).enumerate()
        {
            let Laid {
                text,
                icon,
                default,
                accepting: accepts,
                rejecting,
                narrows: _,
                place: _,
            } = laid;
            // egui has laid the column's own gap after the button before
            if let Some(before) = cancel_gap.filter(|_| rejecting && n > 0) {
                ui.add_space(before - stack_gap);
            }
            let button = match icon {
                Some((icon, tinted)) => {
                    Button::new((icon, text)).image_tint_follows_icon_color(tinted)
                }
                None => Button::new(text),
            }
            .in_dialog_row();
            let kind = if default {
                ButtonKind::Default
            } else {
                ButtonKind::Push
            };
            let cut = match given.as_ref().and_then(|given| given.get(n)) {
                // one given the width it has by itself lays itself
                Some(given) => Some(*given)
                    .zip(kept)
                    .filter(|(given, kept)| (given - kept.own).abs() >= 0.5 * pixel),
                None => share
                    .zip(kept)
                    .filter(|(share, kept)| kept.is_cut(*share, fits)),
            };
            let laid = ui.scope(|ui| match cut {
                // a label wider than its share is cut (whether Kirigami elides it is not
                // measured; egui's cut does), with no least width, the button as wide as the
                // share (K1070)
                Some((share, kept)) => {
                    ui.set_max_width(share);
                    let button = button.min_size(egui::vec2(share - kept.margin, 0.0));
                    ui.add(button.kind(kind).cut_to_room())
                }
                None => ui.add(button.kind(kind)),
            });
            let (shown, room) = (laid.inner, laid.response.rect.width());
            // a cut button reports its least width lowered to the share: its own is the one it
            // had without
            let now = match cut {
                Some((_, kept)) => kept,
                None => {
                    let margin = room - shown.rect.width();
                    let own = shown.intrinsic_size().unwrap_or(shown.rect.size()).x + margin;
                    KeptButton { own, margin, label }
                }
            };
            ui.ctx()
                .data_mut(|d| d.insert_temp(key.with(("own", n)), now));
            let between = if n > 0 { gap } else { 0.0 };
            natural += now.own + between;
            widest = widest.max(now.own);
            let wide = if cut.is_some() { room } else { now.own };
            width += wide + between;
            if shown.clicked() {
                choice = Some(this);
            }
            frames.push((this, shown.rect));
            if accepts
                && accepting
                && let Some(within) = within
            {
                // the button a Kirigami dialog's footer gives the focus to as it opens again
                accepting = false;
                let pass = ui.ctx().cumulative_pass_nr();
                let at = Within::accept_key(within.key);
                ui.ctx().data_mut(|d| d.insert_temp(at, (pass, shown.id)));
            }
        }
        // a row that gives its buttons their width needs what they need
        if column {
            natural = widest;
            width = widest;
        } else if shared.is_some() {
            width = natural;
        }
        (choice, from, (width, natural), frames)
    });
    let (choice, from, (width, natural_now), frames) = shown.inner;
    ui.ctx()
        .data_mut(|d| d.insert_temp(natural_key, natural_now));
    let moved = natural.is_none_or(|natural| (natural - natural_now).abs() >= 0.5 * pixel);
    let gives = column || shared.is_some();
    if gives && !sizing && wanted.is_none() && before.is_some() {
        // one button more than the pass before, whose own width no pass has laid: this one laid
        // every button by itself
        ui.ctx()
            .request_discard("a dialog's button row gives a new button its width");
    }
    if moved || ((shares || gives) && wanted.is_none()) {
        ui.ctx().request_repaint();
    }
    // the place is the right end less the width of the pass before
    if before.is_none_or(|before| (before - width).abs() >= 0.5 * pixel) {
        ui.ctx().data_mut(|d| d.insert_temp(key, width));
        if before.is_some() {
            // not a second pass, which would take the button under the pointer for another
            ui.ctx().request_repaint();
        } else if !sizing {
            ui.ctx()
                .request_discard("a dialog's button row is placed by its width");
        }
    }
    if let Some(within) = within {
        let row = ButtonRow {
            from,
            width,
            height: shown.response.rect.height(),
        };
        let key = Within::row_key(within.key);
        ui.ctx().data_mut(|d| d.insert_temp(key, row));
    }
    let choice = choice.filter(|_| !within.is_some_and(|within| within.leaving));
    (choice, frames)
}
