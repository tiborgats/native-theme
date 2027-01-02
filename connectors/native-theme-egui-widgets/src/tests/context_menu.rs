//! The crate's context menu ([`crate::menu::ContextMenu`]): KDE's place on X11 (kde-more.md K701
//! to K703) and a press outside it used up (K705, K706), under kde-breeze; egui's own elsewhere.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{Direction, Preset, Theme as NtTheme};

use super::{TestResult, atlas_of, installed_atlas, on_x11, pass, patched_theme};
use crate::menu::ContextMenu;

/// The window's room in points.
const ROOM: egui::Vec2 = egui::vec2(400.0, 300.0);

/// A window of a target filling it, a push button on it at (20, 20), and the target's context
/// menu of three buttons; or, [`Scene::in_dialog`], those in the body of an open
/// [`crate::dialog::Dialog`], the target the body's room.
struct Scene {
    ctx: egui::Context,
    x11: (f32, egui::Pos2),
    room: egui::Vec2,
    clicks: u32,
    menu: Option<egui::Rect>,
    /// Whether the scene lies in a dialog.
    dialog: bool,
    /// The target's and the push button's rects in the last pass.
    laid: Option<(egui::Rect, egui::Rect)>,
    /// Whether the dialog was closed by the user.
    dismissed: bool,
    /// The menu's content, a room of this size in place of its three buttons where set.
    content: Option<egui::Vec2>,
    /// The point a key asks the menu at in the next pass alone ([`ContextMenu::by_key`]).
    by_key: Option<egui::Pos2>,
}

/// The target `target` and the push button at `push`, and the target's context menu, its
/// content `content`'s room where set, opened by a key at `by_key` where set: whether the
/// button was clicked, and the menu's rect where it is open.
fn lay(
    ui: &mut egui::Ui,
    target: egui::Rect,
    push: egui::Rect,
    (content, by_key): (Option<egui::Vec2>, Option<egui::Pos2>),
) -> (bool, Option<egui::Rect>) {
    let target = ui.interact(target, egui::Id::unique("target"), egui::Sense::click());
    let clicked = ui.put(push, egui::Button::new("Push")).clicked();
    let menu = ContextMenu::new(&target)
        .by_key(by_key)
        .show(|ui| match content {
            Some(size) => {
                let _ = ui.allocate_exact_size(size, egui::Sense::hover());
            }
            None => {
                for name in ["One", "Two", "Three"] {
                    let _ = ui.button(name);
                }
            }
        })
        .map(|shown| shown.response.rect);
    (clicked, menu)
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
        Self::laid_out(preset, direction, x11, room, false)
    }

    /// [`Scene::new`] in an open dialog.
    fn in_dialog(preset: Preset, x11: (f32, egui::Pos2)) -> Self {
        Self::laid_out(preset, Direction::Ltr, x11, ROOM, true)
    }

    fn laid_out(
        preset: Preset,
        direction: Direction,
        x11: (f32, egui::Pos2),
        room: egui::Vec2,
        dialog: bool,
    ) -> Self {
        let theme = NtTheme::preset(preset);
        let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(direction)));
        let mut scene = Self {
            ctx,
            x11,
            room,
            clicks: 0,
            menu: None,
            dialog,
            laid: None,
            dismissed: false,
            content: None,
            by_key: None,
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
        let (mut clicked, mut menu, mut laid, mut dismissed) = (false, None, None, false);
        let (dialog, content) = (self.dialog, (self.content, self.by_key.take()));
        let _ = pass(&self.ctx, input, |ui| {
            let push_at = |min: egui::Pos2| {
                egui::Rect::from_min_size(min + egui::vec2(20.0, 20.0), egui::vec2(60.0, 24.0))
            };
            if !dialog {
                let target = ui.max_rect();
                let push = push_at(egui::Pos2::ZERO);
                (clicked, menu) = lay(ui, target, push, content);
                laid = Some((target, push));
                return;
            }
            let body = |ui: &mut egui::Ui| {
                let (target, _) =
                    ui.allocate_exact_size(egui::vec2(240.0, 120.0), egui::Sense::hover());
                let push = push_at(target.min);
                let (clicked, menu) = lay(ui, target, push, content);
                (clicked, menu, (target, push))
            };
            let shown = crate::dialog::Dialog::new(egui::Id::unique("dialog"))
                .on_close(|| dismissed = true)
                .show(ui.ctx(), body, |_| ());
            if let Some(shown) = shown {
                let (inner, ()) = shown.inner;
                (clicked, menu) = (inner.0, inner.1);
                laid = Some(inner.2);
            }
        });
        self.clicks += u32::from(clicked);
        self.menu = menu;
        self.laid = laid;
        self.dismissed |= dismissed;
    }

    /// One pass of a second window, empty, with no events.
    fn other_window(&self) {
        let other = egui::ViewportId::from_hash_of("other window");
        let mut input = egui::RawInput {
            viewport_id: other,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, ROOM)),
            ..Default::default()
        };
        input.viewports.insert(other, egui::ViewportInfo::default());
        let _ = pass(&self.ctx, input, |_| ());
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

/// K1186: a menu the Menu key opens at a point stands with its top left corner there left to
/// right, and right to left too, unless the pointer's last place lies from 3 left or above to 2
/// right or below of the point, where its right edge is at the pointer, its top at the point;
/// under adwaita, which states no placement, none.
#[test]
fn a_menu_the_menu_key_opens_stands_at_its_point_as_kdes() -> TestResult {
    let point = egui::pos2(149.0, 164.0);
    let size = egui::vec2(79.0, 153.0);
    let place = |preset, direction, pointer: Option<egui::Pos2>| {
        let ctx = installed_atlas(&atlas_of(&NtTheme::preset(preset), |c| {
            c.with_direction(direction)
        }));
        let mut placed = None;
        let _ = pass(&ctx, on_x11(super::idle(), (1.0, egui::Pos2::ZERO)), |ui| {
            placed =
                native_theme_egui::context_menu_place_by_key(ui.ctx(), point, pointer, Some(size));
        });
        placed
    };
    let at = |x: f32, y: f32| Some(egui::pos2(x, y));
    let kde = Preset::KdeBreeze;
    assert_eq!(
        place(kde, Direction::Ltr, None),
        Some(point),
        "left to right"
    );
    assert_eq!(
        place(kde, Direction::Ltr, at(149.0, 164.0)),
        Some(point),
        "left to right, the pointer at the point"
    );
    assert_eq!(place(kde, Direction::Rtl, None), Some(point), "no pointer");
    for (dx, dy, before) in [
        (0.0, 0.0, true),
        (2.0, 0.0, true),
        (-3.0, 0.0, true),
        (0.0, 2.0, true),
        (-3.0, -3.0, true),
        (2.0, -2.0, true),
        (3.0, 0.0, false),
        (-4.0, 0.0, false),
        (0.0, 3.0, false),
        (0.0, -4.0, false),
    ] {
        let pointer = egui::pos2(point.x + dx, point.y + dy);
        let want = if before {
            egui::pos2(pointer.x - size.x, point.y)
        } else {
            point
        };
        assert_eq!(
            place(kde, Direction::Rtl, Some(pointer)),
            Some(want),
            "right to left, the pointer at ({dx}, {dy})"
        );
    }
    assert_eq!(
        place(Preset::Adwaita, Direction::Ltr, None),
        None,
        "adwaita"
    );
    Ok(())
}

/// Review AS MINOR 1, K1186 through [`ContextMenu::show`]: right to left under kde-breeze, a
/// menu a key opens at a point where the pointer was last seen, the pointer since gone from the
/// window, stands at the pointer's left, its top at the point, and stays open without the key;
/// once closed, a right click elsewhere opens it at the click's place, not the key's.
#[test]
fn a_menu_opened_by_key_reads_the_pointers_last_place_and_a_right_click_forgets_it() -> TestResult {
    let point = egui::pos2(149.0, 164.0);
    let mut scene = Scene::new(Preset::KdeBreeze, Direction::Rtl, (1.0, egui::Pos2::ZERO));
    scene.frame(vec![egui::Event::PointerMoved(point)]);
    scene.frame(vec![egui::Event::PointerGone]);
    scene.by_key = Some(point);
    scene.frame(Vec::new());
    for _ in 0..3 {
        scene.frame(Vec::new());
    }
    let menu = scene.menu.ok_or("the key opened no menu")?;
    let want = egui::pos2(
        kde(1.0, 0.0, point.x, |g| g - menu.width()),
        kde(1.0, 0.0, point.y, |g| g),
    );
    assert_eq!(
        scene.drawn()?,
        want,
        "at the pointer's left, its top at the point: {menu:?}"
    );
    scene.frame(vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    scene.frame(Vec::new());
    assert!(scene.menu.is_none(), "Escape closes it");
    let click = egui::pos2(300.0, 60.0);
    scene.click(click, egui::PointerButton::Secondary);
    let by_click = scene.menu.ok_or("the right click opened no menu")?;
    let mut fresh = Scene::new(Preset::KdeBreeze, Direction::Rtl, (1.0, egui::Pos2::ZERO));
    fresh.click(click, egui::PointerButton::Secondary);
    assert_eq!(Some(by_click), fresh.menu, "the right click's place");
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

/// K702, K703 in Q27's own figures: at 1.25 with the window filling Xvfb's 1600 x 1000 screen
/// (a room of 1280 x 800) and a menu of Qt's 76 x 153, left to right the pointer at device
/// (1560, 300) puts the panel at 1505..1599 x 300..490, slid back; at (400, 980), 400..494 x
/// 789..979, flipped above. The menu's content is sized so that its frame is Qt's.
#[test]
fn a_context_menu_at_the_screens_edges_lands_on_q27s_pixels() -> TestResult {
    let room = egui::vec2(1280.0, 800.0);
    let qt = egui::vec2(76.0, 153.0);
    let open = |content: egui::Vec2, device: egui::Pos2| {
        let mut scene = Scene::in_room(
            Preset::KdeBreeze,
            Direction::Ltr,
            (1.25, egui::Pos2::ZERO),
            room,
        );
        scene.content = Some(content);
        scene.click(device / 1.25, egui::PointerButton::Secondary);
        scene
    };
    // the frame round a content of a known size
    let known = egui::vec2(40.0, 40.0);
    let probe = open(known, egui::pos2(400.0, 300.0));
    let frame = probe.menu.ok_or("no menu")?.size() - known;
    for (device, want) in [
        (egui::pos2(1560.0, 300.0), egui::pos2(1505.0, 300.0)),
        (egui::pos2(400.0, 980.0), egui::pos2(400.0, 789.0)),
    ] {
        let scene = open(qt - frame, device);
        let menu = scene.menu.ok_or(format!("{device:?}: no menu"))?;
        assert_eq!(menu.size(), qt, "{device:?}: the menu is Qt's size");
        assert_eq!(scene.drawn()?, want, "{device:?}: the menu's corner");
    }
    Ok(())
}

/// K705, K706: under kde-breeze a left press outside the open menu, on a push button, closes the
/// menu and is used up: the button is not clicked; a right press outside closes it and opens none.
/// GNOME uses the left press up too (GN-84.8). Under material-3, which states nothing of it,
/// egui's own: the press closes the menu and clicks the button.
#[test]
fn a_press_outside_a_context_menu_is_used_up_where_the_theme_says_so() -> TestResult {
    let push = egui::pos2(50.0, 32.0);
    for (preset, clicked) in [
        (Preset::KdeBreeze, 0),
        (Preset::Adwaita, 0),
        (Preset::Material3, 1),
    ] {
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

/// The same press under a silent theme patched to state `layout.context_menu_dismissal`, as GTK's
/// (GN-84.8) and AppKit's (F2I-7.1) menus are left: used up, by the field alone; unpatched, the
/// press clicks the button.
#[test]
fn a_press_outside_a_context_menu_is_used_up_by_the_field_alone() {
    let theme = patched_theme(
        Preset::Ios13,
        "[layout]\ncontext_menu_dismissal = \"outside_press_consumed\"\n",
    );
    for (stated, clicked) in [(true, 0), (false, 1)] {
        let mut scene = Scene::new(
            Preset::Ios13,
            Direction::Ltr,
            (1.0, egui::pos2(100.0, 80.0)),
        );
        if stated {
            atlas_of(&theme, |ctx| ctx).install(&scene.ctx);
            scene.frame(Vec::new());
        }
        scene.click(egui::pos2(200.0, 100.0), egui::PointerButton::Secondary);
        assert!(scene.menu.is_some(), "stated {stated}: the menu opened");
        scene.click(egui::pos2(50.0, 32.0), egui::PointerButton::Primary);
        assert!(scene.menu.is_none(), "stated {stated}: the press closed it");
        assert_eq!(scene.clicks, clicked, "stated {stated}: the button");
    }
}

/// K705, K706 with a second window whose pass runs before each of the menu's window: the press
/// outside the menu on the push button is used up and closes the menu in its own window, the
/// one the press came in, under kde-breeze.
#[test]
fn a_press_outside_a_context_menu_closes_it_in_its_own_window() -> TestResult {
    let mut scene = Scene::new(
        Preset::KdeBreeze,
        Direction::Ltr,
        (1.0, egui::pos2(100.0, 80.0)),
    );
    scene.click(egui::pos2(200.0, 100.0), egui::PointerButton::Secondary);
    assert!(scene.menu.is_some(), "the menu opened");
    let push = egui::pos2(50.0, 32.0);
    for pressed in [true, false] {
        scene.other_window();
        scene.frame(vec![
            egui::Event::PointerMoved(push),
            egui::Event::PointerButton {
                pos: push,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
    }
    for _ in 0..3 {
        scene.other_window();
        scene.frame(Vec::new());
    }
    assert!(scene.menu.is_none(), "the press closed the menu");
    assert_eq!(scene.clicks, 0, "the push button's clicks");
    Ok(())
}

/// Under kde-breeze, where the release of the press a context menu used up never comes, the
/// next press of that button is the one its next release ends: a press on the push button then
/// clicks it.
#[test]
fn a_lost_release_takes_no_later_one() -> TestResult {
    let mut scene = Scene::new(
        Preset::KdeBreeze,
        Direction::Ltr,
        (1.0, egui::pos2(100.0, 80.0)),
    );
    scene.click(egui::pos2(200.0, 100.0), egui::PointerButton::Secondary);
    assert!(scene.menu.is_some(), "the menu opened");
    let press = |at: egui::Pos2, pressed: bool| {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    let outside = egui::pos2(20.0, 280.0);
    let menu = scene.menu.ok_or("no menu")?;
    assert!(
        !menu.contains(outside),
        "{outside:?} is outside the menu, {menu:?}"
    );
    scene.frame(press(outside, true));
    scene.frame(Vec::new());
    assert!(scene.menu.is_none(), "the press closed the menu");
    scene.click(egui::pos2(50.0, 32.0), egui::PointerButton::Primary);
    assert_eq!(scene.clicks, 1, "the push button's clicks");
    Ok(())
}

/// K705, K706 inside a modal dialog, whose layer egui gives for every place outside the layers
/// above it (`Memory::layer_id_at`): under kde-breeze a left press outside the open menu, on a
/// push button in the dialog, closes the menu and is used up, the button not clicked; a press on
/// the scrim outside the dialog closes the menu alone, the dialog kept open. GNOME uses the press
/// on the button up too (GN-84.8). Under material-3, which states nothing of it, egui's own: the
/// press on the button closes the menu and clicks the button.
#[test]
fn inside_a_dialog_a_press_outside_a_context_menu_is_used_up_where_the_theme_says_so() -> TestResult
{
    let settle = |scene: &mut Scene| {
        for _ in 0..10 {
            scene.frame(Vec::new());
        }
    };
    for (preset, clicked) in [
        (Preset::KdeBreeze, 0),
        (Preset::Adwaita, 0),
        (Preset::Material3, 1),
    ] {
        let mut scene = Scene::in_dialog(preset, (1.0, egui::pos2(100.0, 80.0)));
        settle(&mut scene);
        let (target, push) = scene.laid.ok_or(format!("{preset:?}: no dialog"))?;
        let on_target = target.right_bottom() - egui::vec2(20.0, 20.0);
        scene.click(on_target, egui::PointerButton::Secondary);
        assert!(scene.menu.is_some(), "{preset:?}: the menu opened");
        scene.click(push.center(), egui::PointerButton::Primary);
        assert!(
            scene.menu.is_none(),
            "{preset:?}: the left press closed the menu"
        );
        assert_eq!(
            scene.clicks, clicked,
            "{preset:?}: the push button's clicks"
        );
        if preset != Preset::KdeBreeze {
            continue;
        }
        scene.click(on_target, egui::PointerButton::Secondary);
        assert!(scene.menu.is_some(), "the menu opened again");
        scene.click(egui::pos2(4.0, 4.0), egui::PointerButton::Primary);
        assert!(
            scene.menu.is_none(),
            "the press on the scrim closed the menu"
        );
        settle(&mut scene);
        assert!(
            !scene.dismissed && scene.laid.is_some(),
            "the press on the scrim left the dialog open"
        );
    }
    Ok(())
}
