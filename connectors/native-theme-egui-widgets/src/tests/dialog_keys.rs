//! Enter in a dialog and the focus a dialog takes and gives back (kde-more.md K177, K189), the
//! width it is measured at again, and a press beside an open drop-down.

use std::cell::{Cell, RefCell};

use super::motion::{enter, press};
use super::*;

use crate::check_box::CheckBox;
use crate::combo_box;
use crate::dialog::{Choice, Dialog, buttons};

/// A press of `key`, with its release, or held on.
fn strike(key: egui::Key, released: bool) -> Vec<egui::Event> {
    let event = |pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let mut events = vec![event(true)];
    if released {
        events.push(event(false));
    }
    events
}

const ENTER: egui::Key = egui::Key::Enter;

/// The `dialog.interaction` that states Qt Widgets' dialog rules (K234, K586, K932 to K934).
const QDIALOG: &str = "[widgets.dialog]\ninteraction = \"q_dialog\"\n";

/// kde-breeze with Qt Widgets' dialog rules (`dialog.interaction` `QDialog`), which the tests of
/// those rules run under: kde-breeze itself states Kirigami's (core round 66).
fn qdialog_breeze() -> NtTheme {
    patched_theme(Preset::KdeBreeze, QDIALOG)
}

/// One pass at `ms` milliseconds.
fn run(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
    f: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    sized(ctx, ms, events, egui::vec2(800.0, 600.0), f)
}

fn sized(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
    window: egui::Vec2,
    f: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let input = egui::RawInput {
        time: Some(10.0 + ms / 1000.0),
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, window)),
        events,
        focused: true,
        ..Default::default()
    };
    pass(ctx, input, f)
}

/// Which widget of [`Form`] is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum At {
    Nothing,
    BodyButton,
    ToolButton,
    CheckBox,
    Line,
    Lines,
    Yes,
    No,
}

/// A dialog with one widget of each kind, and what was done to them.
#[derive(Default)]
struct Form {
    open: Cell<bool>,
    default: Cell<Option<Choice>>,
    /// The ids of the body's widgets.
    ids: RefCell<Vec<(At, egui::Id)>>,
    body: Cell<u32>,
    tool: Cell<u32>,
    checked: Cell<bool>,
    line: RefCell<String>,
    lines: RefCell<String>,
    choices: RefCell<Vec<Choice>>,
    /// Whether Enter was still pressed after the dialog.
    enter_left: Cell<bool>,
}

impl Form {
    fn show(&self, ctx: &egui::Context) {
        let mut ids = Vec::new();
        let mut dialog = Dialog::new(egui::Id::unique("form")).open(self.open.get());
        if let Some(default) = self.default.get() {
            dialog = dialog.default_button(default);
        }
        let _ = dialog.show(
            ctx,
            |ui| {
                let body = ui.add(Button::new("Body"));
                self.body.set(self.body.get() + u32::from(body.clicked()));
                let tool = ui.add(Button::new("Tool").kind(ButtonKind::Tool));
                self.tool.set(self.tool.get() + u32::from(tool.clicked()));
                let mut checked = self.checked.get();
                let check = ui.add(CheckBox::new(&mut checked, "Check"));
                self.checked.set(checked);
                let line = ui.text_edit_singleline(&mut *self.line.borrow_mut());
                let lines = ui.text_edit_multiline(&mut *self.lines.borrow_mut());
                ids.extend([
                    (At::BodyButton, body.id),
                    (At::ToolButton, tool.id),
                    (At::CheckBox, check.id),
                    (At::Line, line.id),
                    (At::Lines, lines.id),
                ]);
            },
            |ui| {
                if let Some(choice) = buttons(ui, "Yes", "No") {
                    self.choices.borrow_mut().push(choice);
                }
            },
        );
        self.enter_left.set(ctx.input(|i| i.key_pressed(ENTER)));
        *self.ids.borrow_mut() = ids;
    }

    fn id(&self, at: At) -> Option<egui::Id> {
        let ids = self.ids.borrow();
        ids.iter().find(|(this, _)| *this == at).map(|(_, id)| *id)
    }
}

/// The accessible button `name`, as egui knows it.
fn node(out: &egui::FullOutput, name: &str) -> Option<egui::accesskit::NodeId> {
    let update = out.platform_output.accesskit_update.as_ref()?;
    let named = |(id, node): &(egui::accesskit::NodeId, egui::accesskit::Node)| {
        (node.role() == egui::accesskit::Role::Button && node.label() == Some(name)).then_some(*id)
    };
    update.nodes.iter().find_map(named)
}

/// Gives `at` the focus.
fn focus(ctx: &egui::Context, form: &Form, at: At, out: &egui::FullOutput) -> TestResult {
    let events = match at {
        At::Nothing => {
            if let Some(id) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
            return Ok(());
        }
        At::Yes | At::No => {
            let name = if at == At::Yes { "Yes" } else { "No" };
            let target_node = node(out, name).ok_or("no such button")?;
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Focus,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    target_node,
                    data: None,
                },
            )]
        }
        _ => {
            let id = form.id(at).ok_or("no such widget")?;
            ctx.memory_mut(|m| m.request_focus(id));
            vec![]
        }
    };
    let _ = run(ctx, 1000.0, events, |ui| form.show(ui.ctx()));
    let _ = run(ctx, 1010.0, vec![], |ui| form.show(ui.ctx()));
    assert!(
        ctx.memory(|m| m.focused()).is_some(),
        "{at:?} has the focus"
    );
    Ok(())
}

/// K177: Enter clicks the push button of a dialog that has the focus, and no check box and no
/// tool button; one no widget takes presses the default button, once, if the dialog has one, and
/// goes on if it has none. A field of many lines takes it, one of a single line does not.
#[test]
fn enter_presses_the_focused_or_the_default_button() -> TestResult {
    use Choice::{Accept, Reject};
    // kde-breeze's tool buttons take no focus
    let theme = patched_theme(
        Preset::KdeBreeze,
        &format!("[widgets.toolbar]\nbutton_focus = \"tab_and_click\"\n{QDIALOG}"),
    );
    // what has the focus, the default button; the choices, clicks on the body's button
    let cases: [(At, Option<Choice>, &[Choice], u32); 14] = [
        (At::Nothing, Some(Accept), &[Accept], 0),
        (At::Nothing, Some(Reject), &[Reject], 0),
        (At::Nothing, None, &[], 0),
        (At::BodyButton, Some(Accept), &[], 1),
        (At::BodyButton, None, &[], 1),
        (At::ToolButton, Some(Accept), &[Accept], 0),
        (At::CheckBox, Some(Accept), &[Accept], 0),
        (At::CheckBox, None, &[], 0),
        (At::Line, Some(Accept), &[Accept], 0),
        (At::Lines, Some(Accept), &[], 0),
        (At::Yes, Some(Accept), &[Accept], 0),
        (At::Yes, None, &[Accept], 0),
        (At::No, Some(Accept), &[Reject], 0),
        (At::No, None, &[Reject], 0),
    ];
    for (at, default, choices, body) in cases {
        let ctx = installed(&theme);
        let form = Form::default();
        form.open.set(true);
        form.default.set(default);
        let mut last = run(&ctx, 0.0, vec![], |ui| form.show(ui.ctx()));
        for ms in [10.0, 500.0] {
            last = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        focus(&ctx, &form, at, &last)?;
        let _ = run(&ctx, 1020.0, strike(ENTER, true), |ui| form.show(ui.ctx()));
        let left = form.enter_left.get();
        let _ = run(&ctx, 1030.0, vec![], |ui| form.show(ui.ctx()));
        let _ = run(&ctx, 1040.0, vec![], |ui| form.show(ui.ctx()));
        let case = format!("{at:?}, default {default:?}");
        assert_eq!(*form.choices.borrow(), choices, "{case}");
        assert_eq!(form.body.get(), body, "{case}");
        assert_eq!((form.tool.get(), form.checked.get()), (0, false), "{case}");
        let typed = if at == At::Lines { "\n" } else { "" };
        assert_eq!(*form.lines.borrow(), typed, "{case}");
        let passes = default.is_none() && matches!(at, At::Nothing | At::CheckBox);
        assert_eq!(left, passes || at == At::Lines, "{case}: passes on");
    }
    Ok(())
}

/// Probe Q16 (K584 to K586), the dialog of [`enter_presses_the_focused_or_the_default_button`]
/// with Yes its default button: in its field of many lines Return adds a line and Shift+Return
/// a line break, the dialog staying open, and Ctrl+Return accepts it with no line added; in its
/// field of one line Return and Ctrl+Return accept it, and Shift+Return does not; where the
/// dialog stays open the field keeps the focus (review AA, M2: K586's probe reads the focus on
/// the line edit after Shift+Return, where egui's field gives it up). egui has no
/// key of the keypad's Enter apart from Return (`Key::Enter` stands for both).
#[test]
fn return_with_shift_or_ctrl_in_a_dialogs_field() -> TestResult {
    use Choice::Accept;
    let theme = qdialog_breeze();
    let (none, shift, ctrl) = (
        egui::Modifiers::NONE,
        egui::Modifiers::SHIFT,
        // Ctrl as egui-winit reports it off a Mac
        egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
    );
    let cases: [(At, egui::Modifiers, &str, &[Choice]); 6] = [
        (At::Lines, none, "\n", &[]),
        (At::Lines, shift, "\n", &[]),
        (At::Lines, ctrl, "", &[Accept]),
        (At::Line, none, "", &[Accept]),
        (At::Line, shift, "", &[]),
        (At::Line, ctrl, "", &[Accept]),
    ];
    for (at, modifiers, typed, choices) in cases {
        let ctx = installed(&theme);
        let form = Form::default();
        form.open.set(true);
        form.default.set(Some(Accept));
        let mut last = run(&ctx, 0.0, vec![], |ui| form.show(ui.ctx()));
        for ms in [10.0, 500.0] {
            last = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        focus(&ctx, &form, at, &last)?;
        let strike = [true, false].map(|pressed| egui::Event::Key {
            key: ENTER,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
        let _ = run(&ctx, 1020.0, strike.to_vec(), |ui| form.show(ui.ctx()));
        let _ = run(&ctx, 1030.0, vec![], |ui| form.show(ui.ctx()));
        let _ = run(&ctx, 1040.0, vec![], |ui| form.show(ui.ctx()));
        let case = format!("{at:?}, {modifiers:?}");
        let field = if at == At::Lines {
            &form.lines
        } else {
            &form.line
        };
        assert_eq!(*field.borrow(), typed, "{case}: the field");
        assert_eq!(*form.choices.borrow(), choices, "{case}: the choices");
        if choices.is_empty() {
            // the field keeps the focus (K586: `focus QLineEdit` after Shift+Return)
            let id = form.id(at);
            assert!(id.is_some(), "{case}: the field's id");
            assert_eq!(ctx.memory(|m| m.focused()), id, "{case}: the focus");
        }
    }
    Ok(())
}

/// kde-more.md K364 (P17's `KPageDialog`), review S's minor 4: Enter on a side bar
/// that holds the focus in a dialog activates its current item and goes on to the dialog's
/// default button, which accepts the dialog once.
#[test]
fn enter_on_a_side_bar_goes_on_to_the_default_button() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let choices = RefCell::new(Vec::new());
    let activated = Cell::new(None);
    let bar = Cell::new(None);
    let show = |ctx: &egui::Context| {
        let _ = Dialog::new(egui::Id::unique("pages dialog"))
            .open(true)
            .default_button(Choice::Accept)
            .show(
                ctx,
                |ui| {
                    let shown = crate::sidebar::Sidebar::new("dialog pages")
                        .item(crate::sidebar::SidebarItem::new("General").selected(true))
                        .item(crate::sidebar::SidebarItem::new("Advanced"))
                        .show(ui);
                    if shown.activated.is_some() {
                        activated.set(shown.activated);
                    }
                    bar.set(Some(shown.response.id));
                },
                |ui| {
                    if let Some(choice) = buttons(ui, "OK", "Cancel") {
                        choices.borrow_mut().push(choice);
                    }
                },
            );
    };
    for ms in [0.0, 10.0, 500.0] {
        let _ = run(&ctx, ms, vec![], |ui| show(ui.ctx()));
    }
    let id = bar.get().ok_or("no side bar")?;
    ctx.memory_mut(|m| m.request_focus(id));
    for ms in [1000.0, 1010.0] {
        let _ = run(&ctx, ms, vec![], |ui| show(ui.ctx()));
    }
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(id),
        "the side bar focused"
    );
    let _ = run(&ctx, 1020.0, strike(ENTER, true), |ui| show(ui.ctx()));
    for ms in [1030.0, 1040.0] {
        let _ = run(&ctx, ms, vec![], |ui| show(ui.ctx()));
    }
    assert_eq!(activated.get(), Some(0), "the current item activated");
    assert_eq!(
        *choices.borrow(),
        [Choice::Accept],
        "the dialog accepted once"
    );
    Ok(())
}

/// The default button [`Dialog::default_button`] names has the look of one
/// (`ButtonKind::Default`), and so does a [`Button`] of that kind in the body Enter's press.
#[test]
fn a_default_button_of_the_body_is_one_too() {
    let ctx = installed(&qdialog_breeze());
    let (clicks, on) = (Cell::new(0), Cell::new(true));
    let show = |ctx: &egui::Context| {
        let _ = Dialog::new(egui::Id::unique("one")).show(
            ctx,
            |ui| {
                for (enabled, n) in [(false, 10), (on.get(), 1), (true, 100)] {
                    let button = Button::new("Go").kind(ButtonKind::Default);
                    if ui.add(button.enabled(enabled)).clicked() {
                        clicks.set(clicks.get() + n);
                    }
                }
            },
            |_| {},
        );
    };
    for ms in [0.0, 10.0, 500.0] {
        let _ = run(&ctx, ms, vec![], |ui| show(ui.ctx()));
    }
    let _ = run(&ctx, 510.0, strike(ENTER, true), |ui| show(ui.ctx()));
    let _ = run(&ctx, 520.0, vec![], |ui| show(ui.ctx()));
    assert_eq!(clicks.replace(0), 1, "the first enabled one");
    on.set(false);
    let _ = run(&ctx, 530.0, vec![], |ui| show(ui.ctx()));
    let _ = run(&ctx, 540.0, strike(ENTER, true), |ui| show(ui.ctx()));
    let _ = run(&ctx, 550.0, vec![], |ui| show(ui.ctx()));
    assert_eq!(clicks.get(), 100, "the next one");
}

/// K966: the press of an Enter that opened the dialog presses nothing in it, nor does its
/// release; each of its auto-repeats goes to the dialog's focus, the push button there clicked,
/// else the default button pressed.
#[test]
fn an_enter_held_from_before_presses_at_its_repeats() -> TestResult {
    let theme = qdialog_breeze();
    for focused in [At::Nothing, At::BodyButton, At::Yes] {
        let ctx = installed(&theme);
        let form = Form::default();
        form.default.set(Some(Choice::Accept));
        let opener = Cell::new(None);
        let show = |ui: &mut egui::Ui| {
            let button = ui.button("Open");
            opener.set(Some(button.id));
            if button.clicked() {
                form.open.set(true);
            }
            form.show(ui.ctx());
        };
        let _ = run(&ctx, 0.0, vec![], show);
        let id = opener.get().ok_or("no opener")?;
        ctx.memory_mut(|m| m.request_focus(id));
        let _ = run(&ctx, 10.0, vec![], show);
        let mut last = run(&ctx, 20.0, strike(ENTER, false), show);
        assert!(form.open.get(), "opened by Enter");
        for ms in [30.0, 40.0, 500.0] {
            last = run(&ctx, ms, vec![], show);
        }
        assert_eq!(*form.choices.borrow(), [], "{focused:?}: its press");
        assert_eq!(form.body.get(), 0, "{focused:?}: its press");
        focus(&ctx, &form, focused, &last)?;
        // still held: egui tells the next press of it a repeat
        let _ = run(&ctx, 1020.0, strike(ENTER, false), show);
        let _ = run(&ctx, 1030.0, vec![], show);
        let (body, choices): (u32, &[Choice]) = if focused == At::BodyButton {
            (1, &[])
        } else {
            (0, &[Choice::Accept])
        };
        assert_eq!(form.body.get(), body, "{focused:?}: its repeat");
        assert_eq!(*form.choices.borrow(), choices, "{focused:?}: its repeat");
        let up = strike(ENTER, true).split_off(1);
        let _ = run(&ctx, 1050.0, up, show);
        let _ = run(&ctx, 1060.0, vec![], show);
        assert_eq!(form.body.get(), body, "{focused:?}: its release");
        assert_eq!(*form.choices.borrow(), choices, "{focused:?}: its release");
    }
    Ok(())
}

/// K1062: from a check box, Return with no modifier presses the dialog's default button, with
/// Shift, Alt or Ctrl nothing; its auto-repeat with no modifier presses it as the first press
/// does. egui has one key for Return and the keypad's Enter (`Key::Enter`), which goes by
/// Return's rule.
#[test]
fn from_a_check_box_enter_with_a_modifier_presses_nothing_its_repeat_does() -> TestResult {
    let theme = qdialog_breeze();
    // Ctrl as egui-winit reports it off a Mac
    let ctrl = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    let press = |modifiers| {
        vec![egui::Event::Key {
            key: ENTER,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]
    };
    for modifiers in [
        egui::Modifiers::NONE,
        egui::Modifiers::SHIFT,
        egui::Modifiers::ALT,
        ctrl,
    ] {
        let ctx = installed(&theme);
        let form = Form::default();
        form.open.set(true);
        form.default.set(Some(Choice::Accept));
        let mut last = run(&ctx, 0.0, vec![], |ui| form.show(ui.ctx()));
        for ms in [10.0, 500.0] {
            last = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        focus(&ctx, &form, At::CheckBox, &last)?;
        let _ = run(&ctx, 1020.0, press(modifiers), |ui| form.show(ui.ctx()));
        for ms in [1030.0, 1040.0] {
            let _ = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        let mut choices = Vec::new();
        if !modifiers.any() {
            choices.push(Choice::Accept);
        }
        assert_eq!(*form.choices.borrow(), choices, "{modifiers:?}: its press");
        assert!(!form.checked.get(), "{modifiers:?}: the check box kept");
        // still held, the modifier let go: egui tells the next press of it a repeat
        let _ = run(&ctx, 1050.0, press(egui::Modifiers::NONE), |ui| {
            form.show(ui.ctx());
        });
        for ms in [1060.0, 1070.0] {
            let _ = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        choices.push(Choice::Accept);
        assert_eq!(*form.choices.borrow(), choices, "{modifiers:?}: its repeat");
    }
    Ok(())
}

/// K966: the auto-repeats of an Enter held since before the dialog opened go to egui's own
/// widget that has the focus in it, a button clicked and a field of many lines given a line at
/// each; the press that opened it and its release do nothing there.
#[test]
fn an_enter_held_from_before_repeats_into_the_dialogs_own_widgets() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let (open, clicks) = (Cell::new(false), Cell::new(0));
    let (opener, own) = (Cell::new(None), Cell::new(None));
    let lines = RefCell::new(String::new());
    let show = |ui: &mut egui::Ui| {
        let button = ui.button("Open");
        opener.set(Some(button.id));
        open.set(open.get() || button.clicked());
        let dialog = Dialog::new(egui::Id::unique("stock")).open(open.get());
        let _ = dialog.show(
            ui.ctx(),
            |ui| {
                let stock = ui.button("Stock");
                clicks.set(clicks.get() + u32::from(stock.clicked()));
                let field = ui.text_edit_multiline(&mut *lines.borrow_mut());
                own.set(Some((stock.id, field.id)));
            },
            |_| {},
        );
    };
    let _ = run(&ctx, 0.0, vec![], show);
    let id = opener.get().ok_or("no opener")?;
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = run(&ctx, 10.0, vec![], show);
    let _ = run(&ctx, 20.0, strike(ENTER, false), show);
    assert!(open.get(), "opened by Enter");
    for ms in [30.0, 40.0, 500.0] {
        let _ = run(&ctx, ms, vec![], show);
    }
    let (stock, field) = own.get().ok_or("no dialog")?;
    assert_eq!(ctx.memory(|m| m.focused()), Some(stock), "its first widget");
    assert_eq!(clicks.get(), 0, "the press that opened it");
    // still held: egui tells each next press of it a repeat
    let _ = run(&ctx, 510.0, strike(ENTER, false), show);
    assert_eq!(clicks.get(), 1, "a repeat clicks it");
    ctx.memory_mut(|m| m.request_focus(field));
    for ms in [520.0, 530.0] {
        let _ = run(&ctx, ms, strike(ENTER, false), show);
    }
    assert_eq!(*lines.borrow(), "\n\n", "a line at each repeat");
    let _ = run(&ctx, 540.0, strike(ENTER, true).split_off(1), show);
    let _ = run(&ctx, 550.0, vec![], show);
    assert_eq!(*lines.borrow(), "\n\n", "its release types nothing");
    assert_eq!(clicks.get(), 1, "its release clicks nothing");
    Ok(())
}

/// A window with a button and up to two dialogs over it, each with a button that has asked for
/// the focus once.
struct Desk {
    ctx: egui::Context,
    /// Whether the dialogs are called before the window's button.
    dialogs_first: bool,
    /// Which dialog is called first.
    second_first: bool,
    open: [Cell<bool>; 2],
    opener: Cell<Option<egui::Id>>,
    inside: [Cell<Option<egui::Id>>; 2],
}

impl Desk {
    fn new(ctx: egui::Context, dialogs_first: bool, second_first: bool) -> Self {
        Self {
            ctx,
            dialogs_first,
            second_first,
            open: Default::default(),
            opener: Cell::default(),
            inside: Default::default(),
        }
    }

    fn dialog(&self, n: usize) {
        let _ = Dialog::new(egui::Id::unique(("desk", n)))
            .open(self.open[n].get())
            .show(
                &self.ctx,
                |ui| {
                    let id = ui.add(Button::new(format!("In {n}"))).id;
                    self.inside[n].set(Some(id));
                },
                |_| {},
            );
    }

    fn pass(&self, ms: f64) {
        let _ = run(&self.ctx, ms, vec![], |ui| {
            let order = if self.second_first { [1, 0] } else { [0, 1] };
            if self.dialogs_first {
                order.into_iter().for_each(|n| self.dialog(n));
            }
            self.opener.set(Some(ui.button("Open").id));
            if !self.dialogs_first {
                order.into_iter().for_each(|n| self.dialog(n));
            }
        });
    }

    fn passes(&self, from: f64) {
        for n in 0..6 {
            self.pass(from + 100.0 * f64::from(n));
        }
    }

    /// Gives the widget of `id` the focus.
    fn focus(&self, id: &Cell<Option<egui::Id>>, ms: f64) -> TestResult {
        let id = id.get().ok_or("not laid out")?;
        self.ctx.memory_mut(|m| m.request_focus(id));
        self.pass(ms);
        assert_eq!(self.focused(), Some(id), "the focus was taken");
        Ok(())
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(|m| m.focused())
    }
}

/// `test` with the dialogs called before and after the window's button, the second before and
/// after the first, with motion and without.
fn each_order(test: impl Fn(&Desk, &str) -> TestResult) -> TestResult {
    let theme = qdialog_breeze();
    for still in [false, true] {
        for (dialogs_first, second_first) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let ctx = if still {
                installed_still(&theme)
            } else {
                installed(&theme)
            };
            let desk = Desk::new(ctx, dialogs_first, second_first);
            desk.pass(0.0);
            desk.focus(&desk.opener, 10.0)?;
            let case = format!("still {still}, {dialogs_first}, {second_first}");
            test(&desk, &case)?;
        }
    }
    Ok(())
}

/// K189: the window's focus comes back once the dialog is gone, whether the dialog is called
/// before the widget that had it or after, and stays.
#[test]
fn the_focus_comes_back_in_either_order() -> TestResult {
    each_order(|desk, case| {
        let opener = desk.opener.get();
        desk.open[0].set(true);
        desk.passes(1000.0);
        assert_eq!(
            desk.focused(),
            desk.inside[0].get(),
            "{case}: in the dialog"
        );
        desk.open[0].set(false);
        desk.passes(2000.0);
        assert_eq!(desk.focused(), opener, "{case}");
        Ok(())
    })
}

/// Audit row 3: with no atlas installed the dialog is egui's `Modal`, which moves no focus: it
/// gives its first widget none at the open and the opener none back at the close.
#[test]
fn with_no_atlas_the_dialog_moves_no_focus() -> TestResult {
    let desk = Desk::new(egui::Context::default(), false, false);
    desk.pass(0.0);
    desk.focus(&desk.opener, 10.0)?;
    let opener = desk.opener.get();
    desk.open[0].set(true);
    desk.passes(1000.0);
    let inside = desk.inside[0].get();
    assert!(inside.is_some(), "laid out");
    assert_ne!(desk.focused(), inside, "no first stop");
    desk.open[0].set(false);
    desk.passes(2000.0);
    assert_ne!(desk.focused(), opener, "no focus given back");
    Ok(())
}

/// One dialog takes the place of another in one pass: once the second is gone too, the window's
/// focus comes back, and the first takes nothing from the second as it goes.
#[test]
fn a_dialog_in_anothers_place_gives_the_focus_back() -> TestResult {
    each_order(|desk, case| {
        let opener = desk.opener.get();
        desk.open[0].set(true);
        desk.passes(1000.0);
        desk.open[0].set(false);
        desk.open[1].set(true);
        desk.passes(2000.0);
        assert_eq!(desk.focused(), desk.inside[1].get(), "{case}: kept");
        desk.open[1].set(false);
        desk.passes(3000.0);
        assert_eq!(desk.focused(), opener, "{case}");
        Ok(())
    })
}

/// Two dialogs, one opened from the other: the second gives the focus back to the first; where
/// both close in one pass, or the first before the second, the window gets it back.
#[test]
fn two_dialogs_give_the_focus_back_one_by_one_or_together() -> TestResult {
    each_order(|desk, case| {
        let opener = desk.opener.get();
        desk.open[0].set(true);
        desk.passes(1000.0);
        desk.open[1].set(true);
        desk.passes(2000.0);
        assert_eq!(desk.focused(), desk.inside[1].get(), "{case}: the second's");
        desk.open[1].set(false);
        desk.passes(3000.0);
        assert_eq!(desk.focused(), desk.inside[0].get(), "{case}: the first's");

        desk.open[1].set(true);
        desk.passes(4000.0);
        desk.open[0].set(false);
        desk.open[1].set(false);
        desk.passes(5000.0);
        assert_eq!(desk.focused(), opener, "{case}: both at once");

        desk.open[0].set(true);
        desk.passes(6000.0);
        desk.open[1].set(true);
        desk.passes(7000.0);
        desk.open[0].set(false);
        desk.passes(8000.0);
        assert_eq!(desk.focused(), desk.inside[1].get(), "{case}: still there");
        desk.open[1].set(false);
        desk.passes(9000.0);
        assert_eq!(desk.focused(), opener, "{case}: one after the other");
        Ok(())
    })
}

/// A dialog that leaves takes no key, though its body asks for the focus in every pass, and its
/// buttons answer nothing; the window's focus comes back all the same.
#[test]
fn a_leaving_dialog_takes_no_keys() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let (open, text) = (Cell::new(true), RefCell::new(String::new()));
    let choice = Cell::new(None);
    let opener = Cell::new(None);
    let show = |ui: &mut egui::Ui| {
        opener.set(Some(ui.button("Open").id));
        let dialog = Dialog::new(egui::Id::unique("leaving")).open(open.get());
        let _ = dialog.default_button(Choice::Accept).show(
            ui.ctx(),
            |ui| {
                ui.text_edit_singleline(&mut *text.borrow_mut())
                    .request_focus();
            },
            |ui| choice.set(choice.get().or(buttons(ui, "Yes", "No"))),
        );
    };
    open.set(false);
    let _ = run(&ctx, 0.0, vec![], show);
    let id = opener.get().ok_or("no opener")?;
    ctx.memory_mut(|m| m.request_focus(id));
    let _ = run(&ctx, 10.0, vec![], show);
    open.set(true);
    for ms in [20.0, 30.0, 500.0] {
        let _ = run(&ctx, ms, vec![], show);
    }
    let typed = |text: &str| vec![egui::Event::Text(text.to_owned())];
    let _ = run(&ctx, 510.0, typed("a"), show);
    assert_eq!(*text.borrow(), "a");
    open.set(false);
    for ms in [600.0, 610.0, 650.0] {
        let mut events = typed("b");
        events.extend(strike(ENTER, true));
        events.extend(strike(egui::Key::Space, true));
        let _ = run(&ctx, ms, events, show);
    }
    for ms in [900.0, 910.0, 920.0] {
        let _ = run(&ctx, ms, vec![], show);
    }
    assert_eq!((text.borrow().as_str(), choice.get()), ("a", None));
    assert_eq!(ctx.memory(|m| m.focused()), Some(id));
    Ok(())
}

/// On opening the first widget that takes the focus gets it, the default button where that is a
/// push button, the close button where there is no other; a focus the program gives stays. With
/// `toolbar.button_focus` `Some(ToolbarButtonFocus::Never)`, as kde-breeze's, Tab still stops at
/// the close button, between the footer and the body.
#[test]
fn the_first_widget_has_the_focus_on_opening() -> TestResult {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Body {
        Text,
        Button,
        Field,
        Asks,
    }
    let theme = qdialog_breeze();
    assert_eq!(
        light(&theme).toolbar.button_focus,
        Some(native_theme_egui::native_theme::ToolbarButtonFocus::Never)
    );
    let cases = [
        (Body::Text, true, Some(Choice::Reject), Some("No")),
        (Body::Text, true, None, Some("Yes")),
        (Body::Text, false, None, Some("Shut")),
        (Body::Button, true, Some(Choice::Accept), Some("Yes")),
        (Body::Button, true, None, Some("Go")),
        (Body::Field, true, Some(Choice::Accept), None),
        (Body::Asks, true, Some(Choice::Accept), None),
    ];
    for (body, footer, default, expected) in cases {
        let ctx = installed(&theme);
        let (text, field) = (RefCell::new(String::new()), Cell::new(None));
        let show = |ctx: &egui::Context, first: bool| {
            let mut dialog = Dialog::new(egui::Id::unique("first"))
                .title("First")
                .close_label("Shut")
                .on_close(|| {});
            if let Some(default) = default {
                dialog = dialog.default_button(default);
            }
            let _ = dialog.show(
                ctx,
                |ui| {
                    ui.label("Text");
                    if matches!(body, Body::Button | Body::Asks) {
                        ui.add(Button::new("Off").enabled(false));
                        ui.add(Button::new("Go"));
                    }
                    if matches!(body, Body::Field | Body::Asks) {
                        let line = ui.text_edit_singleline(&mut *text.borrow_mut());
                        if body == Body::Asks && first {
                            line.request_focus();
                        }
                        field.set(Some(line.id));
                    }
                },
                |ui| footer.then(|| buttons(ui, "Yes", "No")),
            );
        };
        let case = format!("{body:?}, footer {footer}, default {default:?}");
        for (ms, first) in [(0.0, true), (10.0, false), (500.0, false)] {
            let _ = run(&ctx, ms, vec![], |ui| show(ui.ctx(), first));
        }
        let out = run(&ctx, 510.0, vec![], |ui| show(ui.ctx(), false));
        let focused = ctx.memory(|m| m.focused()).map(|id| id.accesskit_id());
        let wanted = match expected {
            Some(name) => Some(node(&out, name).ok_or(name)?),
            None => field.get().map(|id| id.accesskit_id()),
        };
        assert_eq!(focused, wanted, "{case}");
        if body != Body::Field {
            continue;
        }
        // on from the field: the footer, the close button, and the field again
        for (n, name) in [Some("Yes"), Some("No"), Some("Shut"), None]
            .into_iter()
            .enumerate()
        {
            let ms = 520.0 + 10.0 * n as f64;
            let tab = strike(egui::Key::Tab, true);
            let _ = run(&ctx, ms, tab, |ui| show(ui.ctx(), false));
            // past the last widget egui finds the first one a pass later
            let out = run(&ctx, ms + 1.0, vec![], |ui| show(ui.ctx(), false));
            let at = ctx.memory(|m| m.focused()).map(|id| id.accesskit_id());
            let wanted = match name {
                Some(name) => Some(node(&out, name).ok_or(name)?),
                None => field.get().map(|id| id.accesskit_id()),
            };
            assert_eq!(at, wanted, "Tab {n}");
        }
    }
    Ok(())
}

/// The window's focus and dialog are its own: the same dialog closed in one viewport and open in
/// another stays open there.
#[test]
fn each_viewport_keeps_its_own_dialog() {
    let ctx = installed(&qdialog_breeze());
    let other = egui::ViewportId::from_hash_of("other");
    let mut shown = [0, 0];
    for n in 0..8 {
        for (at, viewport) in [egui::ViewportId::ROOT, other].into_iter().enumerate() {
            let mut input = egui::RawInput {
                viewport_id: viewport,
                time: Some(10.0 + 0.2 * f64::from(n)),
                focused: true,
                ..Default::default()
            };
            input.viewports = [egui::ViewportId::ROOT, other]
                .map(|id| (id, egui::ViewportInfo::default()))
                .into_iter()
                .collect();
            let _ = pass(&ctx, input, |ui| {
                let dialog = Dialog::new(egui::Id::unique("both")).open(at == 0);
                let there = dialog.show(ui.ctx(), |_| {}, |_| {}).is_some();
                shown[at] += usize::from(there);
            });
        }
    }
    assert!(shown[0] >= 8 && shown[1] == 0, "{shown:?}");
}

/// A dialog of a body so wide and high, in a window so large; its panel and its body's clip in
/// the last of some passes.
struct Wide {
    ctx: egui::Context,
    body: Cell<egui::Vec2>,
    title: Cell<&'static str>,
    ms: Cell<f64>,
}

impl Wide {
    fn new() -> Self {
        Self {
            ctx: installed(&qdialog_breeze()),
            body: Cell::new(egui::vec2(300.0, 60.0)),
            title: Cell::new("Title"),
            ms: Cell::new(0.0),
        }
    }

    /// One frame: the panel's and the body's clip's widths.
    fn frame(&self, window: egui::Vec2) -> Result<(f32, f32), &'static str> {
        self.ms.set(self.ms.get() + 16.0);
        let mut widths = None;
        let _ = sized(&self.ctx, self.ms.get(), vec![], window, |ui| {
            let mut clip = 0.0;
            let dialog = Dialog::new(egui::Id::unique("wide")).title(self.title.get());
            let shown = dialog.show(
                ui.ctx(),
                |ui| {
                    clip = ui.clip_rect().width();
                    let _ = ui.allocate_exact_size(self.body.get(), egui::Sense::hover());
                },
                |_| {},
            );
            widths = shown.map(|shown| (shown.response.rect.width(), clip));
        });
        widths.ok_or("no dialog")
    }
}

/// K189: the panel is as wide as its content while it is open too: it follows the window, and a
/// title and a body that get wider, in the frame they change in; narrower it gets as it opens
/// again.
#[test]
fn the_width_is_measured_again() -> TestResult {
    let wide = Wide::new();
    let window = egui::vec2(800.0, 600.0);
    let around = 18.0;
    for _ in 0..20 {
        wide.frame(window)?;
    }
    assert_eq!(wide.frame(window)?.0, 300.0 + around);
    for (body, expected) in [(400.0, 400.0), (200.0, 400.0)] {
        wide.body.set(egui::vec2(body, 60.0));
        for _ in 0..3 {
            assert_eq!(wide.frame(window)?.0, expected + around, "its body {body}");
        }
    }
    let narrow = egui::vec2(150.0, 600.0);
    assert_eq!(wide.frame(narrow)?.0, 150.0 - 16.0, "8 to each edge");
    assert_eq!(wide.frame(window)?.0, 400.0 + around, "wide again");
    wide.title
        .set("A title that is wider than the body is by far, and then some more");
    let titled = wide.frame(window)?.0;
    assert!(titled > 400.0 + around, "{titled}");
    assert_eq!(wide.frame(window)?.0, titled);

    wide.title.set("Title");
    for _ in 0..2 {
        let _ = sized(&wide.ctx, wide.ms.get(), vec![], window, |_| {});
    }
    wide.frame(window)?;
    assert_eq!(wide.frame(window)?.0, 200.0 + around, "opened again");
    Ok(())
}

/// A body higher than its room has the vertical bar beside it from the first frame on, its whole
/// width in sight: no bar across.
#[test]
fn a_tall_body_has_no_bar_across() -> TestResult {
    let wide = Wide::new();
    let window = egui::vec2(800.0, 600.0);
    wide.body.set(egui::vec2(300.0, 900.0));
    wide.frame(window)?;
    let mut panels = Vec::new();
    for _ in 0..30 {
        let (panel, clip) = wide.frame(window)?;
        assert!(clip >= 300.0, "{clip}: the body is cut off");
        panels.push(panel);
    }
    let bar = wide.ctx.global_style().spacing.scroll.allocated_width();
    assert!(bar > 0.0);
    let expected = 300.0 + 18.0 + bar;
    assert!(panels.iter().all(|w| *w == expected), "{panels:?}");
    Ok(())
}

/// A body that scrolls a part of itself ([`Dialog::scroll_body`]) has the window's room to keep
/// to, less the footer and its own padding, and the dialog has no bar of its own.
#[test]
fn a_body_that_scrolls_itself_has_the_room_to_keep_to() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let window = egui::vec2(400.0, 300.0);
    let mut seen = None;
    for ms in [0.0, 10.0, 20.0, 500.0] {
        let _ = sized(&ctx, ms, vec![], window, |ui| {
            let mut parts = None;
            let dialog = Dialog::new(egui::Id::unique("own")).scroll_body(false);
            let shown = dialog.show(
                ui.ctx(),
                |ui| {
                    let line = ui.label("Search").rect;
                    let rows = egui::ScrollArea::vertical().show(ui, |ui| {
                        for n in 0..100 {
                            let _ = ui.label(format!("Row {n}"));
                        }
                    });
                    parts = Some((line, rows.inner_rect, rows.content_size.y));
                },
                |ui| buttons(ui, "Yes", "No"),
            );
            seen = shown.map(|shown| shown.response.rect).zip(parts);
        });
    }
    let (panel, (line, rows, content)) = seen.ok_or("no dialog")?;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, window);
    assert!(screen.contains_rect(panel), "{panel:?} in the window");
    assert!(panel.contains_rect(line) && panel.contains_rect(rows));
    assert!(rows.height() > 0.0 && rows.height() < content, "{rows:?}");
    assert!(
        line.bottom() <= rows.top(),
        "the field stands over the rows"
    );
    Ok(())
}

/// A press outside the panel while a drop-down in it is open closes the list alone; the next one
/// closes the dialog.
#[test]
fn a_press_beside_an_open_list_closes_the_list_alone() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let closed = Cell::new(false);
    let field = Cell::new(egui::Rect::NOTHING);
    let show = |ui: &mut egui::Ui| {
        let dialog = Dialog::new(egui::Id::unique("list")).on_close(|| closed.set(true));
        let _ = dialog.show(
            ui.ctx(),
            |ui| {
                let shown = ComboBox::from_id_salt("fruit")
                    .selected_text("Apple")
                    .show_ui(ui, |ui| {
                        let _ = ui.selectable_label(true, "Apple");
                    });
                field.set(shown.response.rect);
            },
            |_| {},
        );
    };
    let click = |ms: f64, at: egui::Pos2| {
        let _ = run(&ctx, ms, enter(at), show);
        let _ = run(&ctx, ms + 1.0, press(at, true), show);
        let _ = run(&ctx, ms + 2.0, press(at, false), show);
        let _ = run(&ctx, ms + 3.0, vec![], show);
    };
    for ms in [0.0, 10.0, 500.0] {
        let _ = run(&ctx, ms, vec![], show);
    }
    click(600.0, field.get().center());
    assert!(egui::Popup::is_any_open(&ctx), "the list is open");
    let outside = egui::pos2(20.0, 580.0);
    click(1200.0, outside);
    assert!(!egui::Popup::is_any_open(&ctx), "the list is closed");
    assert!(!closed.get(), "and the dialog is not");
    click(1800.0, outside);
    assert!(closed.get(), "now it is");
    Ok(())
}

/// An Enter that opens a dialog again on its way out accepts nothing in it either; the next one
/// does.
#[test]
fn an_enter_that_opens_a_leaving_dialog_again_accepts_nothing() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let form = Form::default();
    form.default.set(Some(Choice::Accept));
    form.open.set(true);
    let show = |ui: &mut egui::Ui| {
        // the program opens it by the key itself, as the window under it takes none, and gives
        // the focus to a widget that lets Enter pass on
        if !form.open.get() && ui.input(|i| i.key_pressed(ENTER)) {
            form.open.set(true);
            if let Some(check) = form.id(At::CheckBox) {
                ui.memory_mut(|m| m.request_focus(check));
            }
        }
        form.show(ui.ctx());
    };
    for ms in [0.0, 10.0, 500.0] {
        let _ = run(&ctx, ms, vec![], show);
    }
    form.open.set(false);
    let _ = run(&ctx, 600.0, vec![], show);
    let _ = run(&ctx, 650.0, strike(ENTER, true), show);
    assert!(form.open.get(), "opened again");
    for ms in [660.0, 670.0, 1200.0] {
        let _ = run(&ctx, ms, vec![], show);
    }
    assert_eq!(*form.choices.borrow(), []);
    assert_eq!(ctx.memory(|m| m.focused()), form.id(At::CheckBox));
    let _ = run(&ctx, 1300.0, strike(ENTER, true), show);
    let _ = run(&ctx, 1310.0, vec![], show);
    assert_eq!(*form.choices.borrow(), [Choice::Accept]);
    Ok(())
}

/// While a drop-down is open in a dialog with a default button, Enter chooses its row, and
/// presses the button too where `combo_box.list_enter_reaches_parent` says so; Escape closes the
/// list alone; after it the dialog has both keys again.
#[test]
fn an_open_list_takes_enter_and_escape_from_the_dialog() -> TestResult {
    open_list_in_a_dialog(&qdialog_breeze(), &[Choice::Accept])?;
    open_list_in_a_dialog(&NtTheme::preset(Preset::Adwaita), &[])
}

fn open_list_in_a_dialog(theme: &NtTheme, accepted: &[Choice]) -> TestResult {
    let ctx = installed(theme);
    let (closed, picked) = (Cell::new(0), Cell::new(0));
    let choices = RefCell::new(Vec::new());
    let field = Cell::new(egui::Rect::NOTHING);
    let row = Cell::new(None);
    let show = |ui: &mut egui::Ui| {
        let dialog = Dialog::new(egui::Id::unique("list"))
            .default_button(Choice::Accept)
            .on_close(|| closed.set(closed.get() + 1));
        let _ = dialog.show(
            ui.ctx(),
            |ui| {
                let shown = ComboBox::from_id_salt("fruit")
                    .selected_text("Apple")
                    .show_ui(ui, |ui| {
                        let pear = ui.selectable_label(false, "Pear");
                        row.set(Some(pear.id));
                        if pear.clicked() {
                            picked.set(picked.get() + 1);
                            // egui closes the list itself on a click of the pointer alone
                            ui.close();
                        }
                    });
                field.set(shown.response.rect);
            },
            |ui| choices.borrow_mut().extend(buttons(ui, "Yes", "No")),
        );
    };
    let ms = Cell::new(0.0);
    let step = |events: Vec<egui::Event>| {
        ms.set(ms.get() + 100.0);
        let _ = run(&ctx, ms.get(), events, show);
    };
    let settle = || (0..5).for_each(|_| step(vec![]));
    let open = || {
        let at = field.get().center();
        step(enter(at));
        step(press(at, true));
        step(press(at, false));
        settle();
        assert!(egui::Popup::is_any_open(&ctx), "the list is open");
    };
    settle();

    open();
    let pear = row.get().ok_or("no row")?;
    ctx.memory_mut(|m| m.request_focus(pear));
    step(vec![]);
    step(strike(ENTER, true));
    settle();
    assert_eq!(picked.get(), 1, "the row is chosen");
    assert_eq!(*choices.borrow(), accepted, "the dialog");
    assert!(!egui::Popup::is_any_open(&ctx));

    open();
    step(strike(egui::Key::Escape, true));
    settle();
    assert!(!egui::Popup::is_any_open(&ctx), "Escape closes the list");
    assert_eq!(closed.get(), 0, "and not the dialog");
    step(strike(egui::Key::Escape, true));
    assert_eq!(closed.get(), 1, "the next one does");
    Ok(())
}

/// The Enter that closes an open list of rows the application adds (`combo_box::row`) passes on
/// to the dialog only where a row with the keyboard's focus took it: with the focus still on the
/// drop-down, the pointer over another row or not, it is the drop-down's, which shuts the list
/// with nothing chosen, and the dialog does not take the old value.
#[test]
fn an_enter_no_row_took_does_not_accept_the_dialog() -> TestResult {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum By {
        Nothing,
        Pointer,
        Arrows,
    }
    for by in [By::Nothing, By::Pointer, By::Arrows] {
        let ctx = installed(&qdialog_breeze());
        let choices = RefCell::new(Vec::new());
        let fruit = Cell::new(0);
        let field = Cell::new(egui::Id::NULL);
        let pear = Cell::new(None);
        let show = |ui: &mut egui::Ui| {
            let dialog = Dialog::new(egui::Id::unique("list")).default_button(Choice::Accept);
            let _ = dialog.show(
                ui.ctx(),
                |ui| {
                    let shown = ComboBox::from_id_salt("fruit")
                        .selected_text(["Apple", "Pear"][fruit.get()])
                        .show_ui(ui, |ui| {
                            for (i, name) in ["Apple", "Pear"].into_iter().enumerate() {
                                let row = combo_box::row(ui, i == fruit.get(), name);
                                if i == 1 {
                                    pear.set(Some((row.id, row.rect)));
                                }
                                if row.clicked() {
                                    fruit.set(i);
                                    ui.close();
                                }
                            }
                        });
                    field.set(shown.response.id);
                },
                |ui| choices.borrow_mut().extend(buttons(ui, "Yes", "No")),
            );
        };
        let ms = Cell::new(0.0);
        let step = |events: Vec<egui::Event>| {
            ms.set(ms.get() + 100.0);
            let _ = run(&ctx, ms.get(), events, show);
        };
        let focused = || ctx.memory(|m| m.focused());
        (0..3).for_each(|_| step(vec![]));
        for _ in 0..6 {
            if focused() != Some(field.get()) {
                step(strike(egui::Key::Tab, true));
            }
        }
        assert_eq!(focused(), Some(field.get()), "{by:?}: the premise");
        step(strike(egui::Key::Space, true));
        (0..5).for_each(|_| step(vec![]));
        assert!(egui::Popup::is_any_open(&ctx), "{by:?}: the list is open");
        let (id, rect) = pear.get().ok_or("no row")?;
        match by {
            By::Nothing => {}
            By::Pointer => step(enter(rect.center())),
            By::Arrows => {
                for _ in 0..3 {
                    if focused() != Some(id) {
                        step(strike(egui::Key::ArrowDown, true));
                        step(vec![]);
                    }
                }
                assert_eq!(focused(), Some(id), "the arrows reach the row");
            }
        }
        step(vec![]);
        step(strike(ENTER, true));
        (0..3).for_each(|_| step(vec![]));
        assert!(!egui::Popup::is_any_open(&ctx), "{by:?}: the list closes");
        let (row, accepted) = if by == By::Arrows {
            (1, vec![Choice::Accept])
        } else {
            (0, vec![])
        };
        assert_eq!(fruit.get(), row, "{by:?}: the row");
        assert_eq!(*choices.borrow(), accepted, "{by:?}: the dialog");
        step(strike(ENTER, true));
        step(vec![]);
        let again = [Choice::Accept].repeat(accepted.len() + 1);
        assert_eq!(*choices.borrow(), again, "{by:?}: an Enter after it");
    }
    Ok(())
}

/// The Enter that chooses the text row of a drop-down of colours, which asks the application for
/// a colour, is not the dialog's, though `combo_box.list_enter_reaches_parent` passes on the one
/// that chooses a colour: in a drop-down that knows its rows and in one whose rows the
/// application adds.
#[test]
fn an_enter_that_asks_for_a_colour_does_not_accept_the_dialog() -> TestResult {
    let colors = [egui::Color32::RED, egui::Color32::BLUE];
    for (known, custom) in [(true, true), (true, false), (false, true), (false, false)] {
        let ctx = installed(&qdialog_breeze());
        let choices = RefCell::new(Vec::new());
        let chosen = Cell::new(1);
        let field = Cell::new(egui::Id::NULL);
        let rows = RefCell::new(Vec::new());
        let show = |ui: &mut egui::Ui| {
            let dialog = Dialog::new(egui::Id::unique("colour")).default_button(Choice::Accept);
            let body = |ui: &mut egui::Ui| {
                let combo = ComboBox::from_id_salt("colors");
                let response = if known {
                    let mut row = chosen.get();
                    let shown = combo.show_index(ui, &mut row, 3, |row| match row {
                        0 => combo_box::Item::new("Custom"),
                        row => colors[row - 1].into(),
                    });
                    chosen.set(row);
                    shown
                } else {
                    let shown = combo.show_ui(ui, |ui| {
                        rows.borrow_mut().clear();
                        for n in 0..3 {
                            let on = chosen.get() == n;
                            let row = match n {
                                0 => combo_box::color_text_row(ui, on, "Custom", None),
                                n => combo_box::color_row(ui, on, colors[n - 1]),
                            };
                            rows.borrow_mut().push(row.id);
                            if row.clicked() {
                                chosen.set(n);
                                ui.close();
                            }
                        }
                    });
                    shown.response
                };
                field.set(response.id);
            };
            let _ = dialog.show(ui.ctx(), body, |ui| {
                choices.borrow_mut().extend(buttons(ui, "Yes", "No"));
            });
        };
        let ms = Cell::new(0.0);
        let step = |events: Vec<egui::Event>| {
            ms.set(ms.get() + 100.0);
            let _ = run(&ctx, ms.get(), events, show);
        };
        let settle = || (0..4).for_each(|_| step(vec![]));
        settle();
        ctx.memory_mut(|m| m.request_focus(field.get()));
        settle();
        step(strike(egui::Key::F4, true));
        settle();
        assert!(egui::Popup::is_any_open(&ctx), "{known}: the list is open");
        let row = if custom { 0 } else { 2 };
        if known {
            let key = if custom {
                egui::Key::Home
            } else {
                egui::Key::End
            };
            step(strike(key, true));
        } else {
            let id = *rows.borrow().get(row).ok_or("no row")?;
            ctx.memory_mut(|m| m.request_focus(id));
        }
        step(vec![]);
        step(strike(ENTER, true));
        settle();
        let case = format!("known {known}, custom {custom}");
        assert!(!egui::Popup::is_any_open(&ctx), "{case}: the list closes");
        assert_eq!(chosen.get(), row, "{case}: the row");
        let accepted = !choices.borrow().is_empty();
        assert_eq!(accepted, !custom, "{case}: the dialog");
    }
    Ok(())
}

/// The Enter that chooses a row of a drop-down that knows its rows, a field's or not, presses
/// the dialog's default button where `combo_box.list_enter_reaches_parent` says so: kde-breeze,
/// and adwaita with `QComboBox`'s keys stated by a patch (F4 opens the list) and that datum not.
#[test]
fn the_enter_of_a_list_presses_the_default_button_where_stated() {
    for (preset, editable) in [
        (Preset::KdeBreeze, false),
        (Preset::KdeBreeze, true),
        (Preset::Adwaita, false),
        (Preset::Adwaita, true),
    ] {
        let theme = patched_theme(
            preset,
            &format!("[widgets.combo_box]\ninteraction = \"q_combo_box\"\n{QDIALOG}"),
        );
        let ctx = installed(&theme);
        let choices = RefCell::new(Vec::new());
        let fruit = RefCell::new((0, "Apple".to_owned()));
        let field = Cell::new(egui::Id::NULL);
        let show = |ui: &mut egui::Ui| {
            let dialog = Dialog::new(egui::Id::unique("list")).default_button(Choice::Accept);
            let _ = dialog.show(
                ui.ctx(),
                |ui| {
                    let combo = ComboBox::from_id_salt("fruit");
                    let (row, text) = &mut *fruit.borrow_mut();
                    let get = |row: usize| ["Apple", "Pear"][row];
                    let shown = if editable {
                        combo.show_editable(ui, text, 2, get).response
                    } else {
                        combo.show_index(ui, row, 2, get)
                    };
                    field.set(shown.id);
                },
                |ui| choices.borrow_mut().extend(buttons(ui, "Yes", "No")),
            );
        };
        let mut ms = 0.0;
        let mut step = |events: Vec<egui::Event>| {
            ms += 100.0;
            let _ = run(&ctx, ms, events, show);
        };
        (0..5).for_each(|_| step(vec![]));
        ctx.memory_mut(|m| m.request_focus(field.get()));
        step(vec![]);
        for key in [egui::Key::F4, egui::Key::ArrowDown, ENTER] {
            step(strike(key, true));
            step(vec![]);
        }
        let (row, text) = fruit.borrow().clone();
        assert!(row == 1 || text == "Pear", "{preset:?}, {editable}");
        let accepted = choices.borrow().contains(&Choice::Accept);
        assert_eq!(accepted, preset == Preset::KdeBreeze, "{editable}");
    }
}

/// A space is typed in a search field that an open list holds in a dialog, and an Enter there
/// presses nothing.
#[test]
fn a_space_is_typed_in_the_search_field_of_an_open_list() -> TestResult {
    let ctx = installed(&qdialog_breeze());
    let (text, choices) = (RefCell::new(String::new()), RefCell::new(Vec::new()));
    let (opener, search) = (Cell::new(egui::Id::NULL), Cell::new(None));
    let show = |ui: &mut egui::Ui| {
        let dialog = Dialog::new(egui::Id::unique("search")).default_button(Choice::Accept);
        let _ = dialog.show(
            ui.ctx(),
            |ui| {
                let list = ComboBox::from_id_salt("fruit")
                    .selected_text("Apple")
                    .show_ui(ui, |ui| {
                        let field = ui.text_edit_singleline(&mut *text.borrow_mut());
                        search.set(Some(field.id));
                        let _ = combo_box::row(ui, true, "Apple");
                    });
                opener.set(list.response.id);
            },
            |ui| choices.borrow_mut().extend(buttons(ui, "Yes", "No")),
        );
    };
    let ms = Cell::new(0.0);
    let step = |events: Vec<egui::Event>| {
        ms.set(ms.get() + 100.0);
        let _ = run(&ctx, ms.get(), events, show);
    };
    let settle = || (0..4).for_each(|_| step(vec![]));
    settle();
    ctx.memory_mut(|m| m.request_focus(opener.get()));
    settle();
    step(strike(egui::Key::F4, true));
    settle();
    let field = search.get().ok_or("the list is open")?;
    ctx.memory_mut(|m| m.request_focus(field));
    step(vec![]);
    for (key, typed) in [
        (egui::Key::A, "a"),
        (egui::Key::Space, " "),
        (egui::Key::B, "b"),
    ] {
        let mut events = strike(key, true);
        events.push(egui::Event::Text(typed.to_owned()));
        step(events);
    }
    assert_eq!(*text.borrow(), "a b");
    assert_eq!(ctx.memory(|m| m.focused()), Some(field));
    step(strike(ENTER, true));
    settle();
    assert!(choices.borrow().is_empty(), "{:?}", choices.borrow());
    Ok(())
}

/// Of two dialogs, one over the other, Escape closes the upper one, and the next Escape the
/// other.
#[test]
fn escape_closes_the_upper_of_two_dialogs() {
    let ctx = installed(&qdialog_breeze());
    let open = [Cell::new(true), Cell::new(false)];
    let show = |ui: &mut egui::Ui| {
        for (n, open) in open.iter().enumerate() {
            let dialog = Dialog::new(egui::Id::unique(("upper", n))).open(open.get());
            let body = |ui: &mut egui::Ui| {
                let _ = ui.add(Button::new("Go"));
            };
            let _ = dialog
                .on_close(|| open.set(false))
                .show(ui.ctx(), body, |_| {});
        }
    };
    let ms = Cell::new(0.0);
    let step = |events: Vec<egui::Event>| {
        ms.set(ms.get() + 100.0);
        let _ = run(&ctx, ms.get(), events, show);
    };
    let settle = || (0..5).for_each(|_| step(vec![]));
    settle();
    open[1].set(true);
    settle();
    for expected in [[true, false], [false, false]] {
        step(strike(egui::Key::Escape, true));
        settle();
        assert_eq!([open[0].get(), open[1].get()], expected);
    }
}

/// The theme changes from light to dark while the dialog is open: it stays, in the dark panel's
/// fill, with no way in again.
#[test]
fn a_dialog_follows_a_change_to_dark() -> TestResult {
    let theme = qdialog_breeze();
    let ctx = installed(&theme);
    let panel = |ms: f64| {
        let mut place = None;
        let out = run(&ctx, ms, vec![], |ui| {
            let dialog = Dialog::new(egui::Id::unique("dark")).title("Title");
            let shown = dialog.show(ui.ctx(), |ui| ui.label("Body"), |_| {});
            place = shown.map(|shown| shown.response.rect);
        });
        let mut panels = rects(&out).into_iter().filter(|r| Some(r.rect) == place);
        let shown = panels.find(|r| r.fill.a() == 255);
        shown.map(|r| r.fill).ok_or("no panel")
    };
    let fill = |r: &Resolved| {
        crate::reads::fill(&r.dialog.panel, "dialog.panel", &mut Vec::new()).ok_or("no fill")
    };
    for ms in [0.0, 10.0, 500.0] {
        let _ = panel(ms);
    }
    assert_eq!(panel(510.0)?, fill(&light(&theme))?);
    ctx.set_theme(egui::Theme::Dark);
    let _ = panel(520.0);
    let dark = theme.resolve(&ThemeContext::dark());
    assert_eq!(panel(521.0)?, fill(&dark)?);
    Ok(())
}

/// A dialog with a default button, its body a text and its footer [`buttons`], shown in `ctx` at
/// `ms` with `events`: the choice its footer made in that pass, and the pass's output.
fn kirigami_pass(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
) -> (Option<Choice>, egui::FullOutput) {
    let choice = Cell::new(None);
    let out = run(ctx, ms, events, |ui| {
        let _ = Dialog::new(egui::Id::unique("kirigami"))
            .title("Kirigami")
            .on_close(|| {})
            .default_button(Choice::Accept)
            .show(
                ui.ctx(),
                |ui| {
                    ui.label("Text");
                },
                |ui| {
                    if let Some(made) = buttons(ui, "Yes", "No") {
                        choice.set(Some(made));
                    }
                },
            );
    });
    (choice.get(), out)
}

/// The choice `events` make in a pass at `ms` or in the pass after it.
fn kirigami_made(ctx: &egui::Context, ms: f64, events: Vec<egui::Event>) -> Option<Choice> {
    let (made, _) = kirigami_pass(ctx, ms, events);
    made.or(kirigami_pass(ctx, ms + 5.0, vec![]).0)
}

/// Under kde-breeze's `dialog.interaction` `KirigamiDialog` (K234, K377) the focus is on the
/// dialog itself as it opens, on none of its widgets; Return presses no button, the default one
/// neither, with the focus on the dialog or on a footer button, whose own push buttons take no
/// Enter (core round 66's review, S2); Space presses that button at its release (K177).
#[test]
fn under_kirigami_return_presses_no_button() -> TestResult {
    use native_theme_egui::native_theme::DialogInteraction;
    let theme = NtTheme::preset(Preset::KdeBreeze);
    assert_eq!(
        light(&theme).dialog.interaction,
        Some(DialogInteraction::KirigamiDialog)
    );
    let ctx = installed(&theme);
    let mut out = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        out = Some(kirigami_pass(&ctx, ms, vec![]).1);
    }
    let out = out.ok_or("no pass")?;
    assert_eq!(ctx.memory(|m| m.focused()), None, "the dialog itself");
    assert_eq!(
        kirigami_made(&ctx, 520.0, strike(ENTER, true)),
        None,
        "Return on the dialog"
    );
    let no = node(&out, "No").ok_or("no No")?;
    let mut at = None;
    for n in 0..4 {
        let ms = 540.0 + 20.0 * f64::from(n);
        let _ = kirigami_pass(&ctx, ms, strike(egui::Key::Tab, true));
        let _ = kirigami_pass(&ctx, ms + 10.0, vec![]);
        at = ctx.memory(|m| m.focused()).map(|id| id.accesskit_id());
        if at == Some(no) {
            break;
        }
    }
    assert_eq!(at, Some(no), "Tab reaches No");
    assert_eq!(
        kirigami_made(&ctx, 640.0, strike(ENTER, true)),
        None,
        "Return on No"
    );
    assert_eq!(
        kirigami_made(&ctx, 660.0, strike(egui::Key::Space, true)),
        Some(Choice::Reject),
        "Space on No"
    );
    Ok(())
}

/// Where the theme states no `dialog.interaction` (adwaita) the dialog's keys and focus are
/// egui's `Modal`'s: it gives no widget of it the focus as it opens, and an Enter presses no
/// default button.
#[test]
fn under_none_the_dialog_is_egui_modals() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&theme).dialog.interaction, None);
    let ctx = installed(&theme);
    for ms in [0.0, 10.0, 500.0, 510.0] {
        let _ = kirigami_pass(&ctx, ms, vec![]);
    }
    assert_eq!(ctx.memory(|m| m.focused()), None, "no widget focused");
    assert_eq!(
        kirigami_made(&ctx, 520.0, strike(ENTER, true)),
        None,
        "Enter presses no default button"
    );
    Ok(())
}

/// A press of `key` with `modifiers`, with its release.
fn struck(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .to_vec()
}

/// A press of `key` with Shift, with its release.
fn shifted(key: egui::Key) -> Vec<egui::Event> {
    struck(key, egui::Modifiers::SHIFT)
}

/// Under `KirigamiDialog` Return and Enter with Shift or Alt press no button that has the focus,
/// a footer button or the close button; Space presses it (kde-more.md K1012).
#[test]
fn under_kirigami_enter_with_shift_or_alt_presses_no_button() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    for ms in [0.0, 10.0, 500.0, 510.0] {
        let _ = kirigami_pass(&ctx, ms, vec![]);
    }
    // Tab twice from the dialog itself: No (K943)
    for ms in [520.0, 540.0] {
        let _ = kirigami_pass(&ctx, ms, strike(egui::Key::Tab, true));
        let _ = kirigami_pass(&ctx, ms + 10.0, vec![]);
    }
    for (ms, modifiers) in [
        (600.0, egui::Modifiers::SHIFT),
        (620.0, egui::Modifiers::ALT),
    ] {
        assert_eq!(
            kirigami_made(&ctx, ms, struck(ENTER, modifiers)),
            None,
            "{modifiers:?}+Enter on No"
        );
    }
    assert_eq!(
        kirigami_made(&ctx, 700.0, strike(egui::Key::Space, true)),
        Some(Choice::Reject),
        "Space on No"
    );
    Ok(())
}

/// A dialog titled "Body" whose body is a push button "Body" and whose footer is [`buttons`],
/// with no default button and a close button where `closable`, shown in `ctx` at `ms` with
/// `events`.
fn body_pass(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
    closable: bool,
) -> egui::FullOutput {
    body_pass_open(ctx, ms, events, closable, true)
}

/// [`body_pass`], the dialog `open` or not.
fn body_pass_open(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
    closable: bool,
    open: bool,
) -> egui::FullOutput {
    run(ctx, ms, events, |ui| {
        let mut dialog = Dialog::new(egui::Id::unique("body dialog"))
            .title("Body")
            .open(open);
        if closable {
            dialog = dialog.on_close(|| {});
        }
        let _ = dialog.show(
            ui.ctx(),
            |ui| {
                let _ = ui.add(Button::new("Body"));
            },
            |ui| {
                let _ = buttons(ui, "Yes", "No");
            },
        );
    })
}

/// The accessible node of the widget with the focus.
fn focused_node(ctx: &egui::Context) -> Option<egui::accesskit::NodeId> {
    ctx.memory(|m| m.focused()).map(|id| id.accesskit_id())
}

/// The nodes `events` give the focus to, one pass with them and one after each, from `ms` on.
fn walk(
    ctx: &egui::Context,
    ms: f64,
    steps: &[Vec<egui::Event>],
    closable: bool,
) -> Vec<Option<egui::accesskit::NodeId>> {
    let mut at = ms;
    let mut seen = Vec::new();
    for events in steps {
        let _ = body_pass(ctx, at, events.clone(), closable);
        let _ = body_pass(ctx, at + 10.0, vec![], closable);
        seen.push(focused_node(ctx));
        at += 20.0;
    }
    seen
}

/// The opened dialog of [`body_pass`] in `ctx`, and its nodes "Yes", "No", "Close" (where
/// `closable`) and "Body".
fn opened_body(
    ctx: &egui::Context,
    closable: bool,
) -> Result<[Option<egui::accesskit::NodeId>; 4], String> {
    let mut out = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        out = Some(body_pass(ctx, ms, vec![], closable));
    }
    let out = out.ok_or("no pass")?;
    let close = node(&out, "Close");
    if closable && close.is_none() {
        return Err("no Close".to_owned());
    }
    let found = |name: &str| node(&out, name).ok_or_else(|| format!("no {name}"));
    Ok([
        Some(found("Yes")?),
        Some(found("No")?),
        close,
        Some(found("Body")?),
    ])
}

/// Under kde-breeze's `dialog.interaction` `KirigamiDialog` Tab goes from the dialog itself to
/// the footer's buttons from the leading side, then to the title's close button, then to the
/// body, and round again; Shift+Tab the other way (kde-more.md K943), where egui's own order is
/// the order of laying out, the close button first.
#[test]
fn under_kirigami_tab_goes_to_the_footer_the_close_button_and_the_body_round() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let [yes, no, close, body] = opened_body(&ctx, true)?;
    assert_eq!(focused_node(&ctx), None, "the dialog itself");
    let tab = strike(egui::Key::Tab, true);
    let tabs = walk(&ctx, 520.0, &vec![tab; 5], true);
    assert_eq!(tabs, [yes, no, close, body, yes], "Tab");
    let back = walk(&ctx, 640.0, &vec![shifted(egui::Key::Tab); 4], true);
    assert_eq!(back, [body, close, no, yes], "Shift+Tab");
    Ok(())
}

/// A Kirigami dialog whose body is a table of three rows and two columns, shown in `ctx` at `ms`
/// with `events`: its cells' places.
#[cfg(feature = "tables")]
fn table_dialog_pass(ctx: &egui::Context, ms: f64, events: Vec<egui::Event>) -> Vec<egui::Rect> {
    use crate::table::{self as tables, Rows, Table};
    let mut cells = Vec::new();
    let _ = run(ctx, ms, events, |ui| {
        let _ = Dialog::new(egui::Id::unique("table dialog"))
            .title("Table")
            .on_close(|| {})
            .show(
                ui.ctx(),
                |ui| {
                    Table::new(ui).row_count(3).show(|builder, look| {
                        let builder = builder
                            .sense(egui::Sense::click())
                            .min_scrolled_height(120.0)
                            .max_scroll_height(120.0);
                        look.columns(builder, [tables::Column::exact(80.0); 2])
                            .header(look.header_height(), |mut row| {
                                let _ = look.title(&mut row, "0", None);
                                let _ = look.title(&mut row, "1", None);
                            })
                            .body(|mut body| {
                                let rows: Rows<'_> = look.body(&mut body);
                                body.rows(look.row_height(), 3, |row| {
                                    let i = row.index();
                                    let _ = rows.row(row, false, |row| {
                                        look.each_col(row, 2, |row, j| {
                                            let (_, cell) = row.col(|ui| {
                                                ui.label(format!("{i}, {j}"));
                                            });
                                            cells.push(cell.rect);
                                        });
                                    });
                                });
                            });
                    });
                },
                |ui| {
                    let _ = buttons(ui, "Yes", "No");
                },
            );
    });
    cells
}

/// Q51 (kde-more.md K1099): under `KirigamiDialog` a table under `list.interaction`
/// `QtItemView` keeps Tab and Shift+Tab: the dialog's round never takes the focus out of it, as
/// it does from every other widget of the body.
#[cfg(feature = "tables")]
#[test]
fn under_kirigami_a_table_in_the_dialog_keeps_tab() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let mut ms = 0.0;
    let mut step = |events: Vec<egui::Event>| {
        ms += 20.0;
        let mut shown = table_dialog_pass(&ctx, ms, events);
        for _ in 0..3 {
            ms += 20.0;
            shown = table_dialog_pass(&ctx, ms, vec![]);
        }
        shown
    };
    let cells = step(vec![]);
    let cell = cells
        .iter()
        .filter(|cell| cell.is_finite())
        .nth(2)
        .copied()
        .ok_or(format!("the table's cells, laid: {cells:?}"))?;
    let press = |pressed: bool| egui::Event::PointerButton {
        pos: cell.center(),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = step(vec![egui::Event::PointerMoved(cell.center()), press(true)]);
    let _ = step(vec![press(false)]);
    // the table's body: every cell laid, finite
    let body = cells
        .iter()
        .filter(|cell| cell.is_finite())
        .fold(egui::Rect::NOTHING, |all, cell| all.union(*cell));
    let in_table = |ctx: &egui::Context| {
        ctx.memory(|m| m.focused())
            .and_then(|id| ctx.read_response(id))
            .map(|r| r.rect)
            .filter(|rect| body.contains(rect.center()))
    };
    in_table(&ctx).ok_or("the click focuses the table")?;
    for (i, events) in [
        strike(egui::Key::Tab, true),
        strike(egui::Key::Tab, true),
        shifted(egui::Key::Tab),
        strike(egui::Key::Tab, true),
        strike(egui::Key::Tab, true),
        strike(egui::Key::Tab, true),
        strike(egui::Key::Tab, true),
    ]
    .into_iter()
    .enumerate()
    {
        let _ = step(events);
        let focused = ctx.memory(|m| m.focused());
        assert!(
            in_table(&ctx).is_some(),
            "key {i}: the focus stays in the table {body:?}, not on {focused:?}"
        );
    }
    Ok(())
}

/// Under `KirigamiDialog` Left and Right step the footer's current button, the first at the
/// opening, which Tab does not move, toward that side, with no going round, and focus it; on the
/// close button or in the body no arrow moves the focus (kde-more.md K964: Cancel focused by
/// Tab, Left does nothing, Right makes Cancel current, Left then gives OK).
#[test]
fn under_kirigami_the_arrows_step_the_footers_current_button() -> TestResult {
    let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
    let [yes, no, close, body] = opened_body(&ctx, true)?;
    let tab = strike(egui::Key::Tab, true);
    let left = strike(egui::Key::ArrowLeft, true);
    let right = strike(egui::Key::ArrowRight, true);
    let steps = [
        tab.clone(),
        tab.clone(),
        left.clone(),
        right.clone(),
        right.clone(),
        left.clone(),
        left.clone(),
    ];
    let seen = walk(&ctx, 520.0, &steps, true);
    assert_eq!(seen, [yes, no, no, no, no, yes, yes], "the footer");
    let steps = [
        tab.clone(),
        tab.clone(),
        right.clone(),
        strike(egui::Key::ArrowDown, true),
        tab,
        left,
        strike(egui::Key::ArrowUp, true),
    ];
    let seen = walk(&ctx, 700.0, &steps, true);
    assert_eq!(
        seen,
        [no, close, close, close, body, body, body],
        "the close button and the body"
    );
    Ok(())
}

/// Under `dialog.interaction` `QDialog` the arrows on a push button move the focus along the Tab
/// order, going round: Right and Down to the next, Left and Up to the one before; right to left
/// Left and Right swap (kde-more.md K959). egui's own arrows move it by place.
#[test]
fn under_qdialog_the_arrows_on_a_push_button_follow_the_tab_order() -> TestResult {
    use native_theme_egui::native_theme::Direction;
    let ctx = installed(&qdialog_breeze());
    let [yes, no, _, body] = opened_body(&ctx, false)?;
    assert_eq!(focused_node(&ctx), body, "the first stop");
    let steps = [
        strike(egui::Key::ArrowRight, true),
        strike(egui::Key::ArrowDown, true),
        strike(egui::Key::ArrowRight, true),
        strike(egui::Key::ArrowUp, true),
        strike(egui::Key::ArrowLeft, true),
    ];
    let seen = walk(&ctx, 520.0, &steps, false);
    assert_eq!(seen, [yes, no, body, no, yes], "left to right");
    let rtl = installed_atlas(&atlas_of(&qdialog_breeze(), |c| {
        c.with_direction(Direction::Rtl)
    }));
    let [yes, no, _, body] = opened_body(&rtl, false)?;
    assert_eq!(focused_node(&rtl), body, "the first stop, right to left");
    // right to left the footer is laid out No, Yes
    let steps = [
        strike(egui::Key::ArrowLeft, true),
        strike(egui::Key::ArrowLeft, true),
        strike(egui::Key::ArrowRight, true),
        strike(egui::Key::ArrowDown, true),
    ];
    let seen = walk(&rtl, 520.0, &steps, false);
    assert_eq!(seen, [no, yes, no, yes], "right to left");
    Ok(())
}

/// Closes the dialog of [`body_pass`] in `ctx` from `ms` on, with `events` in the last pass it is
/// open in, opens it again and gives the focus it then has.
fn reopened(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
) -> Option<egui::accesskit::NodeId> {
    let _ = body_pass(ctx, ms, events, true);
    for n in 1..4 {
        let _ = body_pass_open(ctx, ms + 10.0 * f64::from(n), vec![], true, false);
    }
    for n in 4..8 {
        let _ = body_pass(ctx, ms + 10.0 * f64::from(n), vec![], true);
    }
    focused_node(ctx)
}

/// Under `KirigamiDialog` a dialog opened again gives the focus to what had it at the close: the
/// close button and a body widget again, OK (the accept button) for any footer button, by any way
/// of closing, Escape too; at its first opening to none of its widgets (kde-more.md K939, K1011).
#[test]
fn under_kirigami_a_dialog_opened_again_focuses_where_it_closed() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let [yes, no, close, body] = opened_body(&ctx, true)?;
    assert_eq!(focused_node(&ctx), None, "the first opening");
    let tab = || strike(egui::Key::Tab, true);
    // Tab twice: No, a footer button
    let _ = walk(&ctx, 520.0, &[tab(), tab()], true);
    assert_eq!(focused_node(&ctx), no, "the case");
    assert_eq!(reopened(&ctx, 600.0, vec![]), yes, "a footer button: OK");
    // from OK, Tab twice: the close button
    let _ = walk(&ctx, 700.0, &[tab(), tab()], true);
    assert_eq!(focused_node(&ctx), close, "the case");
    assert_eq!(reopened(&ctx, 800.0, vec![]), close, "the close button");
    // from the close button, Tab: the body's button, the dialog closed by Escape
    let _ = walk(&ctx, 900.0, &[tab()], true);
    assert_eq!(focused_node(&ctx), body, "the case");
    let escape = strike(egui::Key::Escape, true);
    assert_eq!(
        reopened(&ctx, 1000.0, escape),
        body,
        "a body widget, by Escape"
    );
    Ok(())
}

/// One pass of a Kirigami dialog whose body holds a [`crate::links::hyperlink`]: the choice the
/// footer made, the link's id, and the pass's output.
fn link_pass(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
) -> (Option<Choice>, Option<egui::Id>, egui::FullOutput) {
    let choice = Cell::new(None);
    let link = Cell::new(None);
    let out = run(ctx, ms, events, |ui| {
        let _ = Dialog::new(egui::Id::unique("link dialog"))
            .title("Link")
            .on_close(|| {})
            .show(
                ui.ctx(),
                |ui| {
                    let added = ui.add(crate::links::hyperlink(ui, "Link", LINK_URL));
                    link.set(Some(added.id));
                },
                |ui| {
                    if let Some(made) = buttons(ui, "Yes", "No") {
                        choice.set(Some(made));
                    }
                },
            );
    });
    (choice.get(), link.get(), out)
}

/// The URL of [`link_pass`]'s link.
const LINK_URL: &str = "https://example.com/";

/// Under `KirigamiDialog` a link in the body is a Tab stop after the footer's buttons and the
/// close button; Return and Space on it open its URL, and the dialog neither accepts nor closes
/// (kde-more.md K989).
#[test]
fn under_kirigami_a_body_link_is_a_tab_stop_that_return_opens() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let mut link = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        link = link_pass(&ctx, ms, vec![]).1;
    }
    let link = link.ok_or("no link")?;
    // Yes, No, Close, then the link
    let mut at = 520.0;
    for _ in 0..4 {
        let _ = link_pass(&ctx, at, strike(egui::Key::Tab, true));
        let _ = link_pass(&ctx, at + 10.0, vec![]);
        at += 20.0;
    }
    assert_eq!(ctx.memory(|m| m.focused()), Some(link), "the fourth stop");
    let opened = |out: &egui::FullOutput| {
        out.platform_output.commands.iter().any(
            |command| matches!(command, egui::OutputCommand::OpenUrl(open) if open.url == LINK_URL),
        )
    };
    for (ms, key) in [(700.0, ENTER), (750.0, egui::Key::Space)] {
        let (made, _, out) = link_pass(&ctx, ms, strike(key, true));
        let (after, _, _) = link_pass(&ctx, ms + 10.0, vec![]);
        assert!(opened(&out), "{key:?} opens the link");
        assert_eq!(made.or(after), None, "{key:?}: no choice");
        assert_eq!(
            ctx.memory(|m| m.focused()),
            Some(link),
            "{key:?}: still open"
        );
    }
    Ok(())
}

/// One pass of a closable Kirigami dialog whose body holds a field of one line and after it a
/// field of many lines that keeps Tab (`egui::TextEdit::lock_focus`), with the texts of `texts`,
/// and whose footer is [`buttons`]: the two fields' ids, and the pass's output.
fn area_pass(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
    texts: &RefCell<(String, String)>,
) -> (Option<(egui::Id, egui::Id)>, egui::FullOutput) {
    let ids = Cell::new(None);
    let out = run(ctx, ms, events, |ui| {
        let _ = Dialog::new(egui::Id::unique("area dialog"))
            .title("Area")
            .on_close(|| {})
            .show(
                ui.ctx(),
                |ui| {
                    let mut texts = texts.borrow_mut();
                    let (line_text, area_text) = &mut *texts;
                    let line = ui.text_edit_singleline(line_text);
                    let area = ui.add(egui::TextEdit::multiline(area_text).lock_focus(true));
                    ids.set(Some((line.id, area.id)));
                },
                |ui| {
                    let _ = buttons(ui, "Yes", "No");
                },
            );
    });
    (ids.get(), out)
}

/// Under `KirigamiDialog` a field of many lines that keeps Tab (`egui::TextEdit::lock_focus`)
/// types a tab at Tab and keeps the focus, and Shift+Tab leaves it, typing nothing; a field of
/// one line gives Tab up to the dialog's order, Yes, No, the close button, the field of one line,
/// the field of many lines (kde-more.md K943: a `TextArea` keeps Tab, eight Tabs typing eight
/// tabs, and Shift+Tab leaves it to the title's Close; a `TextField` is a stop of the order).
#[test]
fn under_kirigami_a_field_of_many_lines_keeps_tab() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let texts = RefCell::new((String::new(), "abc".to_owned()));
    let mut opened = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        opened = Some(area_pass(&ctx, ms, vec![], &texts));
    }
    let (ids, out) = opened.ok_or("no pass")?;
    let (line, area) = ids.ok_or("no fields")?;
    let close = node(&out, "Close").ok_or("no Close")?;
    let tabs = |texts: &RefCell<(String, String)>| texts.borrow().1.matches('\t').count();
    let mut at = 520.0;
    let mut step = |events: Vec<egui::Event>| {
        let _ = area_pass(&ctx, at, events, &texts);
        let _ = area_pass(&ctx, at + 10.0, vec![], &texts);
        at += 20.0;
        ctx.memory(|m| m.focused())
    };
    // Yes, No, Close, then the field of one line
    let mut seen = None;
    for _ in 0..4 {
        seen = step(strike(egui::Key::Tab, true));
    }
    assert_eq!(seen, Some(line), "the fourth stop");
    assert_eq!(
        step(strike(egui::Key::Tab, true)),
        Some(area),
        "Tab leaves the field of one line"
    );
    for n in 1..=2 {
        assert_eq!(
            step(strike(egui::Key::Tab, true)),
            Some(area),
            "Tab {n} stays in the field of many lines"
        );
        assert_eq!(tabs(&texts), n, "Tab {n} typed");
    }
    assert_eq!(
        step(shifted(egui::Key::Tab)),
        Some(line),
        "Shift+Tab leaves it"
    );
    assert_eq!(
        tabs(&texts),
        2,
        "Shift+Tab typed nothing and took nothing away"
    );
    assert_eq!(
        step(shifted(egui::Key::Tab)).map(|id| id.accesskit_id()),
        Some(close),
        "then the close button"
    );
    assert_eq!(texts.borrow().0, "", "the field of one line typed no tab");
    Ok(())
}

/// Under `dialog.interaction` `QDialog` the arrows in a text field are the field's: the focus
/// stays in a field of one line and in one of many, where on a push button they move it
/// (kde-more.md K959: on the line edit the arrows move its cursor and the focus stays there).
#[test]
fn under_qdialog_the_arrows_stay_in_a_text_field() -> TestResult {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    for at in [At::Line, At::Lines] {
        let ctx = installed(&qdialog_breeze());
        let form = Form::default();
        form.open.set(true);
        let mut last = run(&ctx, 0.0, vec![], |ui| form.show(ui.ctx()));
        for ms in [10.0, 500.0] {
            last = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        focus(&ctx, &form, at, &last)?;
        let field = form.id(at).ok_or("no field")?;
        let mut ms = 1100.0;
        for key in [ArrowUp, ArrowDown, ArrowLeft, ArrowRight] {
            let _ = run(&ctx, ms, strike(key, true), |ui| form.show(ui.ctx()));
            let _ = run(&ctx, ms + 10.0, vec![], |ui| form.show(ui.ctx()));
            assert_eq!(ctx.memory(|m| m.focused()), Some(field), "{at:?}, {key:?}");
            ms += 20.0;
        }
    }
    Ok(())
}

/// Under `dialog.interaction` `QDialog` Space on a push button holds it at the press and clicks
/// it at the release, Yes accepting the dialog then; in the field of one line Space is typed and
/// presses no button (kde-more.md K957).
#[test]
fn under_qdialog_space_clicks_at_the_release_and_is_typed_in_a_field() -> TestResult {
    let release = egui::Event::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for at in [At::Yes, At::Line] {
        let ctx = installed(&qdialog_breeze());
        let form = Form::default();
        form.open.set(true);
        let mut last = run(&ctx, 0.0, vec![], |ui| form.show(ui.ctx()));
        for ms in [10.0, 500.0] {
            last = run(&ctx, ms, vec![], |ui| form.show(ui.ctx()));
        }
        focus(&ctx, &form, at, &last)?;
        let mut pressed = strike(egui::Key::Space, false);
        if at == At::Line {
            pressed.push(egui::Event::Text(" ".to_owned()));
        }
        let _ = run(&ctx, 1020.0, pressed, |ui| form.show(ui.ctx()));
        let _ = run(&ctx, 1030.0, vec![], |ui| form.show(ui.ctx()));
        assert!(
            form.choices.borrow().is_empty(),
            "{at:?}: nothing at the press"
        );
        let _ = run(&ctx, 1040.0, vec![release.clone()], |ui| {
            form.show(ui.ctx());
        });
        let _ = run(&ctx, 1050.0, vec![], |ui| form.show(ui.ctx()));
        let (choices, typed) = match at {
            At::Yes => (vec![Choice::Accept], ""),
            _ => (Vec::new(), " "),
        };
        assert_eq!(*form.choices.borrow(), choices, "{at:?}: at the release");
        assert_eq!(*form.line.borrow(), typed, "{at:?}: typed");
    }
    Ok(())
}

/// One pass of a closable Kirigami dialog whose body is a text with a
/// [`crate::links::text_link`] in it and whose footer is [`buttons`]: the choice the footer
/// made, the link's response, and the pass's output.
fn text_link_pass(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
) -> (Option<Choice>, Option<egui::Response>, egui::FullOutput) {
    text_link_pass_shown(ctx, ms, events, true)
}

/// [`text_link_pass`], the link laid only where `shown`.
fn text_link_pass_shown(
    ctx: &egui::Context,
    ms: f64,
    events: Vec<egui::Event>,
    shown: bool,
) -> (Option<Choice>, Option<egui::Response>, egui::FullOutput) {
    let choice = Cell::new(None);
    let link = RefCell::new(None);
    let out = run(ctx, ms, events, |ui| {
        let _ = Dialog::new(egui::Id::unique("text link dialog"))
            .title("Text link")
            .on_close(|| {})
            .show(
                ui.ctx(),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("See");
                        if !shown {
                            return;
                        }
                        let added = ui.add(crate::links::text_link(ui, "the notes"));
                        // a pass after the first of a frame gets no events: the click is
                        // the first pass's, where the application acts on it
                        let mut kept = link.borrow_mut();
                        if !kept.as_ref().is_some_and(egui::Response::clicked) {
                            *kept = Some(added);
                        }
                    });
                },
                |ui| {
                    if let Some(made) = buttons(ui, "Yes", "No") {
                        choice.set(Some(made));
                    }
                },
            );
    });
    (choice.get(), link.into_inner(), out)
}

/// Under `QDialog` a click on a link inside a text moves the focus nowhere: K990 is measured for
/// Kirigami alone, so the connector leaves the focus on No, where Tab put it.
#[test]
fn under_qdialog_a_text_links_click_leaves_the_focus_where_it_was() -> TestResult {
    let ctx = installed_still(&qdialog_breeze());
    let mut opened = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        opened = Some(text_link_pass(&ctx, ms, vec![]));
    }
    let (_, link, out) = opened.ok_or("no pass")?;
    let link = link.ok_or("no link")?;
    let no = node(&out, "No").ok_or("no No")?;
    let mut at = 520.0;
    while focused_node(&ctx) != Some(no) && at < 700.0 {
        let _ = text_link_pass(&ctx, at, strike(egui::Key::Tab, true));
        let _ = text_link_pass(&ctx, at + 10.0, vec![]);
        at += 20.0;
    }
    assert_eq!(focused_node(&ctx), Some(no), "the premise: Tab on No");
    let centre = link.rect.center();
    let _ = text_link_pass(&ctx, 700.0, enter(centre));
    let _ = text_link_pass(&ctx, 710.0, press(centre, true));
    let (_, clicked, _) = text_link_pass(&ctx, 720.0, press(centre, false));
    // read before the next pass: a response's click is its pass's input's
    assert!(
        clicked.is_some_and(|link| link.clicked()),
        "the click is the link's"
    );
    let _ = text_link_pass(&ctx, 730.0, vec![]);
    assert_eq!(focused_node(&ctx), Some(no), "the focus kept");
    Ok(())
}

/// The text link of [`text_link_pass`] under `theme`, Tab on No, then clicked, the link laid in
/// the passes after the click only where `shown_after`, and laid again at last: the focused node
/// before the click and at the end.
fn focus_after_a_text_links_click(
    theme: &NtTheme,
    shown_after: bool,
) -> Result<
    (
        Option<egui::accesskit::NodeId>,
        Option<egui::accesskit::NodeId>,
    ),
    String,
> {
    let ctx = installed_still(theme);
    let mut opened = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        opened = Some(text_link_pass(&ctx, ms, vec![]));
    }
    let (_, link, out) = opened.ok_or("no pass")?;
    let link = link.ok_or("no link")?;
    let no = node(&out, "No").ok_or("no No")?;
    let mut at = 520.0;
    while focused_node(&ctx) != Some(no) && at < 700.0 {
        let _ = text_link_pass(&ctx, at, strike(egui::Key::Tab, true));
        let _ = text_link_pass(&ctx, at + 10.0, vec![]);
        at += 20.0;
    }
    let before = focused_node(&ctx);
    let centre = link.rect.center();
    let _ = text_link_pass(&ctx, 700.0, enter(centre));
    let _ = text_link_pass(&ctx, 710.0, press(centre, true));
    let (_, clicked, _) = text_link_pass(&ctx, 720.0, press(centre, false));
    if !clicked.is_some_and(|link| link.clicked()) {
        return Err("the click is not the link's".to_owned());
    }
    for ms in [730.0, 740.0, 750.0, 760.0] {
        let _ = text_link_pass_shown(&ctx, ms, vec![], shown_after);
    }
    let _ = text_link_pass(&ctx, 770.0, vec![]);
    let _ = text_link_pass(&ctx, 780.0, vec![]);
    Ok((before, focused_node(&ctx)))
}

/// Where the theme states no dialog rules (adwaita), a click on a link inside a text leaves the
/// focus as egui leaves it, let go: no row states the focus kept there.
#[test]
fn where_no_dialog_rules_are_stated_a_text_links_click_lets_the_focus_go() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    assert_eq!(light(&theme).dialog.interaction, None, "the premise");
    let (before, after) = focus_after_a_text_links_click(&theme, true)?;
    assert!(before.is_some(), "the premise: Tab on No");
    assert_eq!(after, None, "egui's own: the focus let go");
    Ok(())
}

/// Under `QDialog` the focus a text link's click keeps is given back in the passes right after
/// the click alone: where the link is not laid then, its being laid again later moves no focus.
#[test]
fn under_qdialog_a_text_links_kept_focus_is_not_given_back_late() -> TestResult {
    let (before, after) = focus_after_a_text_links_click(&qdialog_breeze(), false)?;
    assert!(before.is_some(), "the premise: Tab on No");
    assert_eq!(after, None, "nothing given back late");
    Ok(())
}

/// Under `KirigamiDialog` a link inside a text is no Tab stop: Tab goes Yes, No, the close
/// button and round to Yes past it; a click on it is the application's, and the focus is then on
/// the accept button, where Return presses nothing (kde-more.md K990).
#[test]
fn under_kirigami_a_link_in_a_text_is_no_tab_stop() -> TestResult {
    let ctx = installed_still(&NtTheme::preset(Preset::KdeBreeze));
    let mut opened = None;
    for ms in [0.0, 10.0, 500.0, 510.0] {
        opened = Some(text_link_pass(&ctx, ms, vec![]));
    }
    let (_, link, out) = opened.ok_or("no pass")?;
    let link = link.ok_or("no link")?;
    let found = |name: &str| node(&out, name).ok_or_else(|| format!("no {name}"));
    let (yes, no, close) = (found("Yes")?, found("No")?, found("Close")?);
    let mut at = 520.0;
    let mut seen = Vec::new();
    for _ in 0..5 {
        let _ = text_link_pass(&ctx, at, strike(egui::Key::Tab, true));
        let _ = text_link_pass(&ctx, at + 10.0, vec![]);
        seen.push(focused_node(&ctx));
        at += 20.0;
    }
    assert_eq!(
        seen,
        [Some(yes), Some(no), Some(close), Some(yes), Some(no)],
        "Tab"
    );
    let centre = link.rect.center();
    let _ = text_link_pass(&ctx, 700.0, enter(centre));
    let _ = text_link_pass(&ctx, 710.0, press(centre, true));
    let (made, clicked, _) = text_link_pass(&ctx, 720.0, press(centre, false));
    // read before the next pass: a response's click is its pass's input's
    assert!(
        clicked.is_some_and(|link| link.clicked()),
        "the click is the link's"
    );
    let _ = text_link_pass(&ctx, 730.0, vec![]);
    assert_eq!(made, None, "the click makes no choice");
    assert_eq!(
        focused_node(&ctx),
        Some(yes),
        "the focus on the accept button"
    );
    let (made, _, _) = text_link_pass(&ctx, 740.0, strike(ENTER, true));
    let (after, _, _) = text_link_pass(&ctx, 750.0, vec![]);
    assert_eq!(made.or(after), None, "Return presses nothing");
    assert_eq!(focused_node(&ctx), Some(yes), "the dialog still open");
    Ok(())
}
