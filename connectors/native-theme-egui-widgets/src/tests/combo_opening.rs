//! Where a drop-down's list opens: at its chosen row.

use super::*;

use std::cell::{Cell, RefCell};

use native_theme_egui::native_theme::ComboBoxInteraction;

use crate::combo_box;

const ROWS: usize = 60;
const CHOSEN: usize = 41;

/// A drop-down of [`ROWS`] rows, the row [`CHOSEN`] chosen, of colours where `colors`.
struct Long {
    ctx: egui::Context,
    colors: bool,
    clock: Cell<f64>,
    field: Cell<egui::Rect>,
    /// What shows of the open list, and its rows, as the last pass laid them.
    shown: Cell<egui::Rect>,
    rows: RefCell<Vec<egui::Rect>>,
}

impl Long {
    fn new(theme: &NtTheme, colors: bool) -> Self {
        let list = Self {
            ctx: installed(theme),
            colors,
            clock: Cell::new(0.0),
            field: Cell::new(egui::Rect::NOTHING),
            shown: Cell::new(egui::Rect::NOTHING),
            rows: RefCell::default(),
        };
        list.step(vec![]);
        list
    }

    fn step(&self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.clock.set(self.clock.get() + 0.25);
        self.rows.borrow_mut().clear();
        let input = egui::RawInput {
            events,
            ..at(self.clock.get())
        };
        let (out, field) = response(&self.ctx, input, |ui| {
            let list = ComboBox::from_id_salt("long").selected_text("Chosen");
            let show = list.show_ui(ui, |ui| {
                self.shown.set(ui.clip_rect());
                // the sizing pass lays the rows before the pass that draws them
                let mut rows = self.rows.borrow_mut();
                rows.clear();
                for i in 0..ROWS {
                    let row = if self.colors {
                        combo_box::color_row(ui, i == CHOSEN, egui::Color32::BLUE)
                    } else {
                        combo_box::row(ui, i == CHOSEN, format!("Row {i}"))
                    };
                    rows.push(row.rect);
                }
            });
            show.response
        });
        self.field.set(field.rect);
        out
    }

    /// A click on the drop-down, whose pass lays the list unseen
    /// (`egui-0.38.1/src/containers/area.rs`, a sizing pass), and the next frame, the first that
    /// shows it.
    fn first_frame(&self) -> egui::FullOutput {
        let at = self.field.get().center();
        for pressed in [true, false] {
            self.step(pointer(at, pressed).events);
        }
        self.step(vec![])
    }

    /// [`Self::first_frame`] and two frames after it.
    fn open(&self) {
        self.first_frame();
        self.step(vec![]);
        self.step(vec![]);
    }

    fn row(&self, i: usize) -> Result<egui::Rect, String> {
        let rows = self.rows.borrow();
        rows.get(i).copied().ok_or("the list is closed".to_owned())
    }

    /// Whether the row `i` shows whole.
    fn whole(&self, i: usize) -> Result<bool, String> {
        let (row, shown) = (self.row(i)?, self.shown.get());
        Ok(row.top() >= shown.top() && row.bottom() <= shown.bottom())
    }
}

/// A list longer than its panel opens with its chosen row whole in view, moved no further than
/// that, under a theme with KDE's drop-down and under those without, a list of texts and one of
/// colours; a wheel turned then scrolls it away, and it stays away while the list is open;
/// opened again it is in view again. Shown under KDE's alone, the others' lists opened at the
/// top, the chosen row below their panel; asked for in every pass, the wheel would move nothing.
#[test]
fn a_list_opens_with_its_chosen_row_in_view() -> TestResult {
    let mut without = 0;
    for preset in [
        Preset::KdeBreeze,
        Preset::Adwaita,
        Preset::Windows11,
        Preset::Material3,
    ] {
        let theme = NtTheme::preset(preset);
        let qt = light(&theme).combo_box.interaction == Some(ComboBoxInteraction::QComboBox);
        without += usize::from(!qt);
        for colors in [false, true] {
            let case = format!("{preset:?}, colours {colors}");
            let list = Long::new(&theme, colors);
            list.open();
            let (row, shown) = (list.row(CHOSEN)?, list.shown.get());
            assert!(list.whole(CHOSEN)?, "{case}: opened, {row:?} in {shown:?}");
            assert!(
                !list.whole(0)?,
                "{case}: the list is no longer than its panel"
            );
            assert!(
                shown.bottom() - row.bottom() < row.height(),
                "{case}: moved further than into view, {row:?} in {shown:?}"
            );

            // on the row: the list's own clip is as wide as the window
            let over = row.center();
            list.step(vec![egui::Event::PointerMoved(over)]);
            list.step(vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 5000.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            }]);
            for _ in 0..20 {
                list.step(vec![]);
            }
            assert!(list.whole(0)?, "{case}: the wheel scrolls to the top");
            assert!(!list.whole(CHOSEN)?, "{case}: the chosen row came back");

            list.step(pressed(egui::Key::Escape).events);
            list.step(vec![]);
            list.step(vec![]);
            assert!(list.row(0).is_err(), "{case}: Escape closes the list");
            list.open();
            assert!(list.whole(CHOSEN)?, "{case}: opened again");
        }
    }
    assert!(without > 0, "every theme here has KDE's drop-down");
    Ok(())
}

/// The first frame that shows the list shows its chosen row, drawn where it stays, the first time
/// the list opens and the next. As egui takes a row's wish up two passes after it, the list stood
/// two frames at its top.
#[test]
fn the_first_frame_of_a_list_shows_its_chosen_row() -> TestResult {
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Windows11] {
        for colors in [false, true] {
            let case = format!("{preset:?}, colours {colors}");
            let list = Long::new(&NtTheme::preset(preset), colors);
            for time in ["first", "again"] {
                let out = list.first_frame();
                let (row, shown) = (list.row(CHOSEN)?, list.shown.get());
                assert!(list.whole(CHOSEN)?, "{case}, {time}: {row:?} in {shown:?}");
                let words = flat(&out.shapes).into_iter().find_map(|shape| match shape {
                    egui::Shape::Text(text) if text.galley.text() == format!("Row {CHOSEN}") => {
                        Some(text.visual_bounding_rect().center())
                    }
                    _ => None,
                });
                let drawn = words.is_some_and(|at| row.contains(at));
                assert!(colors || drawn, "{case}, {time}: {words:?} in {row:?}");
                list.step(vec![]);
                list.step(vec![]);
                assert_eq!(list.row(CHOSEN)?, row, "{case}, {time}: at rest");
                list.step(pressed(egui::Key::Escape).events);
                // let go: held on it does nothing more under WinUI's model (windows.md E120)
                list.step(vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }]);
                list.step(vec![]);
                assert!(list.row(0).is_err(), "{case}, {time}: closed");
            }
        }
    }
    Ok(())
}
