//! The text input, `input` and `text_area` (spec §5).

use super::{
    IconRules, PartRules, TextRules, WidgetOrigin, unstated_icon, unstated_part, unstated_text,
};
use crate::query::{InputQuery, InputVariant};
use crate::style::{IconStyle, PartStyle, TextStyle};

/// What typing in a field does to its caret's blink
/// ([`InputWidget::caret_typing`]); the blink itself is
/// [`CaretSpec`](crate::CaretSpec)'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CaretTyping {
    /// The caret shows at a key's press, its blink starting again there,
    /// and stays shown while keys come; the blink starts again, shown, at
    /// each key's release, its first hide one shown half later. A key held
    /// down blinks from its press, its first hide one shown half after the
    /// press, until the key repeats; each repeat is a press, so the caret
    /// stays shown while the key repeats. A key that does not repeat, a
    /// modifier, leaves the blink's phase alone at its press and all through
    /// its hold, and starts it again at its release.
    ///
    /// Qt's `QLineEdit` under KDE (kde-more.md K806, probe Q36: no hide
    /// between presses 150 ms apart, 8 of 8 captures; the first hide 479 to
    /// 652 ms after a key's release over 52 keys, a key held 450 ms keeping
    /// the caret shown all along; light and dark, scales 1 and 2); its
    /// `QSpinBox` and `QDoubleSpinBox` the same (K828, probe Q37: no hide
    /// between presses 150 ms apart, 16 of 16; the first hide 478 to 563 ms
    /// after a key's release over 16 keys 150 ms apart, 478 to 636 over 76
    /// keys 600 ms apart, under a load that spread the timer). The held key
    /// (K954, K955, probe Q42, a `QLineEdit` under X with the auto-repeat on
    /// after 660 ms, 25 a second, light, scale 1, keys held 300 to 1200 ms):
    /// at a flash time of 1000 ms the first hide 490 to 623 ms after the
    /// press, none after the first repeat, the first hide 476 to 546 ms after
    /// the release; at 600 ms the same with a half of 300 (293 to 323 ms
    /// after the press); Shift's press keeps the phase, its release starts
    /// it again. Not measured: a field holding a selection, and a key held
    /// in a spin box.
    SolidUntilRelease,
    /// A key's press shows the caret, and the blink keeps its own phase: it
    /// hides at its next turn while keys come or a key is held. Qt's
    /// `QTextEdit` under KDE (K807, probe Q36: hides between presses 150 ms
    /// apart in 8 of 8 captures, and while a key is held 450 ms in 7 of 8).
    /// Not measured: `QPlainTextEdit` and Qt Quick's text areas.
    ShownAtPress,
    /// A typed letter moves the caret and nothing else: the blink goes on,
    /// its phase, its fades
    /// ([`CaretSpec::fade_ms`](crate::CaretSpec::fade_ms)) and its end as
    /// they were, so a hidden caret stays hidden; only after that end does a
    /// letter start it again. An arrow key starts the blink again as
    /// [`RestartsAtKey`](Self::RestartsAtKey) says. GTK's entry
    /// (gnome-rows.md GN-34: a letter every 330 ms, the 1200 ms cycle going
    /// on; GN-74: the fade's frames between letters every 300 ms; GN-86.7:
    /// letters and arrows at nine places of the cycle). Not measured:
    /// Backspace, Delete, a paste.
    ///
    /// A press of the pointer neither starts the blink again nor shows a
    /// hidden caret, at another place and at the caret's own: the blink goes
    /// on in its phase, and its end is put off to the whole time-out after
    /// the press (GN-86.5: 72 presses, the entry and the text view; GN-86.6:
    /// 10 s, [`CaretSpec::blink_timeout_ms`](crate::CaretSpec::blink_timeout_ms)).
    /// After that end a press elsewhere starts the blink again; one at the
    /// caret's own place does in the text view and not in the entry.
    Unaffected,
    /// Every key's press, a letter's and an arrow's, starts the blink again:
    /// the caret is shown in full at once, its next fade comes a whole cycle
    /// less one fade later, and the blink's end is put off to the whole
    /// time-out after the key. So keys closer together than that keep the
    /// caret shown. GTK's text view (gnome-rows.md GN-86.7: the fade 882 to
    /// 904 ms after the key at a cycle of 1200 ms and fades of 300, the one
    /// setting read, the end 10 s after it).
    /// A press of the pointer acts as under
    /// [`Unaffected`](Self::Unaffected). Not measured: Backspace, Delete, a
    /// paste; that keys keep it shown follows from the rest and was not run.
    RestartsAtKey,
}

/// How a number field's two step buttons stand at its trailing end, and their
/// sizes in logical pixels ([`InputWidget::step_buttons`]).
#[derive(Clone, Copy, Debug, PartialEq)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case", deny_unknown_fields)
)]
pub enum StepButtons {
    /// One above the other, the increment at the top, each button as wide as
    /// the column and half its height, its arrow centred in it (KDE,
    /// kde-more.md K161). The column is centred vertically in the field.
    Column {
        /// The column's distance from the field's trailing edge.
        inset: f32,
        /// The column's width.
        width: f32,
        /// The column's height, both buttons'.
        height: f32,
    },
    /// Beside each other, touching, the decrement before the increment in the
    /// reading direction, their glyphs a minus and a plus in place of the
    /// arrows, each centred in its button (GNOME, gnome.md E22, gnome-rows.md
    /// GN-39). Each button is [`InputWidget::step_button`]'s, whose line
    /// between the two stands on the edge they share.
    Row {
        /// The row's distance from the field's trailing edge.
        inset: f32,
        /// One button's width.
        button_width: f32,
        /// One button's height.
        button_height: f32,
    },
}

/// How a text field, a text area and a number field answer the keyboard,
/// the wheel and the direction of their text ([`InputWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum InputInteraction {
    /// Qt's `QLineEdit`, its text edits (`QPlainTextEdit`, `QTextEdit`) and
    /// its spin box (`QSpinBox`, `QDoubleSpinBox`), as KDE runs them (Qt
    /// 6.12.1, Breeze 6.8.4):
    ///
    /// * **Escape**: the field, a text area and a spin box ignore it alike,
    ///   the key going on to the parent, the text, the cursor, the selection
    ///   and a changed value kept (kde-more.md K264, K270, light, scale 1;
    ///   the three text edits in dark at 1 by K581, K582 and K587, the spin
    ///   box in dark at 1 and light at 2 by K336).
    /// * **The spin box's keys, ends and selection** (K243): Up and Down one
    ///   step, Page Up and Page Down ten, Ctrl with Up or Down ten, nothing
    ///   stepped past the range's end, the text selected after a step. A held
    ///   arrow's timings are
    ///   [`UiTimings::spin_repeat_delay_ms`](crate::UiTimings::spin_repeat_delay_ms)'s
    ///   and its interval's, the wheel [`InputWidget::wheel_steps`]'. A held
    ///   arrow steps no more once the pointer moves onto the text or off the
    ///   box, and steps the other way once it moves onto the other arrow
    ///   (kde-more.md K1076).
    /// * **A double spin box's decimals** (K1078, 2 decimals, locales C,
    ///   en_US and de_DE): a typed digit past the last decimal is refused,
    ///   the value not rounded (1.23 stays at a typed 4), and a pasted text
    ///   with more decimals is refused whole.
    /// * **The text's side**: the text stands at the side of its own
    ///   direction whatever
    ///   [`ThemeContext::direction`](crate::ThemeContext::direction) is:
    ///   Latin text and its placeholder at the left, Hebrew text and its
    ///   placeholder at the right, the caret of an empty field at the left;
    ///   only the parts around it are mirrored (K246; a text area, a number
    ///   field and an editable combo box alike). The first strong letter
    ///   decides the direction, digits, spaces and brackets before it not:
    ///   "(abc) א" and "1 abc" at the left, " אבג abc" and "123 אבג" at the
    ///   right (K1077).
    /// * **The wheel's units** (K826, probe Q37, a `QSpinBox` and synthesised
    ///   wheel events): only the angle delta steps, its parts adding up, a
    ///   step at each 120 of their sum ([`InputWidget::wheel_steps`]); an
    ///   event with only a pixel delta never steps. Two-thirds of a notch
    ///   alone, or any part below 120, does not step: 40 three times steps
    ///   at the third, 80 then 40 at the second (K1016, each on a new spin
    ///   box). The remainder is kept from event to event: per event `r +=
    ///   angle`, then `trunc(r / 120)` steps and `r -= 120 × steps`, the
    ///   remainder kept across a pause of 1.5 s at least; the scroll's
    ///   phase, its source and a momentum change nothing, and an event with
    ///   both deltas steps by its angle alone (K1081: 172 of 172 cases, 87
    ///   of them pixel deltas alone, none stepping). Not measured: a real
    ///   touchpad's stream.
    /// * **Group separators** (K827, probe Q37, `QSpinBox::validate` under
    ///   en_US and de_DE): the field accepts its locale's group separator
    ///   only where its range reaches four digits (±1000 or beyond),
    ///   `max(|min|, |max|) ≥ 1000` (K1082: 249 of 249 accepted and 50 of 50
    ///   refused over C, en_US, en_GB, de_DE, fr_FR, hu_HU, sv_SE and de_CH;
    ///   in a shorter range a typed separator is dropped and a pasted text
    ///   with one refused whole; the separator's place is not checked, "1,0"
    ///   reads 10). Where the range reaches 1000 a separator at the end
    ///   ("1,") is accepted, and an ASCII space stands for fr_FR's U+202F and
    ///   sv_SE's U+00A0 but not for hu_HU's U+00A0 (K1083). In en_US
    ///   "1,000" is valid in 0..1000 and invalid in 0..999, and "1.000" is
    ///   invalid. The value read is the number without the separator, and the
    ///   text is shown without it. The locale is the application's data: a
    ///   connector's number field takes the separator from the application,
    ///   and where none is given it accepts none (the documented Rust parse,
    ///   as under `None`).
    /// * **Tab and Shift+Tab into the field, the wrap-round included, select
    ///   all its text** (K957: a `QLineEdit` "abc" in a `QDialog`, reached
    ///   by Tab; the Space typed next replaced the whole text, light, scale
    ///   1, both directions, offscreen and Xvfb; K1157: three fields in a
    ///   column outside a dialog, Shift+Tab to the first and on round to the
    ///   last, and Tab from the last round to the first, each selecting all,
    ///   offscreen). A Tab or Shift+Tab that lands on the field already
    ///   focused, its window's only focusable widget, changes nothing: the
    ///   caret and any selection stay (K1163).
    /// * **Ctrl+Insert, Shift+Insert and Shift+Delete** (kde-more.md K1171,
    ///   probe Q63, the field and both text areas, editable and read-only)
    ///   copy, paste and cut as Ctrl+C, Ctrl+V and Ctrl+X do: with a
    ///   selection Ctrl+Insert copies it, Shift+Insert replaces it by the
    ///   clipboard and Shift+Delete cuts it; with none Shift+Insert inserts
    ///   at the caret and the other two do nothing (Shift+Delete deletes no
    ///   character). Read-only, Ctrl+Insert copies a selection and the other
    ///   two do nothing. The focus stays on the field.
    ///
    /// Not this variant: Qt Quick's fields, whose spin box K243 reads apart.
    /// Not measured: a text field's or a text area's Escape at other scales
    /// than 1; the selection at other ways into the field (a click, the
    /// dialog's first focus, a mnemonic), in a text area or a spin box.
    QLineEdit,
    /// GTK 4's `GtkEntry` and its `GtkSpinButton`, as libadwaita 1.10 runs
    /// them (gnome-rows.md):
    ///
    /// * **The spin button's keys** (GN-23, GN-83.21, GN-89.28): Up and Down
    ///   one step, Page Up and Page Down ten; Ctrl+Page Up and Ctrl+Page Down
    ///   go to the range's largest and smallest value, and with any other
    ///   modifier the four step nothing, nor do Home and End. Escape keeps the
    ///   focus in the text.
    /// * **After a step** (GN-89.27), by a key or a button, nothing is
    ///   selected and the caret stands before the number.
    /// * **Typed text** (GN-89.29) is read at Return, as the focus leaves and
    ///   at a step, which steps from it; a text that is no number gives way to
    ///   the value before. Tab into the field selects all, a click nothing.
    /// * **Its wheel** (GN-83.21): one step a notch
    ///   ([`InputWidget::wheel_steps`]), with Ctrl or Shift held too.
    /// * **A press on a step button** (GN-23, GN-89.28) steps once at the
    ///   press and gives the text the focus; a held one goes on after
    ///   [`UiTimings::spin_repeat_delay_ms`](crate::UiTimings::spin_repeat_delay_ms),
    ///   its steps growing with the time it is held. The middle button steps
    ///   ten at the press, the secondary goes to the range's end at the
    ///   release.
    /// * **A read-only entry** with the focus shows its caret (GN-34).
    ///
    /// Not measured: Escape in an entry, a text view's keys.
    GtkEntry,
    /// AppKit's `NSTextField` and its `NSTextView`, on macOS 15 and 26
    /// (macos-rows.md):
    ///
    /// * **Home and End** do not move the caret; with Shift they extend the
    ///   selection to the start and the end, a text view's to the document's
    ///   (F2I-1.1, F2I-1.3, F2I-2.1, F2I-2.3).
    /// * **Command and Option** with Left and Right move to the line's ends
    ///   and to the word's, with Shift extending the selection (F2I-1.2,
    ///   F2I-1.4, F2I-2.2, F2I-2.3).
    /// * **Up and Down** move a field's caret to the start and the end
    ///   (F2I-1.5); in a text view they move a line, Up on the first line to
    ///   its start (F2I-2.4).
    /// * **Escape** changes nothing: the typed text, the caret and the focus
    ///   stay (F2I-1.7, F2I-2.5).
    /// * **The other keys of a field**, on 26 (MAC-63.26): Page Up and Page
    ///   Down do nothing; Command with Up or Down goes to the start and the
    ///   end, and Shift with Up, Down or a page key extends the selection
    ///   there; Return selects all, and so does the focus that comes by Tab.
    ///
    /// Not settled: Command+A, which selected nothing in a program without a
    /// main menu (F2I-1.6, F2I-2.5).
    NsTextField,
    /// WinUI 3's `TextBox` and its `NumberBox`, as the source of WinUI 2.7.2
    /// has them (windows.md):
    ///
    /// * **The number box's keys** (E62): Up and Down step by its small
    ///   change, 1 by default, Page Up and Page Down by its large change, 10
    ///   by default, at the press and again while held, with Ctrl too. What
    ///   was typed is read first. A step stops at the range's ends, unless
    ///   the application has it wrap.
    /// * **After a step** (E63) the caret stands at the text's end, nothing
    ///   selected.
    /// * **Enter and Escape in a number box** (E64) act at the key's release
    ///   and are taken: Enter reads the text, Escape brings back the value's
    ///   text. Leaving the box reads the text too; what is no number is
    ///   replaced by the value, and an empty text is no value.
    /// * **What a number box reads** (E148; windows-rows.md W-164, measured
    ///   in four languages): the decimal separator of the user's format, and
    ///   its group separator where it stands before each three digits and
    ///   nowhere else, whatever the range. Where the format is "1,234.5",
    ///   "1,234" is 1234 and "1,234.5" is 1234.5, while "12,34", "1,5" and
    ///   "1 234" are no numbers; the box then shows the number without a
    ///   group separator. The separators are the application's to give: a
    ///   theme states no language's numbers.
    /// * **The focus** (E64), by key or by pointer, selects a number box's
    ///   whole text.
    /// * **The step buttons** (E65): a click steps by the small change; a
    ///   held button steps again after
    ///   [`UiTimings::spin_repeat_delay_ms`](crate::UiTimings::spin_repeat_delay_ms)
    ///   and then every
    ///   [`UiTimings::spin_repeat_interval_ms`](crate::UiTimings::spin_repeat_interval_ms),
    ///   not while the pointer is off it. At an end of the range its button
    ///   is disabled.
    /// * **The number box's wheel** (E66): one small change an event,
    ///   whatever its size, and only while the box has the focus; else it
    ///   scrolls what is round it. [`InputWidget::wheel_steps`], which steps
    ///   without the focus, does not state it.
    /// * **A text box's keys** (E67): Ctrl+C and Ctrl+Insert copy, Ctrl+X
    ///   and Shift+Delete cut, Ctrl+V and Shift+Insert paste, Ctrl+A selects
    ///   all, Ctrl+Z undoes and Ctrl+Y does again.
    ///
    /// Not read, as the system's own edit control does it, whose source is
    /// not public: a text box's Escape (E67) and what Tab into a text box
    /// selects (E68). Not read either: Shift with the number box's keys,
    /// Ctrl with its buttons.
    WinUiTextBox,
}

/// A single-line text field (`input`) or a multi-line one (`text_area`).
/// The caret is the theme's (`ResolvedTheme::caret`, `colors.caret`). A
/// number field (a spin box) is a single-line field with step buttons.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InputWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The opacity of the disabled field; `None` where no source states it. A
    /// part for which the theme states a disabled colour of its own, other
    /// than the enabled one, is drawn in that colour as stated and not faded
    /// again; the opacity fades every other part, those drawn as one group. A
    /// number field's step buttons are the exception to a stated opacity being
    /// final ([`IconStyle::opacity`]): theirs is the button's own, and this
    /// one comes over it ([`step_arrow`](Self::step_arrow)).
    pub disabled_opacity: Option<f32>,
    /// How a number field's step buttons stand at the field's trailing end,
    /// and their sizes; `None` where no source states it (the toolkit's own
    /// layout).
    pub step_buttons: Option<StepButtons>,
    /// The height of the box a single-line field's text stands in, in
    /// logical pixels. The box is centred in the field, its top rounded up to
    /// a whole logical pixel: in a field `H` high it is at
    /// `ceil((H - text_box_height) / 2)`, and the text's baseline half the
    /// box's height plus the text's
    /// [`centre_baseline`](TextStyle::centre_baseline) below that top; only
    /// then is the baseline scaled and rounded to a device pixel, once, in
    /// the window: at a scale `D`, for a field whose top lies `y` logical
    /// pixels down the window, its device row is
    /// `floor(D * (y + top + text_box_height / 2 + centre_baseline) + 1/2)`,
    /// the field's own place rounded with the rest. The two are
    /// read together: where the text states no `centre_baseline`, the box
    /// says nothing, and the toolkit centres the text its own way. The box
    /// takes no part in the field's height, which comes from the text's
    /// `line_height`.
    ///
    /// The placeholder stands in the same box, its baseline by the
    /// placeholder's own `centre_baseline`, which need not be the text's. It
    /// is drawn in the text's face but for the parts of the face it states
    /// itself, and its `centre_baseline` belongs to that face: a patch that
    /// changes what the text states of its face, at rest or in any state or
    /// variant, takes away every offset the placeholder had before it.
    ///
    /// A number field and an editable combo box lay their text as this field
    /// does; a plain combo box's label is centred by its own
    /// `centre_baseline` alone. `None` where no source states such a box: the
    /// text is centred as `centre_baseline` says. It belongs to the text's
    /// face, as `centre_baseline` does: a patch that changes the text's
    /// family, size, weight, slant or width at rest takes it away
    /// ([`ResolvedTheme::apply_patch`](crate::ResolvedTheme::apply_patch)).
    pub text_box_height: Option<f32>,
    /// Whether the wheel over a number field steps it, without the focus
    /// too. It then gives the field the focus and stays taken at the range's
    /// end, where nothing steps; a disabled field changes nothing and hands
    /// the wheel on, and a read-only one does not step. A notch is one step:
    /// its parts add up with their sign and without a time limit, several
    /// notches are several steps, and a notch sideways is none. `None` where
    /// no source states it: the field takes no wheel.
    pub wheel_steps: Option<bool>,
    /// How the field answers the keyboard, the wheel and the direction of
    /// its text; `None` where no source states it (the toolkit's own). A
    /// connector runs the stated model whatever the field's look, and where
    /// it is `None` leaves the keys to its toolkit's own field, or, where the
    /// toolkit has none, binds no platform key; a number field then holds
    /// the range and step the application gives and parses its text by its
    /// documented Rust parse, no platform's rule.
    pub interaction: Option<InputInteraction>,
    /// What typing does to the caret's blink in this field; `None` where no
    /// source states it (the toolkit's own). In `input` the one value
    /// stands for the text field and the number field alike, which the
    /// model cannot tell apart here (kde-breeze's
    /// [`CaretTyping::SolidUntilRelease`], read on a `QLineEdit`, K806, and
    /// on a `QSpinBox` and a `QDoubleSpinBox`, K828).
    pub caret_typing: Option<CaretTyping>,
    /// The character that stands for each character of a password field;
    /// `None` where no source states it (the toolkit's own).
    pub password_mask: Option<char>,
    /// How long a character typed into a password field shows before it is
    /// masked, in milliseconds; 0 masks it at once. `None` where no source
    /// states it (the toolkit's own).
    pub password_reveal_ms: Option<u32>,
    pub(crate) field: PartRules<Option<InputVariant>>,
    pub(crate) text: TextRules<Option<InputVariant>>,
    pub(crate) placeholder: TextRules<Option<InputVariant>>,
    pub(crate) helper_text: TextRules<Option<InputVariant>>,
    pub(crate) step_arrow: IconRules<Option<InputVariant>>,
    pub(crate) step_button: PartRules<Option<InputVariant>>,
}

/// The parts of a text input for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InputParts {
    /// The field's frame and background.
    pub field: PartStyle,
    /// The entered text.
    pub text: TextStyle,
    /// The placeholder shown while the field is empty.
    pub placeholder: TextStyle,
    /// The helper text beside the field.
    pub helper_text: TextStyle,
    /// The arrow, or the minus or plus, of a number field's step button.
    pub step_arrow: IconStyle,
    /// The box of a number field's step button.
    pub step_button: PartStyle,
}

impl InputWidget {
    /// A text input of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        field: PartRules<Option<InputVariant>>,
        text: TextRules<Option<InputVariant>>,
        placeholder: TextRules<Option<InputVariant>>,
        helper_text: TextRules<Option<InputVariant>>,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            disabled_opacity,
            step_buttons: None,
            text_box_height: None,
            wheel_steps: None,
            interaction: None,
            caret_typing: None,
            password_mask: None,
            password_reveal_ms: None,
            field,
            text,
            placeholder,
            helper_text,
            step_arrow: unstated_icon(),
            step_button: unstated_part(),
        }
    }

    /// A text input that states nothing: every part's base style empty, no
    /// rule, no metric.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            unstated_part(),
            unstated_text(),
            unstated_text(),
            unstated_text(),
            None,
        )
    }

    /// Whether the text input is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The field's style for `query`.
    #[must_use]
    pub fn field(&self, query: impl Into<InputQuery>) -> PartStyle {
        self.field.eval(&query.into())
    }

    /// The entered text's style for `query`.
    #[must_use]
    pub fn text(&self, query: impl Into<InputQuery>) -> TextStyle {
        self.text.eval(&query.into())
    }

    /// The placeholder's style for `query`.
    #[must_use]
    pub fn placeholder(&self, query: impl Into<InputQuery>) -> TextStyle {
        self.placeholder.eval(&query.into())
    }

    /// The helper text's style for `query`.
    #[must_use]
    pub fn helper_text(&self, query: impl Into<InputQuery>) -> TextStyle {
        self.helper_text.eval(&query.into())
    }

    /// The style for `query` of the glyph on one of a number field's step
    /// buttons, an arrow under [`StepButtons::Column`] and a minus or a plus
    /// under [`StepButtons::Row`]: `HOVER` and `PRESSED` with the pointer on
    /// that button, not elsewhere on the field; `DISABLED` where the field is
    /// disabled or the value is at the bound that button steps towards. Where
    /// it states no colour, the glyph takes the field's text colour.
    ///
    /// `DISABLED` is that button's own state: an opacity stated for it is how
    /// the button looks at its bound in an enabled field, and in a disabled
    /// field [`disabled_opacity`](Self::disabled_opacity) comes over it
    /// (gnome-rows.md GN-89.31). A disabled colour of its own, other than the
    /// enabled one, is final there too, drawn as stated in both (kde-more.md
    /// K46).
    #[must_use]
    pub fn step_arrow(&self, query: impl Into<InputQuery>) -> IconStyle {
        self.step_arrow.eval(&query.into())
    }

    /// The style for `query` of the box of one of a number field's step
    /// buttons, asked with the flags of its [`step_arrow`](Self::step_arrow):
    /// its `fill`, and its line, whose start side from left to right is the
    /// left one and mirrored from right to left. Its size is
    /// [`step_buttons`](Self::step_buttons)'. A button whose box states
    /// neither has its glyph alone, over the field. Its opacity is the fill's
    /// and the line's, the glyph's own stands in `step_arrow`, and for
    /// `DISABLED` the rule given there holds for both.
    #[must_use]
    pub fn step_button(&self, query: impl Into<InputQuery>) -> PartStyle {
        self.step_button.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<InputQuery>) -> InputParts {
        let query = query.into();
        InputParts {
            field: self.field.eval(&query),
            text: self.text.eval(&query),
            placeholder: self.placeholder.eval(&query),
            helper_text: self.helper_text.eval(&query),
            step_arrow: self.step_arrow.eval(&query),
            step_button: self.step_button.eval(&query),
        }
    }
}
