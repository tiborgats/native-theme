//! A dialog as wide as its content that is measured again while it is open (kde-more.md K189):
//! what is drawn, typed and pressed meanwhile.

use std::cell::{Cell, RefCell};

use super::motion::{enter, press};
use super::*;

use crate::dialog::{Dialog, buttons};

/// A dialog whose text, title, window and rows change, with a field, a slider and two buttons.
struct Busy {
    ctx: egui::Context,
    ms: Cell<f64>,
    window: Cell<egui::Vec2>,
    label: RefCell<String>,
    title: RefCell<String>,
    rows: Cell<usize>,
    field: RefCell<String>,
    level: Cell<f32>,
    clicks: Cell<u32>,
    /// The field's id and the button's.
    ids: Cell<Option<(egui::Id, egui::Id)>>,
    slider: Cell<egui::Rect>,
}

impl Busy {
    fn new() -> Self {
        let busy = Self {
            ctx: installed(&NtTheme::preset(Preset::KdeBreeze)),
            ms: Cell::new(0.0),
            window: Cell::new(egui::vec2(800.0, 600.0)),
            label: RefCell::new("9 %".to_owned()),
            title: RefCell::new("Copying".to_owned()),
            rows: Cell::new(0),
            field: RefCell::default(),
            level: Cell::new(0.5),
            clicks: Cell::new(0),
            ids: Cell::new(None),
            slider: Cell::new(egui::Rect::NOTHING),
        };
        for _ in 0..30 {
            let _ = busy.frame(vec![]);
        }
        busy
    }

    /// One frame; the panel's place, as the dialog answers it.
    fn frame(&self, events: Vec<egui::Event>) -> (egui::FullOutput, Option<egui::Rect>) {
        self.ms.set(self.ms.get() + 16.0);
        let input = egui::RawInput {
            time: Some(10.0 + self.ms.get() / 1000.0),
            screen_rect: Some(self.screen()),
            events,
            focused: true,
            ..Default::default()
        };
        let mut panel = None;
        let out = pass(&self.ctx, input, |ui| {
            let dialog = Dialog::new(egui::Id::unique("busy")).title(self.title.borrow().as_str());
            let shown = dialog.on_close(|| {}).show(
                ui.ctx(),
                |ui| self.body(ui),
                |ui| buttons(ui, "Yes", "No"),
            );
            panel = shown.map(|shown| shown.response.rect);
        });
        (out, panel)
    }

    fn body(&self, ui: &mut egui::Ui) {
        ui.label(self.label.borrow().as_str());
        let mut field = self.field.borrow_mut();
        let field = ui.add(egui::TextEdit::singleline(&mut *field).desired_width(40.0));
        let mut level = self.level.get();
        let slider = egui::Slider::new(&mut level, 0.0..=1.0).show_value(false);
        self.slider.set(ui.add(slider).rect);
        self.level.set(level);
        let button = ui.add(Button::new("Go"));
        if button.clicked() {
            self.clicks.set(self.clicks.get() + 1);
        }
        self.ids.set(Some((field.id, button.id)));
        for row in 0..self.rows.get() {
            ui.label(format!("Row {row}"));
        }
    }

    fn screen(&self) -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, self.window.get())
    }

    /// Changes the width of the body, of the title or of the window.
    fn change(&self, what: usize, n: usize) {
        let wide = "wide ".repeat(8 + 4 * (n % 3));
        match what {
            0 => *self.label.borrow_mut() = wide,
            1 => *self.title.borrow_mut() = wide,
            _ => {
                let width = 150.0 + 20.0 * (n % 3) as f32;
                self.window.set(egui::vec2(width, 600.0));
            }
        }
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(|m| m.focused())
    }
}

fn space(pressed: bool) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

/// The panel and the scrim are drawn in every frame, the panel where the dialog says, while the
/// text changes its width, in each frame or in one of four, with the bar of a body that scrolls
/// and without.
#[test]
fn a_dialog_that_changes_its_width_is_drawn_in_every_frame() -> TestResult {
    let texts = [
        "9 %",
        "10 %",
        "a hundred and one of a hundred and ten files are done",
    ];
    for rows in [0, 100] {
        let busy = Busy::new();
        busy.rows.set(rows);
        for _ in 0..4 {
            let _ = busy.frame(vec![]);
        }
        let mut widths = std::collections::BTreeSet::new();
        for n in 0..40_usize {
            let at = if n < 20 { n } else { n / 4 };
            *busy.label.borrow_mut() = texts[at % texts.len()].to_owned();
            let (out, panel) = busy.frame(vec![]);
            let panel = panel.ok_or("no dialog")?;
            let drawn = rects(&out);
            let case = format!("{rows} rows, frame {n}");
            let whole = |r: &&egui::epaint::RectShape| r.rect == panel && r.fill.a() == 255;
            assert!(drawn.iter().any(|r| whole(&r)), "{case}: the panel");
            let scrim = |r: &&egui::epaint::RectShape| {
                r.rect == busy.screen() && r.fill.a() > 0 && r.fill.a() < 255
            };
            assert!(drawn.iter().any(|r| scrim(&r)), "{case}: the scrim");
            widths.insert(panel.width() as i32);
        }
        assert!(widths.len() > 1, "{rows} rows: it followed, {widths:?}");
    }
    Ok(())
}

/// The button under a resting pointer has its hover look in every frame while the text changes
/// the dialog's width in each, and so does the close button; with one pass a frame too.
#[test]
fn a_hovered_button_stays_hovered_while_the_dialog_changes_its_width() -> TestResult {
    let texts = [
        "a hundred of a hundred and ten files.",
        "a hundred of a hundred and ten files...",
    ];
    for passes in [1, 2] {
        for name in ["No", "Close"] {
            let busy = Busy::new();
            busy.ctx.options_mut(|o| {
                o.max_passes =
                    std::num::NonZeroUsize::new(passes).unwrap_or(std::num::NonZeroUsize::MIN)
            });
            *busy.label.borrow_mut() = texts[0].to_owned();
            for _ in 0..4 {
                let _ = busy.frame(vec![]);
            }
            let button = |busy: &Busy| -> Result<egui::Id, Box<dyn std::error::Error>> {
                let (out, _) = busy.frame(vec![]);
                let update = out.platform_output.accesskit_update.ok_or("no nodes")?;
                let named = |node: &egui::accesskit::Node| node.label() == Some(name);
                let found = update.nodes.iter().find(|(_, node)| named(node));
                let (id, _) = found.ok_or("no such button")?;
                let ids = busy.ctx.viewport(|v| {
                    let all = v.prev_pass.widgets.layers().flat_map(|(_, all)| all);
                    let same = all.filter(|w| w.id.accesskit_id() == *id);
                    same.map(|w| w.id).collect::<Vec<_>>()
                });
                Ok(*ids.first().ok_or("no widget")?)
            };
            let id = button(&busy)?;
            let at = busy.ctx.read_response(id).ok_or("no answer")?.rect.center();
            for _ in 0..4 {
                let _ = busy.frame(enter(at));
            }
            let mut widths = std::collections::BTreeSet::new();
            for n in 0..20 {
                *busy.label.borrow_mut() = texts[n % 2].to_owned();
                let (_, panel) = busy.frame(vec![]);
                widths.insert(panel.ok_or("no dialog")?.width() as i32);
                let answer = busy.ctx.read_response(id).ok_or("no answer")?;
                assert!(answer.hovered(), "{name}, {passes} passes, frame {n}");
            }
            assert!(widths.len() > 1, "it followed, {widths:?}");
        }
    }
    Ok(())
}

/// What goes with the dialog's width does not widen it frame by frame, a text the program
/// breaks is no reason to, and one the window broke has its line once there is room.
#[test]
fn the_dialog_settles_whatever_is_in_it() -> TestResult {
    let long = "words that go on ".repeat(12);
    type Body<'a> = &'a dyn Fn(&mut egui::Ui, &str);
    let bodies: [(&str, Body<'_>); 6] = [
        ("a separator", &|ui, text| {
            ui.separator();
            ui.label(text);
        }),
        ("a button after a field", &|ui, text| {
            ui.horizontal(|ui| {
                let mut field = String::new();
                ui.add(egui::TextEdit::singleline(&mut field).desired_width(f32::INFINITY));
                let _ = ui.button("Browse");
            });
            ui.label(text);
        }),
        ("its own width", &|ui, text| {
            ui.set_max_width(200.0);
            ui.label(text);
        }),
        ("a frame", &|ui, text| {
            egui::Frame::NONE
                .inner_margin(9)
                .show(ui, |ui| ui.label(text));
        }),
        ("from the far end", &|ui, text| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.label(text)
            });
        }),
        ("centred", &|ui, text| {
            ui.vertical_centered(|ui| ui.label(text));
        }),
    ];
    for (case, body) in bodies {
        let busy = Busy::new();
        let show = |text: &str, width: f32| {
            busy.window.set(egui::vec2(width, 600.0));
            busy.ms.set(busy.ms.get() + 16.0);
            let input = egui::RawInput {
                time: Some(10.0 + busy.ms.get() / 1000.0),
                screen_rect: Some(busy.screen()),
                ..Default::default()
            };
            let mut panel = None;
            let _ = pass(&busy.ctx, input, |ui| {
                let shown = Dialog::new(egui::Id::unique("settles")).show(
                    ui.ctx(),
                    |ui| body(ui, text),
                    |ui| buttons(ui, "Yes", "No"),
                );
                panel = shown.map(|shown| shown.response.rect.width());
            });
            panel
        };
        let mut widths = Vec::new();
        for (text, width) in [
            ("short", 800.0),
            (long.as_str(), 800.0),
            (long.as_str(), 400.0),
            (long.as_str(), 2000.0),
            ("short", 2000.0),
        ] {
            let mut last = vec![];
            for n in 0..24 {
                let wide = show(text, width).ok_or("no dialog")?;
                if n >= 8 {
                    last.push(wide);
                }
            }
            let what = format!("{case}, {} letters, window {width}", text.len());
            assert!(
                last.windows(2).all(|two| two[0] == two[1]),
                "{what}: {last:?}"
            );
            widths.push(*last.first().ok_or("no frame")?);
        }
        let [short, _, narrow, wide, again] = widths[..] else {
            return Err("five widths".into());
        };
        assert!(narrow <= 384.0, "{case}: {narrow} in a window of 400");
        if case == "its own width" {
            assert!(wide <= short.max(200.0 + 18.0), "{case}: {wide}");
        } else {
            assert!(wide > 1100.0, "{case}: {wide}, the text on one line");
        }
        if ["its own width", "a frame"].contains(&case) {
            assert_eq!(again, short, "{case}: as narrow again");
        }
    }
    Ok(())
}

/// Measured again, the dialog keeps the focus of the field in it and the letter typed in that
/// frame, and a button held by Space is clicked as it is let go.
#[test]
fn measuring_again_keeps_the_focus_and_the_keys() -> TestResult {
    for what in 0..3 {
        let busy = Busy::new();
        let (field, button) = busy.ids.get().ok_or("not laid out")?;
        busy.ctx.memory_mut(|m| m.request_focus(field));
        let _ = busy.frame(vec![]);
        let mut expected = String::new();
        for n in 0..6 {
            busy.change(what, n);
            for letter in ["a", "b", "c"] {
                expected.push_str(letter);
                let _ = busy.frame(vec![egui::Event::Text(letter.to_owned())]);
                assert_eq!(busy.focused(), Some(field), "{what}, change {n}");
            }
        }
        assert_eq!(*busy.field.borrow(), expected, "change of {what}");

        busy.ctx.memory_mut(|m| m.request_focus(button));
        let _ = busy.frame(vec![]);
        let _ = busy.frame(space(true));
        busy.change(what, 1);
        for _ in 0..3 {
            let _ = busy.frame(vec![]);
        }
        busy.change(what, 2);
        let _ = busy.frame(space(false));
        let _ = busy.frame(vec![]);
        assert_eq!(busy.focused(), Some(button), "{what}");
        assert_eq!(busy.clicks.get(), 1, "{what}: held by Space");
    }
    Ok(())
}

/// The close button is the same widget in the pass that measures: it keeps the focus.
#[test]
fn the_close_button_keeps_the_focus_while_measured() -> TestResult {
    let busy = Busy::new();
    let (out, _) = busy.frame(vec![]);
    let update = out.platform_output.accesskit_update.ok_or("no nodes")?;
    let close = update
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("Close"))
        .map(|(id, _)| *id)
        .ok_or("no close button")?;
    let focus = egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Focus,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: close,
        data: None,
    };
    let _ = busy.frame(vec![egui::Event::AccessKitActionRequest(focus)]);
    for n in 0..6 {
        busy.change(n % 2, n);
        let _ = busy.frame(vec![]);
        let focused = busy.focused().map(|id| id.accesskit_id());
        assert_eq!(focused, Some(close), "{n}");
    }
    Ok(())
}

/// The dialog keeps its width while a button of the pointer is down, as a slider reads the
/// pointer against its place, and is measured once it is let go.
#[test]
fn the_dialog_is_not_measured_while_the_pointer_is_down() -> TestResult {
    let busy = Busy::new();
    let before = busy.frame(vec![]).1.ok_or("no dialog")?;
    let at = busy.slider.get().center();
    let _ = busy.frame(enter(at));
    let _ = busy.frame(press(at, true));
    let _ = busy.frame(vec![]);
    let level = busy.level.get();
    busy.change(0, 2);
    busy.change(1, 1);
    for _ in 0..4 {
        let now = busy.frame(vec![]).1.ok_or("no dialog")?;
        assert_eq!(now.width(), before.width(), "held");
        assert_eq!(busy.level.get(), level, "the slider stays");
    }
    let _ = busy.frame(press(at, false));
    assert_eq!(busy.level.get(), level, "let go");
    for _ in 0..3 {
        let _ = busy.frame(vec![]);
    }
    let after = busy.frame(vec![]).1.ok_or("no dialog")?;
    assert!(after.width() > before.width(), "{after:?}");
    assert_eq!(busy.level.get(), level);
    Ok(())
}
