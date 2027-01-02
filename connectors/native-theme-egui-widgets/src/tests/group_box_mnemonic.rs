//! [`group_box_mnemonic`]: Alt and the letter of a group box's title, and the line under it
//! (kde-more.md K619, K623, K627, K650, K657).

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::native_theme::Direction;
use native_theme_egui::native_theme::fonts::MnemonicLineHost;

use super::mnemonics::{lines_in, qt_line, text_shape, texts, typed};
use crate::group_box::group_box_mnemonic;

/// A widget inside the group box of a [`Window`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Child {
    Field,
    DisabledField,
    HiddenField,
    Label,
    Button,
}

/// A window with a group box titled `title` round `children`, under a push button labelled
/// `button` where one is given; its clock and what its last pass saw.
struct Window {
    ctx: egui::Context,
    clock: Cell<f64>,
    /// Whether Alt is held, as egui was told last.
    alt: Cell<bool>,
    title: &'static str,
    children: Vec<Child>,
    button: Option<&'static str>,
    /// Whether the group box's `Ui` is enabled.
    enabled: bool,
    /// The widest the group box may be.
    width: Option<f32>,
    /// The children's ids, in their order.
    ids: RefCell<Vec<egui::Id>>,
    button_id: Cell<Option<egui::Id>>,
    /// How many times a button was clicked.
    clicks: Cell<usize>,
    /// The child that said in the last pass that it gained the focus.
    gained: Cell<Option<usize>>,
    /// The group box's rectangle.
    rect: Cell<egui::Rect>,
}

impl Window {
    fn new(ctx: egui::Context, title: &'static str, children: &[Child]) -> Self {
        Self {
            ctx,
            clock: Cell::new(0.0),
            alt: Cell::new(false),
            title,
            children: children.to_vec(),
            button: None,
            enabled: true,
            width: None,
            ids: RefCell::new(Vec::new()),
            button_id: Cell::new(None),
            clicks: Cell::new(0),
            gained: Cell::new(None),
            rect: Cell::new(egui::Rect::NOTHING),
        }
    }

    /// A pass with Alt held or not and `events`, and the text it left in the input.
    fn pass(&self, alt: bool, mut events: Vec<egui::Event>) -> (egui::FullOutput, Vec<String>) {
        self.clock.set(self.clock.get() + 0.25);
        let modifiers = if alt {
            egui::Modifiers::ALT
        } else {
            egui::Modifiers::NONE
        };
        if self.alt.replace(alt) != alt {
            events.insert(0, egui::Event::ModifiersChanged(modifiers));
        }
        let input = egui::RawInput {
            time: Some(self.clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let left = RefCell::new(Vec::new());
        let out = pass(&self.ctx, input, |ui| {
            self.ids.borrow_mut().clear();
            self.gained.set(None);
            if let Some(label) = self.button {
                let response = ui.add(Button::mnemonic(label));
                self.button_id.set(Some(response.id));
                self.click(&response);
            }
            ui.add_enabled_ui(self.enabled, |ui| {
                if let Some(width) = self.width {
                    ui.set_max_width(width);
                }
                let shown = group_box_mnemonic(ui, self.title, |ui| {
                    for (nth, child) in self.children.iter().enumerate() {
                        let response = self.lay(ui, *child);
                        if response.gained_focus() {
                            self.gained.set(Some(nth));
                        }
                        self.ids.borrow_mut().push(response.id);
                    }
                });
                self.rect.set(shown.response.rect);
            });
            left.replace(ui.input(|i| {
                let typed = i.events.iter().filter_map(|event| match event {
                    egui::Event::Text(text) => Some(text.clone()),
                    _ => None,
                });
                typed.collect::<Vec<_>>()
            }));
        });
        (out, left.into_inner())
    }

    fn lay(&self, ui: &mut egui::Ui, child: Child) -> egui::Response {
        let mut text = String::new();
        let field = egui::TextEdit::singleline(&mut text).desired_width(60.0);
        match child {
            Child::Field => ui.add(field),
            Child::DisabledField => ui.add_enabled(false, field),
            Child::HiddenField => ui.add_visible(false, field),
            Child::Label => ui.label("Name:"),
            Child::Button => {
                let response = ui.add(Button::new("Test"));
                self.click(&response);
                response
            }
        }
    }

    fn click(&self, response: &egui::Response) {
        if response.clicked() {
            self.clicks.set(self.clicks.get() + 1);
        }
    }

    /// Two passes with no key.
    fn quiet(&self) {
        let _ = self.pass(false, Vec::new());
        let _ = self.pass(false, Vec::new());
    }

    /// Alt and `ch` pressed, then two quiet passes: the text the key's pass left in the input,
    /// and the child that gained the focus in it.
    fn alt_and(&self, ch: char) -> (Vec<String>, Option<usize>) {
        let (_, events) = typed(ch, true, false);
        let (_, left) = self.pass(true, events);
        let gained = self.gained.get();
        self.quiet();
        (left, gained)
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(|m| m.focused())
    }

    /// Which child has the focus.
    fn focused_child(&self) -> Option<usize> {
        let focused = self.focused()?;
        self.ids.borrow().iter().position(|id| *id == focused)
    }
}

/// K619, K657: Alt and the title's letter gives the focus to the first widget inside that is
/// visible and takes one, which gains it in that pass, and clicks nothing; a disabled one in front
/// stops it, and a box with none gives it to nothing; the key is used up every time, and the same
/// key again changes nothing. Without the code no child has the focus and the letter is left.
#[test]
fn alt_and_the_titles_letter_focuses_the_first_child() {
    use Child::{Button, DisabledField, Field, HiddenField, Label};
    for (children, want) in [
        (vec![Field], Some(0)),
        (vec![Label, Field], Some(1)),
        (vec![HiddenField, Field], Some(1)),
        (vec![Button, Field], Some(0)),
        (vec![DisabledField, Field], None),
        (vec![DisabledField], None),
        (vec![Label], None),
        (vec![], None),
    ] {
        let window = Window::new(installed(&kde_hinted()), "Gro&up", &children);
        window.quiet();
        assert_eq!(window.focused(), None, "{children:?}: none before");
        let (left, gained) = window.alt_and('u');
        assert!(left.is_empty(), "{children:?}: the key is used up");
        assert_eq!(gained, want, "{children:?}: gained as it is laid");
        assert_eq!(window.focused_child(), want, "{children:?}");
        assert_eq!(window.focused().is_some(), want.is_some(), "{children:?}");
        let (left, gained) = window.alt_and('u');
        assert!(left.is_empty(), "{children:?}: used up again");
        assert_eq!(gained, None, "{children:?}: the focus stays");
        assert_eq!(window.focused_child(), want, "{children:?}: again");
        assert_eq!(window.clicks.get(), 0, "{children:?}: nothing is clicked");
    }
}

/// K657's key beside a letter the title does not mark: it goes on, and no child takes the focus.
#[test]
fn another_letter_goes_on() {
    let window = Window::new(installed(&kde_hinted()), "Gro&up", &[Child::Field]);
    window.quiet();
    let (left, gained) = window.alt_and('g');
    assert_eq!(left, ["g"]);
    assert_eq!((gained, window.focused()), (None, None));
}

/// K650: a push button laid before the box and the box share G: the button's turn focuses it
/// alone, nothing clicked, the box's turn gives its first child the focus, then the button's
/// again. Without the offer of the box the button would be clicked on each press.
#[test]
fn the_box_takes_its_turn_in_a_tie() {
    let mut window = Window::new(installed(&kde_hinted()), "&Gamma", &[Child::Field]);
    window.button = Some("&Go");
    window.quiet();
    let button = window.button_id.get();
    for (press, on_button) in [true, false, true].into_iter().enumerate() {
        let (left, _) = window.alt_and('g');
        assert!(left.is_empty(), "press {press}");
        if on_button {
            assert_eq!(window.focused(), button, "press {press}");
        } else {
            assert_eq!(window.focused_child(), Some(0), "press {press}");
        }
    }
    assert_eq!(window.clicks.get(), 0);
}

/// K623 for a box: in a disabled `Ui` it takes no letter, the key going on.
#[test]
fn a_disabled_box_takes_no_letter() {
    let mut window = Window::new(installed(&kde_hinted()), "Gro&up", &[Child::Field]);
    window.enabled = false;
    window.quiet();
    let (left, _) = window.alt_and('u');
    assert_eq!(left, ["u"]);
    assert_eq!(window.focused(), None);
}

/// K627, K1029: the title is shown without its `&`, and while Alt is held the marked letter has
/// one line, on the rows and columns of the core's band for the face egui draws the title in, in
/// the title's colour, in each of the title's places; none at rest, and the title stands still.
#[test]
fn the_titles_line_is_the_cores_band() -> TestResult {
    for align in ["start", "center", "end"] {
        for (rtl, ppp) in [(false, 1.0), (false, 2.0), (true, 1.0)] {
            let case = format!("{align} rtl={rtl} at {ppp}");
            let theme = hinted(patched_theme(
                Preset::KdeBreeze,
                &format!("[widgets.group_box]\ntitle_align = \"{align}\"\n"),
            ));
            let direction = if rtl { Direction::Rtl } else { Direction::Ltr };
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            ctx.set_pixels_per_point(ppp);
            let window = Window::new(ctx, "&Network", &[Child::Field]);
            window.quiet();
            let (rest, _) = window.pass(false, Vec::new());
            // the contents' own lines are not the title's
            let title = |out: &egui::FullOutput| {
                text_shape(out, "Network")
                    .map(|t| egui::Rect::from_min_size(t.pos, t.galley.size()).expand(1.0))
                    .ok_or_else(|| format!("{case}: no title"))
            };
            let at_rest = title(&rest)?;
            assert!(lines_in(&rest, at_rest).is_empty(), "{case}: none at rest");
            let _ = window.pass(true, Vec::new());
            let (held, _) = window.pass(true, Vec::new());
            assert_eq!(title(&held)?, at_rest, "{case}: the title stands still");
            let lines = lines_in(&held, at_rest);
            let [line] = <[_; 1]>::try_from(lines).map_err(|l| format!("{case}: {l:?}"))?;
            let text = text_shape(&held, "Network").ok_or("no text")?;
            let colour = text.galley.job.sections.first().map(|s| s.format.color);
            assert_eq!(Some(line.fill), colour, "{case}: the title's colour");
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

/// A title cut with an ellipsis has the line under a letter it still shows, and none under the
/// ellipsis for a letter that is cut away.
#[test]
fn a_cut_title_has_its_line_where_its_letter_shows() -> TestResult {
    for (title, lines) in [
        ("&A title wider than the box that it names", 1),
        ("A title wider than the box that it name&s", 0),
    ] {
        let mut window = Window::new(installed(&kde_hinted()), title, &[Child::Label]);
        window.width = Some(120.0);
        window.quiet();
        let _ = window.pass(true, Vec::new());
        let (held, _) = window.pass(true, Vec::new());
        let shown: String = title.chars().filter(|c| *c != '&').collect();
        let text = text_shape(&held, &shown).ok_or("no title")?;
        assert!(text.galley.elided, "the case");
        let at = egui::Rect::from_min_size(text.pos, text.galley.size()).expand(1.0);
        assert_eq!(lines_in(&held, at).len(), lines, "{title}");
        assert!(window.rect.get().width() <= 120.0, "{title}");
    }
    Ok(())
}

/// Where the theme states no mode (ios-13), and with no atlas, the title is shown without its
/// `&`, with no line, and the key goes on.
#[test]
fn with_no_mode_the_title_is_stripped_and_takes_no_key() {
    let silent = NtTheme::preset(Preset::Ios13);
    assert_eq!(light(&silent).typography.mnemonic_underline, None);
    for ctx in [installed(&silent), bare()] {
        let window = Window::new(ctx, "Gro&up", &[Child::Field]);
        window.quiet();
        let (held, _) = window.pass(true, Vec::new());
        let shown = texts(&held);
        assert!(shown.iter().any(|t| t == "Group"), "{shown:?}");
        assert!(!shown.iter().any(|t| t.contains('&')), "{shown:?}");
        let (left, _) = window.alt_and('u');
        assert_eq!(left, ["u"]);
        assert_eq!(window.focused(), None);
    }
}
