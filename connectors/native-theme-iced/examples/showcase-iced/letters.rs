//! The Buttons page's controls whose labels mark a letter: a push button, a
//! field's label, a check box and a group box, each worked by Alt and its
//! letter where the theme has mnemonics (`typography.mnemonic_underline`).
//! The letters are none of the menu bar's titles' (`WINDOW_MENU_LABELS`),
//! which share the window's dispatch with them.

use iced::widget::{column, row, text};
use iced::{Element, Fill};
use native_theme::{MnemonicUnderline, ResolvedTheme, WidgetState};
use native_theme_iced::widgets::{
    Button, ButtonKind, Checkbox, Checked, MnemonicLine, TextLine, group_box_mnemonic,
};

use super::{Message, State, Typeset, themed_button, themed_checkbox, themed_text_field};

/// The ids of the button, the field and the check box.
pub const SAVE: &str = "letters-save";
pub const NAME: &str = "letters-name";
pub const WRAP: &str = "letters-wrap";

/// What the letters do under `r`, and when their lines show.
pub fn caption(r: &ResolvedTheme) -> &'static str {
    match r.typography.mnemonic_underline {
        None | Some(MnemonicUnderline::NoMnemonics) => {
            "The theme has no mnemonics: no letter is underlined, and none works a control."
        }
        Some(MnemonicUnderline::WhileAltHeld) => {
            "Hold Alt to see the letters. Alt+S presses Save, Alt+N goes to the field, Alt+D to \
             the box's first control, Alt+W switches Wrap lines."
        }
        Some(MnemonicUnderline::Never) => {
            "The theme never underlines the letters, and they work: Alt+S presses Save, Alt+N \
             goes to the field, Alt+D to the box's first control, Alt+W switches Wrap lines."
        }
        Some(_) => {
            "Alt+S presses Save, Alt+N goes to the field, Alt+D to the box's first control, \
             Alt+W switches Wrap lines."
        }
    }
}

/// The controls, `gap` apart. The button counts with the page's others, and
/// the field shows the Inputs page's text. Where the connector cannot draw a
/// control on the theme, the page's own in its place, without its letter; a
/// group box it cannot draw, a line that says so over what the box holds.
pub fn view(state: &State, gap: f32) -> Element<'_, Message> {
    let r = state.shown();
    let button_label = r.button.label(WidgetState::NONE);
    let save = MnemonicLine::new(r, &button_label, "&Save");
    let save: Element<'_, Message> = match Button::mnemonic(r, ButtonKind::Plain, save) {
        Ok(save) => save
            .id(SAVE)
            .on_press_maybe(Some(Message::ButtonPressed))
            .into(),
        Err(_) => themed_button(
            r,
            ButtonKind::Plain,
            false,
            || TextLine::new(r, &button_label, "Save").into(),
            Some(Message::ButtonPressed),
        ),
    };
    let name: Element<'_, Message> = MnemonicLine::new(r, &r.typography.body, "&Name:").buddy(NAME);
    let field = themed_text_field(
        r,
        "Type a name...",
        &state.text_input_value,
        Some(Message::TextInputChanged),
        Some(NAME),
        false,
        Fill,
    );

    let checked = if state.letters_wrap {
        Checked::On
    } else {
        Checked::Off
    };
    let wrap = || -> Element<'_, Message> {
        let label = MnemonicLine::new(r, &r.checkbox.label(WidgetState::NONE), "&Wrap lines");
        match Checkbox::mnemonic(r, label, checked) {
            Ok(wrap) => wrap
                .id(WRAP)
                .on_toggle_maybe(Some(Message::LettersWrapToggled))
                .into(),
            Err(_) => {
                themed_checkbox(r, "Wrap lines", checked, Some(Message::LettersWrapToggled)).0
            }
        }
    };
    let details: Element<'_, Message> =
        group_box_mnemonic(r, WidgetState::NONE, "&Details", wrap()).unwrap_or_else(|unmapped| {
            column![
                text(format!("The group box is not drawn: {unmapped}")).body(r),
                wrap(),
            ]
            .spacing(gap)
            .into()
        });

    column![
        row![save, name, field]
            .spacing(gap)
            .align_y(iced::Center)
            .width(Fill),
        details,
    ]
    .spacing(gap)
    .into()
}
