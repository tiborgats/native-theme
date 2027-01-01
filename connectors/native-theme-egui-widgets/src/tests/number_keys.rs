//! The keys, the arrows, the wheel and Escape of a number field under each `input.interaction`
//! (K243; GN-23, GN-83.21, GN-84.11, GN-84.12; F2I-1.7; windows.md E62 to E66), and of a text
//! field at Escape, Home and End.

use super::*;

use native_theme_egui::egui::{Event, Key, Modifiers};
use native_theme_egui::native_theme::InputInteraction;

use crate::line_field::LineField;

const GTK: &str = "[widgets.input]\ninteraction = \"gtk_entry\"\nwheel_steps = true\n";
const APPKIT: &str = "[widgets.input]\ninteraction = \"ns_text_field\"\n";
const WINUI: &str = "[widgets.input]\ninteraction = \"win_ui_text_box\"\n";

mod gtk;
mod no_value;

/// A spin box driven pass by pass: of 0 to 100 at 50, its step 1, unless a test sets them.
struct Number {
    ctx: egui::Context,
    value: f64,
    /// Of a spin box that may have no value, its value in place of `value`.
    optional: Option<Option<f64>>,
    out: egui::FullOutput,
    low: f64,
    top: f64,
    step: f64,
    large: Option<f64>,
    decimals: usize,
    /// Its decimal and its group separator.
    separators: (char, char),
    id: egui::Id,
    field: egui::Rect,
    time: f64,
}

impl Number {
    fn of(theme: &NtTheme) -> Self {
        let mut number = Self {
            ctx: installed_still(theme),
            value: 50.0,
            optional: None,
            out: egui::FullOutput::default(),
            low: 0.0,
            top: 100.0,
            step: 1.0,
            large: None,
            decimals: 0,
            separators: ('.', ','),
            id: egui::Id::NULL,
            field: egui::Rect::NOTHING,
            time: 10.0,
        };
        number.pass(Vec::new());
        number.pass(Vec::new());
        number
    }

    /// One pass with `events`, two seconds after the one before.
    fn pass(&mut self, events: Vec<Event>) {
        self.pass_after(2.0, events);
    }

    /// One pass with `events`, `seconds` after the one before.
    fn pass_after(&mut self, seconds: f64, events: Vec<Event>) {
        self.time += seconds;
        let input = egui::RawInput {
            events,
            ..at(self.time)
        };
        let (range, step, large) = (self.low..=self.top, self.step, self.large);
        let (decimals, (point, group)) = (self.decimals, self.separators);
        let (value, optional) = (&mut self.value, &mut self.optional);
        let (out, response) = response(&self.ctx, input, |ui| {
            let range = range.clone();
            let spin = match optional {
                Some(value) => SpinBox::optional(value, range),
                None => SpinBox::new(value, range),
            };
            let spin = spin.step(step).width(140.0).decimals(decimals);
            let spin = spin.decimal_separator(point).group_separator(group);
            ui.add(match large {
                Some(large) => spin.large_step(large),
                None => spin,
            })
        });
        self.out = out;
        self.id = response.id;
        self.field = response.rect;
    }

    fn focus(&mut self) {
        self.ctx.memory_mut(|m| m.request_focus(self.id));
        self.pass(Vec::new());
    }

    fn focused(&self) -> bool {
        self.ctx.memory(|m| m.has_focus(self.id))
    }

    /// How many characters the field has selected.
    fn selected(&self) -> usize {
        egui::text_edit::TextEditState::load(&self.ctx, self.id)
            .and_then(|state| state.cursor.char_range())
            .map(|range| range.as_sorted_char_range())
            .map_or(0, |range| range.end.0 - range.start.0)
    }

    /// The middle of its arrow up.
    fn up(&self) -> Result<egui::Pos2, &'static str> {
        let up = self.ctx.read_response(self.id.with("up"));
        Ok(up.ok_or("no arrow")?.rect.center())
    }
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn released(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn button(pos: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// The wheel turned up by `lines`.
fn wheel(lines: f32, modifiers: Modifiers) -> Event {
    Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, lines),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers,
    }
}

/// The theme of each model, and what it states.
fn themes() -> [(&'static str, NtTheme, Option<InputInteraction>); 5] {
    [
        (
            "KDE",
            NtTheme::preset(Preset::KdeBreeze),
            Some(InputInteraction::QLineEdit),
        ),
        (
            "GNOME",
            patched_theme(Preset::Adwaita, GTK),
            Some(InputInteraction::GtkEntry),
        ),
        (
            "macOS",
            patched_theme(Preset::MacosTahoe, APPKIT),
            Some(InputInteraction::NsTextField),
        ),
        (
            "Windows",
            patched_theme(Preset::Windows11, WINUI),
            Some(InputInteraction::WinUiTextBox),
        ),
        ("none", NtTheme::preset(Preset::Ios13), None),
    ]
}

/// Each key's steps under each model; no number where no row measured it. Under one model for all
/// of them the GNOME column's tens, or its zeros with Ctrl, would be another's.
#[test]
fn each_key_steps_as_its_model_measured() {
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let alt = Modifiers::ALT;
    let rows = [
        // key, modifiers, KDE, GNOME, macOS (none measured: egui's own), Windows, none stated
        (Key::ArrowUp, none, [1.0, 1.0, 1.0, 1.0, 1.0].map(Some)),
        (
            Key::ArrowDown,
            none,
            [-1.0, -1.0, -1.0, -1.0, -1.0].map(Some),
        ),
        (Key::PageUp, none, [10.0, 10.0, 0.0, 10.0, 0.0].map(Some)),
        (
            Key::PageDown,
            none,
            [-10.0, -10.0, 0.0, -10.0, 0.0].map(Some),
        ),
        (Key::ArrowUp, ctrl, [10.0, 0.0, 0.0, 1.0, 0.0].map(Some)),
        (Key::ArrowDown, ctrl, [-10.0, 0.0, 0.0, -1.0, 0.0].map(Some)),
        // GNOME's to the range's ends (GN-89.28)
        (
            Key::PageUp,
            ctrl,
            [None, Some(50.0), None, Some(10.0), None],
        ),
        (
            Key::PageDown,
            ctrl,
            [None, Some(-50.0), None, Some(-10.0), None],
        ),
        (Key::ArrowUp, shift, [None, Some(0.0), None, None, None]),
        (Key::PageUp, shift, [None, Some(0.0), None, None, None]),
        (Key::ArrowUp, alt, [None, Some(0.0), None, None, None]),
        (Key::PageUp, alt, [None, Some(0.0), None, None, None]),
        (Key::Home, none, [0.0, 0.0, 0.0, 0.0, 0.0].map(Some)),
        (Key::End, none, [0.0, 0.0, 0.0, 0.0, 0.0].map(Some)),
    ];
    for (at, (name, theme, stated)) in themes().into_iter().enumerate() {
        assert_eq!(light(&theme).input.interaction, stated, "{name}");
        let mut number = Number::of(&theme);
        for (pressed, modifiers, steps) in &rows {
            let Some(step) = steps[at] else {
                continue;
            };
            number.value = 50.0;
            number.focus();
            number.pass(vec![key(*pressed, *modifiers)]);
            assert_eq!(
                number.value - 50.0,
                step,
                "{name}: {pressed:?} with {modifiers:?}"
            );
        }
    }
}

/// A page is ten steps under KDE's and GNOME's models, and under WinUI's an amount of its own, 10
/// where the application gives none (E62).
#[test]
fn a_page_is_ten_steps_or_an_amount_of_its_own() {
    for ((name, theme, _), pages) in themes().into_iter().zip([
        [20.0, 20.0],
        [20.0, 20.0],
        [0.0, 0.0],
        [10.0, 25.0],
        [0.0, 0.0],
    ]) {
        for (large, page) in [None, Some(25.0)].into_iter().zip(pages) {
            let mut number = Number::of(&theme);
            number.step = 2.0;
            number.large = large;
            number.focus();
            number.pass(vec![key(Key::PageUp, Modifiers::NONE)]);
            assert_eq!(number.value - 50.0, page, "{name}: {large:?}");
        }
    }
}

/// A key and an arrow held go by steps that grow under GNOME's model: 580 after 85 steps of the
/// key (GN-84.12), 622 after 91 of the arrow (GN-84.11); under WinUI's each step is one.
#[test]
fn a_held_step_grows_under_gtk_alone() -> TestResult {
    const TIMES: &str = "[timings]\nspin_repeat_delay_ms = 500\nspin_repeat_interval_ms = 50\n";
    for (preset, model, by_key, by_arrow) in [
        (Preset::Adwaita, GTK, 580.0, 622.0),
        (Preset::Windows11, WINUI, 85.0, 91.0),
    ] {
        let theme = patched_theme(preset, &format!("{TIMES}{model}"));
        let mut number = Number::of(&theme);
        (number.value, number.top) = (0.0, 1e6);
        number.focus();
        for _ in 0..85 {
            number.pass_after(0.03, vec![key(Key::ArrowUp, Modifiers::NONE)]);
        }
        assert_eq!(number.value, by_key, "{model}: the key");

        // pressed again, it begins with one
        number.value = 0.0;
        let again = vec![released(Key::ArrowUp), key(Key::ArrowUp, Modifiers::NONE)];
        number.pass(again);
        assert_eq!(number.value, 1.0, "{model}: the key again");

        number.value = 0.0;
        let up = number.up()?;
        number.pass(vec![Event::PointerMoved(up)]);
        number.pass(vec![button(up, true)]);
        number.pass_after(0.501, Vec::new());
        for _ in 0..89 {
            number.pass_after(0.051, Vec::new());
        }
        assert_eq!(number.value, by_arrow, "{model}: the arrow");
    }
    Ok(())
}

/// A press on the arrow up steps once; under KDE's and GNOME's models it gives the field the
/// focus, held at the release too, and under KDE's selects the number. Under the others egui's
/// own stands: none is measured.
#[test]
fn a_press_on_an_arrow_gives_the_focus_by_the_model() -> TestResult {
    let want = [
        (true, true),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    for ((name, theme, _), (focus, selects)) in themes().into_iter().zip(want) {
        let mut number = Number::of(&theme);
        let pos = number.up()?;
        number.pass(vec![Event::PointerMoved(pos)]);
        number.pass(vec![button(pos, true)]);
        assert_eq!(number.value, 51.0, "{name}");
        number.pass(vec![button(pos, false)]);
        number.pass(Vec::new());
        assert_eq!(number.value, 51.0, "{name}: released");
        let shown = (number.focused(), number.selected() > 0);
        assert_eq!(shown, (focus, selects), "{name}: the focus, a selection");
        if !focus {
            // held and moved over the number
            let text = number.field.left_center() + egui::vec2(4.0, 0.0);
            number.pass(vec![button(pos, true)]);
            number.pass(vec![Event::PointerMoved(text)]);
            number.pass(Vec::new());
            let shown = (number.focused(), number.selected());
            assert_eq!(shown, (false, 0), "{name}: moved off the arrow");
        }
    }
    Ok(())
}

/// Under WinUI's model a press on an arrow leaves the focus in the field that has it, the typed
/// text read before the step, the caret at the end, and a disabled arrow's leaves it too. Under
/// a theme that states no interaction egui takes it at the release, as it would under WinUI's
/// without its rule.
#[test]
fn a_press_on_a_win_ui_arrow_keeps_the_focus() -> TestResult {
    for (theme, keeps) in [
        (patched_theme(Preset::Windows11, WINUI), true),
        (NtTheme::preset(Preset::Ios13), false),
    ] {
        let mut number = Number::of(&theme);
        number.focus();
        let pos = number.up()?;
        number.pass(vec![Event::PointerMoved(pos)]);
        if keeps {
            number.pass(vec![Event::Text("7".to_owned())]);
        }
        for (pressed, value) in [(0, if keeps { 8.0 } else { 51.0 }), (1, 100.0)] {
            if pressed == 1 {
                number.value = 100.0;
                number.focus();
            }
            number.pass(vec![button(pos, true)]);
            number.pass_after(0.05, vec![button(pos, false)]);
            number.pass(Vec::new());
            assert_eq!(number.value, value, "{keeps}: press {pressed}");
            assert_eq!(number.focused(), keeps, "{keeps}: press {pressed}");
        }
        if keeps {
            number.value = 50.0;
            number.pass(Vec::new());
            number.pass(vec![button(pos, true)]);
            number.pass_after(0.05, vec![button(pos, false)]);
            assert_eq!(number.selected(), 0, "nothing selected after a step");
        }
    }
    Ok(())
}

/// E148: the secondary and the middle button on a WinUI arrow step nothing, and neither takes the
/// focus from the field that has it nor gives it to one that has not. Were they left to egui, the
/// field would have it no more after the release.
#[test]
fn the_other_buttons_on_a_win_ui_arrow_leave_the_focus() -> TestResult {
    use egui::PointerButton::{Middle, Secondary};
    for other in [Secondary, Middle] {
        for focused in [true, false] {
            let case = format!("{other:?}, focused {focused}");
            let mut number = Number::of(&patched_theme(Preset::Windows11, WINUI));
            if focused {
                number.focus();
            }
            let pos = number.up()?;
            number.pass(vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                number.pass_after(
                    0.05,
                    vec![Event::PointerButton {
                        pos,
                        button: other,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
                number.pass_after(0.05, Vec::new());
                assert_eq!(number.focused(), focused, "{case}: pressed {pressed}");
            }
            assert_eq!(number.value, 50.0, "{case}");
        }
    }
    Ok(())
}

/// Under WinUI's model a held arrow takes no step while the pointer is off it, and goes on once it
/// is back (E65), where it would stop for good by the rule of the others.
#[test]
fn a_held_win_ui_arrow_rests_off_the_arrow() -> TestResult {
    const TIMES: &str = "[timings]\nspin_repeat_delay_ms = 500\nspin_repeat_interval_ms = 33\n";
    for (preset, model, back) in [
        (Preset::Windows11, WINUI, 53.0),
        (Preset::Adwaita, GTK, 52.0),
    ] {
        let mut number = Number::of(&patched_theme(preset, &format!("{TIMES}{model}")));
        let up = number.up()?;
        let off = number.field.left_center() + egui::vec2(20.0, 0.0);
        number.pass(vec![Event::PointerMoved(up)]);
        number.pass(vec![button(up, true)]);
        number.pass_after(0.501, Vec::new());
        assert_eq!(number.value, 52.0, "{model}: held");
        number.pass_after(0.01, vec![Event::PointerMoved(off)]);
        number.pass(Vec::new());
        assert_eq!(number.value, 52.0, "{model}: off the arrow");
        number.pass_after(0.01, vec![Event::PointerMoved(up)]);
        assert_eq!(number.value, 52.0, "{model}: back on it");
        number.pass_after(0.501, Vec::new());
        assert_eq!(number.value, back, "{model}: back on it for a while");
    }
    Ok(())
}

/// A notch of the wheel with Ctrl or Shift held is one step under GNOME's model, as without
/// (GN-83.21), and ten with Ctrl under KDE's.
#[test]
fn a_notch_with_a_modifier_steps_by_the_model() {
    for ((name, theme, _), ten) in themes().into_iter().zip([10.0, 1.0]) {
        let mut number = Number::of(&theme);
        let over = number.field.left_center() + egui::vec2(20.0, 0.0);
        number.pass(vec![Event::PointerMoved(over)]);
        for (modifiers, step) in [
            (Modifiers::NONE, 1.0),
            (Modifiers::CTRL, ten),
            (Modifiers::SHIFT, 1.0),
        ] {
            number.value = 50.0;
            number.pass(vec![wheel(1.0, modifiers)]);
            number.pass(Vec::new());
            assert_eq!(number.value - 50.0, step, "{name}: {modifiers:?}");
        }
    }
}

/// Under WinUI's model an event of the wheel is a step whatever its size, and only with the focus
/// (E66), no `wheel_steps` stated.
#[test]
fn each_event_of_the_wheel_steps_a_focused_win_ui_box() {
    let theme = patched_theme(Preset::Windows11, WINUI);
    let mut number = Number::of(&theme);
    let over = number.field.left_center() + egui::vec2(20.0, 0.0);
    number.pass(vec![Event::PointerMoved(over)]);
    number.pass(vec![wheel(1.0, Modifiers::NONE)]);
    assert_eq!(number.value, 50.0, "without the focus");
    number.focus();
    for (lines, value) in [(0.2, 51.0), (3.0, 52.0), (-3.0, 51.0)] {
        number.pass(vec![wheel(lines, Modifiers::NONE)]);
        assert_eq!(number.value, value, "{lines} lines");
    }
}

/// How a test ends the typing in WinUI's box.
#[derive(Clone, Copy, Debug)]
enum By {
    Key(Key),
    Release(Key),
    /// The focus leaves it.
    Leaving,
}

/// WinUI's box reads what was typed at a step, at Enter's release and as the focus leaves, not
/// before; Escape's release drops it; both keys leave the focus; a number past the range is its
/// end, and one that is none the value (E62, E64). After a step nothing is selected (E63). That
/// an empty text is the value too is `SpinBox::new`'s, which holds a number always.
#[test]
fn a_win_ui_box_reads_typed_text_when_it_is_done() {
    let theme = patched_theme(Preset::Windows11, WINUI);
    for (typed, by, value) in [
        (Some("7"), By::Key(Key::ArrowUp), 8.0),
        (Some("x"), By::Key(Key::ArrowUp), 51.0),
        (Some("7"), By::Key(Key::Enter), 50.0),
        (Some("7"), By::Release(Key::Enter), 7.0),
        (Some("250"), By::Release(Key::Enter), 100.0),
        (Some("x"), By::Release(Key::Enter), 50.0),
        (None, By::Release(Key::Enter), 50.0),
        (Some("7"), By::Release(Key::Escape), 50.0),
        (Some("7"), By::Leaving, 7.0),
        (Some("x"), By::Leaving, 50.0),
    ] {
        let case = format!("{typed:?}, {by:?}");
        let mut number = Number::of(&theme);
        number.focus();
        // the whole text is selected, so that what is typed replaces it
        number.pass(vec![match typed {
            Some(text) => Event::Text(text.to_owned()),
            None => key(Key::Backspace, Modifiers::NONE),
        }]);
        assert_eq!(number.value, 50.0, "{case}: typed");
        match by {
            By::Key(pressed) => number.pass(vec![key(pressed, Modifiers::NONE)]),
            By::Release(pressed) => {
                number.pass(vec![key(pressed, Modifiers::NONE)]);
                number.pass(vec![released(pressed)]);
            }
            By::Leaving => {
                number.ctx.memory_mut(|m| m.surrender_focus(number.id));
                number.pass(Vec::new());
            }
        }
        assert_eq!(number.value, value, "{case}");
        if matches!(by, By::Leaving) {
            continue;
        }
        assert!(number.focused(), "{case}: the focus");
        if matches!(by, By::Key(Key::ArrowUp)) {
            assert_eq!(number.selected(), 0, "{case}: nothing selected");
        }
        if matches!(by, By::Release(Key::Escape)) {
            number.pass(vec![released(Key::Enter)]);
            assert_eq!(number.value, 50.0, "{case}: the text is the value's");
        }
    }
}

/// The focus by a key or by a click selects the whole text under WinUI's model (E64), by Tab
/// alone under GTK's (GN-89.29), and under a theme that states none neither does.
#[test]
fn the_focus_selects_a_number_fields_text_by_the_model() {
    for (theme, by_tab, all) in [
        (patched_theme(Preset::Windows11, WINUI), true, true),
        (patched_theme(Preset::Adwaita, GTK), true, false),
        (NtTheme::preset(Preset::Ios13), false, false),
    ] {
        let mut number = Number::of(&theme);
        number.pass(vec![key(Key::Tab, Modifiers::NONE)]);
        number.pass(Vec::new());
        assert!(number.focused(), "{by_tab}, {all}: by Tab");
        assert_eq!(number.selected() == 2, by_tab, "{by_tab}, {all}: by Tab");

        let mut number = Number::of(&theme);
        let on = number.field.left_center() + egui::vec2(20.0, 0.0);
        number.pass(vec![Event::PointerMoved(on)]);
        number.pass_after(0.05, vec![button(on, true)]);
        number.pass_after(0.05, vec![button(on, false)]);
        number.pass_after(0.05, Vec::new());
        assert!(number.focused(), "{all}: by a click");
        assert_eq!(number.selected() == 2, all, "{all}: by a click");
    }
}

/// Escape leaves the focus in a number field and in a text field where the model says so (K264,
/// GN-23, F2I-1.7; E64 for WinUI's number box, which takes the key); WinUI's text box has no rule
/// that was read (E67), and egui's stands there.
#[test]
fn escape_leaves_the_focus_by_the_model() {
    let want = [
        (true, true),
        (true, true),
        (true, true),
        (true, false),
        (false, false),
    ];
    for ((name, theme, _), (number_keeps, text_keeps)) in themes().into_iter().zip(want) {
        let mut number = Number::of(&theme);
        number.focus();
        number.pass(vec![key(Key::Escape, Modifiers::NONE)]);
        number.pass(Vec::new());
        assert_eq!(number.focused(), number_keeps, "{name}: a number field");

        let ctx = installed_still(&theme);
        let mut text = "abc".to_owned();
        let mut field = |events: Vec<Event>, focus: bool| {
            let input = egui::RawInput { events, ..idle() };
            let (_, response) = response(&ctx, input, |ui| ui.add(LineField::new(&mut text)));
            if focus {
                response.request_focus();
            }
            response.has_focus()
        };
        let _ = field(Vec::new(), true);
        assert!(field(Vec::new(), false), "{name}: a text field focused");
        let _ = field(vec![key(Key::Escape, Modifiers::NONE)], false);
        let kept = field(Vec::new(), false);
        assert_eq!(kept, text_keeps, "{name}: a text field");
    }
}

/// Home and End leave the caret of AppKit's text field where it is (F2I-1.1), Up and Down take it
/// to the start and the end (F2I-1.5); under a theme that states none Home and End move it.
#[test]
fn the_caret_of_an_app_kit_field() {
    let app_kit = patched_theme(Preset::MacosTahoe, APPKIT);
    for (name, theme, ends) in [
        ("macOS", app_kit, [1, 1, 0, 3]),
        ("none", NtTheme::preset(Preset::Ios13), [0, 3, 0, 3]),
    ] {
        let ctx = installed_still(&theme);
        let id = egui::Id::unique("a field");
        let mut text = "abc".to_owned();
        let mut field = |events: Vec<Event>| {
            let input = egui::RawInput { events, ..idle() };
            let _ = response(&ctx, input, |ui| ui.add(LineField::new(&mut text).id(id)));
        };
        field(Vec::new());
        ctx.memory_mut(|m| m.request_focus(id));
        field(Vec::new());
        for (pressed, end) in [Key::Home, Key::End, Key::ArrowUp, Key::ArrowDown]
            .into_iter()
            .zip(ends)
        {
            let mut state = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
            let one = egui::text::CCursorRange::one(egui::text::CCursor::new(1));
            state.cursor.set_char_range(Some(one));
            state.store(&ctx, id);
            field(vec![key(pressed, Modifiers::NONE)]);
            let caret = egui::text_edit::TextEditState::load(&ctx, id)
                .and_then(|state| state.cursor.char_range())
                .map(|range| range.primary.index.0);
            assert_eq!(caret, Some(end), "{name}: {pressed:?}");
        }
    }
}
