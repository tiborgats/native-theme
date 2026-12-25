//! Mnemonics, slice 2: the labelled controls [`Button::mnemonic`], [`CheckBox::mnemonic`] and
//! [`RadioButton::mnemonic`], their letters taken window wide by core's
//! `fonts::mnemonic_in_window` beside the bar's titles and the shortcuts handed in, and the line
//! under their marks (kde-more.md K616 to K627, K696, K707 to K709).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::egui::containers::menu::MenuConfig;
use native_theme_egui::native_theme::fonts::MnemonicLineHost;

use super::mnemonics::{lines_in, qt_line, text_shape, texts, typed};
use crate::check_box::CheckBox;
use crate::menu::{AltShortcut, BarTitle, Item, ShortcutPress};

/// A control of a [`Controls`] window, by its label written with `&` marks; its radio buttons
/// one exclusive group.
#[derive(Clone, Copy, Debug)]
enum Control {
    Button(&'static str),
    Check(&'static str),
    Radio(&'static str),
}

impl Control {
    fn label(self) -> &'static str {
        match self {
            Self::Button(label) | Self::Check(label) | Self::Radio(label) => label,
        }
    }
}

/// A window of controls read with mnemonics, laid one under another in the order given, under a
/// bar of `titles` (each holding one entry, `&New`) where any is given, its own Alt shortcuts
/// handed in each pass (`menu::alt_shortcuts`); its clock, its passes and what they did.
struct Controls {
    ctx: egui::Context,
    clock: Cell<f64>,
    controls: Vec<Control>,
    titles: Vec<&'static str>,
    shortcuts: Vec<AltShortcut>,
    /// The modifiers held in the next pass.
    modifiers: Cell<egui::Modifiers>,
    /// The modifiers egui was told of last.
    sent: Cell<egui::Modifiers>,
    /// The labels of the controls not laid.
    hidden: RefCell<Vec<&'static str>>,
    /// The labels of the controls laid disabled.
    disabled: RefCell<Vec<&'static str>>,
    /// The labels of the check boxes and radio buttons checked.
    checked: RefCell<Vec<&'static str>>,
    /// The labels of the buttons clicked since [`Controls::clicked`] was last read.
    clicked: RefCell<Vec<&'static str>>,
    /// Each control's id as it was last laid.
    ids: RefCell<Vec<(&'static str, egui::Id)>>,
    /// Whether a title's menu showed in the last pass.
    menu: Cell<bool>,
    /// What the window did with a shortcut in the last pass (`menu::alt_shortcut_press`).
    press: Cell<Option<ShortcutPress>>,
    /// The text of the last pass's typing the window left in the input.
    left: RefCell<Vec<String>>,
    /// A text field's text, the field laid before the controls where it is given.
    field: RefCell<Option<String>>,
    /// Whether the field asks for the focus in the next pass.
    focus_field: Cell<bool>,
    /// The field's id as it was last laid.
    field_id: Cell<Option<egui::Id>>,
}

impl Controls {
    /// The window of `controls` under `titles` with `theme`'s atlas installed, two quiet passes
    /// in.
    fn new(theme: &NtTheme, controls: Vec<Control>, titles: Vec<&'static str>) -> Self {
        Self::with_ctx(installed(theme), controls, titles)
    }

    fn with_ctx(ctx: egui::Context, controls: Vec<Control>, titles: Vec<&'static str>) -> Self {
        let window = Self {
            ctx,
            clock: Cell::new(0.0),
            controls,
            titles,
            shortcuts: Vec::new(),
            modifiers: Cell::new(egui::Modifiers::NONE),
            sent: Cell::new(egui::Modifiers::NONE),
            hidden: RefCell::new(Vec::new()),
            disabled: RefCell::new(Vec::new()),
            checked: RefCell::new(Vec::new()),
            clicked: RefCell::new(Vec::new()),
            ids: RefCell::new(Vec::new()),
            menu: Cell::new(false),
            press: Cell::new(None),
            left: RefCell::new(Vec::new()),
            field: RefCell::new(None),
            focus_field: Cell::new(false),
            field_id: Cell::new(None),
        };
        window.quiet();
        window
    }

    /// This window with `shortcuts` handed in each pass.
    fn with_shortcuts(mut self, shortcuts: Vec<AltShortcut>) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    fn pass(&self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.clock.set(self.clock.get() + 0.25);
        let mut events = events;
        if self.modifiers.get() != self.sent.get() {
            self.sent.set(self.modifiers.get());
            events.insert(0, egui::Event::ModifiersChanged(self.modifiers.get()));
        }
        let input = egui::RawInput {
            time: Some(self.clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        pass(&self.ctx, input, |ui| {
            crate::menu::alt_shortcuts(ui.ctx(), &self.shortcuts);
            self.menu.set(false);
            if !self.titles.is_empty() {
                let style = native_theme_egui::role_modifier(ui, Role::Menu, RoleVariant::Normal)
                    .unwrap_or_default();
                egui::MenuBar::new()
                    .config(MenuConfig::new().style(style))
                    .ui(ui, |ui| {
                        for title in &self.titles {
                            let _ = BarTitle::mnemonic(*title).show(ui, |ui| {
                                let _ = ui.add(Item::mnemonic("&New"));
                                self.menu.set(true);
                            });
                        }
                    });
            }
            if let Some(text) = self.field.borrow_mut().as_mut() {
                let response = ui.text_edit_singleline(text);
                if self.focus_field.take() {
                    response.request_focus();
                }
                self.field_id.set(Some(response.id));
            }
            for control in &self.controls {
                self.lay(ui, *control);
            }
            self.press.set(crate::menu::alt_shortcut_press(ui.ctx()));
            ui.add_space(200.0);
            let typed = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            self.left.replace(typed);
        })
    }

    /// Lays `control` in `ui`, keeping its state as an application keeps it.
    fn lay(&self, ui: &mut egui::Ui, control: Control) {
        let label = control.label();
        if self.hidden.borrow().contains(&label) {
            return;
        }
        let enabled = !self.disabled.borrow().contains(&label);
        let on = self.checked.borrow().contains(&label);
        let response = match control {
            Control::Button(_) => {
                let response = ui.add(Button::mnemonic(label).enabled(enabled));
                if response.clicked() {
                    self.clicked.borrow_mut().push(label);
                }
                response
            }
            Control::Check(_) => {
                let mut now = on;
                let response = ui.add(CheckBox::mnemonic(&mut now, label).enabled(enabled));
                if now != on {
                    let mut checked = self.checked.borrow_mut();
                    if now {
                        checked.push(label);
                    } else {
                        checked.retain(|held| *held != label);
                    }
                }
                response
            }
            Control::Radio(_) => {
                let response = ui.add(RadioButton::mnemonic(on, label).enabled(enabled));
                if response.clicked() {
                    let radios: Vec<&'static str> = self
                        .controls
                        .iter()
                        .filter_map(|control| match control {
                            Control::Radio(radio) => Some(*radio),
                            _ => None,
                        })
                        .collect();
                    let mut checked = self.checked.borrow_mut();
                    checked.retain(|held| !radios.contains(held));
                    checked.push(label);
                }
                response
            }
        };
        let mut ids = self.ids.borrow_mut();
        ids.retain(|(laid, _)| *laid != label);
        ids.push((label, response.id));
    }

    /// Two passes with no key.
    fn quiet(&self) {
        let _ = self.pass(Vec::new());
        let _ = self.pass(Vec::new());
    }

    /// The key press `press` and two quiet passes after it, Alt and Shift released after it: the
    /// text the key's pass left in the input, and what the window did with a shortcut there.
    fn step(
        &self,
        (modifiers, events): (egui::Modifiers, Vec<egui::Event>),
    ) -> (Vec<String>, Option<ShortcutPress>) {
        self.modifiers.set(modifiers);
        let _ = self.pass(events);
        let left = self.left.borrow().clone();
        let press = self.press.get();
        self.modifiers.set(egui::Modifiers::NONE);
        self.quiet();
        (left, press)
    }

    /// The buttons clicked since this was last asked, in order.
    fn clicked(&self) -> Vec<&'static str> {
        self.clicked.take()
    }

    /// The check boxes and radio buttons checked, in the order they were checked.
    fn checked(&self) -> Vec<&'static str> {
        self.checked.borrow().clone()
    }

    /// The label of the control with the focus, where one laid in the last pass has it.
    fn focused(&self) -> Option<&'static str> {
        let focus = self.ctx.memory(|m| m.focused())?;
        let ids = self.ids.borrow();
        ids.iter()
            .find(|(_, id)| *id == focus)
            .map(|(label, _)| *label)
    }

    /// The rectangle `label`'s control answered with in the last pass.
    fn rect_of(&self, label: &str) -> Result<egui::Rect, String> {
        let ids = self.ids.borrow();
        let (_, id) = ids
            .iter()
            .find(|(laid, _)| *laid == label)
            .ok_or_else(|| format!("{label}: not laid"))?;
        let response = self.ctx.read_response(*id);
        response
            .map(|response| response.rect)
            .ok_or_else(|| format!("{label}: no response"))
    }
}

/// The colour a text shape is drawn in: its own, else its section's, else the painter's.
fn colour_of(text: &egui::epaint::TextShape) -> egui::Color32 {
    let own = text.galley.job.sections.first().map(|s| s.format.color);
    text.override_text_color.unwrap_or_else(|| {
        own.filter(|c| *c != egui::Color32::PLACEHOLDER)
            .unwrap_or(text.fallback_color)
    })
}

/// The window of `controls` under Breeze.
fn breeze(controls: Vec<Control>) -> Controls {
    Controls::new(&NtTheme::preset(Preset::KdeBreeze), controls, Vec::new())
}

/// K616: Alt and a push button's letter clicks it on every press, the focus where it was; Alt,
/// Shift and the letter, or the letter alone, clicks nothing and goes on (K625, K626).
#[test]
fn alt_and_a_buttons_letter_clicks_it_and_the_focus_stays() -> TestResult {
    let window = breeze(vec![Control::Button("&Apply")]);
    // no setup by hand: the control laid registers the keys' plugin, once
    assert!(
        window
            .ctx
            .plugin_opt::<crate::menu::mnemonic::MnemonicKeys>()
            .is_some(),
        "registered by the control"
    );
    for n in 0..2 {
        let (left, _) = window.step(typed('a', true, false));
        assert_eq!(window.clicked(), ["&Apply"], "Alt+A, press {n}");
        assert!(left.is_empty(), "Alt+A is taken, press {n}");
        assert_eq!(
            window.focused(),
            None,
            "the focus stays where it was, press {n}"
        );
    }
    let (left, _) = window.step(typed('a', true, true));
    assert!(window.clicked().is_empty(), "Alt+Shift+A clicks nothing");
    assert_eq!(left, ["a"], "Alt+Shift+A goes on");
    let (left, _) = window.step(typed('a', false, false));
    assert!(window.clicked().is_empty(), "A alone clicks nothing");
    assert_eq!(left, ["a"], "A alone goes on");
    Ok(())
}

/// K616, K626: with a text field laid before the controls and focused, Alt and a button's
/// letter clicks the button and types nothing into the field, the focus staying in it; Alt and a
/// letter no control marks goes on and is typed into the field.
#[test]
fn a_focused_field_laid_first_gets_no_letter_a_mnemonic_takes() -> TestResult {
    let window = breeze(vec![Control::Button("&Apply")]);
    window.field.replace(Some(String::new()));
    window.focus_field.set(true);
    window.quiet();
    let field = window.field_id.get().ok_or("no field")?;
    assert_eq!(window.ctx.memory(|m| m.focused()), Some(field), "focused");
    let (left, _) = window.step(typed('a', true, false));
    assert_eq!(window.clicked(), ["&Apply"], "Alt+A clicks Apply");
    assert!(left.is_empty(), "Alt+A is taken");
    assert_eq!(
        window.field.borrow().as_deref(),
        Some(""),
        "the field got no letter"
    );
    let focus = window.ctx.memory(|m| m.focused());
    assert_eq!(focus, Some(field), "the focus stays in the field (K616)");
    let (left, _) = window.step(typed('z', true, false));
    assert_eq!(left, ["z"], "Alt+Z goes on");
    assert!(window.clicked().is_empty(), "Alt+Z clicks nothing");
    let text = window.field.borrow().clone();
    assert_eq!(
        text.as_deref(),
        Some("z"),
        "Alt+Z is typed into the field (K626)"
    );
    Ok(())
}

/// K621, K644: push buttons sharing a letter take it in turn in the order they are laid, each
/// only given the focus, nothing clicked: `&Save`, `&Send`, `&Save` again.
#[test]
fn buttons_sharing_a_letter_take_it_in_turn_each_only_focused() -> TestResult {
    let window = breeze(vec![Control::Button("&Save"), Control::Button("&Send")]);
    for (n, want) in ["&Save", "&Send", "&Save"].into_iter().enumerate() {
        let (left, _) = window.step(typed('s', true, false));
        assert_eq!(window.focused(), Some(want), "Alt+S, press {n}");
        assert!(
            window.clicked().is_empty(),
            "Alt+S clicks nothing, press {n}"
        );
        assert!(left.is_empty(), "Alt+S is taken, press {n}");
    }
    Ok(())
}

/// K622: a push button and the bar's title sharing a letter take it in turn, the button first:
/// Alt+F gives `&Find` the focus, nothing clicked and no menu; Alt+F again opens `&File`'s menu.
#[test]
fn a_button_and_a_title_sharing_a_letter_take_turns_the_button_first() -> TestResult {
    let window = Controls::new(
        &NtTheme::preset(Preset::KdeBreeze),
        vec![Control::Button("&Find")],
        vec!["&File"],
    );
    let _ = window.step(typed('f', true, false));
    assert_eq!(window.focused(), Some("&Find"), "Alt+F, press 1");
    assert!(window.clicked().is_empty(), "press 1 clicks nothing");
    assert!(!window.menu.get(), "press 1 opens no menu");
    let _ = window.step(typed('f', true, false));
    assert!(window.menu.get(), "Alt+F, press 2: File's menu");
    assert!(window.clicked().is_empty(), "press 2 clicks nothing");
    Ok(())
}

/// K623: a disabled push button takes no letter, the key going on; beside an enabled one on its
/// letter it leaves the tie, the enabled one clicked on every press.
#[test]
fn a_disabled_button_takes_no_letter_and_leaves_the_tie() -> TestResult {
    let window = breeze(vec![
        Control::Button("&Delete"),
        Control::Button("&Mute"),
        Control::Button("&Mirror"),
    ]);
    window.disabled.replace(vec!["&Delete", "&Mute"]);
    window.quiet();
    let (left, _) = window.step(typed('d', true, false));
    assert_eq!(left, ["d"], "Alt+D goes on");
    assert!(window.clicked().is_empty(), "Alt+D clicks nothing");
    for n in 0..2 {
        let _ = window.step(typed('m', true, false));
        assert_eq!(window.clicked(), ["&Mirror"], "Alt+M, press {n}");
    }
    Ok(())
}

/// K624: a control not laid neither takes its letter nor shares it: Alt+H with `&Hidden` not
/// laid goes on; Alt+V clicks `&Visible` on every press though `&Visual`, not laid, marks V;
/// `&Hidden` laid again, Alt+H clicks it.
#[test]
fn a_control_not_laid_takes_no_letter_and_leaves_the_tie() -> TestResult {
    let window = breeze(vec![
        Control::Button("&Hidden"),
        Control::Button("&Visual"),
        Control::Button("&Visible"),
    ]);
    window.hidden.replace(vec!["&Hidden", "&Visual"]);
    window.quiet();
    let (left, _) = window.step(typed('h', true, false));
    assert_eq!(left, ["h"], "Alt+H goes on");
    for n in 0..2 {
        let _ = window.step(typed('v', true, false));
        assert_eq!(window.clicked(), ["&Visible"], "Alt+V, press {n}");
    }
    window.hidden.replace(vec!["&Visual"]);
    window.quiet();
    let _ = window.step(typed('h', true, false));
    assert_eq!(window.clicked(), ["&Hidden"], "laid again, Alt+H");
    Ok(())
}

/// K696, K688: a window's own shortcut handed in shares its letter with a push button, the
/// button's turn first: the button focused, then the shortcut told the key is ambiguous, then the
/// button again; a shortcut alone on its letter beside the button is activated on every press.
#[test]
fn a_shortcut_handed_in_takes_its_turn_after_the_buttons() -> TestResult {
    let window = breeze(vec![Control::Button("&Edit")]).with_shortcuts(vec![
        AltShortcut::new('e', true),
        AltShortcut::new('q', true),
    ]);
    // a key reaches the shortcuts handed in the pass before it
    window.quiet();
    let (_, press) = window.step(typed('e', true, false));
    assert_eq!(
        (window.focused(), press),
        (Some("&Edit"), None),
        "Alt+E, press 1"
    );
    let (_, press) = window.step(typed('e', true, false));
    assert_eq!(press, Some(ShortcutPress::Ambiguous(0)), "Alt+E, press 2");
    assert!(window.clicked().is_empty(), "nothing clicked");
    // the button's turn again: no shortcut answered
    let (_, press) = window.step(typed('e', true, false));
    assert_eq!(
        (window.focused(), press),
        (Some("&Edit"), None),
        "Alt+E, press 3"
    );
    for n in 0..2 {
        let (_, press) = window.step(typed('q', true, false));
        assert_eq!(press, Some(ShortcutPress::Activated(1)), "Alt+Q, press {n}");
    }
    Ok(())
}

/// K617: Alt and a check box's letter toggles it and gives it the focus, on every press.
#[test]
fn alt_and_a_check_boxs_letter_toggles_it_and_focuses_it() -> TestResult {
    let window = breeze(vec![Control::Button("&Apply"), Control::Check("&Wrap")]);
    for (n, want) in [vec!["&Wrap"], vec![]].into_iter().enumerate() {
        let (left, _) = window.step(typed('w', true, false));
        assert_eq!(window.checked(), want, "Alt+W, press {n}");
        assert_eq!(window.focused(), Some("&Wrap"), "Alt+W, press {n}");
        assert!(left.is_empty(), "Alt+W is taken, press {n}");
    }
    assert!(window.clicked().is_empty(), "no button clicked");
    Ok(())
}

/// K618: Alt and an unchecked radio button's letter checks it and gives it the focus; a checked
/// one's gives it the focus alone, its group as it was.
#[test]
fn alt_and_a_radio_buttons_letter_checks_it_and_focuses_it() -> TestResult {
    let window = breeze(vec![Control::Radio("&Red"), Control::Radio("&Green")]);
    window.checked.replace(vec!["&Red"]);
    window.quiet();
    let _ = window.step(typed('r', true, false));
    assert_eq!(window.checked(), ["&Red"], "Alt+R on the checked one");
    assert_eq!(window.focused(), Some("&Red"), "Alt+R focuses it");
    let (left, _) = window.step(typed('g', true, false));
    assert_eq!(window.checked(), ["&Green"], "Alt+G checks Green alone");
    assert_eq!(window.focused(), Some("&Green"), "Alt+G focuses it");
    assert!(left.is_empty(), "Alt+G is taken");
    Ok(())
}

/// K621: a push button and a check box sharing a letter take it in turn in the order they are
/// laid, each only focused: nothing clicked, nothing toggled.
#[test]
fn a_button_and_a_check_box_sharing_a_letter_are_only_focused_in_turn() -> TestResult {
    let window = breeze(vec![Control::Button("&Print"), Control::Check("&Pretty")]);
    for (n, want) in ["&Print", "&Pretty", "&Print"].into_iter().enumerate() {
        let _ = window.step(typed('p', true, false));
        assert_eq!(window.focused(), Some(want), "Alt+P, press {n}");
        assert!(
            window.clicked().is_empty(),
            "Alt+P clicks nothing, press {n}"
        );
        assert!(
            window.checked().is_empty(),
            "Alt+P toggles nothing, press {n}"
        );
    }
    Ok(())
}

/// K623: a disabled check box takes no letter and leaves the tie: `&Mute` disabled beside
/// `&Mirror`, Alt+M toggles `&Mirror` alone, focused.
#[test]
fn a_disabled_check_box_leaves_the_tie() -> TestResult {
    let window = breeze(vec![Control::Check("&Mute"), Control::Check("&Mirror")]);
    window.disabled.replace(vec!["&Mute"]);
    window.quiet();
    let _ = window.step(typed('m', true, false));
    assert_eq!(window.checked(), ["&Mirror"], "Alt+M");
    assert_eq!(window.focused(), Some("&Mirror"), "Alt+M");
    Ok(())
}

/// K627, K667 to K669: a check box's and a radio button's line with Alt held, in the label's
/// colour: the core's band for the face egui draws the label in, its rows and columns, one row at
/// scale 1 and two at 2.
#[test]
fn a_check_boxs_and_a_radio_buttons_line_is_the_cores_band() -> TestResult {
    for ppp in [1.0, 2.0] {
        let window = breeze(vec![Control::Check("&Wrap"), Control::Radio("&Green")]);
        window.ctx.set_pixels_per_point(ppp);
        window.quiet();
        window.modifiers.set(egui::Modifiers::ALT);
        let _ = window.pass(Vec::new());
        let out = window.pass(Vec::new());
        window.modifiers.set(egui::Modifiers::NONE);
        for (label, shown) in [("&Wrap", "Wrap"), ("&Green", "Green")] {
            let case = format!("{label} at {ppp}");
            let lines = lines_in(&out, window.rect_of(label)?);
            let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{case}: {l:?}"))?;
            assert_eq!(
                line.rect.height() * ppp,
                ppp,
                "{case}: one row at 1, two at 2"
            );
            let text = text_shape(&out, shown).ok_or("no text")?;
            assert_eq!(line.fill, colour_of(&text), "{case}: the label's colour");
            let qt = qt_line(&window.ctx, &text, MnemonicLineHost::Control)?;
            let (rows, columns) = (qt.aliased_rows(), qt.aliased_columns());
            let (rows, columns) = rows.zip(columns).ok_or("the rows and columns")?;
            let whole = |v: i64| f32::from(i16::try_from(v).unwrap_or(i16::MAX)) / ppp;
            let solid = egui::Rect::from_min_max(
                egui::pos2(whole(columns.start), whole(rows.start)),
                egui::pos2(whole(columns.end), whole(rows.end)),
            );
            assert_eq!(line.rect, solid, "{case}: the core's rows and columns");
        }
    }
    Ok(())
}

/// The clip rectangle of the text shape showing `text` in a pass.
fn clip_of(out: &egui::FullOutput, text: &str) -> Option<egui::Rect> {
    out.shapes.iter().find_map(|clipped| {
        let shows =
            |shape: &egui::Shape| matches!(shape, egui::Shape::Text(t) if t.galley.text() == text);
        let found = match &clipped.shape {
            egui::Shape::Vec(inner) => inner.iter().any(shows),
            shape => shows(shape),
        };
        found.then_some(clipped.clip_rect)
    })
}

/// K709: a check box's label whose mark kerns, `T&o` and `A&V`, keeps its start while its line
/// shows, and its glyphs are cut where its line is, at its start plus its laid-out width rounded
/// up to a whole logical pixel; a label whose mark does not kern is not cut. In egui's own face
/// both kern (`mnemonics::an_entry_whose_mark_ends_it_is_cut_at_its_whole_pixel_rect` measured `To`
/// and `aLT` at the menu's size; this test asserts it at the check box's).
#[test]
fn a_check_boxs_kerning_label_keeps_its_start_and_is_cut_at_its_rect() -> TestResult {
    let mut cut = 0;
    for ppp in [1.0, 2.0] {
        for label in ["T&o", "A&V", "&Wrap"] {
            let shown: String = label.chars().filter(|c| *c != '&').collect();
            let window = breeze(vec![Control::Check(label)]);
            window.ctx.set_pixels_per_point(ppp);
            window.quiet();
            let rest = window.pass(Vec::new());
            window.modifiers.set(egui::Modifiers::ALT);
            let _ = window.pass(Vec::new());
            let held = window.pass(Vec::new());
            window.modifiers.set(egui::Modifiers::NONE);
            let what = format!("{label} at {ppp}");
            let rest_text = text_shape(&rest, &shown).ok_or_else(|| what.clone())?;
            let text = text_shape(&held, &shown).ok_or_else(|| what.clone())?;
            assert_eq!(text.pos, rest_text.pos, "{what}: laid where it was");
            let advance = |t: &egui::epaint::TextShape| -> f32 {
                t.galley
                    .rows
                    .iter()
                    .flat_map(|row| row.row.glyphs.iter().map(|g| g.advance_width))
                    .sum()
            };
            let row = text.galley.rows.first().ok_or("no row")?;
            let rest_row = rest_text.galley.rows.first().ok_or("no row")?;
            assert_eq!(row.pos.x, rest_row.pos.x, "{what}: its start kept");
            let clip = clip_of(&held, &shown).ok_or_else(|| what.clone())?;
            let start = (text.pos.x * ppp).round() / ppp + text.galley.rect.left();
            let laid =
                (advance(&rest_text) * crate::indicator::GRID).round() / crate::indicator::GRID;
            let end = start + laid.ceil();
            // whether the mark kerns: the core's answer in the face it is drawn in, as the
            // widget asks it
            let at = label.chars().take_while(|c| *c != '&').count();
            let glyph = row.row.glyphs.get(at).ok_or("no mark")?;
            let font = &text
                .galley
                .job
                .sections
                .first()
                .ok_or("no section")?
                .format
                .font_id;
            let kerns = window.ctx.fonts(|f| {
                native_theme_egui::fonts::mark_kerns(
                    f.definitions(),
                    font,
                    glyph.chr,
                    (advance(&text), advance(&rest_text)),
                )
            }) == Some(true);
            if kerns {
                if label != "&Wrap" {
                    cut += 1;
                }
                assert_eq!(clip.max.x, end, "{what}: cut at its rect");
            } else {
                assert!(clip.max.x > end, "{what}: not cut");
            }
        }
    }
    assert_eq!(cut, 4, "T&o and A&V kern at 1 and at 2");
    Ok(())
}

/// Where the theme states no mode a marked label is shown stripped and takes no key; with no
/// atlas installed it is shown stripped too.
#[test]
fn with_no_mode_or_no_atlas_a_controls_label_is_stripped_and_takes_no_key() -> TestResult {
    let window = Controls::new(
        &NtTheme::preset(Preset::Adwaita),
        vec![Control::Button("&Apply")],
        Vec::new(),
    );
    window.modifiers.set(egui::Modifiers::ALT);
    let out = window.pass(Vec::new());
    window.modifiers.set(egui::Modifiers::NONE);
    let shown = texts(&out);
    assert!(shown.iter().any(|t| t == "Apply"), "{shown:?}");
    assert!(!shown.iter().any(|t| t.contains('&')), "{shown:?}");
    assert!(
        lines_in(&out, window.rect_of("&Apply")?).is_empty(),
        "no line"
    );
    let (left, _) = window.step(typed('a', true, false));
    assert_eq!(left, ["a"], "Alt+A goes on");
    assert!(window.clicked().is_empty(), "Alt+A clicks nothing");
    let plain = Controls::with_ctx(bare(), vec![Control::Button("&Apply")], Vec::new());
    let out = plain.pass(Vec::new());
    let shown = texts(&out);
    assert!(shown.iter().any(|t| t == "Apply"), "no atlas: {shown:?}");
    assert!(
        !shown.iter().any(|t| t.contains('&')),
        "no atlas: {shown:?}"
    );
    Ok(())
}

/// K627, K667 to K669, K708: with Alt held a push button's line is one solid row at scale 1 and
/// two at 2, in the label's colour (K627: light #232629, dark #fcfcfc), the core's band for the
/// face egui draws the label in, its rows and columns, under its marked letter: `&Apply` at its
/// natural width, which no cut reaches (K708: nothing is cut at a natural width). It proves the
/// wiring: K627's rows are Noto Sans', which the repository does not hold, as
/// `mnemonics::an_entrys_line_is_qts` says.
#[test]
fn a_buttons_line_is_one_solid_row_at_1_and_two_at_2_in_its_labels_colour() -> TestResult {
    let light_words = egui::Color32::from_rgb(0x23, 0x26, 0x29);
    let dark_words = egui::Color32::from_rgb(0xfc, 0xfc, 0xfc);
    for (dark, words) in [(false, light_words), (true, dark_words)] {
        for ppp in [1.0, 2.0] {
            let window = breeze(vec![Control::Button("&Apply")]);
            if dark {
                window.ctx.set_theme(egui::Theme::Dark);
            }
            window.ctx.set_pixels_per_point(ppp);
            window.quiet();
            window.modifiers.set(egui::Modifiers::ALT);
            let _ = window.pass(Vec::new());
            let out = window.pass(Vec::new());
            window.modifiers.set(egui::Modifiers::NONE);
            let case = format!("dark {dark} at {ppp}");
            let rect = window.rect_of("&Apply")?;
            let lines = lines_in(&out, rect);
            let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{case}: {l:?}"))?;
            assert_eq!(
                line.rect.height() * ppp,
                ppp,
                "{case}: one row at 1, two at 2"
            );
            let text = text_shape(&out, "Apply").ok_or("no text")?;
            assert_eq!(line.fill, colour_of(&text), "{case}: the label's colour");
            assert_eq!(line.fill, words, "{case}: K627");
            let qt = qt_line(&window.ctx, &text, MnemonicLineHost::Control)?;
            assert!(!qt.antialiased, "{case}: K667");
            let (rows, columns) = (qt.aliased_rows(), qt.aliased_columns());
            let (rows, columns) = rows.zip(columns).ok_or("the rows and columns")?;
            let whole = |v: i64| f32::from(i16::try_from(v).unwrap_or(i16::MAX)) / ppp;
            let solid = egui::Rect::from_min_max(
                egui::pos2(whole(columns.start), whole(rows.start)),
                egui::pos2(whole(columns.end), whole(rows.end)),
            );
            assert_eq!(line.rect, solid, "{case}: the core's rows and columns");
        }
    }
    Ok(())
}

/// K707, K708: with the line shown a push button's label is shaped in pieces split at its mark
/// and centred on the width they are drawn in, its glyphs left by half what the split adds, at
/// their fraction of a pixel; the galley as wide as at rest, laid where it was; one line, inside
/// the button. Where the cut at the button's rect less 2 logical pixels shortens the line, the
/// core's tests check it (`QtMnemonicLine::cut_to_push_button`): egui lays a button at least its
/// label and its padding wide, so no button here reaches it.
#[test]
fn a_push_buttons_split_label_is_centred_on_its_drawn_width() -> TestResult {
    for ppp in [1.0, 2.0] {
        for label in ["T&o", "&AV", "A&V"] {
            let shown: String = label.chars().filter(|c| *c != '&').collect();
            let window = breeze(vec![Control::Button(label)]);
            window.ctx.set_pixels_per_point(ppp);
            window.quiet();
            let rest = window.pass(Vec::new());
            window.modifiers.set(egui::Modifiers::ALT);
            let _ = window.pass(Vec::new());
            let held = window.pass(Vec::new());
            window.modifiers.set(egui::Modifiers::NONE);
            let what = format!("{label} at {ppp}");
            let rest = text_shape(&rest, &shown).ok_or_else(|| what.clone())?;
            let split = text_shape(&held, &shown).ok_or_else(|| what.clone())?;
            assert_eq!(rest.galley.job.sections.len(), 1, "{what}: whole at rest");
            assert_eq!(
                split.galley.job.sections.len(),
                2,
                "{what}: split at its mark"
            );
            assert_eq!(split.pos, rest.pos, "{what}: laid where it was");
            assert_eq!(
                split.galley.rect.width(),
                rest.galley.rect.width(),
                "{what}"
            );
            let advance = |t: &egui::epaint::TextShape| -> f32 {
                t.galley
                    .rows
                    .iter()
                    .flat_map(|row| row.row.glyphs.iter().map(|g| g.advance_width))
                    .sum()
            };
            let row = split.galley.rows.first().ok_or("no row")?;
            let rest_row = rest.galley.rows.first().ok_or("no row")?;
            let lead = split
                .galley
                .job
                .sections
                .first()
                .map_or(0.0, |s| s.leading_space);
            let want = -0.5 * (advance(&split) - advance(&rest));
            let moved = row.pos.x - rest_row.pos.x + lead;
            assert!(
                (moved - want).abs() < 1e-3,
                "{what}: the label moved {moved}, want {want}"
            );
            assert!((0.0..1.0 / ppp).contains(&lead), "{what}: lead {lead}");
            let lines = lines_in(&held, window.rect_of(label)?);
            assert_eq!(lines.len(), 1, "{what}: one line, inside the button");
        }
    }
    Ok(())
}
