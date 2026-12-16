//! The date picker in a [`Dialog`] with a default button: the keys and the presses its calendar
//! and what opens over it take are theirs alone, and the calendar lies over the dialog.

use std::cell::{Cell, RefCell};

use super::*;

use egui::accesskit::{Action, ActionRequest, NodeId, TreeId};
use jiff::civil::{Date, date};

use crate::date_picker::DatePickerButton;
use crate::dialog::{Choice, Dialog, buttons};

const TODAY: Date = date(2026, 12, 15);

/// A dialog holding the picker, driven pass by pass, and what became of it.
struct Form {
    ctx: egui::Context,
    date: Cell<Date>,
    opener: Cell<egui::Rect>,
    closed: Cell<u32>,
    choices: RefCell<Vec<Choice>>,
    out: RefCell<egui::FullOutput>,
}

impl Form {
    fn new() -> Self {
        Self::under(Preset::KdeBreeze)
    }

    fn under(preset: Preset) -> Self {
        let form = Self {
            ctx: installed_still(&NtTheme::preset(preset)),
            date: Cell::new(TODAY),
            opener: Cell::new(egui::Rect::NOTHING),
            closed: Cell::new(0),
            choices: RefCell::default(),
            out: RefCell::default(),
        };
        form.rest();
        form
    }

    fn step(&self, input: egui::RawInput) {
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0));
        let input = egui::RawInput {
            screen_rect: Some(window),
            ..input
        };
        let out = pass(&self.ctx, input, |ui| {
            let dialog = Dialog::new(egui::Id::unique("form"))
                .title("Form")
                .default_button(Choice::Accept)
                .on_close(|| self.closed.set(self.closed.get() + 1));
            let _ = dialog.show(
                ui.ctx(),
                |ui| {
                    let mut date = self.date.get();
                    let shown = ui.add(DatePickerButton::new(&mut date).today(TODAY));
                    self.date.set(date);
                    self.opener.set(shown.rect);
                },
                |ui| self.choices.borrow_mut().extend(buttons(ui, "Yes", "No")),
            );
        });
        self.out.replace(out);
    }

    fn rest(&self) {
        (0..5).for_each(|_| self.step(idle()));
    }

    fn click(&self, at: egui::Pos2) {
        self.step(egui::RawInput {
            events: vec![egui::Event::PointerMoved(at)],
            ..idle()
        });
        self.step(pointer(at, true));
        self.step(pointer(at, false));
        self.rest();
    }

    fn press(&self, key: egui::Key) {
        self.step(pressed(key));
        self.rest();
    }

    /// The node named `name`, the last there is: one of the calendar's before the dialog's.
    fn named(&self, name: &str) -> Option<(NodeId, egui::Pos2)> {
        let out = self.out.borrow();
        let update = out.platform_output.accesskit_update.as_ref()?;
        update
            .nodes
            .iter()
            .filter(|(_, node)| node.label() == Some(name))
            .filter_map(|(id, node)| {
                let b = node.bounds()?;
                let at = egui::pos2((b.x0 + b.x1) as f32, (b.y0 + b.y1) as f32) * 0.5;
                Some((*id, at))
            })
            .next_back()
    }

    fn click_named(&self, name: &str) -> TestResult {
        let (_, at) = self.named(name).ok_or(format!("no {name:?}"))?;
        self.click(at);
        Ok(())
    }

    fn is_open(&self) -> bool {
        self.named("Next month").is_some()
    }

    fn open(&self) {
        self.click(self.opener.get().center());
        assert!(self.is_open(), "the calendar opens");
    }
}

#[test]
fn escape_closes_one_thing_at_a_time() -> TestResult {
    let form = Form::new();
    form.open();
    for (opener, inside) in [
        ("December", "June"),
        ("2026", "Select a year"),
        ("Select a week: Week 51", "Week 2"),
    ] {
        let before = form.named(inside).is_some();
        form.click_named(opener)?;
        assert!(form.named(inside).is_some(), "{opener} opens");
        form.press(egui::Key::Escape);
        assert!(!before && form.named(inside).is_none(), "{opener} closes");
        assert!(form.is_open(), "not the calendar with {opener}");
        assert_eq!(form.closed.get(), 0, "nor the dialog");
    }
    form.press(egui::Key::Escape);
    assert!(!form.is_open());
    assert_eq!(form.closed.get(), 0, "the calendar alone");
    form.press(egui::Key::Escape);
    assert_eq!(form.closed.get(), 1, "now the dialog");
    Ok(())
}

#[test]
fn a_press_outside_closes_the_calendar_and_not_the_dialog() {
    let outside = egui::pos2(5.0, 5.0);
    let form = Form::new();
    form.open();
    form.click(outside);
    assert!(!form.is_open());
    assert_eq!(form.closed.get(), 0);
    form.click(outside);
    assert_eq!(form.closed.get(), 1);
}

/// Enter on a widget of the calendar that lets it pass on, the weeks' closed drop-down and a tool
/// button (which takes no focus on KDE), is no answer to the dialog; nor is the Enter that takes
/// a day.
#[test]
fn enter_in_the_calendar_does_not_accept_the_dialog() -> TestResult {
    for (preset, name) in [
        (Preset::KdeBreeze, "Select a week: Week 51"),
        (Preset::Adwaita, "Next month"),
    ] {
        let form = Form::under(preset);
        form.open();
        let (widget, _) = form.named(name).ok_or(format!("no {name}"))?;
        form.step(egui::RawInput {
            events: vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Focus,
                target_tree: TreeId::ROOT,
                target_node: widget,
                data: None,
            })],
            ..idle()
        });
        let focused = form.ctx.memory(|m| m.focused()).map(|id| id.accesskit_id());
        assert_eq!(focused, Some(widget), "the case, {name}");
        form.press(egui::Key::Enter);
        assert!(form.is_open(), "{name}");
        assert_eq!(*form.choices.borrow(), [], "{name}");
    }

    let form = Form::new();
    form.open();
    form.press(egui::Key::ArrowRight);
    form.press(egui::Key::Enter);
    assert!(!form.is_open());
    assert_eq!(form.date.get(), date(2026, 12, 16));
    assert_eq!(*form.choices.borrow(), []);
    Ok(())
}

/// The calendar is painted over the dialog and takes the presses on itself, opened again after a
/// press on the dialog, which egui lifts to the top, too.
#[test]
fn the_calendar_lies_over_the_dialog() -> TestResult {
    let form = Form::new();
    for day in [date(2026, 12, 16), date(2026, 12, 17)] {
        form.open();
        let texts: Vec<String> = flat(&form.out.borrow().shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        let at = |words: &str| texts.iter().position(|text| text == words);
        let calendar = at("December").ok_or("no month")?;
        for words in ["Form", "Yes", "No"] {
            let dialog = at(words).ok_or(format!("no {words}"))?;
            assert!(dialog < calendar, "{words} in {texts:?}");
        }
        form.click_named(&day.to_string())?;
        assert_eq!(form.date.get(), day);
        assert!(!form.is_open());
        assert_eq!(form.closed.get(), 0);
        let title = painted_text(&form.out.borrow(), "Form")?.visual_bounding_rect();
        form.click(title.center());
    }
    Ok(())
}
