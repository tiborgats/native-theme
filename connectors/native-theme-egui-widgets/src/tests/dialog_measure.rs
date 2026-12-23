//! How a dialog as wide as its content finds its width while it is open (the 0.8.3 spec, E16,
//! *Size and keys*): its width, its passes and the widget under the pointer in every frame.

use std::cell::{Cell, RefCell};

use super::motion::enter;
use super::*;

use crate::dialog::{Dialog, buttons};

/// What is in the dialog.
#[derive(Clone, Debug)]
struct Content {
    title: String,
    text: String,
    /// Whether the text is one line whatever its length (`Label::extend`).
    extend: bool,
    accept: String,
    /// Whether the body has a button more, before all else.
    more: bool,
    /// How many rows the body has after all else.
    rows: usize,
    /// The body in place of the text and the buttons, given the text.
    body: Option<fn(&mut egui::Ui, &str)>,
    /// A line over the footer's buttons.
    line: String,
    /// Whether the dialog's key is this content.
    keyed: bool,
}

impl Default for Content {
    fn default() -> Self {
        Self {
            title: "Copying".to_owned(),
            text: "a hundred of a hundred and ten files".to_owned(),
            extend: false,
            accept: "Yes".to_owned(),
            more: false,
            rows: 0,
            body: None,
            line: String::new(),
            keyed: false,
        }
    }
}

/// One frame of a [`Scene`].
struct Frame {
    out: egui::FullOutput,
    panel: egui::Rect,
}

impl Frame {
    fn width(&self) -> f32 {
        self.panel.width()
    }

    fn passes(&self) -> usize {
        self.out.platform_output.num_completed_passes
    }

    /// How long egui may wait with the next frame.
    fn delay(&self) -> std::time::Duration {
        self.out.viewport_output[&egui::ViewportId::ROOT].repaint_delay
    }

    /// How many lines `text` is drawn on.
    fn lines(&self, text: &str) -> Option<usize> {
        flat(&self.out.shapes)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(drawn) if drawn.galley.text() == text => {
                    Some(drawn.galley.rows.len())
                }
                _ => None,
            })
    }

    /// How many scroll bars are there.
    fn bars(&self) -> usize {
        let update = self.out.platform_output.accesskit_update.as_ref();
        let nodes = update.into_iter().flat_map(|update| &update.nodes);
        let bar = |(_, node): &&(_, egui::accesskit::Node)| {
            node.role() == egui::accesskit::Role::ScrollBar
        };
        nodes.filter(bar).count()
    }

    /// The fills and lines drawn at `place`.
    fn looks(&self, place: egui::Rect) -> Vec<(egui::Color32, egui::Stroke)> {
        rects(&self.out)
            .iter()
            .filter(|r| place.expand(2.0).contains_rect(r.rect) && r.rect.contains(place.center()))
            .map(|r| (r.fill, r.stroke))
            .collect()
    }
}

/// An open dialog drawn frame by frame.
struct Scene {
    ctx: egui::Context,
    ms: Cell<f64>,
    window: Cell<egui::Vec2>,
    /// Pixels to a point.
    scale: Cell<f32>,
    content: RefCell<Content>,
    /// The body's button, and the one more.
    go: Cell<Option<egui::Id>>,
    more: Cell<Option<egui::Id>>,
}

impl Scene {
    /// `content` in a dialog that has come to rest.
    fn new(content: Content) -> Result<Self, &'static str> {
        Self::on(installed(&NtTheme::preset(Preset::KdeBreeze)), content).rested()
    }

    /// `content` in a dialog no frame has shown yet, 800 points of window wide.
    fn on(ctx: egui::Context, content: Content) -> Self {
        Self {
            ctx,
            ms: Cell::new(0.0),
            window: Cell::new(egui::vec2(800.0, 600.0)),
            scale: Cell::new(1.0),
            content: RefCell::new(content),
            go: Cell::new(None),
            more: Cell::new(None),
        }
    }

    /// The dialog come to rest.
    fn rested(self) -> Result<Self, &'static str> {
        for _ in 0..30 {
            let _ = self.frame(vec![])?;
        }
        Ok(self)
    }

    fn resize(&self, width: f32) {
        self.window.set(egui::vec2(width, 600.0));
    }

    /// How wide a dialog that opens with `content` is.
    fn opened(content: &Content) -> Result<f32, &'static str> {
        Ok(Self::new(content.clone())?.frame(vec![])?.width())
    }

    fn frame(&self, events: Vec<egui::Event>) -> Result<Frame, &'static str> {
        let (out, panel) = self.pass(events);
        let panel = panel.ok_or("no dialog")?;
        Ok(Frame { out, panel })
    }

    fn pass(&self, events: Vec<egui::Event>) -> (egui::FullOutput, Option<egui::Rect>) {
        self.ms.set(self.ms.get() + 16.0);
        let viewport = egui::ViewportInfo {
            native_pixels_per_point: Some(self.scale.get()),
            ..Default::default()
        };
        let input = egui::RawInput {
            viewports: std::iter::once((egui::ViewportId::ROOT, viewport)).collect(),
            time: Some(10.0 + self.ms.get() / 1000.0),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                self.window.get(),
            )),
            events,
            focused: true,
            ..Default::default()
        };
        let content = self.content.borrow();
        let mut panel = None;
        let out = pass(&self.ctx, input, |ui| {
            let mut dialog = Dialog::new(egui::Id::unique("measured")).title(&content.title);
            if content.keyed {
                dialog = dialog.width_key(format!("{content:?}"));
            }
            let shown = dialog.on_close(|| {}).show(
                ui.ctx(),
                |ui| {
                    if let Some(body) = content.body {
                        return body(ui, &content.text);
                    }
                    if content.more {
                        self.more.set(Some(ui.add(Button::new("More")).id));
                    }
                    let mut text = egui::Label::new(&content.text);
                    if content.extend {
                        text = text.extend();
                    }
                    ui.add(text);
                    self.go.set(Some(ui.add(Button::new("Go")).id));
                    for row in 0..content.rows {
                        ui.label(format!("Row {row}"));
                    }
                },
                |ui| {
                    if !content.line.is_empty() {
                        ui.label(&content.line);
                    }
                    buttons(ui, content.accept.as_str(), "No")
                },
            );
            panel = shown.map(|shown| shown.response.rect);
        });
        (out, panel)
    }

    /// The button `name` of the dialog.
    fn button(&self, name: &str) -> Result<egui::Id, &'static str> {
        let out = self.frame(vec![])?.out;
        let update = out.platform_output.accesskit_update.ok_or("no nodes")?;
        let named = |(_, node): &&(_, egui::accesskit::Node)| node.label() == Some(name);
        let (id, _) = update.nodes.iter().find(named).ok_or("no such button")?;
        self.ctx
            .viewport(|v| {
                let mut all = v.prev_pass.widgets.layers().flat_map(|(_, all)| all);
                all.find(|w| w.id.accesskit_id() == *id).map(|w| w.id)
            })
            .ok_or("no widget")
    }

    /// Where widget `id` was drawn last, and whether it was under the pointer. Between frames
    /// `Context::read_response` has the places of a discarded pass.
    fn at(&self, id: egui::Id) -> Result<(egui::Rect, bool), &'static str> {
        let place = |v: &egui::ViewportState| v.prev_pass.widgets.get(id).map(|w| w.rect);
        let place = self.ctx.viewport(place).ok_or("not drawn")?;
        let answer = self.ctx.read_response(id).ok_or("no answer")?;
        Ok((place, answer.hovered()))
    }
}

/// With [`Dialog::width_key`] a text that changes its length is measured in the frame it changes
/// in: every frame has two passes and shows the width that text opens with, and the button under
/// a resting pointer is drawn hovered in each, its fade at its end.
#[test]
fn a_changed_key_measures_in_its_frame_and_keeps_the_hover() -> TestResult {
    let texts = [
        "a hundred of a hundred and ten files.",
        "a hundred of a hundred and ten files...",
    ];
    for name in ["No", "Close", "Go"] {
        let content = |n: usize| Content {
            text: texts[n % 2].to_owned(),
            keyed: true,
            ..Content::default()
        };
        let widths = [Scene::opened(&content(0))?, Scene::opened(&content(1))?];
        assert!(widths[0] < widths[1], "{widths:?}");

        let scene = Scene::new(content(0))?;
        let id = scene.button(name)?;
        let pointer = scene.at(id)?.0.center();
        for _ in 0..30 {
            let _ = scene.frame(enter(pointer))?;
        }
        let rested = scene.frame(vec![])?;
        assert_eq!(rested.passes(), 1, "{name}: at rest");
        let (place, hovered) = scene.at(id)?;
        assert!(hovered, "{name}: at rest");
        let look = rested.looks(place);
        assert!(!look.is_empty(), "{name}: a hover look");

        for n in 1..=20 {
            scene.content.replace(content(n));
            let frame = scene.frame(vec![])?;
            let case = format!("{name}, frame {n}");
            assert_eq!(frame.passes(), 2, "{case}");
            assert_eq!(frame.width(), widths[n % 2], "{case}");
            let (place, hovered) = scene.at(id)?;
            assert!(hovered, "{case}");
            assert_eq!(frame.looks(place), look, "{case}");
        }
        let after = scene.frame(vec![])?;
        assert_eq!(after.passes(), 1, "{name}: at rest again");
    }
    Ok(())
}

/// A button the key's change adds is not hovered in its first frame, though the pointer is where
/// the measuring pass has laid it.
#[test]
fn a_widget_new_with_the_key_takes_no_hover_in_its_first_frame() -> TestResult {
    let content = Content {
        keyed: true,
        ..Content::default()
    };
    // where the body's first widget stands
    let scene = Scene::new(Content {
        more: true,
        ..content.clone()
    })?;
    let more = scene.more.get().ok_or("no button more")?;
    let pointer = scene.at(more)?.0.center();

    let scene = Scene::new(content.clone())?;
    for _ in 0..10 {
        let _ = scene.frame(enter(pointer))?;
    }
    scene.content.replace(Content {
        more: true,
        ..content
    });
    assert_eq!(scene.frame(vec![])?.passes(), 2);
    let (place, hovered) = scene.at(more)?;
    assert!(place.contains(pointer), "{place:?}, {pointer:?}");
    assert!(!hovered, "in its first frame");
    let _ = scene.frame(vec![])?;
    assert!(scene.at(more)?.1, "in the next one");
    Ok(())
}

/// What stands out of the dialog widens it in the same frame, by a second pass: no line is broken,
/// no bar shown and nothing is higher, and a button is hovered where the frame before drew it
/// under the pointer.
#[test]
fn what_stands_out_widens_the_dialog_in_its_frame() -> TestResult {
    type Grow = fn(&mut Content, &str);
    let cases: [(&str, Grow); 3] = [
        ("text", |content, more| content.text.push_str(more)),
        ("title", |content, more| {
            content.title = format!("A title wider than all else in the dialog{more}");
        }),
        ("button", |content, more| {
            content.accept = format!("Accept it, with a label wider than all else{more}");
        }),
    ];
    for (case, grow) in cases {
        for beside in [1.0, 5.0, 12.0] {
            let content = |n: usize| {
                let mut content = Content {
                    extend: true,
                    ..Content::default()
                };
                grow(&mut content, &"m".repeat(n));
                content
            };
            let scene = Scene::new(content(0))?;
            let no = scene.button("No")?;
            let pointer = scene.at(no)?.0.left_center() + egui::vec2(beside, 0.0);
            for _ in 0..30 {
                let _ = scene.frame(enter(pointer))?;
            }
            let rested = scene.frame(vec![])?;
            for n in 1..=6 {
                let case = format!("{case}, {beside} beside, frame {n}");
                let content = content(n);
                let wide = Scene::opened(&content)?;
                let before = scene.at(no)?.0;
                scene.content.replace(content.clone());
                let frame = scene.frame(vec![])?;
                assert_eq!(frame.passes(), 2, "{case}");
                assert_eq!(frame.width(), wide, "{case}");
                for text in [&content.text, &content.title, &content.accept] {
                    assert_eq!(frame.lines(text), Some(1), "{case}: {text}");
                }
                assert_eq!(frame.bars(), 0, "{case}");
                assert_eq!(frame.panel.height(), rested.panel.height(), "{case}");
                let radius = scene.ctx.global_style().interaction.interact_radius;
                let hovered = scene.at(no)?.1;
                if before.contains(pointer) {
                    assert!(hovered, "{case}: {pointer:?} in {before:?}");
                } else if !before.expand(radius).contains(pointer) {
                    assert!(!hovered, "{case}: {pointer:?} beside {before:?}");
                }
            }
            assert_eq!(scene.frame(vec![])?.passes(), 1, "{case}: at rest again");
        }
    }
    Ok(())
}

/// The pass a dialog opens in draws nothing; from the next frame on it has one width, in one
/// pass a frame, and once it has come in egui is asked for no frame.
#[test]
fn the_opening_pass_draws_nothing_and_the_next_has_the_width() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let content = Content::default();
    let scene = Scene::on(ctx, content.clone());
    let first = scene.frame(vec![])?;
    assert_eq!(first.passes(), 1);
    assert_eq!(first.lines(&content.text), None, "nothing is drawn");
    let wide = scene.frame(vec![])?;
    assert_eq!(wide.lines(&content.text), Some(1));
    for n in 2..60 {
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.width()), (1, wide.width()), "{n}");
        if n >= 40 {
            assert!(frame.delay() > std::time::Duration::ZERO, "{n}: idle");
        }
    }
    Ok(())
}

/// A text that breaks into lines in any window of these tests.
fn long() -> String {
    "words that go on ".repeat(60)
}

/// Whatever is in a dialog, it has one width in every frame after the first and draws each in one
/// pass.
#[test]
fn one_width_whatever_is_in_the_dialog() -> TestResult {
    type Body = fn(&mut egui::Ui, &str);
    let bodies: [(&str, Body); 10] = [
        ("a separator", |ui, text| {
            ui.separator();
            ui.label(text);
        }),
        ("a button after a field", |ui, text| {
            ui.horizontal(|ui| {
                let mut field = String::new();
                ui.add(egui::TextEdit::singleline(&mut field).desired_width(f32::INFINITY));
                let _ = ui.button("Browse");
            });
            ui.label(text);
        }),
        ("its own width", |ui, text| {
            ui.set_max_width(150.0);
            ui.label(text);
        }),
        ("a width of its own, or less", |ui, text| {
            ui.set_max_width(ui.available_width().min(300.0));
            ui.label(text);
        }),
        ("a frame", |ui, text| {
            egui::Frame::NONE
                .inner_margin(9)
                .show(ui, |ui| ui.label(text));
        }),
        ("from the far end", |ui, text| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.label(text)
            });
        }),
        ("centred", |ui, text| {
            ui.vertical_centered(|ui| ui.label(text));
        }),
        ("half its room", |ui, _| {
            let half = egui::vec2(0.5 * ui.available_width(), 20.0);
            let _ = ui.allocate_exact_size(half, egui::Sense::hover());
        }),
        ("wrapped rows", |ui, text| {
            ui.horizontal_wrapped(|ui| {
                for word in text.split(' ') {
                    ui.label(word);
                }
            });
        }),
        ("a bar", |ui, text| {
            ui.add(egui::ProgressBar::new(0.5));
            ui.label(text);
        }),
    ];
    for (case, body) in bodies {
        for text in ["short".to_owned(), long()] {
            for window in [300.0, 800.0] {
                let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
                let scene = Scene::on(
                    ctx,
                    Content {
                        text: text.clone(),
                        body: Some(body),
                        ..Content::default()
                    },
                );
                scene.resize(window);
                let _ = scene.frame(vec![])?;
                let wide = scene.frame(vec![])?.width();
                assert!(wide <= window - 16.0, "{case}: {wide} in {window}");
                for n in 2..30 {
                    let frame = scene.frame(vec![])?;
                    let case = format!("{case}, {} letters, {window}, {n}", text.len());
                    assert_eq!((frame.passes(), frame.width()), (1, wide), "{case}");
                }
            }
        }
    }
    Ok(())
}

/// While the window gets wider the dialog keeps its width, and is measured in the first frame the
/// window stays as it is; as it gets narrower the dialog does at once, and back again.
#[test]
fn more_room_is_measured_once_it_stands() -> TestResult {
    type Body = fn(&mut egui::Ui, &str);
    let bodies: [(&str, Option<Body>); 2] = [
        ("a text", None),
        (
            "wrapped rows",
            Some(|ui, text| {
                ui.horizontal_wrapped(|ui| {
                    for word in text.split(' ') {
                        ui.label(word);
                    }
                });
            }),
        ),
    ];
    for (case, body) in bodies {
        let content = Content {
            text: "words that go on ".repeat(5).trim_end().to_owned(),
            body,
            ..Content::default()
        };
        let wide = Scene::opened(&content)?;
        assert!(wide > 400.0 && wide < 700.0, "{case}: {wide}");

        let scene = Scene::on(installed(&NtTheme::preset(Preset::KdeBreeze)), content);
        scene.resize(300.0);
        let scene = scene.rested()?;
        let narrow = scene.frame(vec![])?.width();
        assert!(narrow <= 284.0, "{case}: {narrow}");
        for n in 1..=5 {
            scene.resize(300.0 + 100.0 * n as f32);
            let frame = scene.frame(vec![])?;
            let got = (frame.passes(), frame.width(), frame.delay().is_zero());
            assert_eq!(got, (1, narrow, true), "{case}: wider {n}");
        }
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.width()), (2, wide), "{case}: stands");
        for n in 0..5 {
            let frame = scene.frame(vec![])?;
            assert_eq!((frame.passes(), frame.width()), (1, wide), "{case}: {n}");
        }
        for window in [400.0, 800.0] {
            scene.resize(window);
            for n in 0..5 {
                let frame = scene.frame(vec![])?;
                let expected = (1, wide.min(window - 16.0));
                let case = format!("{case}: window {window}, {n}");
                assert_eq!((frame.passes(), frame.width()), expected, "{case}");
            }
        }
    }
    Ok(())
}

/// Another scale, another atlas and the other scheme are measured in the frame they come in.
#[test]
fn another_scale_or_theme_is_measured_in_its_frame() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let larger = atlas_of(&theme, |ctx| ctx.with_text_scale(1.5));
    let content = Content::default();
    let dark = |ctx: &egui::Context| ctx.set_theme(egui::Theme::Dark);
    type Change<'a> = &'a dyn Fn(&Scene);
    let changes: [(&str, Change<'_>); 3] = [
        ("scale", &|scene| scene.scale.set(1.5)),
        ("atlas", &|scene| larger.install(&scene.ctx)),
        ("scheme", &|scene| dark(&scene.ctx)),
    ];
    for (case, change) in changes {
        let opened = Scene::on(installed(&theme), content.clone());
        change(&opened);
        let wide = opened.rested()?.frame(vec![])?.width();

        let scene = Scene::new(content.clone())?;
        let before = scene.frame(vec![])?.width();
        change(&scene);
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.width()), (2, wide), "{case}");
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.width()), (1, wide), "{case}: after");
        if case == "atlas" {
            assert!(wide > before, "{wide}, {before}");
        }
    }
    Ok(())
}

/// Tab in the frame the key changes moves the focus as it does without the change, and the
/// dialog is measured a frame later.
#[test]
fn tab_comes_before_the_measure() -> TestResult {
    for keyed in [false, true] {
        let scene = Scene::new(Content {
            keyed,
            ..Content::default()
        })?;
        let close = Some(scene.button("Close")?);
        for (from, to) in [("Go", "Yes"), ("Yes", "No"), ("No", "Close")] {
            let (from, to) = (scene.button(from)?, scene.button(to)?);
            scene.ctx.memory_mut(|m| m.request_focus(from));
            let _ = scene.frame(vec![])?;
            scene.content.borrow_mut().text.push_str(" more");
            let content = scene.content.borrow().clone();
            let events = tab().events;
            let frame = scene.frame(events)?;
            assert_eq!(frame.passes(), 1, "{keyed}");
            // past the last widget egui finds the first one a pass later
            let now = (Some(to) != close).then_some(to);
            assert_eq!(scene.ctx.memory(|m| m.focused()), now, "{keyed}");
            let frame = scene.frame(vec![])?;
            assert_eq!(scene.ctx.memory(|m| m.focused()), Some(to), "{keyed}");
            if keyed {
                let wide = Scene::opened(&content)?;
                assert_eq!((frame.passes(), frame.width()), (2, wide));
            }
        }
    }
    Ok(())
}

/// With one pass a frame an open dialog is not measured: what stands out widens it a frame late,
/// and a key that changes does nothing.
#[test]
fn with_one_pass_a_frame_the_dialog_grows_late() -> TestResult {
    let content = Content {
        extend: true,
        ..Content::default()
    };
    let scene = Scene::new(content.clone())?;
    scene.ctx.options_mut(|o| {
        o.max_passes = std::num::NonZeroUsize::MIN;
    });
    let before = scene.frame(vec![])?.width();
    let longer = Content {
        text: format!("{} more", content.text),
        ..content.clone()
    };
    let wide = Scene::opened(&longer)?;
    assert!(wide > before);
    scene.content.replace(longer.clone());
    let frame = scene.frame(vec![])?;
    assert!(frame.passes() == 1 && frame.delay().is_zero());
    for n in 0..3 {
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.width()), (1, wide), "{n}");
    }

    scene.content.replace(Content {
        keyed: true,
        ..content
    });
    for n in 0..5 {
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.width()), (1, wide), "key, {n}");
    }
    assert!(scene.frame(vec![])?.delay() > std::time::Duration::ZERO);
    Ok(())
}

/// A field of infinite width with a button after it, added to an open dialog, widens it in every
/// frame up to the room, and never back.
#[test]
fn a_field_of_infinite_width_widens_up_to_the_room() -> TestResult {
    let scene = Scene::new(Content::default())?;
    let mut last = scene.frame(vec![])?.width();
    scene.content.borrow_mut().body = Some(|ui, _| {
        ui.horizontal(|ui| {
            let mut field = String::new();
            ui.add(egui::TextEdit::singleline(&mut field).desired_width(f32::INFINITY));
            let _ = ui.button("Browse");
        });
    });
    let mut frames = 0;
    while last < 784.0 {
        let frame = scene.frame(vec![])?;
        assert!(frame.width() > last, "{} after {last}", frame.width());
        assert!(frame.delay().is_zero() || frame.width() >= 784.0);
        last = frame.width();
        frames += 1;
        assert!(frames < 40, "{last}");
    }
    for _ in 0..10 {
        let frame = scene.frame(vec![])?;
        assert_eq!(frame.width(), 784.0);
    }
    assert_eq!(scene.frame(vec![])?.passes(), 1);
    Ok(())
}

/// A body that scrolls is as wide as its content and the bar from the first frame on, while egui
/// moves the bar in; rows added to an open dialog widen it by the bar at once, and what fills the
/// body never widens it.
#[test]
fn the_bar_has_its_room_in_the_first_frame() -> TestResult {
    let body: fn(&mut egui::Ui, &str) = |ui, text| {
        let filled = egui::vec2(ui.available_width(), 900.0);
        let _ = ui.allocate_exact_size(filled, egui::Sense::hover());
        ui.add(egui::Label::new(text).extend());
    };
    let scrolls = Content {
        rows: 60,
        extend: true,
        ..Content::default()
    };
    let flat = Content {
        rows: 0,
        ..scrolls.clone()
    };
    let ctx = || installed(&NtTheme::preset(Preset::KdeBreeze));
    let bar = {
        let scene = Scene::new(scrolls.clone())?;
        let style = scene.ctx.global_style();
        style.spacing.scroll.allocated_width()
    };
    assert!(bar > 0.0);
    let (narrow, wide) = (Scene::opened(&flat)?, Scene::opened(&scrolls)?);
    assert!((wide - narrow - bar).abs() <= 1.0, "{narrow}, {wide}");
    for body in [None, Some(body)] {
        let scene = Scene::on(
            ctx(),
            Content {
                body,
                ..scrolls.clone()
            },
        );
        let _ = scene.frame(vec![])?;
        let first = scene.frame(vec![])?.width();
        for n in 0..30 {
            let frame = scene.frame(vec![])?;
            assert_eq!((frame.passes(), frame.width()), (1, first), "{n}");
        }
    }
    let scene = Scene::new(flat)?;
    scene.content.replace(scrolls);
    let mut widths = Vec::new();
    for _ in 0..20 {
        widths.push(scene.frame(vec![])?.width());
    }
    widths.dedup();
    assert!(
        widths == [narrow, wide] || widths == [wide],
        "{widths:?}: {narrow} to {wide}"
    );
    Ok(())
}

/// A button row that gets wider than the panel widens it with a line over it in the footer too.
#[test]
fn a_button_row_under_a_line_widens_the_dialog() -> TestResult {
    let content = Content {
        line: "A line".to_owned(),
        ..Content::default()
    };
    let scene = Scene::new(content.clone())?;
    let before = scene.frame(vec![])?.width();
    let longer = Content {
        accept: "Accept it, with a label wider than all else".to_owned(),
        ..content
    };
    let wide = Scene::opened(&longer)?;
    assert!(wide > before, "{wide}, {before}");
    scene.content.replace(longer);
    let frame = scene.frame(vec![])?;
    assert_eq!((frame.passes(), frame.width()), (2, wide));
    assert_eq!(scene.frame(vec![])?.passes(), 1);
    Ok(())
}

/// A body scrolled to its end stays there as the dialog is measured again, and a notch of the
/// wheel in that frame counts.
#[test]
fn measuring_again_keeps_the_body_scrolled() -> TestResult {
    let content = Content {
        text: long().repeat(8),
        rows: 4,
        keyed: true,
        ..Content::default()
    };
    let scene = Scene::on(installed(&NtTheme::preset(Preset::KdeBreeze)), content);
    scene.resize(300.0);
    let scene = scene.rested()?;
    let go = scene.go.get().ok_or("no button")?;
    let wheel = |notches: f32| egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, notches),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    };
    let centre = scene.frame(vec![])?.panel.center();
    let _ = scene.frame(enter(centre))?;
    let _ = scene.frame(vec![wheel(-100_000.0)])?;
    for _ in 0..40 {
        let _ = scene.frame(vec![])?;
    }
    let end = scene.at(go)?.0.top();
    scene.content.borrow_mut().accept = "Yea".to_owned();
    let frame = scene.frame(vec![])?;
    assert_eq!((frame.passes(), frame.bars()), (2, 1));
    assert_eq!(scene.at(go)?.0.top(), end, "in the frame it is measured in");
    for n in 0..10 {
        let _ = scene.frame(vec![])?;
        assert_eq!(scene.at(go)?.0.top(), end, "{n}");
    }

    let turned = |measured: bool| -> Result<f32, &'static str> {
        let _ = scene.frame(vec![wheel(-100_000.0)])?;
        for _ in 0..40 {
            let _ = scene.frame(vec![])?;
        }
        if measured {
            scene.content.borrow_mut().accept.push('s');
        }
        assert_eq!(
            scene.frame(vec![wheel(60.0)])?.passes(),
            1 + usize::from(measured)
        );
        for _ in 0..40 {
            let _ = scene.frame(vec![])?;
        }
        Ok(scene.at(go)?.0.top())
    };
    let (plain, measured) = (turned(false)?, turned(true)?);
    assert!(plain > end, "{plain}, {end}");
    assert_eq!(measured, plain, "the notch counts");
    Ok(())
}

/// What a widget opens over the dialog stays open, as large as it was, its row under the pointer
/// hovered, while the key changes in every frame; the dialog is measured once it has closed.
#[test]
fn what_is_open_over_the_dialog_stays_as_it_is() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (ms, text) = (Cell::new(0.0), RefCell::new("a hundred".to_owned()));
    let (opener, row) = (Cell::new(egui::Rect::NOTHING), Cell::new(None));
    let step = |events: Vec<egui::Event>| -> Result<(usize, f32), &'static str> {
        ms.set(ms.get() + 16.0);
        let input = egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..at(10.0 + ms.get() / 1000.0)
        };
        let mut width = None;
        row.set(None);
        let out = pass(&ctx, input, |ui| {
            let text = text.borrow();
            let dialog = Dialog::new(egui::Id::unique("under")).width_key(text.as_str());
            let body = |ui: &mut egui::Ui| {
                ui.add(egui::Label::new(text.as_str()).extend());
                // at the left edge in a sizing pass
                ui.vertical_centered(|ui| {
                    let list = crate::combo_box::ComboBox::from_id_salt("fruit")
                        .selected_text("Apple")
                        .show_ui(ui, |ui| {
                            let pear = ui.selectable_label(false, "Pear");
                            row.set(Some((pear.rect, pear.hovered())));
                        });
                    opener.set(list.response.rect);
                });
            };
            let shown = dialog.show(ui.ctx(), body, |ui| buttons(ui, "Yes", "No"));
            width = shown.map(|shown| shown.response.rect.width());
        });
        let passes = out.platform_output.num_completed_passes;
        Ok((passes, width.ok_or("no dialog")?))
    };
    for _ in 0..30 {
        let _ = step(vec![])?;
    }
    let (_, before) = step(vec![])?;
    let field = opener.get().center();
    let _ = step(enter(field))?;
    let _ = step(super::motion::press(field, true))?;
    let _ = step(super::motion::press(field, false))?;
    for _ in 0..30 {
        let _ = step(vec![])?;
    }
    let (place, _) = row.get().ok_or("the list is open")?;
    for _ in 0..10 {
        let _ = step(enter(place.center()))?;
    }
    assert_eq!(row.get(), Some((place, true)), "at rest");
    for n in 0..20 {
        let more = if n % 2 == 0 {
            " and ten files are done"
        } else {
            ""
        };
        *text.borrow_mut() = format!("a hundred{more}");
        let (passes, width) = step(vec![])?;
        // it grows, and gets no narrower
        assert!(width > before && width < 400.0, "frame {n}: {width}");
        assert_eq!(passes, if n == 0 { 2 } else { 1 }, "frame {n}");
        let (now, hovered) = row.get().ok_or("the list is open")?;
        assert!(hovered, "frame {n}: {now:?}, {place:?}");
        assert_eq!(now.size(), place.size(), "frame {n}");
    }
    // the text, its key, is the one before the list opened
    assert_eq!(*text.borrow(), "a hundred");
    let away = egui::pos2(2.0, 2.0);
    let _ = step(super::motion::press(away, true))?;
    let _ = step(super::motion::press(away, false))?;
    for _ in 0..30 {
        let _ = step(vec![])?;
    }
    assert!(row.get().is_none(), "the list has closed");
    assert_eq!(step(vec![])?, (1, before), "measured again");
    Ok(())
}

/// Two dialogs, one over the other, each measured again in the frame the keys change in: each
/// has the width of its text, and the button of the upper one keeps its hover. One that leaves is
/// not measured: it keeps its width to the end.
#[test]
fn two_dialogs_and_one_that_leaves() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let (ms, texts) = (Cell::new(0.0), Cell::new(["", ""]));
    let (open, go) = (Cell::new(true), Cell::new(None));
    let step = |events: Vec<egui::Event>| {
        ms.set(ms.get() + 16.0);
        let input = egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..at(10.0 + ms.get() / 1000.0)
        };
        let mut widths = [None; 2];
        let out = pass(&ctx, input, |ui| {
            for (n, text) in texts.get().into_iter().enumerate() {
                let shown = Dialog::new(egui::Id::unique(("two", n)))
                    .open(n == 0 || open.get())
                    .width_key(text)
                    .show(
                        ui.ctx(),
                        |ui| {
                            ui.add(egui::Label::new(text).extend());
                            let button = ui.vertical_centered(|ui| ui.add(Button::new("Go")));
                            if n == 1 {
                                let button = button.inner;
                                go.set(Some((button.rect, button.hovered())));
                            }
                        },
                        |ui| buttons(ui, "Yes", "No"),
                    );
                widths[n] = shown.map(|shown| shown.response.rect.width());
            }
        });
        (out.platform_output.num_completed_passes, widths)
    };
    let pairs = [
        [
            "a hundred and one of two hundred files",
            "a hundred and two of them",
        ],
        [
            "a hundred and one of two hundred",
            "a hundred and two of them all",
        ],
    ];
    let mut opened = Vec::new();
    for pair in [pairs[1], pairs[0]] {
        open.set(false);
        texts.set(pair);
        for _ in 0..40 {
            let _ = step(vec![]);
        }
        open.set(true);
        for _ in 0..40 {
            let _ = step(vec![]);
        }
        opened.insert(0, step(vec![]).1);
    }
    // the lower one has been measured by its key
    assert_ne!(opened[0][0], opened[1][0]);
    assert_ne!(opened[0][1], opened[1][1]);
    let (place, _) = go.get().ok_or("no button")?;
    for _ in 0..10 {
        let _ = step(enter(place.center()));
    }
    assert_eq!(go.get(), Some((place, true)), "at rest");
    for n in 1..=20 {
        texts.set(pairs[n % 2]);
        assert_eq!(step(vec![]), (2, opened[n % 2]), "frame {n}");
        assert!(go.get().is_some_and(|(_, hovered)| hovered), "frame {n}");
    }

    open.set(false);
    texts.set([pairs[0][0], "ten"]);
    let mut left = 0;
    while let (passes, [_, Some(width)]) = step(vec![]) {
        assert_eq!((passes, Some(width)), (1, opened[0][1]), "leaving, {left}");
        left += 1;
        assert!(left < 60, "it is gone at last");
    }
    assert!(left > 2, "{left}: it leaves in some frames");
    Ok(())
}

/// From right to left the button under the pointer keeps its hover too.
#[test]
fn right_to_left_the_hover_stays_too() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl));
    let content = |n: usize| Content {
        text: ["a hundred of them all.", "a hundred of them all..."][n % 2].to_owned(),
        extend: true,
        line: "a hundred of a hundred and ten files are done".repeat(n % 2 + 1),
        keyed: true,
        ..Content::default()
    };
    for name in ["No", "Yes", "Close"] {
        let scene = Scene::on(installed_atlas(&atlas), content(0)).rested()?;
        let id = scene.button(name)?;
        let pointer = scene.at(id)?.0.center();
        for _ in 0..10 {
            let _ = scene.frame(enter(pointer))?;
        }
        for n in 1..=10 {
            let before = scene.at(id)?.0;
            scene.content.replace(content(n));
            assert_eq!(scene.frame(vec![])?.passes(), 2, "{name}, {n}");
            let hovered = scene.at(id)?.1;
            assert_eq!(hovered, before.contains(pointer), "{name}, {n}");
        }
    }
    Ok(())
}

/// From right to left a widget of the body keeps its id in the pass that measures the dialog
/// again: a field with the focus keeps it while the key changes.
#[test]
fn right_to_left_a_field_keeps_the_focus_while_measured() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    fn body(ui: &mut egui::Ui, text: &str) {
        let field = ui.add(egui::TextEdit::singleline(&mut text.to_owned()));
        if !ui.is_sizing_pass() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("the field"), field.id));
        }
    }
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&theme, |ctx| ctx.with_direction(Direction::Rtl));
    let content = |n: usize| Content {
        text: ["a hundred of them all.", "a hundred of them all..."][n % 2].to_owned(),
        body: Some(body),
        keyed: true,
        ..Content::default()
    };
    let scene = Scene::on(installed_atlas(&atlas), content(0)).rested()?;
    let field = scene
        .ctx
        .data(|d| d.get_temp::<egui::Id>(egui::Id::unique("the field")))
        .ok_or("no field")?;
    scene.ctx.memory_mut(|m| m.request_focus(field));
    let _ = scene.frame(vec![])?;
    assert_eq!(
        scene.ctx.memory(|m| m.focused()),
        Some(field),
        "the premise"
    );
    for n in 1..=4 {
        scene.content.replace(content(n));
        assert_eq!(scene.frame(vec![])?.passes(), 2, "{n}: measured");
        assert_eq!(scene.ctx.memory(|m| m.focused()), Some(field), "{n}");
    }
    Ok(())
}

/// The body scrolls sideways only where the panel is as wide as the window lets it be: no bar
/// while a wider line widens an open dialog, one from the frame on it reaches the limit, and none
/// in any frame of one that fits.
#[test]
fn the_body_scrolls_sideways_only_at_the_limit() -> TestResult {
    let line = |words: usize| Content {
        text: "word ".repeat(words),
        extend: true,
        ..Content::default()
    };
    let scene = Scene::on(installed(&NtTheme::preset(Preset::KdeBreeze)), line(1));
    let _ = scene.frame(vec![])?;
    for words in 1..60 {
        scene.content.replace(line(words));
        for n in 0..2 {
            let frame = scene.frame(vec![])?;
            let limit = frame.width() == 784.0;
            assert!(frame.width() <= 784.0, "{words}: {}", frame.width());
            // egui's bar comes in from the frame after
            let bars = frame.bars();
            assert!(bars <= usize::from(limit), "{words} words, {n}: {bars}");
            assert!(bars == 1 || n == 0 || !limit, "{words} words: none");
        }
    }
    assert_eq!(scene.frame(vec![])?.width(), 784.0, "the case");
    let opened = Scene::on(installed(&NtTheme::preset(Preset::KdeBreeze)), line(60));
    let _ = opened.frame(vec![])?;
    for n in 0..5 {
        let frame = opened.frame(vec![])?;
        let expected = (784.0, usize::from(n > 0));
        assert_eq!((frame.width(), frame.bars()), expected, "opened, {n}");
    }
    Ok(())
}

/// A line that gets longer while a button of the pointer is down moves nothing in the dialog: it
/// is as wide as before until the button is let go.
#[test]
fn a_line_that_grows_under_a_held_button_moves_nothing() -> TestResult {
    let scene = Scene::new(Content {
        extend: true,
        ..Content::default()
    })?;
    let go = scene.go.get().ok_or("no button")?;
    let (yes, no) = (scene.button("Yes")?, scene.button("No")?);
    let (place, _) = scene.at(go)?;
    let buttons = [scene.at(yes)?.0, scene.at(no)?.0];
    let before = scene.frame(vec![])?.panel;
    let _ = scene.frame(enter(place.center()))?;
    let _ = scene.frame(super::motion::press(place.center(), true))?;
    for n in 0..10 {
        scene.content.borrow_mut().text.push_str(" more");
        let frame = scene.frame(vec![])?;
        assert_eq!((frame.passes(), frame.panel), (1, before), "{n}");
        assert_eq!(scene.at(go)?.0, place, "{n}");
        let now = [scene.at(yes)?.0, scene.at(no)?.0];
        assert_eq!(now, buttons, "{n}: the footer's");
    }
    let wide = Scene::opened(&scene.content.borrow().clone())?;
    let frame = scene.frame(super::motion::press(place.center(), false))?;
    assert_eq!((frame.passes(), frame.width()), (2, wide));
    Ok(())
}

/// How far from the left edge of the place the next press finds the button `id` at its name is
/// painted.
fn inset(scene: &Scene, frame: &Frame, id: egui::Id, name: &str) -> Result<f32, &'static str> {
    let painted = painted_text(&frame.out, name).map_err(|_| "not painted")?;
    Ok(painted.pos.x - scene.at(id)?.0.left())
}

/// A widget is where it is drawn for the next press, in every frame in which the dialog grows:
/// with one pass a frame, and where the frame's second pass grows again.
#[test]
fn a_press_finds_the_buttons_where_they_are_drawn() -> TestResult {
    let scene = Scene::new(Content {
        extend: true,
        ..Content::default()
    })?;
    let (yes, no) = (scene.button("Yes")?, scene.button("No")?);
    scene.ctx.options_mut(|o| {
        o.max_passes = std::num::NonZeroUsize::MIN;
    });
    let frame = scene.frame(vec![])?;
    let rest = [
        inset(&scene, &frame, yes, "Yes")?,
        inset(&scene, &frame, no, "No")?,
    ];
    for n in 0..8 {
        scene.content.borrow_mut().text.push_str(" more");
        let frame = scene.frame(vec![])?;
        for ((id, name), rest) in [(yes, "Yes"), (no, "No")].into_iter().zip(rest) {
            let now = inset(&scene, &frame, id, name)?;
            assert!((now - rest).abs() <= 1.0, "one pass, {name}, {n}: {now}");
        }
    }

    let scene = Scene::new(Content::default())?;
    let (yes, no) = (scene.button("Yes")?, scene.button("No")?);
    scene.content.borrow_mut().body = Some(|ui, _| {
        ui.horizontal(|ui| {
            let mut field = String::new();
            ui.add(egui::TextEdit::singleline(&mut field).desired_width(f32::INFINITY));
            let _ = ui.button("Browse");
        });
    });
    for n in 0..12 {
        let frame = scene.frame(vec![])?;
        for ((id, name), rest) in [(yes, "Yes"), (no, "No")].into_iter().zip(rest) {
            let now = inset(&scene, &frame, id, name)?;
            assert!((now - rest).abs() <= 1.0, "two passes, {name}, {n}: {now}");
        }
    }
    Ok(())
}

/// A dialog at the limit that is scrolled to the right stays there as it is measured again for
/// another key, scale or theme; for a text that fits it is narrower, with nothing scrolled, and
/// the bar goes.
#[test]
fn measuring_again_keeps_the_body_scrolled_sideways() -> TestResult {
    let content = Content {
        text: "word ".repeat(60).trim_end().to_owned(),
        extend: true,
        keyed: true,
        ..Content::default()
    };
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let larger = atlas_of(&theme, |ctx| ctx.with_text_scale(1.2));
    type Change<'a> = &'a dyn Fn(&Scene);
    let changes: [(&str, Change<'_>); 3] = [
        ("key", &|scene| {
            scene.content.borrow_mut().accept = "Yea".to_owned();
        }),
        ("scale", &|scene| scene.scale.set(1.25)),
        ("atlas", &|scene| larger.install(&scene.ctx)),
    ];
    let left = |scene: &Scene, frame: &Frame| -> Result<f32, &'static str> {
        let text = scene.content.borrow().text.clone();
        let painted = painted_text(&frame.out, &text).map_err(|_| "no text")?;
        Ok(painted.pos.x - frame.panel.left())
    };
    for (case, change) in changes {
        let scene = Scene::new(content.clone())?;
        let start = left(&scene, &scene.frame(vec![])?)?;
        let at = scene.frame(vec![])?.panel.center();
        let _ = scene.frame(enter(at))?;
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(-200.0, 0.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = scene.frame(vec![wheel])?;
        for _ in 0..40 {
            let _ = scene.frame(vec![])?;
        }
        let before = left(&scene, &scene.frame(vec![])?)?;
        assert!(before < start - 50.0, "{case}: scrolled, {before}");
        change(&scene);
        for n in 0..5 {
            let frame = scene.frame(vec![])?;
            assert_eq!((frame.width(), frame.bars()), (784.0, 1), "{case}, {n}");
            let now = left(&scene, &frame)?;
            assert!((now - before).abs() <= 1.0, "{case}, {n}: {now}, {before}");
        }
        scene.content.borrow_mut().text = "short".to_owned();
        for n in 0..25 {
            let frame = scene.frame(vec![])?;
            assert!(frame.width() < 400.0, "{case}, {n}: {}", frame.width());
            // egui fades the bar out first
            assert!(frame.bars() == 0 || n < 20, "{case}, {n}: a bar");
            let now = left(&scene, &frame)?;
            assert!((now - start).abs() <= 1.0, "{case}, {n}: {now}, {start}");
        }
    }
    Ok(())
}

/// A popup the program closes lets the measure it held up be made in the next frame, which is
/// asked for.
#[test]
fn a_popup_the_program_closes_lets_the_measure_go_on() -> TestResult {
    let id = || egui::Id::unique("popup over the dialog");
    let body: fn(&mut egui::Ui, &str) = |ui, text| {
        let id = egui::Id::unique("popup over the dialog");
        match text {
            "opens" => egui::Popup::open_id(ui.ctx(), id),
            "closes it" => egui::Popup::close_id(ui.ctx(), id),
            _ => {}
        }
        let label = ui.add(egui::Label::new(text).extend());
        let popup = egui::Popup::from_response(&label).id(id).open_memory(None);
        let _ = popup.show(|ui| ui.label("Popup"));
    };
    let content = |text: &str| Content {
        text: text.to_owned(),
        body: Some(body),
        keyed: true,
        ..Content::default()
    };
    let still = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let scene = Scene::on(still, content("closes it")).rested()?;
    let narrow = scene.frame(vec![])?.width();
    for text in ["opens", "a text that is wider than all else in this dialog"] {
        scene.content.replace(content(text));
        for _ in 0..20 {
            let _ = scene.frame(vec![])?;
        }
    }
    assert!(egui::Popup::is_id_open(&scene.ctx, id()));
    let frame = scene.frame(vec![])?;
    assert!(frame.width() > narrow && !frame.delay().is_zero());
    scene.content.replace(content("closes it"));
    let frame = scene.frame(vec![])?;
    assert!(frame.passes() == 1 && frame.delay().is_zero(), "asked for");
    let frame = scene.frame(vec![])?;
    assert_eq!((frame.passes(), frame.width()), (2, narrow));
    Ok(())
}

/// A window that gets lower brings the bar in, whose room the dialog takes, so that a text keeps
/// its lines; higher again, the dialog gives it back.
#[test]
fn the_bars_room_comes_and_goes_with_the_windows_height() -> TestResult {
    let content = Content {
        rows: 12,
        ..Content::default()
    };
    let scene = Scene::new(content.clone())?;
    let wide = scene.frame(vec![])?.width();
    assert_eq!(scene.frame(vec![])?.bars(), 0);
    for _ in 0..2 {
        scene.window.set(egui::vec2(800.0, 250.0));
        let _ = scene.frame(vec![])?;
        let lower = Scene::on(
            installed(&NtTheme::preset(Preset::KdeBreeze)),
            content.clone(),
        );
        lower.window.set(egui::vec2(800.0, 250.0));
        let with_bar = lower.rested()?.frame(vec![])?.width();
        assert!(with_bar > wide, "{with_bar}, {wide}");
        for n in 0..20 {
            let frame = scene.frame(vec![])?;
            let passes = 1 + usize::from(n == 0);
            assert_eq!((frame.passes(), frame.width()), (passes, with_bar), "{n}");
            assert_eq!(frame.lines(&content.text), Some(1), "{n}");
        }
        scene.window.set(egui::vec2(800.0, 600.0));
        let _ = scene.frame(vec![])?;
        for n in 0..20 {
            let frame = scene.frame(vec![])?;
            let passes = 1 + usize::from(n == 0);
            assert_eq!((frame.passes(), frame.width()), (passes, wide), "{n}");
        }
    }
    Ok(())
}

/// A text that wraps does not widen the dialog: it breaks from the frame on it does not fit in.
#[test]
fn a_text_that_wraps_keeps_the_width() -> TestResult {
    let scene = Scene::new(Content::default())?;
    let wide = scene.frame(vec![])?.width();
    for n in 1..=6 {
        scene.content.borrow_mut().text.push('m');
        let text = scene.content.borrow().text.clone();
        let frame = scene.frame(vec![])?;
        assert_eq!(frame.passes(), 1, "frame {n}");
        assert_eq!(frame.width(), wide, "frame {n}");
        assert_eq!(frame.lines(&text), Some(2), "frame {n}");
    }
    Ok(())
}
