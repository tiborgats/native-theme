//! An empty list and disabled rows through the list itself under the models of GTK, AppKit and
//! WinUI.

use super::*;

const WIN_UI: &str = "[widgets.list]\ninteraction = \"win_ui_list_view\"\n";

/// The list of the first `count` of [`ROWS`], the rows `disabled` disabled, one row selected at a
/// time, and a button after it.
struct Rows {
    ctx: egui::Context,
    count: usize,
    disabled: Vec<usize>,
    out: RefCell<ListOutput>,
    after: Cell<Option<egui::Id>>,
}

impl Rows {
    fn new(model: &str, count: usize, disabled: &[usize]) -> Self {
        let list = Self {
            ctx: installed_still(&patched_theme(Preset::Adwaita, model)),
            count,
            disabled: disabled.to_vec(),
            out: RefCell::default(),
            after: Cell::default(),
        };
        list.settle(idle());
        list
    }

    fn settle(&self, input: egui::RawInput) {
        for input in [input, idle(), idle()] {
            let _ = pass(&self.ctx, input, |ui| {
                let out = List::new(ui)
                    .height(480.0)
                    .selection(Selection::Row)
                    .disabled(&self.disabled)
                    .row_text(|row| text(row).to_owned())
                    .show(self.count, |ui, row| {
                        ui.label(text(row));
                    });
                *self.out.borrow_mut() = out;
                self.after.set(Some(ui.button("after").id));
            });
        }
    }

    fn selected(&self) -> Vec<usize> {
        self.out.borrow().selected.clone()
    }

    fn click(&self, row: usize) -> TestResult {
        let at = {
            let out = self.out.borrow();
            let laid = out.rows.iter().find(|(index, _)| *index == row);
            laid.map(|(_, row)| row.rect.center()).ok_or("no row")?
        };
        self.settle(pointer(at, true));
        self.settle(pointer(at, false));
        Ok(())
    }
}

/// The keys on a list of no rows select nothing and Tab goes on past it: no row to go to is none,
/// and not the row 0.
#[test]
fn the_keys_of_an_empty_list_select_nothing() {
    for model in [GTK, APP_KIT, WIN_UI] {
        let list = Rows::new(model, 0, &[]);
        // to the list, or past it where nothing of it takes the focus
        list.settle(pressed(egui::Key::Tab));
        for key in [
            egui::Key::ArrowDown,
            egui::Key::ArrowUp,
            egui::Key::Home,
            egui::Key::End,
            egui::Key::PageDown,
            egui::Key::PageUp,
            egui::Key::Space,
            egui::Key::Enter,
        ] {
            list.settle(pressed(key));
            assert!(list.selected().is_empty(), "{model}: {key:?}");
        }
        list.settle(pressed(egui::Key::Tab));
        let focused = list.ctx.memory(egui::Memory::focused);
        assert!(
            focused.is_none() || focused == list.after.get(),
            "{model}: Tab"
        );
    }
}

/// Up and Down go past a disabled row, End and Home to the last and the first that is not, a
/// letter to the first enabled row it begins and a click on a disabled one selects nothing. Were
/// the rows told disabled not passed over, Down from the row 0 would select the row 1.
#[test]
fn the_keys_pass_over_disabled_rows() -> TestResult {
    use egui::Key;
    for model in [GTK, APP_KIT, WIN_UI] {
        let list = Rows::new(model, ROWS.len(), &[1, 11]);
        list.click(0)?;
        assert_eq!(list.selected(), [0], "{model}: the click");
        list.click(1)?;
        assert_eq!(list.selected(), [0], "{model}: a click on a disabled row");
        list.settle(pressed(Key::ArrowDown));
        assert_eq!(list.selected(), [2], "{model}: Down");
        list.settle(pressed(Key::ArrowUp));
        assert_eq!(list.selected(), [0], "{model}: Up");
        if model == APP_KIT {
            // Apple is disabled
            let mut input = at(10.0);
            input.events.push(egui::Event::Text("a".to_owned()));
            list.settle(input);
            assert_eq!(list.selected(), [2], "{model}: a letter");
        } else {
            list.settle(pressed(Key::End));
            assert_eq!(list.selected(), [10], "{model}: End");
            list.settle(pressed(Key::Home));
            assert_eq!(list.selected(), [0], "{model}: Home");
        }
    }
    Ok(())
}
