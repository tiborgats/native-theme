//! What a key asks of the rows of a list, a tree or a side bar under the
//! toolkit the theme states (`list.interaction`, `sidebar.interaction`), and
//! the letters typed in one ([`TypedLetters`]).

use gpui::{App, ElementId, KeyDownEvent, Keystroke, MouseButton, SharedString, Window};

use super::CurrentKey;
use super::interaction::Toolkit;
use super::item_selection::RowPick;

/// What a key asks of a list's rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowAsk {
    /// The current row moves as by this key and the selection follows, with
    /// Shift where `true`.
    Move(CurrentKey, bool),
    /// The current row moves as by this key, and the selection stays.
    MoveAlone(CurrentKey),
    /// The current row is selected, and never unselected.
    Select,
    /// The view scrolls to its last row; the current row and the selection
    /// stay.
    ScrollToEnd,
    /// The current row goes where this key, one without Control, goes, a
    /// page key to the last or the first row in view whole, and the selection
    /// does as the second says (WinUI 3's `ListView`). Where there is no row
    /// that way the view alone scrolls, and the key goes on.
    Go(CurrentKey, GoHow),
    /// The current row is selected as a click selects it.
    Choose,
    /// Shift with Space or Enter (WinUI 3's `ListView`): of several rows the
    /// range from the anchor to the current row, beside what was selected
    /// where `keep`, which is Control (windows.md E118); where one row is
    /// selected alone as without Shift (E109).
    ChooseShifted { keep: bool },
    /// The current row's selection is turned over.
    TurnOver,
    /// The current row moves as by this key, one without Control, and the
    /// row it reaches is selected as the second says, whatever the mode
    /// (GNOME's view of several rows, [`view_ask`]).
    Step(CurrentKey, RowPick),
    /// The current row is selected as this says.
    Take(RowPick),
}

/// What the selection does as a [`RowAsk::Go`] moves the current row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GoHow {
    /// It follows, as the mode says.
    Select,
    /// It stays.
    Alone,
    /// It is the range from the anchor, beside what was selected where
    /// `keep`; where one row is selected alone, as without Shift, and where
    /// `keep`, which is Control, it stays (windows.md E109).
    Range { keep: bool },
}

/// The moving key without Control that `key` is, and whether it is held with
/// Control; `None` for a key that moves no row.
fn moving(key: CurrentKey) -> Option<(CurrentKey, bool)> {
    use CurrentKey as K;
    Some(match key {
        K::Up | K::Down | K::Home | K::End | K::PageUp | K::PageDown => (key, false),
        K::ControlUp => (K::Up, true),
        K::ControlDown => (K::Down, true),
        K::ControlHome => (K::Home, true),
        K::ControlEnd => (K::End, true),
        K::ControlPageUp => (K::PageUp, true),
        K::ControlPageDown => (K::PageDown, true),
        _ => return None,
    })
}

/// What `key`, with Shift where `shift`, asks of the rows of GNOME's
/// `GtkListView` and `GtkColumnView`, which a list of several selectable
/// rows, a tree and a table answer as: the moving keys select the row they
/// reach alone, with Shift the range from the anchor in place of the rest
/// (gnome-rows.md GN-89.3), with Control move the focus alone (GN-89.2), with
/// both as with Shift; Space, with Control too, turns the row over, and
/// selects it where one row is selected (GN-89.4). `None` for another key;
/// Space with Shift, no [`CurrentKey`], is [`super::list_select::adds_row`]'s.
pub(super) fn view_ask(key: CurrentKey, shift: bool) -> Option<RowAsk> {
    if matches!(key, CurrentKey::Space | CurrentKey::ControlSpace) {
        return Some(RowAsk::Take(RowPick::TurnOver));
    }
    Some(match moving(key)? {
        (key, _) if shift => RowAsk::Step(key, RowPick::Range { keep: false }),
        (key, true) => RowAsk::MoveAlone(key),
        (key, false) => RowAsk::Step(key, RowPick::Alone),
    })
}

impl Toolkit {
    /// What `key`, with Shift where `shift`, asks of a list's or a tree's
    /// rows; `None` for a key the view does not take. A key no row measured
    /// is taken only where gpui-component's own `List` takes it, and then does
    /// what it does there.
    ///
    /// * Qt's item view takes every one ([`super::RowSelection::key`]).
    /// * `GtkListBox`, a list of one selectable row and a side bar: the moving
    ///   keys move and select (gnome-rows.md GN-29), Shift changing nothing,
    ///   but with Control, with Shift too, move the focus alone (GN-89.2,
    ///   GN-89.3); Space selects the focused row, never unselecting it, and
    ///   Control with Space turns it over (GN-89.4); Left and Right do nothing
    ///   (GN-29). A list of several rows, a tree and a table: [`view_ask`].
    /// * `NSTableView`: Up and Down move and select (macos-rows.md F2I-3.1);
    ///   End scrolls to the end, the selection staying (F2I-3.2); Home, which
    ///   is not measured, as gpui-component's.
    /// * WinUI 3's `ListView` (windows.md E36 to E38, E43): Up, Down, Home,
    ///   End and the page keys move and select, with Control move alone, with
    ///   Shift select the range; Space selects the focused row, with Control
    ///   turns it over; Left and Right go on.
    pub(super) fn row_ask(self, key: CurrentKey, shift: bool) -> Option<RowAsk> {
        use CurrentKey as K;
        match self {
            Self::Qt => Some(RowAsk::Move(key, shift)),
            Self::Gtk => match key {
                K::Space => Some(RowAsk::Select),
                K::ControlSpace => Some(RowAsk::TurnOver),
                _ => moving(key).map(|(key, control)| {
                    if control {
                        RowAsk::MoveAlone(key)
                    } else {
                        RowAsk::Move(key, shift)
                    }
                }),
            },
            Self::AppKit => match key {
                K::Up | K::Down => Some(RowAsk::Move(key, shift)),
                K::Home if !shift => Some(RowAsk::Move(key, shift)),
                K::End if !shift => Some(RowAsk::ScrollToEnd),
                _ => None,
            },
            Self::WinUi => {
                let (key, control) = match key {
                    K::Space => return Some(RowAsk::Choose),
                    K::ControlSpace => return Some(RowAsk::TurnOver),
                    _ => moving(key)?,
                };
                let how = match (control, shift) {
                    (keep, true) => GoHow::Range { keep },
                    (true, false) => GoHow::Alone,
                    (false, false) => GoHow::Select,
                };
                Some(RowAsk::Go(key, how))
            }
        }
    }

    /// Whether a click chooses its row at the release, the row chosen before
    /// staying so while the button is held (gnome-rows.md GN-29, windows.md
    /// E40); else the press chooses, AppKit's as on macOS 15 and 26
    /// (macos-rows.md MAC-57.22). Where the theme states the moment itself,
    /// that holds: [`Toolkit::waits`].
    pub(super) fn chooses_at_release(self) -> bool {
        matches!(self, Self::Gtk | Self::WinUi)
    }

    /// Whether a press of `button` on a row waits for its release to choose
    /// it: as the toolkit does ([`Toolkit::chooses_at_release`]), but for
    /// the left button where the theme states the moment, `at_press`
    /// (`list.selects_at_press`, `sidebar.selects_at_press`; macOS 27 states
    /// the release, macos-rows.md MAC-57.22).
    pub(super) fn waits(self, at_press: Option<bool>, button: MouseButton) -> bool {
        at_press
            .filter(|_| button == MouseButton::Left)
            .map_or(self.chooses_at_release(), |at_press| !at_press)
    }

    /// Whether a press of `button` on a row is the row's: every button's
    /// under Qt's rules, the left one's under every other, and the right
    /// one's too under WinUI 3's ([`Toolkit::focuses_at_release`]); another's
    /// stays gpui-component's.
    pub(super) fn answers(self, button: MouseButton) -> bool {
        match self {
            Self::Qt => true,
            Self::Gtk | Self::AppKit => button == MouseButton::Left,
            Self::WinUi => matches!(button, MouseButton::Left | MouseButton::Right),
        }
    }

    /// Whether a press of `button` on a tree's arrow turns its folder, where
    /// the press does (`tree.toggles_at_press`): the left one's and the right
    /// one's under Qt's rules (kde-more.md K1308), any under WinUI 3's
    /// (windows.md E153).
    pub(super) fn turns_by(self, button: MouseButton) -> bool {
        match self {
            Self::Qt => matches!(button, MouseButton::Left | MouseButton::Right),
            Self::WinUi => true,
            Self::Gtk | Self::AppKit => button == MouseButton::Left,
        }
    }

    /// What Enter asks of the rows before it confirms the current one
    /// (gnome-rows.md GN-89.5, a `GtkListBox`'s and a side bar's; a
    /// `GtkListView`'s selection stays, [`super::RowSelection::boxed`];
    /// windows.md E38).
    pub(super) fn enter_asks(self) -> Option<RowAsk> {
        match self {
            Self::Gtk => Some(RowAsk::Select),
            Self::WinUi => Some(RowAsk::Choose),
            Self::Qt | Self::AppKit => None,
        }
    }

    /// Whether the focus comes to a list at the release of a press on a row,
    /// not at the press, and the right button's goes to its row, which is
    /// current then and not selected (windows.md E40).
    pub(super) fn focuses_at_release(self) -> bool {
        self == Self::WinUi
    }

    /// Whether letters typed in a list choose the first row that begins with
    /// them (macos-rows.md F2I-3.3).
    pub(super) fn letters_choose(self) -> bool {
        self == Self::AppKit
    }
}

/// The focus given to the next control, `back` to the one before.
pub(super) fn leave(back: bool, window: &mut Window, cx: &mut App) {
    if back {
        window.focus_prev(cx);
    } else {
        window.focus_next(cx);
    }
}

/// `heard` told each key pressed in `window`, but a modifier's alone, before
/// anything acts on it, as long as what asks by `id` is drawn: a key bound to
/// an action, the application's own too, reaches no key listener.
pub(super) fn hear_keys(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    heard: impl Fn(&Keystroke, &mut App) + 'static,
) {
    window.use_keyed_state(id, cx, move |window, cx| {
        let of = window.window_handle();
        App::intercept_keystrokes(cx, move |event, window, cx| {
            if window.window_handle() == of && !event.keystroke.is_modifier_key() {
                heard(&event.keystroke, cx);
            }
        })
    });
}

/// Whether `stroke` is Tab, by which the focus may come to a view under
/// `toolkit`'s rules, and whether backwards, with Shift. GNOME's Control with
/// Tab leaves a list for the next control as Tab leaves any other
/// (gnome-rows.md GN-89.7), so it comes as Tab.
pub(super) fn tab_in(stroke: &Keystroke, toolkit: Toolkit, cx: &App) -> Option<bool> {
    let m = stroke.modifiers;
    let control = (m.control || m.platform) && !(toolkit == Toolkit::Gtk && m.secondary(cx));
    (stroke.key == "tab" && !(control || m.alt || m.function)).then_some(m.shift)
}

/// [`letter_in`] the key of `event`.
pub(super) fn letter_of(event: &KeyDownEvent) -> Option<String> {
    letter_in(&event.keystroke)
}

/// The letter `stroke` types, lower-cased, for [`TypedLetters`]: none with
/// Control, Alt, Command or the function key, and none for a key that types
/// no one visible character.
pub(super) fn letter_in(stroke: &Keystroke) -> Option<String> {
    let m = stroke.modifiers;
    if m.control || m.alt || m.platform || m.function {
        return None;
    }
    stroke
        .key_char
        .as_deref()
        .or(Some(stroke.key.as_str()))
        .filter(|typed| !typed.trim().is_empty() && typed.chars().count() == 1)
        .map(str::to_lowercase)
}

/// The letters typed in a list, which together are the beginning of the row
/// they choose (macos-rows.md F2I-3.3: "b" chose the first row that begins
/// with it, "e" typed 200 ms later the first with "be"). The time after which
/// they begin anew is not measured, and none is made up: they do where no row
/// begins with them and the next letter, and where a key that types none,
/// bound to an action or not ([`hear_keys`]), a press or the focus leaving
/// comes between ([`TypedLetters::clear`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct TypedLetters(String);

impl TypedLetters {
    /// `letter` typed in a list of the rows `texts`, `None` for one that is
    /// disabled or has no text: the row it chooses.
    pub(super) fn typed(&mut self, letter: &str, texts: &[Option<SharedString>]) -> Option<usize> {
        let begins = |prefix: &str| {
            texts.iter().position(|text| {
                text.as_ref()
                    .is_some_and(|text| text.to_lowercase().starts_with(prefix))
            })
        };
        let longer = format!("{}{letter}", self.0);
        let (prefix, row) = match begins(&longer) {
            Some(row) => (longer, Some(row)),
            None => (letter.to_owned(), begins(letter)),
        };
        self.0 = if row.is_some() { prefix } else { String::new() };
        row
    }

    /// The next letter begins anew.
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(rows: &[&str]) -> Vec<Option<SharedString>> {
        rows.iter()
            .map(|row| Some(SharedString::from(row.to_string())))
            .collect()
    }

    /// F2I-3.3: "b" chooses bravo, "e" after it beta; a letter that leaves no
    /// row begins anew, and so does one after [`TypedLetters::clear`]. Without
    /// the prefix "e" would choose echo at once.
    #[test]
    fn letters_build_one_beginning() {
        let rows = texts(&["alpha", "bravo", "Beta", "echo"]);
        let mut letters = TypedLetters::default();
        assert_eq!(letters.typed("b", &rows), Some(1));
        assert_eq!(letters.typed("e", &rows), Some(2), "be");
        assert_eq!(letters.typed("a", &rows), Some(0), "bea is none's: a");
        assert_eq!(letters.typed("z", &rows), None);
        assert_eq!(letters.typed("b", &rows), Some(1), "after none");
        letters.clear();
        assert_eq!(letters.typed("e", &rows), Some(3), "after another key");
    }

    /// A disabled row, whose text is not given, is passed over.
    #[test]
    fn letters_pass_over_a_disabled_row() {
        let mut rows = texts(&["beta"]);
        rows.insert(0, None);
        assert_eq!(TypedLetters::default().typed("b", &rows), Some(1));
    }
}
