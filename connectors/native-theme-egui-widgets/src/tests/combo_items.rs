//! The drop-down that knows its rows, and its editable form
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K160, K185).

use super::*;

use native_theme_egui::native_theme::{Direction, WidgetState};

use crate::combo_box::Item;
use crate::reads;

mod fields;
mod long_lists;
mod models;
mod no_choice;
mod open_lists;

const FRUITS: [&str; 5] = ["Apple", "Banana", "Blueberry", "Cherry", "Banana split"];

/// A drop-down of `rows`, driven pass by pass, `text` its field's where `editable`; the clock
/// goes a quarter of a second on at each pass.
struct Combo {
    ctx: egui::Context,
    rows: Vec<Item>,
    editable: bool,
    enabled: bool,
    selected: usize,
    /// Of a drop-down that may have no row chosen, its choice in place of `selected`.
    choice: Option<Option<usize>>,
    text: String,
    time: f64,
    out: egui::FullOutput,
    id: egui::Id,
    rect: egui::Rect,
    changed: bool,
    activated: bool,
    /// The keys pressed in the last pass that the drop-down did not use.
    passed: Vec<egui::Key>,
}

impl Combo {
    fn of(ctx: egui::Context, editable: bool) -> Self {
        let mut combo = Self {
            ctx,
            rows: FRUITS.map(Item::from).to_vec(),
            editable,
            enabled: true,
            selected: 1,
            choice: None,
            text: FRUITS[1].to_owned(),
            time: 0.0,
            out: egui::FullOutput::default(),
            id: egui::Id::NULL,
            rect: egui::Rect::NOTHING,
            changed: false,
            activated: false,
            passed: Vec::new(),
        };
        combo.frame(idle());
        combo.frame(idle());
        combo
    }

    fn breeze(editable: bool) -> Self {
        Self::of(installed(&NtTheme::preset(Preset::KdeBreeze)), editable)
    }

    fn frame(&mut self, mut input: egui::RawInput) {
        self.time += 0.25;
        input.time = Some(self.time);
        let Self {
            ctx,
            rows,
            editable,
            enabled,
            selected,
            choice,
            text,
            activated,
            passed,
            ..
        } = self;
        let (out, response) = response(ctx, input, |ui| {
            let combo = ComboBox::from_id_salt("fruits")
                .width(150.0)
                .enabled(*enabled);
            let get = |row: usize| rows[row].clone();
            let response = if *editable {
                let edited = combo.show_editable(ui, text, rows.len(), get);
                *activated = edited.activated;
                edited.response
            } else if let Some(choice) = choice {
                let combo = combo.selected_text("none");
                combo.show_index_optional(ui, choice, rows.len(), get)
            } else {
                combo.show_index(ui, selected, rows.len(), get)
            };
            *passed = ui.input(|i| {
                let pressed = |event: &egui::Event| match event {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                };
                i.events.iter().filter_map(pressed).collect()
            });
            response
        });
        self.out = out;
        self.id = response.id;
        self.rect = response.rect;
        self.changed = response.changed();
    }

    fn focused(mut self) -> Self {
        self.ctx.memory_mut(|m| m.request_focus(self.id));
        self.frame(idle());
        self
    }

    fn press_with(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        self.frame(egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..idle()
        });
    }

    fn press(&mut self, key: egui::Key) {
        self.press_with(key, egui::Modifiers::NONE);
    }

    /// The release of `key`; whether it is left for the application.
    fn release(&mut self, key: egui::Key) -> bool {
        self.frame(egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..idle()
        });
        self.ctx.input(|i| i.key_released(key))
    }

    fn letter(&mut self, text: &str) {
        self.frame(egui::RawInput {
            events: vec![egui::Event::Text(text.to_owned())],
            ..idle()
        });
    }

    fn click(&mut self, at: egui::Pos2) {
        self.frame(moved(at));
        self.frame(pointer(at, true));
        self.frame(pointer(at, false));
    }

    fn is_open(&self) -> bool {
        egui::ComboBox::is_open(&self.ctx, self.id)
    }

    fn has_focus(&self) -> bool {
        self.ctx.memory(|m| m.has_focus(self.id))
    }

    /// Opens the list by F4, drawn at rest.
    fn open(&mut self) {
        self.press(egui::Key::F4);
        for _ in 0..3 {
            self.frame(idle());
        }
        assert!(self.is_open(), "F4 opens the list");
    }

    /// The text of the row drawn in the current row's fill, every one there is.
    fn current(&self) -> Result<Vec<String>, String> {
        let r = light(&NtTheme::preset(Preset::KdeBreeze));
        let fill = native_theme_egui::fill_of(
            &r.combo_box.item(WidgetState::HOVER),
            "combo_box.item(HOVER).fill",
        )
        .map_err(|e| format!("{e:?}"))?
        .ok_or("no fill")?;
        let lit: Vec<egui::Rect> = rects(&self.out)
            .into_iter()
            .filter(|s| s.fill == fill && s.rect.top() > self.rect.bottom() - 1.0)
            .map(|s| s.rect)
            .collect();
        Ok(flat(&self.out.shapes)
            .into_iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => {
                    let at = text.visual_bounding_rect().center();
                    lit.iter()
                        .any(|rect| rect.contains(at))
                        .then(|| text.galley.text().to_owned())
                }
                _ => None,
            })
            .collect())
    }

    /// The middle of the text `text` as drawn in the list.
    fn row(&self, text: &str) -> Result<egui::Pos2, String> {
        flat(&self.out.shapes)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Text(t)
                    if t.galley.text() == text
                        && t.visual_bounding_rect().top() > self.rect.bottom() =>
                {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .ok_or(format!("no row {text}"))
    }
}

#[test]
fn the_keys_of_a_closed_drop_down_choose_without_opening() {
    let mut combo = Combo::breeze(false).focused();
    for (key, to) in [
        (egui::Key::ArrowDown, 2),
        (egui::Key::PageDown, 3),
        (egui::Key::ArrowUp, 2),
        (egui::Key::PageUp, 1),
        (egui::Key::End, 4),
        (egui::Key::ArrowDown, 4),
        (egui::Key::Home, 0),
        (egui::Key::ArrowUp, 0),
    ] {
        let from = combo.selected;
        combo.press(key);
        assert_eq!(combo.selected, to, "{key:?} from {from}");
        assert_eq!(combo.changed, from != to, "{key:?} from {from}");
        assert!(!combo.is_open() && combo.has_focus(), "{key:?}");
        assert!(combo.passed.is_empty(), "{key:?} is used");
    }
    // a letter goes round the rows that start with it
    for to in [1, 2, 4, 1] {
        combo.letter("b");
        assert_eq!(combo.selected, to);
    }
    combo.letter("x");
    assert_eq!(combo.selected, 1);
    // Enter does nothing and passes on
    combo.press(egui::Key::Enter);
    assert!(!combo.is_open());
    assert_eq!(
        (combo.selected, combo.passed.as_slice()),
        (1, &[egui::Key::Enter][..])
    );
}

#[test]
fn the_keys_pass_over_a_disabled_row() {
    let mut combo = Combo::breeze(false).focused();
    combo.rows[2] = Item::new("Blueberry").enabled(false);
    combo.rows[4] = Item::new("Banana split").enabled(false);
    combo.press(egui::Key::ArrowDown);
    assert_eq!(combo.selected, 3);
    combo.press(egui::Key::End);
    assert_eq!(combo.selected, 3);
    combo.press(egui::Key::ArrowUp);
    assert_eq!(combo.selected, 1);
    combo.letter("b");
    assert_eq!(combo.selected, 1, "the one enabled row that starts with it");
}

#[test]
fn a_list_is_opened_by_space_alt_down_and_f4() {
    for (key, modifiers) in [
        (egui::Key::Space, egui::Modifiers::NONE),
        (egui::Key::ArrowDown, egui::Modifiers::ALT),
        (egui::Key::F4, egui::Modifiers::NONE),
    ] {
        let mut combo = Combo::breeze(false).focused();
        combo.press_with(key, modifiers);
        assert!(combo.is_open(), "{key:?}");
        assert_eq!(combo.selected, 1, "{key:?}");
    }
}

#[test]
fn the_keys_of_an_open_list_move_its_highlight_and_enter_chooses() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    assert_eq!(combo.current()?, ["Banana"]);
    for (key, to) in [
        (egui::Key::ArrowDown, "Blueberry"),
        (egui::Key::ArrowDown, "Cherry"),
        (egui::Key::ArrowUp, "Blueberry"),
        (egui::Key::End, "Banana split"),
        (egui::Key::Home, "Apple"),
        // nothing to these, the list as it was
        (egui::Key::Space, "Apple"),
        (egui::Key::Tab, "Apple"),
    ] {
        combo.press(key);
        assert_eq!(combo.current()?, [to], "{key:?}");
        assert!(combo.is_open() && combo.has_focus(), "{key:?}");
        assert!(combo.passed.is_empty(), "{key:?} is used");
        assert_eq!((combo.selected, combo.changed), (1, false), "{key:?}");
    }
    combo.press_with(egui::Key::Tab, egui::Modifiers::SHIFT);
    assert!(combo.is_open() && combo.has_focus(), "Shift+Tab");
    combo.letter("c");
    assert_eq!(combo.current()?, ["Cherry"]);
    combo.press(egui::Key::Enter);
    assert!(!combo.is_open() && combo.has_focus());
    assert_eq!((combo.selected, combo.changed), (3, true));
    Ok(())
}

/// The Enter that chose a row passes on where `combo_box.list_enter_reaches_parent` says so, from
/// a field too, which does not take it for its own; F4 and Escape never do.
#[test]
fn the_enter_of_an_open_list_passes_on_where_stated() {
    // adwaita with `QComboBox`'s keys stated, its `list_enter_reaches_parent` unstated
    for (preset, reaches) in [(Preset::KdeBreeze, true), (Preset::Adwaita, false)] {
        for editable in [false, true] {
            let ctx = installed(&q_combo_box(preset));
            let mut combo = Combo::of(ctx, editable).focused();
            let passed: &[egui::Key] = if reaches { &[egui::Key::Enter] } else { &[] };
            for (key, passed) in [
                (egui::Key::Enter, passed),
                (egui::Key::F4, &[]),
                (egui::Key::Escape, &[]),
            ] {
                combo.open();
                combo.press(key);
                assert!(!combo.is_open() && !combo.activated, "{key:?}");
                assert_eq!(combo.passed, passed, "{preset:?}, {editable}: {key:?}");
            }
        }
    }
}

#[test]
fn a_key_that_comes_before_the_lists_first_pass_is_not_lost() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.press(egui::Key::F4);
    combo.press(egui::Key::ArrowDown);
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Blueberry"]);
    Ok(())
}

#[test]
fn escape_closes_the_list_as_it_was() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    combo.press(egui::Key::End);
    combo.press(egui::Key::Escape);
    assert!(!combo.is_open() && combo.has_focus());
    assert!(combo.passed.is_empty(), "Escape is used");
    assert_eq!((combo.selected, combo.changed), (1, false));
    combo.open();
    assert_eq!(combo.current()?, ["Banana"], "opened again");
    Ok(())
}

/// Escape on a closed editable drop-down passes on, and its field keeps the focus and its text,
/// pressed once and again: the box hands the key to its line edit (K185), which ignores it
/// (K264).
#[test]
fn escape_on_a_closed_editable_drop_down_passes_on() {
    let mut combo = Combo::breeze(true).focused();
    combo.frame(idle());
    for press in ["once", "again"] {
        combo.press(egui::Key::Escape);
        assert!(combo.has_focus() && !combo.is_open(), "{press}");
        assert_eq!(combo.passed, [egui::Key::Escape], "{press}");
        assert_eq!((combo.text.as_str(), combo.changed), ("Banana", false));
    }
    combo.frame(idle());
    assert!(combo.has_focus());
}

/// The program choosing another row, or giving other rows, while the list is open ends the place
/// the keys had come to: the highlight is on the chosen row.
#[test]
fn the_place_of_the_keys_goes_with_the_choice_and_the_rows() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    combo.press(egui::Key::End);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Banana split"]);
    combo.selected = 3;
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Cherry"], "another choice");
    combo.press(egui::Key::Home);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Apple"]);
    combo.rows = ["Fig", "Grape", "Kiwi", "Lemon"].map(Item::from).to_vec();
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Lemon"], "other rows");
    combo.press(egui::Key::Enter);
    assert_eq!(combo.selected, 3);
    Ok(())
}

/// A row whose text changes every pass, as a live value does, leaves the place the keys came to
/// where it is.
#[test]
fn a_live_rows_text_keeps_the_place_of_the_keys() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    combo.press(egui::Key::ArrowDown);
    for percent in 50..54 {
        combo.rows[0] = Item::from(format!("Battery {percent}%").as_str());
        combo.frame(idle());
        assert_eq!(combo.current()?, ["Blueberry"], "{percent}");
    }
    combo.press(egui::Key::ArrowDown);
    combo.rows[0] = Item::from("Battery 54%");
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Cherry"]);
    // the live row itself, the same item by the id the program gives it
    combo.rows[0] = Item::from("Battery 54%").id("battery");
    combo.frame(idle());
    combo.press(egui::Key::Home);
    for percent in 55..58 {
        combo.rows[0] = Item::from(format!("Battery {percent}%").as_str()).id("battery");
        combo.frame(idle());
        assert_eq!(
            combo.current()?,
            [format!("Battery {percent}%")],
            "{percent}"
        );
    }
    Ok(())
}

/// As QMenu keeps its current row only while that same item is still in it, other rows of the
/// same number end the place the keys came to; the same item, by its id or else its text, keeps
/// it where it now stands.
#[test]
fn the_place_of_the_keys_stays_with_its_item() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    combo.press(egui::Key::End);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Banana split"]);
    combo.rows = ["Fig", "Apple", "Banana", "Blueberry", "Banana split"]
        .map(Item::from)
        .to_vec();
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Banana split"], "the same item");
    combo.press(egui::Key::ArrowUp);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Blueberry"]);
    combo.rows = ["Kiwi", "Fig", "Apple", "Banana", "Blueberry"]
        .map(Item::from)
        .to_vec();
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Blueberry"], "where it now stands");
    combo.rows = ["Fig", "Grape", "Kiwi", "Lemon", "Mango"]
        .map(Item::from)
        .to_vec();
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Grape"], "other rows: the chosen one");
    Ok(())
}

/// Rows without an id and of the same text keep the place of the keys by their place among
/// those alike: the second "Apple" stays the second when another row changes.
#[test]
fn the_place_of_the_keys_stays_with_the_nth_of_rows_alike() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.rows = ["Apple", "Apple", "Live 1", "Cherry"]
        .map(Item::from)
        .to_vec();
    combo.selected = 0;
    combo.frame(idle());
    combo.open();
    combo.press(egui::Key::Home);
    combo.press(egui::Key::ArrowDown);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Apple"]);
    combo.rows[2] = Item::from("Live 2");
    combo.frame(idle());
    combo.frame(idle());
    combo.press(egui::Key::ArrowDown);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Live 2"], "from the second Apple");
    Ok(())
}

/// A row that turns disabled keeps the place of the keys, as QMenu keeps its current action
/// while the action is in the menu; the keys then go on from it.
#[test]
fn a_row_that_turns_disabled_keeps_the_place_of_the_keys() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    combo.press(egui::Key::End);
    combo.press(egui::Key::ArrowUp);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Cherry"]);
    combo.rows[3] = Item::new("Cherry").enabled(false);
    combo.frame(idle());
    combo.frame(idle());
    combo.press(egui::Key::ArrowDown);
    combo.frame(idle());
    assert_eq!(
        combo.current()?,
        ["Banana split"],
        "from the disabled Cherry"
    );
    Ok(())
}

#[test]
fn a_resting_pointer_does_not_take_the_highlight_back() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.open();
    let apple = combo.row("Apple")?;
    combo.frame(moved(apple));
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Apple"], "the pointer's row");
    combo.press(egui::Key::ArrowDown);
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Banana"], "the key's row");
    combo.frame(moved(apple + egui::vec2(1.0, 0.0)));
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Apple"], "the pointer moved");
    Ok(())
}

#[test]
fn a_press_on_a_row_chooses_it_and_the_focus_comes_back() -> TestResult {
    let mut combo = Combo::breeze(false);
    combo.click(combo.rect.center());
    combo.frame(idle());
    combo.frame(idle());
    assert!(combo.is_open(), "a press opens the list");
    combo.click(combo.row("Cherry")?);
    assert_eq!((combo.selected, combo.changed), (3, true));
    combo.frame(idle());
    assert!(!combo.is_open() && combo.has_focus());
    // a press outside closes the list, nothing chosen
    combo.open();
    combo.click(egui::pos2(combo.rect.right() + 60.0, combo.rect.top()));
    combo.frame(idle());
    assert_eq!(combo.selected, 3);
    assert!(!combo.is_open() && combo.has_focus(), "a press outside");
    Ok(())
}

#[test]
fn a_long_list_shows_the_current_row() -> TestResult {
    let mut combo = Combo::breeze(false).focused();
    combo.rows = (0..40).map(|row| Item::new(format!("Row {row}"))).collect();
    combo.selected = 30;
    combo.open();
    assert_eq!(combo.current()?, ["Row 30"], "opened");
    combo.press(egui::Key::Home);
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(combo.current()?, ["Row 0"], "Home");
    Ok(())
}

#[test]
fn an_editable_drop_down_takes_a_typed_text_and_its_rows() -> TestResult {
    let mut combo = Combo::breeze(true).focused();
    combo.press(egui::Key::ArrowDown);
    assert_eq!((combo.text.as_str(), combo.changed), ("Blueberry", true));
    combo.press(egui::Key::ArrowUp);
    assert_eq!(combo.text, "Banana");
    // a letter and Space are typed, behind the text; the list stays closed
    combo.letter("s");
    combo.letter(" ");
    assert_eq!((combo.text.as_str(), combo.changed), ("Bananas ", true));
    assert!(!combo.is_open());
    // Enter takes the text as typed and passes on
    combo.press(egui::Key::Enter);
    assert!(combo.activated);
    assert_eq!(combo.text, "Bananas ");
    assert_eq!(combo.passed, [egui::Key::Enter]);
    combo.frame(idle());
    assert!(combo.has_focus() && !combo.activated);
    // the rows go on from the one chosen last
    combo.press(egui::Key::ArrowDown);
    assert_eq!(combo.text, "Blueberry");
    // the open list's keys are not the field's
    combo.open();
    combo.letter("c");
    assert_eq!(combo.text, "Blueberry");
    assert_eq!(combo.current()?, ["Cherry"]);
    combo.press(egui::Key::Backspace);
    assert_eq!(combo.text, "Blueberry");
    combo.press(egui::Key::Enter);
    assert!(!combo.activated && !combo.is_open());
    assert_eq!((combo.text.as_str(), combo.changed), ("Cherry", true));
    // Escape leaves the text
    combo.open();
    combo.press(egui::Key::Home);
    combo.press(egui::Key::Escape);
    assert!(combo.has_focus() && !combo.is_open());
    assert_eq!(combo.text, "Cherry");
    Ok(())
}

#[test]
fn the_arrow_of_an_editable_drop_down_opens_and_closes_its_list() -> TestResult {
    let mut combo = Combo::breeze(true);
    let arrow = combo.ctx.read_response(combo.id.with("arrow"));
    let arrow = arrow.ok_or("no arrow")?.rect;
    // K160: a column of 20, its right edge 2 from the widget's
    assert!((arrow.width() - 20.0).abs() < 1e-3, "{arrow:?}");
    assert!(
        (combo.rect.right() - arrow.right() - 2.0).abs() < 1e-3,
        "{arrow:?} in {:?}",
        combo.rect
    );
    combo.click(combo.rect.left_center() + egui::vec2(20.0, 0.0));
    assert!(!combo.is_open(), "a press on the text");
    combo.click(arrow.center());
    combo.frame(idle());
    combo.frame(idle());
    assert!(combo.is_open() && combo.has_focus());
    combo.click(arrow.center());
    combo.frame(idle());
    assert!(!combo.is_open() && combo.has_focus(), "a second press");
    combo.click(arrow.center());
    combo.frame(idle());
    combo.frame(idle());
    combo.click(combo.row("Cherry")?);
    combo.frame(idle());
    assert_eq!(combo.text, "Cherry");
    assert!(!combo.is_open() && combo.has_focus());
    Ok(())
}

#[test]
fn the_arrow_of_an_editable_drop_down_has_its_own_states() -> TestResult {
    let r = light(&NtTheme::preset(Preset::KdeBreeze));
    let want = |state: WidgetState| {
        reads::icon(&r.combo_box.edit_chevron(state)).ok_or(format!("no colour at {state:?}"))
    };
    let (rest, hover) = (want(WidgetState::NONE)?, want(WidgetState::HOVER)?);
    let disabled = want(WidgetState::DISABLED)?;
    assert!(rest != hover && rest != disabled, "the case");
    let drawn = |combo: &Combo| -> Result<egui::Color32, String> {
        let arrow = combo.ctx.read_response(combo.id.with("arrow"));
        let arrow = arrow.ok_or("no arrow")?.rect;
        flat(&combo.out.shapes)
            .into_iter()
            .find_map(|shape| match shape {
                egui::Shape::Mesh(mesh) if arrow.contains(mesh.calc_bounds().center()) => {
                    mesh.vertices.iter().map(|v| v.color).max_by_key(|c| c.a())
                }
                _ => None,
            })
            .ok_or("no arrow drawn".to_owned())
    };
    let mut combo = Combo::breeze(true);
    let text = combo.rect.left_center() + egui::vec2(20.0, 0.0);
    let arrow = combo.rect.right_center() - egui::vec2(12.0, 0.0);
    for (at, color, case) in [
        (egui::pos2(0.0, 0.0), rest, "at rest"),
        (text, rest, "the pointer on the text"),
        (arrow, hover, "the pointer on the arrow"),
    ] {
        combo.frame(moved(at));
        combo.frame(idle());
        combo.frame(idle());
        assert_eq!(drawn(&combo)?, color, "{case}");
    }
    combo.rows.clear();
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(drawn(&combo)?, disabled, "no rows");
    combo.click(arrow);
    assert!(!combo.is_open(), "no rows");
    let mut combo = Combo::breeze(true);
    combo.enabled = false;
    combo.frame(idle());
    combo.frame(idle());
    assert_eq!(drawn(&combo)?, disabled, "disabled");
    combo.click(arrow);
    assert!(!combo.is_open(), "disabled");
    Ok(())
}

/// Qt's measure of a drop-down's rows is the theme's `typography.text_metrics`, not its
/// `combo_box.text_end_room` alone: adwaita with the room stated (200, by a patch, so that no
/// width is egui's least) and no metrics
/// sizes a row "H" by its advance and a drop-down without a row as egui does, as wide as
/// adwaita's own without the room; with `qt_font_metrics` stated too, "H" by its bounding width
/// (K251) and the empty one by seven advances of an "x" in whole pixels (K250, K762), each in
/// the same room round its text.
#[test]
fn a_drop_downs_rows_are_measured_as_qt_measures_them_where_the_theme_states_it() -> TestResult {
    let widths = |toml: &str| -> Result<(f32, f32, egui::Context), String> {
        let ctx = installed(&patched_theme(Preset::Adwaita, toml));
        let mut shown = (0.0, 0.0);
        for _ in 0..3 {
            let _ = pass(&ctx, idle(), |ui| {
                let mut none = 0;
                let empty = ComboBox::from_id_salt("empty".to_owned()).show_index(
                    ui,
                    &mut none,
                    0,
                    |_| "H",
                );
                let letter = ComboBox::from_id_salt("letter".to_owned()).show_index(
                    ui,
                    &mut none,
                    1,
                    |_| "H",
                );
                shown = (empty.rect.width(), letter.rect.width());
            });
        }
        Ok((shown.0, shown.1, ctx))
    };
    let room = "[widgets.combo_box]\ntext_end_room = 200\n";
    let metrics = "[typography]\ntext_metrics = \"qt_font_metrics\"\n";
    let (own_empty, _, _) = widths("")?;
    let (empty, letter, ctx) = widths(room)?;
    let (qt_empty, qt_letter, qt_ctx) = widths(&format!("{room}{metrics}"))?;
    let font = |ctx: &egui::Context| crate::text::button_font(&ctx.style_of(egui::Theme::Light));
    let laid = |ctx: &egui::Context, words: &str| {
        let font = font(ctx);
        ctx.fonts_mut(|f| f.layout_no_wrap(words.to_owned(), font, egui::Color32::BLACK))
    };
    let qt_font = font(&qt_ctx);
    let bounding = qt_ctx
        .fonts(|f| native_theme_egui::fonts::bounding_width(f.definitions(), &qt_font, "H", 1.0))
        .ok_or("the core reaches the face")?;
    let advance = laid(&ctx, "H").size().x;
    assert!((advance - bounding).abs() > 0.5, "else this proves nothing");
    assert!(
        (empty - own_empty).abs() < 0.1,
        "{empty}: egui's own, {own_empty}"
    );
    let chrome = letter - advance;
    let qt_chrome = qt_letter - bounding;
    assert!(
        (chrome - qt_chrome).abs() < 0.1,
        "{chrome} {qt_chrome}: the same room"
    );
    let none = 7.0 * laid(&qt_ctx, "x").size().x.round();
    assert!(
        (qt_empty - none - qt_chrome).abs() < 0.1,
        "{qt_empty} without a row"
    );
    Ok(())
}

/// Over every preset and in both directions an editable drop-down as wide as its rows shows its
/// longest row whole: between the field's leading padding and the arrow.
#[test]
fn an_editable_drop_down_shows_its_longest_row_whole() -> TestResult {
    const ROWS: [&str; 2] = [
        "Short",
        "A row that is longer than every other row of the list",
    ];
    let mut wrong = Vec::new();
    for &preset in Preset::ALL {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let theme = NtTheme::preset(preset);
            let r = theme.resolve(&ThemeContext::light().with_direction(direction));
            let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
            let mut shown = None;
            for _ in 0..3 {
                let _ = pass(&ctx, idle(), |ui| {
                    let mut text = ROWS[1].to_owned();
                    let combo = ComboBox::from_id_salt("rows");
                    let edited = combo.show_editable(ui, &mut text, 2, |row| ROWS[row]);
                    shown = Some(edited.response);
                });
            }
            let field = shown.ok_or("not shown")?;
            let parts = Parts::of(&field).ok_or("no parts")?;
            let words = parts.get("text").ok_or("no text")?;
            let arrow = parts.get("arrow").ok_or("no arrow")?;
            let margin = native_theme_egui::input_margin(&r)?;
            let (from, to) = if direction == Direction::Rtl {
                let end = field.rect.right() - f32::from(margin.right);
                (arrow.right(), end)
            } else {
                let start = field.rect.left() + f32::from(margin.left);
                (start, arrow.left())
            };
            if words.width() > to - from + 1.0 {
                let room = to - from;
                wrong.push(format!(
                    "{preset:?} {direction:?}: {} in {room}",
                    words.width()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// kde-more.md K250 (and U79): a drop-down is as wide as its leading line and padding, its widest
/// row and `combo_box.text_end_room`, the plain one and the one of colours by their own padding,
/// so their text + 36, the editable one by the text field's, so its text + 38, under a theme
/// whose field states no least width; a width of the application's wins.
#[test]
fn a_drop_down_is_as_wide_as_its_widest_row() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    let combo = |salt: &str| ComboBox::from_id_salt(salt.to_owned());
    let ctx = installed(&theme);
    let mut text = String::from("Apple");
    let mut selected = 0;
    let mut shown = Vec::new();
    for _ in 0..3 {
        let _ = pass(&ctx, idle(), |ui| {
            let fruit = |row: usize| FRUITS[row];
            let red = |row: usize| match row {
                0 => Item::new("Custom"),
                _ => Item::from(egui::Color32::RED),
            };
            let mut first = 0;
            let plain = combo("plain").show_index(ui, &mut selected, 5, fruit);
            let edit = combo("edit").show_editable(ui, &mut text, 5, fruit);
            let colour = combo("colour").show_index(ui, &mut first, 5, red);
            let own = combo("own").width(210.0);
            let own = own.show_editable(ui, &mut text, 5, fruit);
            let mut none = 0;
            let empty = combo("empty").show_index(ui, &mut none, 0, fruit);
            let empty_edit = combo("empty edit").show_editable(ui, &mut text, 0, fruit);
            let letter = combo("letter").show_index(ui, &mut none, 1, |_| "H");
            let all = [
                plain,
                edit.response,
                colour,
                own.response,
                empty,
                empty_edit.response,
                letter,
            ];
            shown = all.map(|response| response.rect.width()).to_vec();
        });
    }
    let [plain, editable, colours, own, empty, empty_edit, letter] = shown[..] else {
        return Err("seven".into());
    };
    let laid = |words: &str| {
        let style = ctx.style_of(egui::Theme::Light);
        let font = crate::text::button_font(&style);
        let color = egui::Color32::BLACK;
        ctx.fonts_mut(|fonts| fonts.layout_no_wrap(words.to_owned(), font, color))
    };
    // a text as Qt's `QFontMetrics::boundingRect` measures it (K251)
    let qt = |words: &str| {
        let style = ctx.style_of(egui::Theme::Light);
        let font = crate::text::button_font(&style);
        let scale = ctx.pixels_per_point();
        ctx.fonts(|f| {
            native_theme_egui::fonts::bounding_width(f.definitions(), &font, words, scale)
        })
    };
    let words = |words: &str| qt(words).unwrap_or(f32::NAN);
    // K250, K251: "H" is narrower than its advance, "Custom" wider than its ink's box in whole
    // pixels
    assert!(
        qt("H").is_some() && qt("Custom").is_some(),
        "the face is measured"
    );
    let advance = laid("H").size().x;
    assert!(
        advance - words("H") > 0.5,
        "else this proves nothing: {advance} {}",
        words("H")
    );
    let ink = laid("Custom").mesh_bounds.width().round();
    assert!(
        words("Custom") - ink > 0.5,
        "else this proves nothing: {} {ink}",
        words("Custom")
    );
    // without a row, seven advances of an "x" in whole pixels (K250: 87 at 10 pt)
    let none = 7.0 * laid("x").size().x.round();
    let r = light(&theme);
    let room = r.combo_box.text_end_room.ok_or("no room after the text")?;
    let field = r.combo_box.field(WidgetState::NONE);
    let [_, _, _, left] = native_theme_egui::padding_of(&field);
    let line = native_theme_egui::stroke_width_of(&field).ok_or("no line")?;
    let leading = left.ok_or("no left padding")? + line;
    let input = f32::from(native_theme_egui::input_margin(&r)?.left);
    let chrome = plain - words("Banana split");
    assert!((chrome - (leading + room)).abs() < 0.1, "{chrome}");
    let edit_chrome = editable - words("Banana split");
    assert!((edit_chrome - (input + room)).abs() < 0.1, "{edit_chrome}");
    assert!(
        (colours - words("Custom") - chrome).abs() < 0.1,
        "{colours}"
    );
    assert!((own - 210.0).abs() < 0.1, "{own}");
    assert!((letter - words("H") - chrome).abs() < 0.1, "{letter} for H");
    assert!((empty - none - chrome).abs() < 0.1, "{empty} without a row");
    assert!(
        (empty_edit - none - edit_chrome).abs() < 0.1,
        "{empty_edit} without a row"
    );
    // K250's measured frames
    assert!((chrome - 36.0).abs() < 0.1, "{chrome} round the words");
    assert!(
        (edit_chrome - 38.0).abs() < 0.1,
        "{edit_chrome} round the words"
    );
    Ok(())
}

/// K160: the arrow's column, 20 wide, ends 2 from the edge of Qt's box in both forms: the field's
/// frame fills that box, the plain drop-down's stands 1 inside it (the sheet of Breeze's
/// controls).
#[test]
fn the_arrow_of_both_forms_is_in_the_same_column() -> TestResult {
    for scheme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut middles = Vec::new();
        for editable in [false, true] {
            let ctx = installed(&NtTheme::preset(Preset::KdeBreeze));
            ctx.set_theme(scheme);
            let combo = Combo::of(ctx, editable);
            let right = combo.rect.right();
            let arrow = flat(&combo.out.shapes)
                .into_iter()
                .filter(|shape| !matches!(shape, egui::Shape::Text(_) | egui::Shape::Rect(_)))
                .map(|shape| shape.visual_bounding_rect())
                .find(|at| at.is_finite() && at.left() > right - 24.0 && at.width() < 16.0)
                .ok_or("no arrow")?;
            middles.push(right - arrow.center().x);
        }
        let [plain, edit] = middles.as_slice() else {
            return Err("two forms".into());
        };
        assert!((plain - 11.0).abs() < 0.6, "{plain} from the edge");
        assert!((edit - 12.0).abs() < 0.6, "{edit} from the edge");
    }
    Ok(())
}

/// Where the theme states no `marks.arrow` the editable drop-down's arrow is the plain one's
/// chevron, as wide and as high, not one as high as the field.
#[test]
fn without_a_stated_arrow_both_forms_draw_the_same_chevron() -> TestResult {
    for preset in [
        Preset::Material3,
        Preset::Adwaita,
        Preset::Windows11,
        Preset::MacosTahoe,
    ] {
        let theme = NtTheme::preset(preset);
        assert!(light(&theme).marks.arrow.is_none(), "{preset:?}: the case");
        let drawn = |editable| chevron(&Combo::of(installed(&theme), editable).out);
        let (plain, edit) = (drawn(false)?.size(), drawn(true)?.size());
        assert!(
            (plain - edit).length() < 1e-3,
            "{preset:?}: {edit:?}, the plain drop-down's {plain:?}"
        );
    }
    Ok(())
}

/// K250: an editable drop-down's arrow column stands `combo_box.edit_arrow_inset` from the
/// field's trailing edge, `arrow_area_width` wide, not where a number field's arrows stand.
#[test]
fn the_editable_arrow_stands_by_its_own_inset() -> TestResult {
    let theme = patched_theme(
        Preset::KdeBreeze,
        "[widgets.combo_box]\nedit_arrow_inset = 6.0\n",
    );
    let r = light(&theme);
    let width = r.combo_box.arrow_area_width.ok_or("no column")?;
    let combo = Combo::of(installed(&theme), true);
    let right = combo.rect.right();
    let arrow = flat(&combo.out.shapes)
        .into_iter()
        .filter(|shape| !matches!(shape, egui::Shape::Text(_) | egui::Shape::Rect(_)))
        .map(|shape| shape.visual_bounding_rect())
        .find(|at| at.is_finite() && at.left() > right - 30.0 && at.width() < 16.0)
        .ok_or("no arrow")?;
    let middle = right - arrow.center().x;
    assert!(
        (middle - (6.0 + 0.5 * width)).abs() < 0.6,
        "{middle} from the edge"
    );
    Ok(())
}

#[test]
fn the_arrow_of_an_editable_drop_down_stands_left_from_right_to_left() -> TestResult {
    let breeze = NtTheme::preset(Preset::KdeBreeze);
    let atlas = atlas_of(&breeze, |c| c.with_direction(Direction::Rtl));
    let combo = Combo::of(installed_atlas(&atlas), true);
    let arrow = combo.ctx.read_response(combo.id.with("arrow"));
    let arrow = arrow.ok_or("no arrow")?.rect;
    assert!((arrow.left() - combo.rect.left() - 2.0).abs() < 1e-3);
    Ok(())
}

/// From right to left a drop-down is the mirror image of itself from left to right: its arrow at
/// the left, its text's advance ending at the right where it began at the left, each as far from
/// its side, at rest, open and cut to its room; `Parts` say so too.
#[test]
fn a_drop_down_is_mirrored_from_right_to_left() -> TestResult {
    for (preset, text, width) in [
        (Preset::KdeBreeze, "Medium", 160.0),
        (Preset::Adwaita, "Medium", 160.0),
        (Preset::KdeBreeze, "A text far too long for its room", 120.0),
    ] {
        let theme = NtTheme::preset(preset);
        for open in [false, true] {
            let case = format!("{preset:?}, {text}, open {open}");
            let mut shown = Vec::new();
            for direction in [Direction::Ltr, Direction::Rtl] {
                let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
                let draw = |input: egui::RawInput| {
                    response(&ctx, input, |ui| {
                        ui.set_max_width(width);
                        ComboBox::from_id_salt("mirrored")
                            .selected_text(text)
                            .width(width)
                            .truncate()
                            .show_ui(ui, |ui| ui.label("one"))
                            .response
                    })
                };
                let (_, combo) = draw(idle());
                if open {
                    let _ = draw(pointer(combo.rect.center(), true));
                    let _ = draw(pointer(combo.rect.center(), false));
                }
                let _ = draw(idle());
                let (out, combo) = draw(idle());
                assert_eq!(egui::Popup::is_any_open(&ctx), open, "{case}");
                let field = combo.rect;
                let letters = flat(&out.shapes)
                    .into_iter()
                    .find_map(|s| match s {
                        egui::Shape::Text(t) if field.contains(t.pos) => {
                            Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
                        }
                        _ => None,
                    })
                    .ok_or("no text")?;
                let arrow = flat(&out.shapes)
                    .into_iter()
                    .filter_map(|s| match s {
                        egui::Shape::Mesh(m) => Some(m.calc_bounds()),
                        egui::Shape::Path(p) => Some(egui::Rect::from_points(&p.points)),
                        _ => None,
                    })
                    .find(|r| field.contains_rect(*r) && r.width() < 20.0)
                    .ok_or("no arrow")?;
                let parts = Parts::of(&combo).ok_or("no parts")?;
                let part = |name: &str| parts.get(name).ok_or(format!("no part {name}"));
                let [text_part, arrow_part] = [part("text")?, part("arrow")?];
                assert!((text_part.left() - letters.left()).abs() < 1.0, "{case}");
                assert!(
                    (arrow_part.center().x - arrow.center().x).abs() < 1.0,
                    "{case}"
                );
                shown.push([letters, arrow].map(|r| {
                    let sides = [r.left() - field.left(), field.right() - r.right()];
                    (sides, r.y_range())
                }));
            }
            let [ltr, rtl] = shown[..] else {
                return Err("two directions".into());
            };
            assert!(ltr[1].0[0] > ltr[1].0[1], "{case}: at the right");
            for (a, b) in ltr.into_iter().zip(rtl) {
                let ([left, right], [left_too, right_too]) = (a.0, b.0);
                assert!((left - right_too).abs() < 0.01, "{case}: {a:?}, {b:?}");
                assert!((right - left_too).abs() < 0.01, "{case}: {a:?}, {b:?}");
                assert_eq!(a.1, b.1, "{case}");
            }
        }
    }
    Ok(())
}

/// Without rows neither a press nor a key opens a list, and nothing of one is drawn.
#[test]
fn a_drop_down_without_rows_opens_nothing() {
    for editable in [false, true] {
        let mut combo = Combo::breeze(editable);
        combo.rows.clear();
        combo.frame(idle());
        let before = combo.out.shapes.len();
        let mut combo = combo.focused();
        combo.frame(moved(combo.rect.center()));
        for (name, input) in [
            ("press", pointer(combo.rect.center(), true)),
            ("release", pointer(combo.rect.center(), false)),
            ("F4", pressed(egui::Key::F4)),
            ("Space", pressed(egui::Key::Space)),
            ("idle", idle()),
        ] {
            combo.frame(input);
            assert!(!combo.is_open(), "editable {editable}, {name}");
            let list = rects(&combo.out)
                .into_iter()
                .find(|s| s.fill.a() > 0 && s.rect.top() >= combo.rect.bottom());
            assert_eq!(list, None, "editable {editable}, {name}");
        }
        assert!(before > 0 && combo.text == FRUITS[1]);
    }
}

/// Under adwaita, with `QComboBox`'s model stated by a patch, both forms take a row by the keys
/// and by a press on it, as under kde-breeze.
#[test]
fn under_adwaita_both_forms_take_a_row() -> TestResult {
    for editable in [false, true] {
        let ctx = installed(&q_combo_box(Preset::Adwaita));
        let mut combo = Combo::of(ctx, editable).focused();
        combo.press(egui::Key::ArrowDown);
        combo.open();
        combo.click(combo.row("Cherry")?);
        if editable {
            assert_eq!(combo.text, "Cherry");
        } else {
            assert_eq!(combo.selected, 3);
        }
        assert!(!combo.is_open() && combo.has_focus());
    }
    Ok(())
}

/// `preset` with `QComboBox`'s model stated by a patch (`combo_box.interaction` `QComboBox`),
/// which kde-breeze states itself.
fn q_combo_box(preset: Preset) -> NtTheme {
    patched_theme(
        preset,
        "[widgets.combo_box]\ninteraction = \"q_combo_box\"\n",
    )
}

/// The place of the press that opens the list of `combo`: the drop-down, or an editable one's
/// arrow.
fn opener(combo: &Combo) -> Result<egui::Pos2, String> {
    if !combo.editable {
        return Ok(combo.rect.center());
    }
    let arrow = combo.ctx.read_response(combo.id.with("arrow"));
    Ok(arrow.ok_or("no arrow")?.rect.center())
}

/// N4 (`combo_box.interaction`): adwaita states none, and without an atlas none is stated, so
/// both forms are egui's in their keys: on the focused, closed drop-down Down chooses nothing
/// and F4 opens nothing, where `QComboBox`'s Down takes the next row and F4 opens the list
/// (kde-breeze, adwaita with the model stated); a press opens the list and a press on a row
/// chooses it.
#[test]
fn without_qcomboboxs_model_stated_a_drop_downs_keys_are_eguis() -> TestResult {
    let adwaita = NtTheme::preset(Preset::Adwaita);
    assert_eq!(
        light(&adwaita).combo_box.interaction,
        None,
        "adwaita states none"
    );
    for editable in [false, true] {
        for (name, ctx, qt) in [
            (
                "kde-breeze",
                installed(&NtTheme::preset(Preset::KdeBreeze)),
                true,
            ),
            (
                "adwaita, stated",
                installed(&q_combo_box(Preset::Adwaita)),
                true,
            ),
            ("adwaita", installed(&adwaita), false),
            ("no atlas", egui::Context::default(), false),
        ] {
            let name = format!("{name}, editable {editable}");
            let mut combo = Combo::of(ctx, editable).focused();
            combo.press(egui::Key::ArrowDown);
            let after = if qt { FRUITS[2] } else { FRUITS[1] };
            let chosen = if editable {
                combo.text.as_str()
            } else {
                FRUITS[combo.selected]
            };
            assert_eq!(chosen, after, "{name}: Down");
            combo.press(egui::Key::F4);
            for _ in 0..3 {
                combo.frame(idle());
            }
            assert_eq!(combo.is_open(), qt, "{name}: F4");
            if !qt {
                combo.click(opener(&combo)?);
                combo.frame(idle());
                combo.frame(idle());
                assert!(combo.is_open(), "{name}: a press opens the list");
            }
            combo.click(combo.row("Cherry")?);
            let chosen = if editable {
                combo.text.as_str()
            } else {
                FRUITS[combo.selected]
            };
            assert_eq!(chosen, "Cherry", "{name}: a press on a row");
        }
    }
    Ok(())
}

/// Over every preset and without an atlas, in both forms: a disabled row of a drop-down's list is
/// chosen by no press on it, nor by the arrow keys and Enter or Space, which reach the rows after
/// it.
#[test]
fn a_disabled_row_is_never_chosen() -> TestResult {
    let mut wrong = Vec::new();
    let presets = Preset::ALL.iter().copied().map(Some).chain([None]);
    for (preset, editable) in presets.flat_map(|p| [(p, false), (p, true)]) {
        let opened = || -> Result<Combo, String> {
            let ctx = match preset {
                Some(preset) => installed(&NtTheme::preset(preset)),
                None => egui::Context::default(),
            };
            let mut combo = Combo::of(ctx, editable);
            combo.rows[2] = Item::new("Blueberry").enabled(false);
            combo.click(opener(&combo)?);
            for _ in 0..3 {
                combo.frame(idle());
            }
            if !combo.is_open() {
                return Err(format!("{preset:?}, editable {editable}: not open"));
            }
            Ok(combo)
        };
        let chosen = |combo: &Combo| {
            if editable {
                combo.text.clone()
            } else {
                FRUITS[combo.selected].to_owned()
            }
        };
        let mut combo = opened()?;
        combo.click(combo.row("Blueberry")?);
        if chosen(&combo) != "Banana" {
            wrong.push(format!("{preset:?}, editable {editable}: by a press"));
        }
        for key in [egui::Key::Enter, egui::Key::Space] {
            let mut reached = Vec::new();
            for steps in 1..=FRUITS.len() + 1 {
                let mut combo = opened()?;
                for _ in 0..steps {
                    combo.press(egui::Key::ArrowDown);
                    combo.frame(idle());
                }
                combo.press(key);
                reached.push(chosen(&combo));
            }
            if reached.iter().any(|row| row == "Blueberry") {
                wrong.push(format!("{preset:?}, editable {editable}: by {key:?}"));
            }
            if key == egui::Key::Enter && !reached.iter().any(|row| row == "Cherry") {
                wrong.push(format!(
                    "{preset:?}, editable {editable}: Cherry not reached"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

#[test]
fn a_drop_down_that_knows_its_rows_works_without_an_atlas() -> TestResult {
    let ctx = egui::Context::default();
    let mut combo = Combo::of(ctx, false);
    combo.click(combo.rect.center());
    combo.frame(idle());
    combo.frame(idle());
    combo.click(combo.row("Cherry")?);
    assert_eq!((combo.selected, combo.changed), (3, true));
    // the editable form too, press-only as no theme states `QComboBox`'s keys
    let mut combo = Combo::of(egui::Context::default(), true);
    combo.click(opener(&combo)?);
    combo.frame(idle());
    combo.frame(idle());
    combo.click(combo.row("Apple")?);
    assert_eq!(combo.text, "Apple");
    Ok(())
}
