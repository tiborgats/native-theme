//! The crate's context menu ([`crate::menu::ContextMenu`]): KDE's place on X11 (kde-more.md K701
//! to K703) and a press outside it used up (K705, K706), under kde-breeze; egui's own elsewhere.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{Direction, Preset, Theme as NtTheme};

use super::{TestResult, atlas_of, installed_atlas, on_x11, pass};
use crate::menu::ContextMenu;

/// The window's room in points.
const ROOM: egui::Vec2 = egui::vec2(400.0, 300.0);

/// A window of a target filling it, a push button on it at (20, 20), and the target's context
/// menu of three buttons.
struct Scene {
    ctx: egui::Context,
    x11: (f32, egui::Pos2),
    room: egui::Vec2,
    clicks: u32,
    menu: Option<egui::Rect>,
}

impl Scene {
    fn new(preset: Preset, direction: Direction, x11: (f32, egui::Pos2)) -> Self {
        Self::in_room(preset, direction, x11, ROOM)
    }

    fn in_room(
        preset: Preset,
        direction: Direction,
        x11: (f32, egui::Pos2),
        room: egui::Vec2,
    ) -> Self {
        let theme = NtTheme::preset(preset);
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let mut scene = Self {
            ctx,
            x11,
            room,
            clicks: 0,
            menu: None,
        };
        for _ in 0..2 {
            scene.frame(Vec::new());
        }
        scene
    }

    /// One pass of `events`.
    fn frame(&mut self, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.room)),
            events,
            focused: true,
            ..Default::default()
        };
        let input = on_x11(input, self.x11);
        let mut clicks = 0;
        let mut menu = None;
        let _ = pass(&self.ctx, input, |ui| {
            let target = ui.interact(
                ui.max_rect(),
                egui::Id::unique("target"),
                egui::Sense::click(),
            );
            let push = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(60.0, 24.0));
            if ui.put(push, egui::Button::new("Push")).clicked() {
                clicks += 1;
            }
            menu = ContextMenu::new(&target)
                .show(|ui| {
                    for name in ["One", "Two", "Three"] {
                        let _ = ui.button(name);
                    }
                })
                .map(|shown| shown.response.rect);
        });
        self.clicks += clicks;
        self.menu = menu;
    }

    /// A press and, a pass later, the release of `button` at `at`, then passes until the menu
    /// is laid.
    fn click(&mut self, at: egui::Pos2, button: egui::PointerButton) {
        for pressed in [true, false] {
            self.frame(vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
        }
        for _ in 0..3 {
            self.frame(Vec::new());
        }
    }

    /// The menu's top left corner on the device, from the window's.
    fn drawn(&self) -> Result<egui::Pos2, String> {
        let menu = self.menu.ok_or("the menu is not open")?;
        let s = self.x11.0;
        Ok(egui::pos2(
            (s * menu.min.x).round(),
            (s * menu.min.y).round(),
        ))
    }
}

/// KDE's place for a menu `size` points large opened at `at` (points in the window) on one axis,
/// from the window's device place `w` at `s`: the pointer's global logical position rounded,
/// `g`, made `at` by `lay`, times the scale rounded halves up, less `w`.
fn kde(s: f32, w: f32, at: f32, lay: impl Fn(f32) -> f32) -> f32 {
    let r = |v: f32| (v + 0.5).floor();
    r(s * lay(r(w / s + at))) - w
}

/// K701: at 1.25 with the window at the screen's origin, the pointer at device (401, 302), the
/// logical (320.8, 241.6), the menu's top left corner at `g` (321, 242), its first device row
/// 303, one below the pointer's, where egui's own place is the pointer's row; under adwaita, which
/// states no placement, egui's own.
#[test]
fn a_context_menu_opens_at_the_pointers_rounded_logical_place() -> TestResult {
    let at = egui::pos2(401.0 / 1.25, 302.0 / 1.25);
    for (preset, want) in [
        (Preset::KdeBreeze, egui::pos2(401.0, 303.0)),
        (Preset::Adwaita, egui::pos2(401.0, 302.0)),
    ] {
        let room = egui::vec2(800.0, 600.0);
        let mut scene = Scene::in_room(preset, Direction::Ltr, (1.25, egui::Pos2::ZERO), room);
        scene.click(at, egui::PointerButton::Secondary);
        assert_eq!(
            scene.drawn()?,
            want,
            "{preset:?}: the menu's corner on the device"
        );
    }
    Ok(())
}

/// K702, K703: right to left the menu's right edge is at `g`, at the left edge it flips to `g`;
/// left to right at the right edge it slides back to end at the window's; at the bottom, both
/// ways, it flips above the pointer; at 0.75 with the window at device (76, 50), K558's.
#[test]
fn a_context_menu_flips_and_slides_at_the_edges_as_kdes() -> TestResult {
    let (s, w) = (0.75, egui::pos2(76.0, 50.0));
    let mut wrong = Vec::new();
    for (direction, at, name) in [
        (Direction::Ltr, egui::pos2(150.3, 100.6), "left to right"),
        (Direction::Rtl, egui::pos2(150.3, 100.6), "right to left"),
        (
            Direction::Ltr,
            egui::pos2(397.1, 100.6),
            "at the right edge",
        ),
        (
            Direction::Rtl,
            egui::pos2(3.1, 100.6),
            "right to left at the left edge",
        ),
        (Direction::Ltr, egui::pos2(150.3, 296.2), "at the bottom"),
        (
            Direction::Rtl,
            egui::pos2(150.3, 296.2),
            "right to left at the bottom",
        ),
    ] {
        let mut scene = Scene::new(Preset::KdeBreeze, direction, (s, w));
        scene.click(at, egui::PointerButton::Secondary);
        let menu = scene.menu.ok_or(format!("{name}: no menu"))?;
        let size = menu.size();
        let (first, last) = (w / s, (w / s) + ROOM);
        let rtl = direction == Direction::Rtl;
        let want_x = kde(s, w.x, at.x, |g| {
            if rtl {
                if g - size.x >= first.x { g - size.x } else { g }
            } else if g + size.x > last.x {
                last.x - size.x
            } else {
                g
            }
        });
        let want_y = kde(s, w.y, at.y, |g| {
            if g + size.y > last.y { g - size.y } else { g }
        });
        let drawn = scene.drawn()?;
        if drawn != egui::pos2(want_x, want_y) {
            wrong.push(format!("{name}: {drawn:?}, want ({want_x}, {want_y})"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// K705, K706: under kde-breeze a left press outside the open menu, on a push button, closes the
/// menu and is used up: the button is not clicked; a right press outside closes it and opens none.
/// Under adwaita, egui's own: the press closes the menu and clicks the button.
#[test]
fn a_press_outside_a_context_menu_is_used_up_where_the_theme_says_so() -> TestResult {
    let push = egui::pos2(50.0, 32.0);
    for (preset, clicked) in [(Preset::KdeBreeze, 0), (Preset::Adwaita, 1)] {
        let mut scene = Scene::new(preset, Direction::Ltr, (1.0, egui::pos2(100.0, 80.0)));
        scene.click(egui::pos2(200.0, 100.0), egui::PointerButton::Secondary);
        assert!(scene.menu.is_some(), "{preset:?}: the menu opened");
        scene.click(push, egui::PointerButton::Primary);
        assert!(
            scene.menu.is_none(),
            "{preset:?}: the left press closed the menu"
        );
        assert_eq!(
            scene.clicks, clicked,
            "{preset:?}: the push button's clicks"
        );
    }
    let mut scene = Scene::new(
        Preset::KdeBreeze,
        Direction::Ltr,
        (1.0, egui::pos2(100.0, 80.0)),
    );
    scene.click(egui::pos2(200.0, 100.0), egui::PointerButton::Secondary);
    assert!(scene.menu.is_some(), "the menu opened");
    scene.click(egui::pos2(300.0, 250.0), egui::PointerButton::Secondary);
    assert!(scene.menu.is_none(), "a right press outside opened no menu");
    Ok(())
}
