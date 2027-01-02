//! The keys a control answers in its own `on_key_down`, kept from the
//! bindings of what lies round it.
//!
//! gpui runs the bindings that match a key before any key listener, so a
//! control in a `List`, a `DataTable` or a dialog, or under `Root`, which
//! bind the arrows, Escape, Enter and Tab, would never hear them. A binding
//! to `NoAction` in the control's own, inner context takes the outer ones
//! out (gpui `keymap.rs`, `Keymap::resolve_bindings_for_input`), and the key
//! reaches the control's listener. Deeper bindings, such as those of a text
//! field in the control, still run before it.

use std::rc::Rc;

use gpui::{
    Action as _, App, Global, InvalidKeystrokeError, KeyBinding, KeyBindingContextPredicate,
    Keystroke, NoAction, Unbind, Window,
};
use gpui_base::actions::Confirm;
use gpui_component::input::ToggleSearchRegex;
use gpui_component::menu::ShowContextMenu;

use super::interaction::Toolkit;

/// A closed drop-down's trigger.
pub(super) const DROP_DOWN: &str = "NativeOpens NativeSteps NativeJumps";
/// That of a multiple choice, which has no value to step from.
pub(super) const MULTIPLE: &str = "NativeOpens";
/// A closed drop-down's trigger under macOS's rules, which Down opens, with
/// Alt too; a single choice's and a multiple one's.
pub(super) const POP_UP_BUTTON: &str = "NativePopUpButton";
/// A closed drop-down's trigger under GNOME's rules, whose Enter opens the
/// list and whose Up and Down move the focus.
pub(super) const GTK_BUTTON: &str = "NativePresses NativeStepsFocus";
/// A closed drop-down's trigger under WinUI 3's rules, a multiple choice's,
/// which opens alone, and an editable one's field and arrow (windows.md E56,
/// E58). The page keys go on from all three.
pub(super) const WIN_BOX: &str = "NativePresses NativeOpensBothWays NativeWalks";
pub(super) const WIN_MULTIPLE: &str = "NativePresses NativeOpens NativeOpensBothWays";
pub(super) const WIN_EDITABLE: &str = "NativeOpensBothWays";
/// A closed date field under `calendar.interaction` `KDatePicker`; under no
/// such rule it takes [`LINK`]'s Enter alone, which opens it.
pub(super) const DATE_FIELD: &str = "NativeOpens NativeSteps";
/// An editable drop-down's field and arrow.
pub(super) const EDITABLE: &str = "NativeEditable";
/// The same under GNOME's rules, whose Alt+Down opens the list and whose Up,
/// Down and page keys take a word (gnome-rows.md GN-92.26, GN-92.31).
pub(super) const GTK_EDITABLE: &str = "NativeTakesWords";
/// Its arrow, whose Enter opens the list, and whose Home and End take the
/// first and the last word.
pub(super) const GTK_EDIT_ARROW: &str = "NativePresses NativeTakesEnds";
/// An open calendar or another popup with more than one place for the focus.
pub(super) const POPUP: &str = "NativePopup";
/// An open list or menu, whose rows are one place for the focus.
pub(super) const LIST: &str = "NativePopup NativePopupList";
/// An open menu, or a drop-down's open list, of another toolkit's than Qt's:
/// it owns the keyboard (gnome-rows.md GN-27, GN-84.8), so the keys that move
/// in a list, a tree or a table it opened over, with Shift or Control too, and
/// Shift+F10 reach none behind it.
pub(super) const MENU: &str = "NativePopup NativePopupList NativeOwnsKeys";
/// A drop-down's open list, which the keys that opened it close.
pub(super) const DROP_LIST: &str = "NativePopup NativePopupList NativeDropList";
/// A menu laid in place, which leaves Tab and Escape to what lies round it.
pub(super) const INLINE_MENU: &str = "NativeInlineMenu";
/// The same while a submenu of it is open, which Escape closes.
pub(super) const INLINE_MENU_OPEN: &str = "NativeInlineMenu NativeSubmenu";
/// What holds a drop-down under WinUI 3's rules from the Escape that closed
/// its list to that key's release (windows.md E120).
pub(super) const ESCAPE_HELD: &str = "NativeEscapeHeld";
/// An editor's search panel, in which Alt+R (Command+Option+R on macOS)
/// takes the query as a regular expression, as in gpui-component's.
pub(super) const SEARCH: &str = "NativeSearchPanel";
/// A menu bar holding a title lit with no menu, which Escape clears and
/// Left and Right leave for a neighbour's menu.
pub(super) const MENU_BAR: &str = "NativeMenuBar";
/// A sidebar, whose items are one place for the focus.
pub(super) const SIDEBAR: &str = "NativeSidebar";
/// A push button, which Enter presses in a dialog too where the theme
/// states `button.interaction` (`stated`, kde-more.md K234, gnome-rows.md
/// GN-89.26); elsewhere as a
/// gpui-component button (gpui-component `dialog/mod.rs`, `CONTENT_CONTEXT`).
pub(super) fn button(stated: bool) -> &'static str {
    if stated {
        "NativePresses NativeButton"
    } else {
        "NativeButton"
    }
}

/// A link, which Enter follows in a dialog too; taken only where the theme
/// states `button.interaction` (`super::button::qbutton`) or Kirigami's
/// dialog (`dialog.interaction` `KirigamiDialog`). Also a closed
/// date field's where the theme states no `calendar.interaction`, Enter
/// opening it as gpui-component's `DatePicker` (`date_picker.rs`).
pub(super) const LINK: &str = "NativePresses";
/// What holds a dialog's default button, or its first accepting one where
/// it has none, and what holds its title's close button; they claim no key.
pub(super) const ACCEPT: &str = "NativeDialogAccept";
pub(super) const CLOSE: &str = "NativeDialogClose";
/// A dialog of ours, whose default button Control with Enter presses from
/// wherever its focus is, a text area's too, as the shortcut KDE's dialog
/// gives its accepting button (probe Q16, K585, K586).
pub(super) const DIALOG: &str = "NativeDialog";
/// A dialog of ours under Kirigami's rules, in which Enter presses no
/// button, the focused one's neither (kde-more.md K377, K234): a button in it
/// leaves its keyboard click by Enter ([`enter_pressed_in_kirigami`]). A
/// focused link there is a Tab stop that Enter, Return and Space open, the
/// dialog neither accepting nor closing (kde-more.md K989): the link keeps
/// its keyboard click.
pub(super) const KIRIGAMI_DIALOG: &str = "NativeKirigamiDialog";

/// Whether `event` is a click by Enter on a control inside a dialog of
/// Kirigami's rules ([`KIRIGAMI_DIALOG`]), which presses nothing there.
pub(super) fn enter_pressed_in_kirigami(event: &gpui::ClickEvent, window: &Window) -> bool {
    matches!(event, gpui::ClickEvent::Keyboard(key)
        if matches!(key.button, gpui::KeyboardButton::Enter))
        && within(KIRIGAMI_DIALOG, window)
}

/// A number field, KDE's spin box, which steps by Page Up and Page Down
/// and by Up and Down with the step modifier.
pub(super) const SPIN: &str = "NativeSpin";
/// The same under GNOME's and WinUI 3's rules, which takes Up, Down and the
/// page keys from its text field, whose bindings hand them to gpui-base's own
/// steps.
pub(super) const SPIN_STEPS: &str = "NativeSpin NativeSpinKeys";

/// What holds a text field of one line under macOS's rules, whose Home and
/// End move no caret (macos-rows.md F2I-1.1), while the other keys bound to
/// gpui-base's actions for the line's ends do (F2I-1.2).
pub(super) const MAC_FIELD: &str = "NativeMacField";

/// The keys of each name in the contexts.
const CLAIMED: [(&str, &[&str]); 24] = [
    (
        "NativeSpin",
        &["pageup", "pagedown", "secondary-up", "secondary-down"],
    ),
    ("NativePresses", &["enter"]),
    ("NativeOpens", &["space", "alt-down", "f4"]),
    ("NativeSteps", &["up", "down", "pageup", "pagedown"]),
    ("NativeJumps", &["alt-up", "home", "end"]),
    (
        "NativeEditable",
        &["alt-up", "alt-down", "f4", "pageup", "pagedown"],
    ),
    ("NativePopUpButton", &["down", "alt-down"]),
    (
        "NativeTakesWords",
        &["up", "down", "alt-down", "pageup", "pagedown"],
    ),
    ("NativeTakesEnds", &["home", "end"]),
    ("NativeStepsFocus", &["up", "down"]),
    ("NativeOpensBothWays", &["alt-up", "alt-down", "f4"]),
    ("NativeWalks", &["space", "up", "down", "home", "end"]),
    ("NativeDropList", &["alt-down", "f4"]),
    (
        "NativePopup",
        &[
            "escape", "enter", "space", "up", "down", "left", "right", "home", "end", "pageup",
            "pagedown",
        ],
    ),
    ("NativePopupList", &["tab", "shift-tab"]),
    (
        "NativeOwnsKeys",
        &[
            "shift-up",
            "shift-down",
            "shift-left",
            "shift-right",
            "shift-home",
            "shift-end",
            "shift-pageup",
            "shift-pagedown",
            "secondary-up",
            "secondary-down",
            "secondary-left",
            "secondary-right",
            "secondary-home",
            "secondary-end",
            "secondary-pageup",
            "secondary-pagedown",
            "secondary-enter",
        ],
    ),
    (
        "NativeInlineMenu",
        &[
            "enter", "up", "down", "left", "right", "home", "end", "pageup", "pagedown",
        ],
    ),
    ("NativeSubmenu", &["escape"]),
    ("NativeEscapeHeld", &["escape"]),
    ("NativeSearchPanel", &["escape"]),
    (
        "NativeMenuBar",
        &["escape", "left", "right", "up", "down", "enter", "space"],
    ),
    (
        "NativeSidebar",
        &[
            "enter",
            "space",
            "secondary-space",
            "up",
            "down",
            "home",
            "end",
        ],
    ),
    (
        "NativeTableKeys",
        &[
            "space",
            "secondary-space",
            "tab",
            "shift-tab",
            "secondary-tab",
            "secondary-shift-tab",
            "secondary-left",
            "secondary-right",
            "secondary-up",
            "secondary-down",
            "secondary-home",
            "secondary-end",
            "secondary-pageup",
            "secondary-pagedown",
        ],
    ),
    (
        "NativeTableSelects",
        &["secondary-shift-home", "secondary-shift-end"],
    ),
];

/// What holds a table whose current cell the keys move
/// ([`super::TablePlace`]): it keeps Space, Tab and the moving keys with
/// Control, as Qt's table view does (kde-more.md K256, K271 (2), (5), K274,
/// K277).
pub(super) const TABLE_KEYS: &str = "NativeTableKeys NativeItemView";

/// What holds such a table whose mirror keeps the selection itself
/// ([`super::TableSource::selection_mode`]): it keeps Home and End with
/// Control and Shift too (kde-more.md K1275).
pub(super) const TABLE_SELECTS: &str = "NativeTableKeys NativeTableSelects NativeItemView";

/// What holds a table of rows under GNOME's rules
/// ([`super::TablePlace`]), which hears every key its rows answer
/// (gnome-rows.md GN-89.1 to GN-89.7).
pub(super) const TABLE_GNOME: &str = "NativeTableKeys NativeGtkRows";

/// What holds a table of rows under macOS' rules ([`super::TablePlace`]),
/// which hears the keys its rows answer (macos-rows.md F2I-3) and those that
/// page by them; Left and Right stay gpui-component's.
pub(super) const TABLE_MAC: &str = "NativeMacRows";

/// What holds such a table whose mirror keeps the selection itself: it hears
/// Up and Down with Shift and Command with A too, by which gpui-component's
/// own selects several.
pub(super) const TABLE_MAC_SELECTS: &str = "NativeMacRows NativeMacSelects";

/// What holds a list over a [`super::SelectingListDelegate`]
/// ([`super::SelectingList`]), or a tree that selects as one
/// ([`super::SelectingTree`]): Qt's opens no menu at Shift+F10
/// ([`ITEM_VIEW`]), another toolkit's, where the key is not measured, keeps
/// gpui-component's; GNOME's keeps Tab, confirms nothing by Control with
/// Enter, and hears Enter itself, whose repeats confirm nothing more
/// (gnome-rows.md GN-89.5, GN-89.7).
pub(super) fn item_rows(toolkit: Toolkit) -> &'static str {
    match toolkit {
        Toolkit::Qt => "NativeItemRows NativeItemView",
        Toolkit::Gtk => "NativeItemRows NativeGtkRows",
        Toolkit::AppKit | Toolkit::WinUi => "NativeItemRows",
    }
}

/// The views in them and the keys taken from gpui-component's own bindings
/// there, which then reach the room round the view: the keys a table's
/// cells extend to the side by (`table/data_table.rs`, `init`, bound since
/// 1.2.0), and those that move a list's or a tree's one selected row or
/// select several its own way (`list/list.rs`, `init`; gpui-base `tree.rs`,
/// `init`).
const SELECTING_VIEWS: [(&str, &[&str]); 11] = [
    // No view, but macOS's text field ([`MAC_FIELD`]).
    ("NativeMacField > Input", &["home", "end"]),
    // No view, but the number field's text field ([`SPIN_STEPS`]).
    (
        "NativeSpinKeys > Input",
        &["up", "down", "pageup", "pagedown"],
    ),
    (
        "NativeTableSelects > DataTable",
        &["shift-left", "shift-right"],
    ),
    ("NativeItemRows > List", ROW_KEYS),
    // The query's own, which a field of one line hands on as the action of
    // Up and Down (gpui-base `input/base/state.rs`, `init`).
    ("NativeItemRows > List > Input", &["shift-up", "shift-down"]),
    ("NativeItemRows > Tree", ROW_KEYS),
    (
        "NativeGtkRows > List",
        &[
            "tab",
            "shift-tab",
            "secondary-tab",
            "secondary-shift-tab",
            "enter",
            "secondary-enter",
        ],
    ),
    // Left and Right, which open and close nothing there (gnome-rows.md
    // GN-89.11).
    (
        "NativeGtkRows > Tree",
        &[
            "tab",
            "shift-tab",
            "secondary-tab",
            "secondary-shift-tab",
            "enter",
            "left",
            "right",
        ],
    ),
    (
        "NativeGtkRows > DataTable",
        &[
            "up",
            "down",
            "left",
            "right",
            "home",
            "end",
            "pageup",
            "pagedown",
            "shift-up",
            "shift-down",
            "shift-home",
            "shift-end",
            "shift-pageup",
            "shift-pagedown",
            "enter",
            "secondary-a",
        ],
    ),
    (
        "NativeMacRows > DataTable",
        &["up", "down", "home", "end", "pageup", "pagedown"],
    ),
    (
        "NativeMacSelects > DataTable",
        &["shift-up", "shift-down", "secondary-a"],
    ),
];
const ROW_KEYS: &[&str] = &[
    "up",
    "down",
    "home",
    "end",
    "shift-up",
    "shift-down",
    "secondary-a",
];

/// What holds a list, a tree or a table drawn as Qt's item view
/// (`list.interaction` `QtItemView`), whose Shift+F10 opens no context menu
/// and goes on to the window (kde-more.md K1185, K1221).
pub(super) const ITEM_VIEW: &str = "NativeItemView";

/// The views in it, where the key is taken from [`ShowContextMenu`] alone:
/// gpui-component binds it without a context (`menu/context_menu.rs`,
/// `init`), which ranks with the innermost one (gpui `keymap.rs`,
/// `Keymap::bindings_for_input`), the view's own while it has the focus.
const ITEM_VIEWS: [&str; 4] = [
    "NativeItemView > DataTable",
    "NativeItemView > List",
    "NativeItemView > Tree",
    // An open menu or list, as `MENU` says.
    "NativeOwnsKeys",
];

gpui::actions!(
    native_theme_gpui,
    [
        /// A number field's ten steps up: the step modifier with Up.
        SpinLongUp,
        /// A number field's ten steps down: the step modifier with Down.
        SpinLongDown
    ]
);

/// The number field's text field: gpui-base binds Command with Up and
/// Down there on macOS to the text's start and end (`input/base/state.rs`),
/// which a `NoAction` in [`SPIN`] round it cannot take out, so the keys are
/// bound to the number field's own steps in the text field itself.
const SPIN_INPUT: &str = "NativeSpin > Input";

struct Claimed;

impl Global for Claimed {}

fn bindings(cx: &App) -> Result<Vec<KeyBinding>, InvalidKeystrokeError> {
    let claimed = CLAIMED
        .iter()
        .flat_map(|(context, keys)| keys.iter().map(move |key| (context, key)))
        .map(|(context, key)| {
            let context = KeyBindingContextPredicate::Identifier((*context).into());
            let action = Box::new(NoAction);
            KeyBinding::load(key, action, Some(Rc::new(context)), false, None, cx)
        });
    // A context that did not parse binds no key, where no context would
    // bind the keys in the whole window; `tests::every_claimed_key_is_bound`
    // counts the steps, the views' keys, the dialog's and the search
    // panel's.
    let steps = KeyBindingContextPredicate::parse(SPIN_INPUT)
        .ok()
        .map(Rc::new)
        .into_iter()
        .flat_map(|spin| {
            [
                (
                    "secondary-up",
                    Box::new(SpinLongUp) as Box<dyn gpui::Action>,
                ),
                ("secondary-down", Box::new(SpinLongDown)),
            ]
            .into_iter()
            .map(move |(key, action)| {
                KeyBinding::load(key, action, Some(spin.clone()), false, None, cx)
            })
        });
    let selecting = SELECTING_VIEWS
        .iter()
        .filter_map(|(view, keys)| {
            let view = KeyBindingContextPredicate::parse(view).ok()?;
            Some((Rc::new(view), keys))
        })
        .flat_map(|(view, keys)| {
            keys.iter().map(move |key| {
                let action = Box::new(NoAction);
                KeyBinding::load(key, action, Some(view.clone()), false, None, cx)
            })
        });
    let views = ITEM_VIEWS
        .iter()
        .filter_map(|view| KeyBindingContextPredicate::parse(view).ok())
        .map(|view| {
            let action = Box::new(Unbind(ShowContextMenu.name().into()));
            KeyBinding::load("shift-f10", action, Some(Rc::new(view)), false, None, cx)
        });
    // A text field's own binding of the key runs first and hands it on
    // (`input/base/state.rs`, `enter`), so this one runs after it.
    let dialog = KeyBindingContextPredicate::parse(DIALOG)
        .ok()
        .map(Rc::new)
        .into_iter()
        .map(|dialog| {
            let action = Box::new(Confirm { secondary: true });
            KeyBinding::load("secondary-enter", action, Some(dialog), false, None, cx)
        });
    // gpui-component binds it in its own panel's context alone
    // (`input/search.rs`, `init`).
    let regex = {
        let key = if cx.platform_info().is_mac() {
            "cmd-alt-r"
        } else {
            "alt-r"
        };
        let panel = Rc::new(KeyBindingContextPredicate::Identifier(SEARCH.into()));
        let action = Box::new(ToggleSearchRegex);
        KeyBinding::load(key, action, Some(panel), false, None, cx)
    };
    claimed
        .chain(steps)
        .chain(selecting)
        .chain(views)
        .chain(dialog)
        .chain([regex])
        .collect()
}

/// Binds the keys of every context, once for the application. A control
/// with one of the contexts calls it as it is drawn.
pub(super) fn claim(cx: &mut App) {
    if cx.has_global::<Claimed>() {
        return;
    }
    cx.set_global(Claimed);
    // Every key parses: `tests::every_claimed_key_is_bound`.
    if let Ok(bindings) = bindings(cx) {
        cx.bind_keys(bindings);
    }
}

/// Whether an open popup keeps `key` though nothing in it took it: on the
/// desktop it is a window of its own that has the keyboard, so no key goes
/// on to what lies under it. Space goes on while a text field in it has the
/// focus, since gpui types only a key no listener stopped
/// (`Window::dispatch_keystroke`).
pub(super) fn stays(key: &str, window: &Window) -> bool {
    CLAIMED
        .iter()
        .any(|(context, keys)| *context == "NativePopup" && keys.contains(&key))
        && !(key == "space" && types(window))
}

/// Whether `stroke` may be an application's shortcut, which goes on from an
/// open menu or list that owns the keyboard ([`MENU`]): the secondary
/// modifier with a key that types a character.
pub(super) fn is_shortcut(stroke: &Keystroke, cx: &App) -> bool {
    stroke.modifiers.secondary(cx) && stroke.key.chars().count() == 1
}

/// Whether a text field inside an open popup has the focus: gpui-component's
/// (`input/base/state.rs`, `CONTEXT`); the contexts round the popup are the
/// application's.
pub(super) fn types(window: &Window) -> bool {
    window
        .context_stack()
        .iter()
        .rev()
        .take_while(|context| !context.contains("NativePopup"))
        .any(|context| context.contains("Input"))
}

/// Whether what has the focus lies in a context of the name `context`.
pub(super) fn within(context: &str, window: &Window) -> bool {
    window.context_stack().iter().any(|c| c.contains(context))
}

/// Whether a push button has the focus, ours or gpui-component's that ours
/// draws in its place.
pub(super) fn on_button(window: &Window) -> bool {
    window
        .context_stack()
        .last()
        .is_some_and(|own| own.contains("NativeButton"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn every_claimed_key_is_bound(cx: &mut gpui::TestAppContext) {
        let keys: usize = CLAIMED.iter().map(|(_, keys)| keys.len()).sum();
        let bound = cx.update(|cx| bindings(cx).map(|bound| bound.len()));
        let selecting: usize = SELECTING_VIEWS.iter().map(|(_, keys)| keys.len()).sum();
        assert!(matches!(bound, Ok(n) if n == keys + selecting + ITEM_VIEWS.len() + 4));
    }
}
