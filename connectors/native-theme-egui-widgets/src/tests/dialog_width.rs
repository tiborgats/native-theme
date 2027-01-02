//! A dialog as wide as its content that is measured again while it is open (kde-more.md K189):
//! what is drawn, typed and pressed meanwhile.

use std::cell::{Cell, RefCell};

use super::motion::{enter, press};
use super::*;

use crate::dialog::{Dialog, buttons};

/// A dialog whose text, title, window and rows change, with a field, a slider and two buttons;
/// its key is the text and the title.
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
            let dialog = Dialog::new(egui::Id::unique("busy"))
                .title(self.title.borrow().as_str())
                .width_key((self.label.borrow().as_str(), self.title.borrow().as_str()));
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

/// Where the window has no room for the buttons beside each other they stand in a row each, every
/// label whole in the window, at the footer's end, the buttons' gap between the rows' boxes, each
/// frame inside its box by `button.body`'s margin (K261), and both answer; with room they share a
/// row again. kde-breeze, whose buttons never stack (K833), is patched to stack them
/// (`dialog.button_row_stacks` true), as is a theme that states it so; one stated `false`
/// keeps them in one row (`buttons_never_stack_where_the_theme_says_so`).
#[test]
fn buttons_without_room_stand_in_a_row_each() -> TestResult {
    use crate::dialog::Choice;
    use native_theme_egui::native_theme::{Direction, WidgetState};
    const NAMES: [&str; 2] = ["Keep every change", "Throw them all away"];
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.dialog]\nbutton_row_stacks = true\n",
    );
    let r = light(&theme);
    let margin = r.button.body(WidgetState::NONE).margin;
    let gap = r.dialog.button_gap + margin.bottom + margin.top;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let (time, answer) = (Cell::new(0.0), Cell::new(None));
        let frame = |width: f32, events: Vec<egui::Event>| {
            time.set(time.get() + 0.5);
            let window = egui::vec2(width, 600.0);
            let input = egui::RawInput {
                time: Some(time.get()),
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, window)),
                events,
                focused: true,
                ..Default::default()
            };
            pass(&ctx, input, |ui| {
                // a body as wide as leaves each button's share past its own width (K1070)
                let _ = Dialog::new(egui::Id::unique("narrow")).title("T").show(
                    ui.ctx(),
                    |ui| ui.set_min_width(ui.available_width().min(500.0)),
                    |ui| {
                        let chosen = buttons(ui, NAMES[0], NAMES[1]);
                        answer.set(answer.get().or(chosen));
                    },
                );
            })
        };
        let places = |out: &egui::FullOutput| -> Result<[egui::Rect; 2], String> {
            let [a, b] = NAMES.map(|name| {
                let text = painted_text(out, name)?;
                let whole = !text.galley.elided && text.galley.rows.len() == 1;
                whole
                    .then_some(text.galley.rect.translate(text.pos.to_vec2()))
                    .ok_or(format!("{name} is cut or wraps"))
            });
            Ok([a?, b?])
        };
        let settled = |width: f32| {
            for _ in 0..4 {
                let _ = frame(width, vec![]);
            }
            frame(width, vec![])
        };
        for width in [800.0, 200.0, 800.0, 200.0] {
            let out = settled(width);
            let at = places(&out).map_err(|e| format!("{direction:?}, {width}: {e}"))?;
            let beside = at[0].y_range() == at[1].y_range();
            assert_eq!(beside, width > 500.0, "{direction:?}, {width}: {at:?}");
            for rect in at {
                let inside = rect.left() >= 0.0 && rect.right() <= width;
                assert!(inside, "{direction:?}, {width}: {rect:?}");
            }
            if beside {
                continue;
            }
            let nodes = &out.platform_output.accesskit_update;
            let nodes = &nodes.as_ref().ok_or("no nodes")?.nodes;
            let mut sides: Vec<f32> = nodes
                .iter()
                .filter(|(_, node)| NAMES.iter().any(|name| node.label() == Some(name)))
                .filter_map(|(_, node)| node.bounds())
                .flat_map(|bounds| [bounds.y0 as f32, bounds.y1 as f32])
                .collect();
            sides.sort_by(f32::total_cmp);
            let between = sides.get(2).zip(sides.get(1)).map(|(low, high)| low - high);
            let between = between.ok_or("no buttons")?;
            assert!((between - gap).abs() < 0.5, "{direction:?}: {between}");
            let ends = match direction {
                Direction::Rtl => at.map(|rect| rect.left()),
                _ => at.map(|rect| rect.right()),
            };
            assert!((ends[0] - ends[1]).abs() < 1.0, "{direction:?}: {at:?}");
            for (rect, choice) in at.into_iter().zip([Choice::Accept, Choice::Reject]) {
                answer.set(None);
                let _ = frame(width, enter(rect.center()));
                let _ = frame(width, press(rect.center(), true));
                let _ = frame(width, press(rect.center(), false));
                assert_eq!(answer.get(), Some(choice), "{direction:?}");
            }
        }
    }
    Ok(())
}

/// A label wider than the window keeps the buttons in a row each, pass after pass: the row is
/// measured unwrapped, though a label wraps where the buttons are stacked.
#[test]
fn a_label_wider_than_the_window_keeps_the_buttons_stacked() -> TestResult {
    const NAMES: [&str; 2] = ["Wwwwwwwwwwwwww Wwwwwwwwwwwwww", "No"];
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        let ctx = installed(&NtTheme::preset(preset));
        let time = Cell::new(0.0);
        let frame = |width: f32| {
            time.set(time.get() + 0.5);
            let input = egui::RawInput {
                time: Some(time.get()),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 600.0),
                )),
                focused: true,
                ..Default::default()
            };
            pass(&ctx, input, |ui| {
                let _ = Dialog::new(egui::Id::unique("long")).title("T").show(
                    ui.ctx(),
                    |ui| ui.label("x"),
                    |ui| buttons(ui, NAMES[0], NAMES[1]),
                );
            })
        };
        let beside = |out: &egui::FullOutput| -> Result<bool, String> {
            let nodes = &out.platform_output.accesskit_update;
            let nodes = &nodes.as_ref().ok_or("no nodes")?.nodes;
            let [a, b] = NAMES.map(|name| {
                nodes
                    .iter()
                    .find(|(_, node)| node.label() == Some(name))
                    .and_then(|(_, node)| node.bounds())
                    .map(|bounds| (bounds.y0, bounds.y1))
                    .ok_or(format!("no button {name:?}"))
            });
            let (a, b) = (a?, b?);
            Ok(a.0 < b.1 && b.0 < a.1)
        };
        for width in (16..64).map(|n| n as f32 * 10.0) {
            for _ in 0..6 {
                let _ = frame(width);
            }
            let seen = (0..6)
                .map(|_| beside(&frame(width)))
                .collect::<Result<Vec<_>, _>>()?;
            let steady = seen.iter().all(|b| *b == seen[0]);
            assert!(steady, "{preset:?}, {width}: {seen:?}");
        }
    }
    Ok(())
}

/// kde-breeze's dialog buttons never stack (K833, `dialog.button_row_stacks` false): in a
/// window without room for them beside each other they still share one row, pass after pass.
#[test]
fn buttons_never_stack_where_the_theme_says_so() -> TestResult {
    const NAMES: [&str; 2] = ["Keep every change", "Throw them all away"];
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&theme).dialog.button_row_stacks,
        Some(false),
        "the premise"
    );
    let ctx = installed(&theme);
    let time = Cell::new(0.0);
    let frame = |width: f32| {
        time.set(time.get() + 0.5);
        let input = egui::RawInput {
            time: Some(time.get()),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 600.0),
            )),
            focused: true,
            ..Default::default()
        };
        pass(&ctx, input, |ui| {
            let _ = Dialog::new(egui::Id::unique("never")).title("T").show(
                ui.ctx(),
                |ui| ui.label("x"),
                |ui| buttons(ui, NAMES[0], NAMES[1]),
            );
        })
    };
    for width in [800.0, 200.0] {
        for _ in 0..4 {
            let _ = frame(width);
        }
        let out = frame(width);
        let nodes = &out.platform_output.accesskit_update;
        let nodes = &nodes.as_ref().ok_or("no nodes")?.nodes;
        let [a, b] = NAMES.map(|name| {
            nodes
                .iter()
                .find(|(_, node)| node.label() == Some(name))
                .and_then(|(_, node)| node.bounds())
                .map(|bounds| (bounds.y0, bounds.y1))
                .ok_or(format!("no button {name:?} at {width}"))
        });
        let (a, b) = (a?, b?);
        assert!(
            a.0 < b.1 && b.0 < a.1,
            "{width}: {a:?} and {b:?} in a row each"
        );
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
/// pointer against its place, whatever changes; in the frame it is let go it grows for what
/// stands out, the title, and in the next it is measured.
#[test]
fn the_dialog_is_not_measured_while_the_pointer_is_down() -> TestResult {
    let busy = Busy::new();
    let width = |events| -> Result<(usize, f32), &'static str> {
        let (out, panel) = busy.frame(events);
        let passes = out.platform_output.num_completed_passes;
        Ok((passes, panel.ok_or("no dialog")?.width()))
    };
    let (_, before) = width(vec![])?;
    let at = busy.slider.get().center();
    let _ = busy.frame(enter(at));
    let _ = busy.frame(press(at, true));
    let _ = busy.frame(vec![]);
    let level = busy.level.get();
    busy.change(0, 2);
    busy.change(1, 0);
    busy.window.set(egui::vec2(801.0, 600.0));
    for n in 0..4 {
        assert_eq!(width(vec![])?, (1, before), "held, {n}");
        assert_eq!(busy.level.get(), level, "the slider stays");
    }
    let (passes, grown) = width(press(at, false))?;
    assert!(passes == 2 && grown > before, "{passes}, {grown}");
    assert_eq!(busy.level.get(), level, "let go");
    let (passes, measured) = width(vec![])?;
    assert!(passes == 2 && measured > grown, "{passes}, {measured}");
    assert_eq!(width(vec![])?, (1, measured));
    assert_eq!(busy.level.get(), level);
    Ok(())
}
