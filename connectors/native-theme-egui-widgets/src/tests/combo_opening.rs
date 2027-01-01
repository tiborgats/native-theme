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

    fn step(&self, events: Vec<egui::Event>) {
        self.clock.set(self.clock.get() + 0.25);
        self.rows.borrow_mut().clear();
        let input = egui::RawInput {
            events,
            ..at(self.clock.get())
        };
        let (_, field) = response(&self.ctx, input, |ui| {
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
    }

    /// A click on the drop-down and three passes after it. egui lays the list unseen in the
    /// click's (`egui-0.38.1/src/containers/area.rs`, a sizing pass), draws it in the next and
    /// takes the row's wish to be seen up in the one after, whose content it has laid by then
    /// (`scroll_area.rs`, `ScrollArea::begin`): the third shows the row.
    fn open(&self) {
        let at = self.field.get().center();
        for pressed in [true, false] {
            self.step(pointer(at, pressed).events);
        }
        self.step(vec![]);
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
