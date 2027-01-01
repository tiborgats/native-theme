//! [`SpinBox`]: a number in the theme's field, with an arrow up and one down that step it
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K46, K161, K203, K243).

use std::ops::RangeInclusive;

use native_theme_egui::egui;
use native_theme_egui::native_theme::{Direction, ResolvedTheme, StepButtons, WidgetState};
use native_theme_egui::{Note, ThemeAtlas};

use crate::combo_box::{arrow_box, field_end};
use crate::field::{self, Field};
use crate::marks::Arrow;
use crate::parts::Parts;
use crate::scope;

mod buttons;
mod keys;
mod numbers;
mod steps;

use keys::Ended;
use numbers::{Numbers, Reading};
use steps::{After, Amount, Steps};

/// `NumberBox.LargeChange`'s default (windows.md E62).
const LARGE: f64 = 10.0;

/// What a text that begins with no number is to a `GtkSpinButton`, before it is put into the
/// range (gnome-rows.md GN-89.30).
const NO_NUMBER: f64 = 0.0;

type Words<'a> = Box<dyn Fn(f64) -> String + 'a>;
type Parse<'a> = Box<dyn Fn(&str) -> Option<f64> + 'a>;

/// A number typed in a field or stepped by the two arrows at its end.
///
/// **Tier C.** egui's `DragValue` is a number dragged in a button and has no arrows. Here an
/// egui `TextEdit` stands in `input.field`'s frame, its line fading as the field's
/// ([`connector::input_frame`](native_theme_egui::input_frame)), and the arrows in the column
/// `input.step_buttons` `Column` states: its distance from the field's trailing edge, its width
/// and its height, the arrow up in its upper half and the one down in its lower. Each is
/// `marks.arrow` in `input.step_arrow`'s size, pen and colour of its own state, `DISABLED` where
/// the number stands at that end of the range, the colour fading as `input.step_arrow` states. An
/// opacity stated for `DISABLED` is the arrow's own, and a disabled field's fade comes over it
/// (gnome-rows.md GN-89.31); a colour of its own for it is final, as any part's.
///
/// Where the theme states `input.step_buttons` `Row`, the two stand beside each other and touch,
/// the one that steps down first in the reading direction, the row at its stated distance from
/// the field's trailing edge, each button of its stated width and height. Each is a box of
/// `input.step_button`'s fill and line of its own state with a minus or a plus in it, in
/// `input.step_arrow`'s colour and the text's font at its size; an opacity or a colour stated for
/// `DISABLED` is the box's own as the arrow's is.
///
/// An arrow steps the number at the press, and held where the theme states
/// `timings.spin_repeat_delay_ms` and `spin_repeat_interval_ms`, after the one again and then
/// each time after the other, until the pointer leaves the arrow; over the other arrow it steps
/// the other way. Where the theme states `input.wheel_steps` true, the wheel over the field steps
/// it by each whole notch, without the focus too, and scrolls nothing else. With the focus in the
/// field Up and Down step it. Where the theme states `input.interaction` `QLineEdit` (K243),
/// Page Up and Page Down go ten steps, with Ctrl a step of a key, an arrow or a notch is ten, a
/// press on an arrow gives the field the focus, and every step selects the number, the wheel's
/// at each turn, a part of a notch too. Where it states `GtkEntry` (GN-23, GN-83.21, GN-89.27 to
/// GN-89.30), Page Up and Page Down go ten steps too, Ctrl with them goes to the range's greatest
/// and smallest number, no key steps it with Alt, Shift, the Windows key or Ctrl held, a notch is
/// one step with them as without, a press on an arrow gives the field the focus, a middle
/// button's press on it goes ten steps and a secondary one's release to the range's end, Escape
/// passes on and leaves the focus, a step leaves nothing selected and the caret before the
/// number, and the steps of a held arrow or a held Up or Down grow from 1 to 10 (GN-84.11,
/// GN-84.12). Typed text there is read by a step, which steps from it, by Enter, which leaves the
/// focus, and as the focus leaves: the number the text begins with, blanks before it skipped, or
/// 0 where it begins with none, put into the range (GN-89.30). Its decimal separator is the
/// application's or a point, an exponent counts, and a group separator ends it: "1,234" is 1
/// (GN-93.7). The value is the number read, the text that number with [`Self::decimals`]; where
/// that is another text than the typed one, Enter leaves the caret before it. Tab into the field
/// selects all of it. `NsTextField` leaves the focus at Escape
/// (F2I-1.7) and has no key of its own for a number field, none being measured. Where it states
/// `WinUiTextBox` (windows.md E62 to E66), Page Up and Page Down go a [`Self::large_step`],
/// no modifier changes a key, a step leaves the caret at the text's end, each event of the wheel
/// is a step, with the focus alone and whatever `input.wheel_steps` says, a held arrow rests
/// while the pointer is off it, and a press on an arrow leaves the focus where it is (E148). Typed
/// text there is read by a step, by Enter's release and as the focus leaves, a number past the range as
/// the range's end, and one that is none as the value; Escape's release brings
/// the value's text back, the field takes both keys, and the whole text is selected as the focus
/// comes. Where it states none, and under `NsTextField`, Up and Down alone step it, with no
/// modifier, as egui's `DragValue` (egui 0.38.0 `src/widgets/drag_value.rs`,
/// `count_and_consume_key(Modifiers::NONE, Key::ArrowUp)`), an arrow takes no focus, as egui
/// gives none at a click outside a text field, and no step selects anything.
///
/// Where the theme states `input.interaction` `QLineEdit`, typing is checked as KDE's Qt checks
/// it (`QSpinBox` without [`Self::decimals`], else `QDoubleSpinBox`): white space typed at either end is dropped, and the decimal separator typed
/// on the separator steps over it. Text that no further typing makes a number of the range (a
/// letter, an unfinished exponent such as `1e`, a `-` where the range has no number below zero,
/// with decimals none at or below zero, a `+` where it has none at or above zero, a number beyond
/// the range's end on its side of zero, a character past the decimals) is refused: the field
/// keeps its text and caret. With decimals a number is read with an exponent too, as
/// Qt's spin box reads it by the plan's clean-room description (`spin_box::numbers`): a pasted
/// `1e2` is 100. The group separator
/// ([`Self::group_separator`]) is read where the range reaches 1000 from zero. A
/// number of the range counts as soon as it is typed. Text that further typing can still make one
/// stays in the field and changes nothing; Enter, the focus leaving and a step bring the last
/// number back for it, and that step does not step. Enter keeps the focus, selects the number and
/// passes on; Escape passes on and leaves the focus and the text. Where the theme states no
/// `input.interaction`, the field binds no platform's rule: it holds the range and step the
/// application gives, text counts as a number where Rust's `f64::from_str` reads one of the
/// range, the application's [`Self::decimal_separator`] read as `.` first, and is unfinished
/// otherwise, a group separator is no part of a number, a `.` the decimal separator is not
/// leaves the text unfinished as a group separator does, nothing typed is refused or tidied, and
/// Enter and Escape
/// are egui's `TextEdit`'s, which let go of the focus. With [`Self::parse`] the text is the
/// application's: a number where that reads one of the range, else unfinished. The response is
/// `changed()` where the number changed.
///
/// Where the theme states no `step_buttons`, the column stands at the field's own padding, as wide
/// as `input.step_arrow`, or where that is unstated too as the drop-down's arrow, with egui's
/// spacing before it. With no atlas installed, it is egui's own `DragValue`.
///
/// ```rust,no_run
/// use native_theme_egui_widgets::connector::egui;
/// use native_theme_egui_widgets::spin_box::SpinBox;
///
/// fn copies(ui: &mut egui::Ui, copies: &mut f64) {
///     ui.add(SpinBox::new(copies, 1.0..=99.0));
/// }
/// ```
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct SpinBox<'a> {
    target: Target<'a>,
    /// The number of `target`, not a number where that is none.
    value: f64,
    range: RangeInclusive<f64>,
    step: f64,
    large: f64,
    decimals: usize,
    id_salt: Option<egui::IdSalt>,
    width: Option<f32>,
    enabled: bool,
    format: Option<Words<'a>>,
    parse: Option<Parse<'a>>,
    separator: char,
    group: char,
    refused: Option<Fault>,
    /// What its keys and arrows do by the theme, set where it is shown.
    steps: Steps,
}

/// The application's number a [`SpinBox`] shows and changes.
enum Target<'a> {
    Number(&'a mut f64),
    Optional(&'a mut Option<f64>),
}

/// What a [`SpinBox`] was given that it cannot take, which [`SpinBox::fault`] reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// A decimal or group separator that is a digit, a sign or an exponent's `e` or `E`, or a
    /// decimal separator that is white space, which typed text could not be read with: the field
    /// keeps the separator it had.
    Separator(char),
}

/// Whether `c` can stand between a number's parts: no digit, sign or exponent's `e` or `E`,
/// each of which a number's text holds. White space may group digits (such as U+00A0 or
/// U+202F), as `Numbers` reads a gap of it between them.
fn separates(c: char) -> bool {
    !(c.is_ascii_digit() || matches!(c, '+' | '-' | 'e' | 'E'))
}

/// Whether `c` can be the decimal separator: one that [`separates`], and no white space, which
/// the field drops at either end of its text, so that a decimal separator typed last would go.
fn separates_decimals(c: char) -> bool {
    separates(c) && !c.is_whitespace()
}

/// The beginning of `text` up to the first character no number holds, where `decimal` is its
/// decimal separator, or a point: a long text pasted into the field is not tried as a number at
/// each of its lengths.
fn number_part(text: &str, decimal: char) -> &str {
    let end = text.find(|c: char| !(c == decimal || c == '.') && separates(c));
    end.and_then(|end| text.get(..end)).unwrap_or(text)
}

/// The key a [`SpinBox`]'s [`Fault`] is kept under, by its response's id.
fn fault_key(id: egui::Id) -> egui::Id {
    id.with("native_theme_egui_widgets::spin_box::fault")
}

impl<'a> SpinBox<'a> {
    /// A spin box of `value` in `range`, stepped by 1 and shown without decimals.
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>) -> Self {
        Self::of(*value, Target::Number(value), range)
    }

    /// [`Self::new`] of a value that may be none, which the field shows as an empty text. Where
    /// the theme states `input.interaction` `WinUiTextBox`, an emptied text read by Enter's
    /// release, a step or the focus leaving makes it none, and with none no step steps and both
    /// arrows are disabled (windows.md E64). Under `GtkEntry` an emptied field is read as 0, put
    /// into the range (gnome-rows.md GN-89.30), and under the other models it has its last number
    /// back, each as [`Self::new`]'s; a step from none goes from the range's start.
    ///
    /// ```rust,no_run
    /// use native_theme_egui_widgets::connector::egui;
    /// use native_theme_egui_widgets::spin_box::SpinBox;
    ///
    /// fn limit(ui: &mut egui::Ui, limit: &mut Option<f64>) {
    ///     ui.add(SpinBox::optional(limit, 1.0..=99.0));
    /// }
    /// ```
    pub fn optional(value: &'a mut Option<f64>, range: RangeInclusive<f64>) -> Self {
        Self::of(value.unwrap_or(f64::NAN), Target::Optional(value), range)
    }

    fn of(value: f64, target: Target<'a>, range: RangeInclusive<f64>) -> Self {
        Self {
            target,
            value,
            range,
            step: 1.0,
            large: LARGE,
            decimals: 0,
            id_salt: None,
            width: None,
            enabled: true,
            format: None,
            parse: None,
            separator: '.',
            group: ',',
            refused: None,
            steps: Steps::default(),
        }
    }

    /// What one step adds.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// What Page Up and Page Down add where the theme states `input.interaction` `WinUiTextBox`,
    /// WinUI's `LargeChange` (windows.md E62): an amount of its own, 10 unless set, whatever
    /// [`Self::step`] is. Under the other models a page is ten steps or none.
    pub fn large_step(mut self, step: f64) -> Self {
        self.large = step;
        self
    }

    /// How many decimals the number is shown with: a stepped, a typed and a screen reader's number
    /// is rounded to them, with [`Self::format`] too; a typed one is not where the theme states
    /// `input.interaction` `GtkEntry`, whose text alone is (gnome-rows.md GN-93.7).
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// The character between a number's whole part and its decimals, shown and read: the
    /// application's locale's, such as `,` for Hungarian, which the theme does not carry (KDE's
    /// Qt writes a number in the widget's `QLocale`); where the theme states no
    /// `input.interaction`, typed text is read with it as `.` by Rust's `f64::from_str`. Unset,
    /// `.`, as Rust writes and reads a
    /// number. A digit, a sign, `e`, `E` or white space is refused: the separator stays as it
    /// was, and [`Self::fault`] reports it.
    pub fn decimal_separator(mut self, separator: char) -> Self {
        if separates_decimals(separator) {
            self.separator = separator;
        } else {
            self.refused = Some(Fault::Separator(separator));
        }
        self
    }

    /// The character between groups of a number's digits that typed text may hold, read where
    /// the theme states `input.interaction` `QLineEdit` and the range reaches 1000
    /// from zero, as Qt's spin boxes read it: the application's locale's, which the theme does not
    /// carry (KDE's Qt reads it from the widget's `QLocale`). Under `GtkEntry` a number ends at it
    /// (gnome-rows.md GN-93.7), unless it is a point, and under `WinUiTextBox` and
    /// `NsTextField` a text holding one is no number. Where the theme states no
    /// `input.interaction` it is not read: Rust's `f64::from_str` reads no group, so text holding
    /// one is unfinished. It is never shown, and the same character as
    /// [`Self::decimal_separator`] is no group separator. Unset, `,`, the C locale's, as `.` is its decimal one. White space is taken, such as the
    /// no-break space U+00A0 or the narrow one U+202F; a digit, a sign, `e` or `E` is refused: the
    /// separator stays as it was, and [`Self::fault`] reports it.
    pub fn group_separator(mut self, group: char) -> Self {
        if separates(group) {
            self.group = group;
        } else {
            self.refused = Some(Fault::Separator(group));
        }
        self
    }

    /// What the spin box whose response had the id `id` refused of what it was given in its
    /// last pass, the last such setting where it refused more than one; `None` where it took
    /// everything.
    #[must_use]
    pub fn fault(ctx: &egui::Context, id: egui::Id) -> Option<Fault> {
        ctx.data(|d| d.get_temp(fault_key(id)))
    }

    /// What the field's state is kept under, in place of an id by its place in the `Ui`.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    /// The width of the field; unless set, room for the longer end of the range, and for a range
    /// without an end egui's `Spacing::text_edit_width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// `false` shows the platform's disabled field and takes no input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The number's text, in place of its digits with a decimal point; give [`Self::parse`] with
    /// it, so that the text reads back.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// The number a typed text means, `None` for one that does not read.
    pub fn parse(mut self, parse: impl Fn(&str) -> Option<f64> + 'a) -> Self {
        self.parse = Some(Box::new(parse));
        self
    }

    /// Whether the value may be none and is.
    fn is_none(&self) -> bool {
        self.value.is_nan() && matches!(self.target, Target::Optional(_))
    }

    /// Gives the application the value.
    fn give(&mut self) {
        let value = self.value;
        match &mut self.target {
            Target::Number(number) => **number = value,
            Target::Optional(number) => **number = Some(value).filter(|value| !value.is_nan()),
        }
    }

    /// The text of the value.
    fn shown(&self) -> String {
        if self.is_none() {
            String::new()
        } else {
            self.words(self.value)
        }
    }

    fn words(&self, value: f64) -> String {
        match &self.format {
            Some(format) => format(value),
            None if self.separator == '.' => format!("{value:.*}", self.decimals),
            None => format!("{value:.*}", self.decimals).replace('.', &self.separator.to_string()),
        }
    }

    /// The range and how typed text is read in it: as whole numbers without decimals, else as
    /// decimal numbers of [`Self::decimals`].
    fn numbers(&self) -> Numbers {
        Numbers {
            low: *self.range.start(),
            high: *self.range.end(),
            decimals: (self.decimals > 0).then_some(self.decimals),
            separator: self.separator,
            group: (self.group != self.separator).then_some(self.group),
        }
    }

    /// What `text` is to the range, a number as [`Self::fit`] has it; with [`Self::parse`], or
    /// `f64::from_str` where the theme states no Qt field (the application's decimal separator
    /// read as `.` first), a number where that reads one of the range, else unfinished.
    fn reading(&self, text: &str) -> Reading {
        let read = if self.steps == Steps::Qt && self.parse.is_none() {
            self.numbers().read(text)
        } else {
            self.parsed(text)
                .filter(|value| self.range.contains(value))
                .map_or(Reading::Unfinished, Reading::Number)
        };
        match read {
            Reading::Number(value) => Reading::Number(self.fit(value)),
            other => other,
        }
    }

    /// The number `text` is, of the range or not: by [`Self::parse`], or by `f64::from_str` with
    /// the application's decimal separator read as `.`.
    fn parsed(&self, text: &str) -> Option<f64> {
        let number = match &self.parse {
            Some(parse) => parse(text),
            // only the application's decimal separator is the point: a `.` it is not, or its
            // group separator, is no part of a number
            None if (self.separator != '.' && text.contains('.'))
                || (self.group != self.separator && text.contains(self.group)) =>
            {
                None
            }
            None if self.separator == '.' => text.parse().ok(),
            None => text.replace(self.separator, ".").parse().ok(),
        };
        number.filter(|value| value.is_finite())
    }

    /// The number `text` begins with, blanks before it skipped: the longest beginning of it that
    /// is a number ([`Self::parsed`]), one with a point for its decimal separator too (GN-93.7),
    /// looked for no further than a number can go on; where the application reads the text itself,
    /// the longest it reads.
    fn begun(&self, text: &str) -> Option<f64> {
        let text = text.trim_start();
        let own = self.parse.is_some();
        let text = if own {
            text
        } else {
            number_part(text, self.separator)
        };
        let pointed = |start: &str| start.parse().ok().filter(|value: &f64| value.is_finite());
        text.char_indices()
            .rev()
            .filter_map(|(at, last)| text.get(..at.saturating_add(last.len_utf8())))
            .find_map(|start| {
                let read = self.parsed(start);
                read.or_else(|| pointed(start).filter(|_| !own))
            })
    }

    /// Takes the number `typed` is, the range's end where it lies past it. In WinUI's number box an
    /// empty text is no value where there may be none, and another that is no number leaves the
    /// value (windows.md E62, E64); under GTK's model the number the text begins with counts, not
    /// rounded to the decimals shown (GN-93.7), and [`NO_NUMBER`] where it begins with none.
    fn take(&mut self, typed: Option<String>) {
        let Some(text) = typed else {
            return;
        };
        if self.steps.is_spin_button() {
            let read = self.parsed(&text).or_else(|| self.begun(&text));
            self.value = self.bound(read.unwrap_or(NO_NUMBER));
            return;
        }
        if let Some(value) = self.parsed(&text) {
            self.value = self.fit(value);
        } else if text.trim().is_empty() && matches!(self.target, Target::Optional(_)) {
            self.value = f64::NAN;
        }
    }

    /// Whether `typed` text, where there is some, is no number of the range: a step then brings
    /// the last number back and does not step.
    fn unfinished(&self, typed: Option<&str>) -> bool {
        typed.is_some_and(|text| !matches!(self.reading(text), Reading::Number(_)))
    }

    /// Whether no step steps: WinUI's number box with no value (E64).
    fn rests(&self) -> bool {
        self.steps == Steps::WinUi && self.is_none()
    }

    /// The value `by` on: from the range's start where the value is no number, from 0, or the
    /// end nearest to it, in a range without a start.
    fn stepped(&self, by: Amount) -> f64 {
        if self.rests() {
            return self.value;
        }
        // a range without an end there leaves the value
        let end = if by.end > 0.0 {
            *self.range.end()
        } else {
            *self.range.start()
        };
        let from = Some(end).filter(|end| by.end != 0.0 && end.is_finite());
        let mut to = from.unwrap_or_else(|| self.first()) + by.steps * self.step;
        if by.large != 0.0 {
            to += by.large * self.large;
        }
        self.fit(to)
    }

    /// The number a step goes from ([`Self::stepped`]).
    fn first(&self) -> f64 {
        let start = *self.range.start();
        if !self.value.is_nan() {
            self.value
        } else if start.is_finite() {
            start
        } else {
            self.bound(0.0)
        }
    }

    /// Lays the field's selection as its model leaves it after a step.
    fn select(&self, ctx: &egui::Context, id: egui::Id) {
        match self.steps.after() {
            After::Kept => {}
            After::All => field::select_all(ctx, id, &self.shown()),
            After::CaretAtEnd => field::cursor_at_end(ctx, id, &self.shown()),
            After::CaretAtStart => field::cursor_at_start(ctx, id),
        }
    }

    /// `value` rounded to the decimals shown, then kept in the range.
    fn fit(&self, value: f64) -> f64 {
        let rounded = format!("{value:.*}", self.decimals).parse();
        self.bound(rounded.unwrap_or(value))
    }

    fn bound(&self, value: f64) -> f64 {
        value.min(*self.range.end()).max(*self.range.start())
    }

    /// egui's own number widget, where no atlas is installed.
    fn stock(mut self, ui: &mut egui::Ui) -> egui::Response {
        // it knows no value that is none: it is given the number a step goes from, and no text
        let none = self.is_none();
        let mut value = if none { self.first() } else { self.value };
        let mut given = false;
        let mut drag = egui::DragValue::from_get_set(|number| {
            if let Some(number) = number {
                (value, given) = (number, true);
            }
            value
        })
        .range(self.range.clone())
        .speed(self.step)
        .fixed_decimals(self.decimals);
        if none {
            drag = drag.custom_formatter(|_, _| String::new());
        } else if let Some(format) = self.format.take() {
            drag = drag.custom_formatter(move |value, _| format(value));
        }
        if let Some(parse) = self.parse.take() {
            drag = drag.custom_parser(parse);
        }
        let mut response = ui.add_enabled(self.enabled, drag);
        if none {
            let _ = ui.ctx().accesskit_node_builder(response.id, |node| {
                node.clear_numeric_value();
            });
        }
        if given {
            self.value = value;
            self.give();
            if none {
                response.mark_changed();
            }
        }
        response
    }
}

impl std::fmt::Debug for SpinBox<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpinBox")
            .field("value", &self.value)
            .field("range", &self.range)
            .field("step", &self.step)
            .field("enabled", &self.enabled)
            .finish_non_exhaustive()
    }
}

impl egui::Widget for SpinBox<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let refused = self.refused;
        let response = self.show(ui);
        let key = fault_key(response.id);
        ui.ctx().data_mut(|d| match refused {
            Some(fault) => {
                d.insert_temp(key, fault);
            }
            None => {
                d.remove::<Fault>(key);
            }
        });
        response
    }
}

impl SpinBox<'_> {
    fn show(mut self, ui: &mut egui::Ui) -> egui::Response {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
            return self.stock(ui);
        };
        self.steps = Steps::of(r);
        let qt = self.steps == Steps::Qt;
        let id = match self.id_salt {
            Some(salt) => ui.make_persistent_id(salt),
            None => ui.next_auto_id().with("SpinBox"),
        };
        // asked before the field is, which loses it at a click on an arrow
        let focused = ui.ctx().memory(|m| m.has_focus(id));
        let key = id.with("native_theme_egui_widgets::spin_box::typed");
        let mut typed: Option<String> = ui.ctx().data(|d| d.get_temp(key));
        let before = self.value;
        if self.enabled && ui.is_enabled() {
            let keys = keys::steps_asked(ui.ctx(), id, self.steps);
            let wheel = (r.input.wheel_steps == Some(true) || self.steps.one_a_wheel_event())
                .then(|| wheel_asked(ui, id, self.steps))
                .flatten()
                // a part of a notch is no step, and leaves the text and the caret
                .filter(|steps| !self.steps.is_spin_button() || *steps != 0.0)
                .map(Amount::steps);
            let actions = Amount::steps(actions_asked(ui.ctx(), id));
            let steps = [keys, wheel, Some(actions)]
                .into_iter()
                .flatten()
                .reduce(|sum, steps| sum + steps)
                .filter(|steps| *steps != Amount::default());
            let set = value_asked(ui.ctx(), id).map(|value| self.fit(value));
            if self.steps.is_number_box() {
                if focus_came(ui.ctx(), id) {
                    field::select_text(ui.ctx(), id, &self.shown());
                }
                match keys::ended(ui.ctx(), id) {
                    Some(Ended::Reverted) => typed = None,
                    Some(Ended::Read) => self.take(typed.take()),
                    None => {}
                }
            }
            if self.steps.reads_when_done() && steps.is_some() {
                self.take(typed.take());
            }
            let steps = steps.filter(|_| !self.unfinished(typed.as_deref()));
            if let Some(value) = set.or_else(|| steps.map(|steps| self.stepped(steps))) {
                self.value = value;
                typed = None;
            }
            if keys.is_some() || wheel.is_some() {
                typed = None;
                self.select(ui.ctx(), id);
            }
        }
        let shown = self.shown();
        let had = typed.is_some();
        let mut text = typed.unwrap_or_else(|| shown.clone());

        let column = Column::of(ui, r);
        let ends = [
            self.words(*self.range.start()),
            self.words(*self.range.end()),
        ];
        let at = (
            self.rests() || self.value >= *self.range.end(),
            self.rests() || self.value <= *self.range.start(),
        );
        let open = !(self.range.start().is_finite() && self.range.end().is_finite());
        let field = Field {
            id,
            width: self
                .width
                .or_else(|| open.then_some(ui.spacing().text_edit_width)),
            enabled: self.enabled,
            trailing: column.distance + column.width + column.gap,
            bare: None,
            least: None,
            corners: None,
            escape: self.steps.keeps_escape(r),
        };
        let mut asked = Asked::default();
        let (kept, edited) = (
            text.clone(),
            egui::text_edit::TextEditState::load(ui.ctx(), id),
        );
        let (mut response, _) = field.show(ui, &mut text, &ends, |ui, response, words| {
            let column = column.place(response.rect, r);
            asked = arrows(ui, r, id, (response.rect, column), at, self.steps);
            let mut parts = Parts::default();
            parts.push("text", words);
            parts.push("arrows", column);
            parts.store(ui.ctx(), id);
        });
        if response.changed() {
            self.judge(ui.ctx(), id, &mut text, (kept, edited));
        }
        // a value that is not rounded is another number than the text shown, which may be typed again
        let again = self.steps.reads_when_done() && (had || response.changed());
        let mut typed = (again || text != shown).then_some(text);
        let holds = focused && self.steps.arrow_keeps_focus();
        if asked.touched && (holds || self.steps.arrow_focuses()) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let by = Amount::steps(asked.steps) + asked.other;
        let steps = by != Amount::default();
        if steps {
            if self.steps.reads_when_done() {
                self.take(typed.take());
            }
            if !self.unfinished(typed.as_deref()) {
                self.value = self.stepped(by);
            }
            typed = None;
        }
        if steps || asked.stepped {
            self.select(ui.ctx(), id);
        }
        let done = typed.is_some() && !response.has_focus();
        let mut rewritten = false;
        if done {
            // the field was drawn with the text
            let left = typed.take();
            if self.steps.reads_when_done() {
                self.take(left.clone());
            }
            rewritten = left.is_some_and(|left| left != self.shown());
            ui.ctx().request_repaint();
        }
        if self.steps.is_number_box() && focus_came(ui.ctx(), id) {
            field::select_text(ui.ctx(), id, &self.shown());
            ui.ctx().request_repaint();
        }
        if self.steps.is_spin_button() {
            let by_tab = matches!(
                response.focused_via(),
                Some(egui::FocusDirection::Next | egui::FocusDirection::Previous)
            );
            if response.gained_focus() && by_tab {
                field::select_text(ui.ctx(), id, &self.shown());
                ui.ctx().request_repaint();
            }
            // egui's field lets go of the focus at Return, which GTK's keeps, its caret before the
            // number where that is written otherwise than it was typed (GN-89.30, GN-93.7)
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if rewritten {
                    field::cursor_at_start(ui.ctx(), id);
                }
                ui.memory_mut(|m| m.request_focus(id));
            }
        }
        if qt && response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            field::select_all(ui.ctx(), id, &self.shown());
        }
        ui.ctx().data_mut(|d| match typed {
            Some(typed) => {
                d.insert_temp(key, typed);
            }
            None => d.remove::<String>(key),
        });
        self.speak(ui, id);
        // a number that is none equals nothing, itself included
        let changed = self.value != before && !(self.value.is_nan() && before.is_nan());
        response.flags.set(egui::response::Flags::CHANGED, changed);
        if changed {
            self.give();
            // the field was drawn with the number before
            ui.ctx().request_repaint();
        }
        response
    }
}

impl SpinBox<'_> {
    /// Judges the `text` an edit of this pass left in the field `id`, which held `kept` with the
    /// state `edited` before it: refused, the text and the caret go back to those; else its white
    /// space at both ends dropped and the separator typed on the separator stepped over, the caret
    /// with it ([`Numbers::tidied`]), and a number of the range taken. With [`Self::parse`], or
    /// where the theme states no Qt field, the text is taken where it reads, as it is; WinUI's
    /// number box reads it when it is done ([`Steps::reads_when_done`]).
    fn judge(
        &mut self,
        ctx: &egui::Context,
        id: egui::Id,
        text: &mut String,
        (kept, edited): (String, Option<egui::text_edit::TextEditState>),
    ) {
        if self.steps.reads_when_done() {
            return;
        }
        if self.parse.is_some() || self.steps != Steps::Qt {
            if let Reading::Number(value) = self.reading(text) {
                self.value = value;
            }
            return;
        }
        let state = egui::text_edit::TextEditState::load(ctx, id);
        let caret = state
            .as_ref()
            .and_then(|state| state.cursor.char_range())
            .map_or(text.chars().count(), |range| range.primary.index.0);
        let (tidied, at) = self.numbers().tidied(text, caret);
        let reading = self.numbers().read(&tidied);
        // the field was drawn with the edit: where it does not stand so, that is not shown, and
        // the pass is laid again with what does (once, as egui allows; else in the next frame)
        if matches!(reading, Reading::Refused) || tidied != *text {
            ctx.request_discard("a number field's refused or tidied text");
        }
        ctx.request_repaint();
        match reading {
            Reading::Refused => {
                *text = kept;
                if let Some(edited) = edited {
                    edited.store(ctx, id);
                }
            }
            reading => {
                if tidied != *text
                    && let Some(mut state) = state
                {
                    let one = egui::text::CCursorRange::one(egui::text::CCursor::new(at));
                    state.cursor.set_char_range(Some(one));
                    state.store(ctx, id);
                }
                *text = tidied;
                if let Reading::Number(value) = reading {
                    self.value = self.fit(value);
                }
            }
        }
    }

    /// Tells a screen reader that the field `id` is a spin button, and where it stands.
    fn speak(&self, ui: &egui::Ui, id: egui::Id) {
        use egui::accesskit::{Action, Role};
        let (low, high) = (*self.range.start(), *self.range.end());
        let _ = ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::SpinButton);
            if !self.is_none() {
                node.set_numeric_value(self.value);
            }
            node.set_numeric_value_step(self.step);
            if low.is_finite() {
                node.set_min_numeric_value(low);
            }
            if high.is_finite() {
                node.set_max_numeric_value(high);
            }
            node.add_action(Action::SetValue);
            let steps = self.is_none() && !self.rests();
            if steps || self.value < high {
                node.add_action(Action::Increment);
            }
            if steps || self.value > low {
                node.add_action(Action::Decrement);
            }
        });
    }
}

/// The steps a screen reader asks of the field `id` in this pass.
fn actions_asked(ctx: &egui::Context, id: egui::Id) -> f64 {
    use egui::accesskit::Action;
    ctx.input(|i| {
        let asked = |action| i.num_accesskit_action_requests(id, action) as f64;
        asked(Action::Increment) - asked(Action::Decrement)
    })
}

/// Whether the field `id` has the focus and had it not before, asked in every pass; egui's own
/// answer counts a focus the application gives between two passes as an old one.
fn focus_came(ctx: &egui::Context, id: egui::Id) -> bool {
    if !ctx.memory(|m| m.has_focus(id)) {
        return false;
    }
    let key = id.with("native_theme_egui_widgets::spin_box::focused");
    let pass = ctx.cumulative_pass_nr();
    let had: Option<u64> = ctx.data_mut(|d| {
        let had = d.get_temp(key);
        d.insert_temp(key, pass);
        had
    });
    !had.is_some_and(|pass| still_shown(ctx, pass))
}

/// The number a screen reader sets the field `id` to in this pass.
fn value_asked(ctx: &egui::Context, id: egui::Id) -> Option<f64> {
    use egui::accesskit::{Action, ActionData};
    ctx.input(|i| {
        i.accesskit_action_requests(id, Action::SetValue)
            .filter_map(|request| match request.data {
                Some(ActionData::NumericValue(value)) if value.is_finite() => Some(value),
                _ => None,
            })
            .last()
    })
}

/// The column the arrows stand in, at the field's trailing end, or the row of the two buttons
/// (`input.step_buttons` `Row`).
#[derive(Clone, Copy, Debug)]
struct Column {
    distance: f32,
    /// The width of the column, of both buttons in a row.
    width: f32,
    height: Option<f32>,
    /// The room kept between the number and the column: none where the theme states the column.
    gap: f32,
}

impl Column {
    fn of(ui: &egui::Ui, r: &ResolvedTheme) -> Self {
        let stated = r.input.step_buttons.and_then(|stated| {
            let (inset, width, height) = match stated {
                StepButtons::Column {
                    inset,
                    width,
                    height,
                    ..
                } => (inset, scope::length(width)?, height),
                StepButtons::Row {
                    inset,
                    button_width,
                    button_height,
                    ..
                } => {
                    let one = scope::length(button_width)?;
                    (inset, one + one, button_height)
                }
                _ => return None,
            };
            Some(Self {
                distance: scope::length(inset)?,
                width,
                height: Some(scope::length(height)?),
                gap: 0.0,
            })
        });
        // the field's own padding, and the drop-down's arrow where the theme states none here
        stated.unwrap_or_else(|| {
            let (width, gap) = arrow_box(ui);
            let arrow = Arrow::of(r, &r.input.step_arrow(WidgetState::NONE));
            let one = arrow.size().unwrap_or(width);
            Self {
                distance: field_end(ui, Some(r)),
                width: if buttons::in_a_row(r) { one + one } else { one },
                height: None,
                gap,
            }
        })
    }

    /// Its place in `field`, centred in the height; all of the height where none is stated.
    fn place(self, field: egui::Rect, r: &ResolvedTheme) -> egui::Rect {
        let half = 0.5 * self.height.unwrap_or(field.height());
        let (left, right) = if r.context.direction == Direction::Rtl {
            let left = field.left() + self.distance;
            (left, left + self.width)
        } else {
            let right = field.right() - self.distance;
            (right - self.width, right)
        };
        let middle = field.center().y;
        egui::Rect::from_min_max(
            egui::pos2(left, middle - half),
            egui::pos2(right, middle + half),
        )
    }
}

/// Whether what a field kept in the pass `kept` still counts: no pass without the field came
/// between that one and this one.
fn still_shown(ctx: &egui::Context, kept: u64) -> bool {
    kept.saturating_add(1) >= ctx.cumulative_pass_nr()
}

/// The wheel over a field, from one pass to the next.
#[derive(Clone, Copy, Debug, Default)]
struct Wheel {
    /// The pass it was kept in.
    pass: u64,
    /// The part of a notch turned so far.
    part: f64,
    /// Whether the field has the wheel's last turn, which egui spreads over later passes.
    taken: bool,
}

/// The whole notches the wheel was turned over the widget `id`, no number field, up above zero, as
/// [`wheel_asked`] counts them.
pub(crate) fn notches(ui: &egui::Ui, id: egui::Id) -> Option<f64> {
    wheel_asked(ui, id, Steps::Stock)
}

/// The steps the wheel asks of the enabled field `id` in this pass, one a whole notch, the parts
/// of one added up, a notch [`Steps::one`]; `None` where it was not turned over the field. The page round the field does not scroll by it. It is asked only while the
/// field is enabled: a pass in which the field is disabled, as one without the field, drops the
/// part of a notch turned before it. Under WinUI's model each event is a step, whatever its size,
/// and without the focus the wheel is not the field's ([`Steps::one_a_wheel_event`]).
fn wheel_asked(ui: &egui::Ui, id: egui::Id, rule: Steps) -> Option<f64> {
    let ctx = ui.ctx();
    if rule.one_a_wheel_event() && !ctx.memory(|m| m.has_focus(id)) {
        return None;
    }
    let key = id.with("native_theme_egui_widgets::spin_box::wheel");
    let kept: Option<Wheel> = ctx.data(|d| d.get_temp(key));
    let kept = kept.filter(|wheel| still_shown(ctx, wheel.pass));
    let mut wheel = Wheel {
        pass: ctx.cumulative_pass_nr(),
        ..kept.unwrap_or_default()
    };
    let over = ctx
        .read_response(id)
        .is_some_and(|field| ui.rect_contains_pointer(field.rect));
    let page = ctx.input(|i| i.viewport_rect().height());
    let notch = ctx.options(|o| o.input_options.line_scroll_speed);
    let mut steps = None;
    ctx.input(|i| {
        for event in &i.events {
            let egui::Event::MouseWheel {
                unit,
                delta,
                phase: egui::TouchPhase::Move,
                modifiers,
                ..
            } = event
            else {
                continue;
            };
            wheel.taken = over && delta.y != 0.0;
            if !wheel.taken {
                continue;
            }
            let turned = match unit {
                egui::MouseWheelUnit::Line => delta.y,
                egui::MouseWheelUnit::Point => delta.y / notch,
                egui::MouseWheelUnit::Page => delta.y * page / notch,
            };
            if turned.is_finite() {
                wheel.part += if rule.one_a_wheel_event() {
                    f64::from(turned.signum())
                } else {
                    f64::from(turned)
                };
            }
            // thirds of a notch make a whole one
            let whole = f64::from((wheel.part as f32).trunc());
            wheel.part -= whole;
            *steps.get_or_insert(0.0) += whole * rule.one(modifiers.ctrl);
        }
    });
    if wheel.taken {
        ctx.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
    }
    ctx.data_mut(|d| d.insert_temp(key, wheel));
    steps
}

/// The arrow of a field a button is held on.
#[derive(Clone, Copy, Debug)]
struct Held {
    /// The pass it was kept in.
    pass: u64,
    up: bool,
    /// When it steps again; `None` where the theme states no times.
    next: Option<f64>,
    /// The pointer has left it: it steps no more, or not until it is back
    /// ([`Steps::rests_off_the_arrow`]).
    left: bool,
    /// It has stepped the number.
    stepped: bool,
    /// How often it has gone since the press, by which GTK's steps grow.
    made: u32,
}

/// What the arrows of a field ask for in a pass.
#[derive(Clone, Copy, Debug, Default)]
struct Asked {
    steps: f64,
    /// What the middle and the secondary button ask for ([`Steps::of_other_buttons`]).
    other: Amount,
    /// One of them is pressed or let go: the field has the focus.
    touched: bool,
    /// One that stepped is let go, at which egui drops the selection with the focus.
    stepped: bool,
}

/// The steps the held arrow of the field `id` asks for by time, from what it was in the last
/// pass (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K243): the first `ui_timings`' delay
/// after the press and the next each an interval later, one a pass however late it comes. Over
/// the other arrow it steps that way at once and begins again; off both it stops. Under WinUI's
/// model it rests off its own arrow, and begins again with the delay as the pointer is back.
fn repeated(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    held: &mut Held,
    over: Option<bool>,
    rule: Steps,
) -> f64 {
    let Some((delay, interval, next)) = times(r).zip(held.next).map(|((d, i), n)| (d, i, n)) else {
        return 0.0;
    };
    let now = ui.input(|i| i.time);
    if rule.rests_off_the_arrow() {
        let left = over != Some(held.up);
        if held.left && !left {
            held.next = Some(now + delay);
        }
        let back = std::mem::replace(&mut held.left, left);
        if left || back {
            return 0.0;
        }
    }
    let mut steps = 0.0;
    match over {
        _ if held.left => return 0.0,
        None => {
            held.left = true;
            return 0.0;
        }
        Some(up) if up != held.up => {
            held.up = up;
            held.next = Some(now + delay);
            held.made = 1;
            steps = 1.0;
        }
        Some(_) if now >= next => {
            let on_time = next + interval;
            held.next = Some(if on_time > now {
                on_time
            } else {
                now + interval
            });
            steps = rule.of_held_arrow(held.made);
            held.made = held.made.saturating_add(1);
        }
        Some(_) => {}
    }
    if held.up { steps } else { -steps }
}

/// The seconds from a press to the first repeat and from one to the next, where both are stated.
fn times(r: &ResolvedTheme) -> Option<(f64, f64)> {
    let seconds = |ms: u32| std::time::Duration::from_millis(ms.into()).as_secs_f64();
    let delay = r.timings.spin_repeat_delay_ms?;
    Some((seconds(delay), seconds(r.timings.spin_repeat_interval_ms?)))
}

/// The id of the arrow of the field `field`, the one `up` or the one down.
fn arrow_id(field: egui::Id, up: bool) -> egui::Id {
    field.with(if up { "up" } else { "down" })
}

/// Takes from the field `field` the drag of a press on one of its arrows. An arrow senses clicks
/// alone, so that the field under it stays hovered (kde-more.md K194), and egui then gives the field
/// the drag: the press would focus it under every model, and a move after it select its text. Asked
/// once the field's frame is chosen, which a press in this pass leaves hovered, and before egui's
/// `TextEdit` is added; nothing for a field with no arrows.
pub(crate) fn spare_field(ctx: &egui::Context, field: egui::Id) {
    let pressed = [true, false].into_iter().any(|up| {
        ctx.read_response(arrow_id(field, up))
            .is_some_and(|arrow| arrow.is_pointer_button_down_on())
    });
    if pressed {
        ctx.stop_dragging();
    }
}

/// The two arrows of the field `id`, its box first, in `column`, the one up first, each with
/// whether the number stands at its end of the range, and what a press in this pass or the held
/// one asks for, each [`Steps::one`].
fn arrows(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    field: egui::Id,
    (field_box, column): (egui::Rect, egui::Rect),
    (highest, lowest): (bool, bool),
    rule: Steps,
) -> Asked {
    let [up, down] = buttons::places(r, column);
    let halves = [(up, 1.0, highest), (down, -1.0, lowest)];
    let arrow = Arrow::of(r, &r.input.step_arrow(WidgetState::NONE));
    let (pressed, down, pointer, now, ctrl) = ui.input(|i| {
        let p = &i.pointer;
        (
            p.primary_pressed(),
            p.primary_down(),
            p.latest_pos(),
            i.time,
            i.modifiers.ctrl,
        )
    });
    let halves = halves.map(|(half, step, at)| {
        let id = arrow_id(field, step > 0.0);
        let response = ui
            .interact(half, id, egui::Sense::CLICK)
            .on_hover_cursor(egui::CursorIcon::Default);
        (response, step, at)
    });
    let key = field.with("native_theme_egui_widgets::spin_box::held");
    let pass = ui.ctx().cumulative_pass_nr();
    let held: Option<Held> = ui.data(|d| d.get_temp(key));
    let mut held = held
        .filter(|held| still_shown(ui.ctx(), held.pass))
        .map(|held| Held { pass, ..held });
    let mut asked = Asked {
        // egui takes the focus from the field at the release, which clicks the arrow
        touched: held.is_some() && ui.is_enabled(),
        ..Asked::default()
    };
    if !down || !ui.is_enabled() {
        asked.stepped = ui.is_enabled() && held.is_some_and(|held| held.stepped);
        held = None;
    } else if let Some(held) = &mut held {
        let over = halves
            .iter()
            .find(|(response, ..)| pointer.is_some_and(|at| response.rect.contains(at)))
            .map(|(_, step, _)| *step > 0.0);
        asked.steps = repeated(ui, r, held, over, rule);
        let at = if held.up { highest } else { lowest };
        held.stepped |= asked.steps != 0.0 && !at;
    }
    for (response, step, at) in &halves {
        // pressed and let go in one pass, it is down in none
        let tapped = !down && response.clicked();
        if pressed && ui.is_enabled() && (tapped || response.is_pointer_button_down_on()) {
            asked = Asked {
                steps: *step,
                touched: true,
                ..Asked::default()
            };
            held = (!tapped).then(|| Held {
                pass,
                up: *step > 0.0,
                next: times(r).map(|(delay, _)| now + delay),
                left: false,
                stepped: !at,
                made: 1,
            });
        }
        let let_go = response.middle_clicked() || response.secondary_clicked();
        if rule.arrow_keeps_focus() && ui.is_enabled() {
            // any button's press or release (E148)
            asked.touched |= let_go || response.is_pointer_button_down_on();
        }
        let Some([at_press, at_release]) = rule.of_other_buttons().filter(|_| ui.is_enabled())
        else {
            continue;
        };
        let middle = ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Middle))
            && (response.is_pointer_button_down_on() || response.middle_clicked());
        let mut other = Amount::default();
        if middle {
            other = other + at_press;
        }
        if response.secondary_clicked() {
            other = other + at_release;
        }
        if !at && other != Amount::default() {
            asked.other = other.towards(*step);
        }
        // the release, which clicks the arrow, takes the field's focus and its selection
        asked.touched |= middle || let_go;
        asked.stepped |= let_go;
    }
    ui.data_mut(|d| match held {
        Some(held) => {
            d.insert_temp(key, held);
        }
        None => d.remove::<Held>(key),
    });
    let held = held.filter(|held| !held.left);
    for (response, step, at) in halves {
        let (id, half) = (response.id, response.rect);
        let up = step > 0.0;
        let state = if at || !ui.is_enabled() {
            if step * asked.steps > 0.0 {
                asked.steps = 0.0;
            }
            WidgetState::DISABLED
        } else {
            let mut state = WidgetState::NONE;
            let down = held.filter(|held| held.up == up);
            let over = pointer.is_some_and(|pos| half.contains(pos));
            if response.hovered() || down.is_some() && over {
                state |= WidgetState::HOVER;
            }
            if let Some(held) = down {
                state |= WidgetState::PRESSED;
                if let Some(next) = held.next {
                    let wait = std::time::Duration::try_from_secs_f64(next - now);
                    ui.ctx().request_repaint_after(wait.unwrap_or_default());
                }
            }
            state
        };
        let own = ui.visuals().widgets.inactive.fg_stroke;
        let look = |q: WidgetState| r.input.step_arrow(q);
        let color = crate::marks::color(ui.ctx(), id, r, state, look, own.color);
        if buttons::in_a_row(r) {
            buttons::paint(ui, r, (id, half, field_box), state, (up, color));
            continue;
        }
        let turn = if up { std::f32::consts::PI } else { 0.0 };
        let stroke = egui::Stroke::new(own.width, color);
        ui.painter().add(arrow.shape(ui.ctx(), half, turn, stroke));
    }
    asked.steps *= rule.one(ctrl);
    asked
}

/// The colours the theme gives the box of a disabled button of its own, its fill's and its
/// line's ([`buttons::own_disabled`]).
pub(crate) fn own_disabled_button(r: &ResolvedTheme) -> [Option<egui::Color32>; 2] {
    buttons::own_disabled(r)
}

/// A [`Note::Unmapped`] where `input.step_arrow` states a fade the arrows do not draw, and where
/// `input.step_button` states a fill egui cannot paint.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    buttons::noted(r, unmapped);
    let arrow = r.input.step_arrow(WidgetState::NONE);
    crate::marks::noted_fades(r, &arrow, "input.step_arrow(NONE).fades", unmapped);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number is looked for in a text's beginning alone that can hold one. Were it the whole
    /// text, each length of a long pasted one would be tried.
    #[test]
    fn a_texts_number_part_ends_at_the_first_other_character() {
        for (text, decimal, want) in [
            ("427x9", '.', "427"),
            ("lorem ipsum 7", '.', ""),
            ("1,234", '.', "1"),
            ("1.5", ',', "1.5"),
            ("1.5", '\'', "1.5"),
            ("-1,5e3 mm", ',', "-1,5e3"),
            ("42", '.', "42"),
            ("7\u{a0}8", '.', "7"),
        ] {
            assert_eq!(number_part(text, decimal), want, "{text:?}, {decimal:?}");
        }
    }

    /// Under a parser of the application's the whole text is its to read, its beginnings from
    /// the longest on. Were the text cut at the `x`, `0x1f` would be 0.
    #[test]
    fn a_parser_reads_every_beginning() {
        let hex = |text: &str| {
            let digits = text.strip_prefix("0x")?;
            u32::from_str_radix(digits, 16).ok().map(f64::from)
        };
        let mut value = 0.0;
        let spin = SpinBox::new(&mut value, 0.0..=100.0).parse(hex);
        assert_eq!(spin.begun("0x1f mm"), Some(31.0));
    }
}
