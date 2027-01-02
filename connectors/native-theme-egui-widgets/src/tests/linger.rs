//! A menu and a drop-down's list that stay a while after a click ran an item
//! (`timings.menu_linger_ms`).

use super::*;

use std::cell::Cell;

use crate::combo_box;
use crate::menu::Item;
use native_theme_egui::native_theme::{Timing, Transition};

/// The colour of a square in the popup; no theme's.
const MARK: egui::Color32 = egui::Color32::from_rgb(255, 0, 255);

/// A popup of one row that an application opens, under a theme whose menus and lists stay 118 ms
/// and then fade evenly in 100.
struct Stage {
    ctx: egui::Context,
    role: Role,
    ran: Cell<u32>,
    row: Cell<egui::Rect>,
}

impl Stage {
    fn of(role: Role) -> Self {
        let fades = Some(Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        });
        let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(move |r| {
            r.timings.menu_linger_ms = Some(118);
            r.menu.exit_transition = fades;
            r.combo_box.list_exit_transition = fades;
        });
        let stage = Self {
            ctx: installed(&theme),
            role,
            ran: Cell::new(0),
            row: Cell::new(egui::Rect::NOTHING),
        };
        let _ = stage.pass(0.0, vec![]);
        egui::Popup::open_id(&stage.ctx, Self::id());
        for ms in [10.0, 20.0, 1000.0] {
            let _ = stage.pass(ms, vec![]);
        }
        stage
    }

    fn id() -> egui::Id {
        egui::Id::unique("lingers")
    }

    /// The opacity of the square in a pass `ms` milliseconds in, where the popup is drawn.
    fn pass(&self, ms: f64, events: Vec<egui::Event>) -> Option<f32> {
        let input = egui::RawInput {
            time: Some(ms / 1000.0),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            events,
            focused: true,
            ..Default::default()
        };
        let out = pass(&self.ctx, input, |ui| {
            let at = egui::pos2(50.0, 50.0);
            egui::Popup::new(Self::id(), ui.ctx().clone(), at, ui.layer_id())
                .kind(egui::PopupKind::Menu)
                .open_memory(None)
                .show(|ui| {
                    ui.native_set_style(self.role, RoleVariant::Normal);
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, MARK);
                    let row = if self.role == Role::Menu {
                        ui.add(Item::new("Run"))
                    } else {
                        combo_box::row(ui, false, "Run")
                    };
                    self.row.set(row.rect);
                    if row.clicked() {
                        self.ran.set(self.ran.get() + 1);
                    }
                });
        });
        rects(&out)
            .into_iter()
            .find(|r| r.rect.size() == egui::vec2(20.0, 20.0) && r.fill.g() == 0 && r.fill.r() > 0)
            .map(|r| f32::from(r.fill.a()) / 255.0)
    }

    /// A click on the row, let go at `ms`.
    fn click(&self, ms: f64) -> Option<f32> {
        let at = self.row.get().center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = self.pass(ms - 20.0, vec![egui::Event::PointerMoved(at)]);
        let _ = self.pass(ms - 10.0, vec![button(true)]);
        self.pass(ms, vec![button(false)])
    }
}

/// The row runs at the release; the popup is drawn whole for 118 ms from there, takes no second
/// click meanwhile, and then fades. Without the code it fades from the pass after the click.
#[test]
fn a_popup_stays_after_a_click_ran_its_item() {
    for role in [Role::Menu, Role::ComboBoxList] {
        let stage = Stage::of(role);
        assert_eq!(stage.click(2000.0), Some(1.0), "{role:?}");
        assert_eq!(stage.ran.get(), 1, "{role:?}: at the release");
        assert!(
            !egui::Popup::is_id_open(&stage.ctx, Stage::id()),
            "{role:?}"
        );
        assert_eq!(stage.pass(2010.0, vec![]), Some(1.0), "{role:?}");
        assert_eq!(stage.click(2060.0), Some(1.0), "{role:?}");
        assert_eq!(stage.ran.get(), 1, "{role:?}: no second click");
        assert_eq!(stage.pass(2117.0, vec![]), Some(1.0), "{role:?}");
        let going = stage.pass(2119.0, vec![]);
        assert!(going.is_some_and(|left| left < 1.0), "{role:?}: {going:?}");
        let half = stage.pass(2168.0, vec![]);
        assert!(
            half.is_some_and(|left| (left - 0.5).abs() < 0.01),
            "{role:?}: {half:?}"
        );
        assert_eq!(stage.pass(2220.0, vec![]), None, "{role:?}: gone");
    }
}

/// Closed by the application it fades at once. Were the wait every closing's, it would be whole.
#[test]
fn a_popup_closed_without_a_click_does_not_stay() {
    for role in [Role::Menu, Role::ComboBoxList] {
        let stage = Stage::of(role);
        assert_eq!(stage.pass(2000.0, vec![]), Some(1.0), "{role:?}");
        egui::Popup::close_id(&stage.ctx, Stage::id());
        let _ = stage.pass(2010.0, vec![]);
        let half = stage.pass(2060.0, vec![]);
        assert!(
            half.is_some_and(|left| (left - 0.5).abs() < 0.01),
            "{role:?}: {half:?}"
        );
    }
}
