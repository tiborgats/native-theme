//! The keys, the arrows, the wheel and Escape of a number field under each `input.interaction`
//! (K243; GN-23, GN-83.21; F2I-1.7), and of a text field at Escape.

use super::*;

use native_theme_egui::egui::{Event, Key, Modifiers};
use native_theme_egui::native_theme::InputInteraction;

use crate::line_field::LineField;

const GTK: &str = "[widgets.input]\ninteraction = \"gtk_entry\"\nwheel_steps = true\n";
const APPKIT: &str = "[widgets.input]\ninteraction = \"ns_text_field\"\n";

/// A spin box of 0 to 100 driven pass by pass.
struct Number {
    ctx: egui::Context,
    value: f64,
    id: egui::Id,
    field: egui::Rect,
    time: f64,
}

impl Number {
    fn of(theme: &NtTheme) -> Self {
        let mut number = Self {
            ctx: installed_still(theme),
            value: 50.0,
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
        self.time += 2.0;
        let input = egui::RawInput {
            events,
            ..at(self.time)
        };
        let value = &mut self.value;
        let (_, response) = response(&self.ctx, input, |ui| {
            ui.add(SpinBox::new(value, 0.0..=100.0).width(140.0))
        });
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

/// The theme of each model, and what it states.
fn themes() -> [(&'static str, NtTheme, Option<InputInteraction>); 4] {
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
        ("none", NtTheme::preset(Preset::Adwaita), None),
    ]
}

/// Each key's steps under each model; no number where no row measured it. Under one model for all
/// of them the GNOME column's tens, or its zeros with Ctrl, would be another's.
#[test]
fn each_key_steps_as_its_model_measured() {
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let rows = [
        // key, modifiers, KDE, GNOME, macOS (none measured: egui's own), none stated
        (Key::ArrowUp, none, [1.0, 1.0, 1.0, 1.0].map(Some)),
        (Key::ArrowDown, none, [-1.0, -1.0, -1.0, -1.0].map(Some)),
        (Key::PageUp, none, [10.0, 10.0, 0.0, 0.0].map(Some)),
        (Key::PageDown, none, [-10.0, -10.0, 0.0, 0.0].map(Some)),
        (Key::ArrowUp, ctrl, [10.0, 0.0, 0.0, 0.0].map(Some)),
        (Key::ArrowDown, ctrl, [-10.0, 0.0, 0.0, 0.0].map(Some)),
        (Key::PageUp, ctrl, [None, Some(0.0), None, None]),
        (Key::PageDown, ctrl, [None, Some(0.0), None, None]),
        (Key::ArrowUp, shift, [None, Some(0.0), None, None]),
        (Key::PageUp, shift, [None, Some(0.0), None, None]),
        (Key::Home, none, [0.0, 0.0, 0.0, 0.0].map(Some)),
        (Key::End, none, [0.0, 0.0, 0.0, 0.0].map(Some)),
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

/// A press on the arrow up steps once; under KDE's and GNOME's models it gives the field the
/// focus, held at the release too, and under KDE's selects the number.
#[test]
fn a_press_on_an_arrow_gives_the_focus_by_the_model() -> TestResult {
    let want = [(true, true), (true, false), (false, false), (false, false)];
    for ((name, theme, _), (focus, selects)) in themes().into_iter().zip(want) {
        let mut number = Number::of(&theme);
        let up = number.ctx.read_response(number.id.with("up"));
        let pos = up.ok_or("no arrow")?.rect.center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        number.pass(vec![Event::PointerMoved(pos)]);
        number.pass(vec![button(true)]);
        assert_eq!(number.value, 51.0, "{name}");
        number.pass(vec![button(false)]);
        number.pass(Vec::new());
        assert_eq!(number.value, 51.0, "{name}: released");
        let shown = (number.focused(), number.selected() > 0);
        assert_eq!(shown, (focus, selects), "{name}: the focus, a selection");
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
            number.pass(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, 1.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers,
            }]);
            number.pass(Vec::new());
            assert_eq!(number.value - 50.0, step, "{name}: {modifiers:?}");
        }
    }
}

/// Escape leaves the number field's focus where its model says so (GN-23 for GTK's spin button),
/// and a text field's under Qt's and AppKit's alone: an entry's is not measured on GNOME.
#[test]
fn escape_leaves_the_focus_by_the_model() {
    let want = [(true, true), (true, false), (true, true), (false, false)];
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
