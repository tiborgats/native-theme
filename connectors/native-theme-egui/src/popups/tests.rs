//! The 0.8.3 spec's E16 tests of a popup's two fades and of a layer drawn at an opacity and an
//! offset, on a clock set by hand.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use egui::layers::ShapeIdx;
use egui::{Color32, Context, Id, Popup, PopupKind, Pos2, Rect, Vec2, pos2, vec2};
use native_theme::{MotionPreference, Preset, Theme, ThemeContext};

use crate::{NativeThemeUiExt as _, Role, RoleVariant};

mod at_once;
mod grows;
mod unrolls;

type TestResult = Result<(), crate::Unmapped>;

/// The colour of what a test's popup shows; no theme's.
const MARK: Color32 = Color32::from_rgb(255, 0, 255);

/// The colour of a second popup's.
const OTHER: Color32 = Color32::from_rgb(0, 255, 255);

/// The least a pass is after the one before it.
const STEP_MS: f64 = 10.0;

/// kde-breeze light, installed, resolved for `motion`.
fn kde(motion: MotionPreference) -> Result<Context, crate::Unmapped> {
    let ctx = Context::default();
    let light =
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_motion(motion));
    crate::to_theme(&light, &light, &light, &light)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    Ok(ctx)
}

/// One pass's rectangles of a colour, each with its opacity and place, and whether it asked for
/// the next frame at once.
struct Pass {
    shapes: Vec<egui::epaint::ClippedShape>,
    repaint: bool,
}

impl Pass {
    /// The opacity (`0.0..=1.0`) and the place of each rectangle of `color`'s hue.
    fn rects(&self, color: Color32) -> Vec<(f32, Rect)> {
        fn walk(shape: &egui::Shape, of: Color32, out: &mut Vec<(f32, Rect)>) {
            let hue = |c: Color32| [c.r() > 0, c.g() > 0, c.b() > 0];
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, of, out)),
                egui::Shape::Rect(rect)
                    if (rect.rect.size() - Vec2::splat(20.0)).length() < 1e-3
                        && (rect.fill.a() == 0 || hue(rect.fill) == hue(of)) =>
                {
                    out.push((f32::from(rect.fill.a()) / 255.0, rect.rect));
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in &self.shapes {
            let before = out.len();
            walk(&clipped.shape, color, &mut out);
            for (_, rect) in &mut out[before..] {
                *rect = clipped.transform_after_tessellation * *rect;
            }
        }
        out
    }

    /// The opacity of the one rectangle of `color`.
    fn opacity(&self, color: Color32) -> f32 {
        let rects = self.rects(color);
        assert_eq!(rects.len(), 1, "one mark is painted: {rects:?}");
        rects[0].0
    }
}

/// One pass at `ms`, `add` filling the window.
fn pass(ctx: &Context, ms: f64, add: impl FnMut(&mut egui::Ui)) -> Pass {
    let input = egui::RawInput {
        time: Some(ms / 1000.0),
        predicted_dt: (STEP_MS / 1000.0) as f32,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, add);
    out.textures_delta.clear();
    Pass {
        shapes: out.shapes,
        repaint: out
            .viewport_output
            .values()
            .any(|viewport| viewport.repaint_delay.is_zero()),
    }
}

/// A 20-point square of `color`.
fn mark(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, color);
}

/// A popup of `role` (a tooltip where `None`) holding a square of `color`.
fn popup(ui: &egui::Ui, id: &str, role: Option<Role>, color: Color32) {
    let kind = match role {
        Some(Role::Menu) => PopupKind::Menu,
        Some(_) => PopupKind::Popup,
        None => PopupKind::Tooltip,
    };
    Popup::new(
        Id::unique(id),
        ui.ctx().clone(),
        pos2(50.0, 50.0),
        ui.layer_id(),
    )
    .kind(kind)
    .show(|ui| {
        if let Some(role) = role {
            ui.native_set_style(role, RoleVariant::Normal);
        }
        mark(ui, color);
    });
}

/// A context past its first passes, in which egui asks for the next one itself.
fn settled(motion: MotionPreference) -> Result<Context, crate::Unmapped> {
    let ctx = kde(motion)?;
    for n in 0..4 {
        pass(&ctx, f64::from(n) * STEP_MS, |_| {});
    }
    Ok(ctx)
}

/// kde-breeze's popups: a menu, a drop-down's list and a tooltip come in over 150 ms, linear, a
/// popover over 200 ms, `QuadInOut` (kde-more.md K59, K60), counted from egui's own moment, half
/// a frame into the pass.
#[test]
fn a_popup_fades_in_over_its_parts_transition() -> TestResult {
    let linear = |ms: f32| ms / 150.0;
    let quad = |ms: f32| {
        let t = ms / 200.0;
        if t < 0.5 {
            2.0 * t * t
        } else {
            1.0 - 2.0 * (1.0 - t) * (1.0 - t)
        }
    };
    for (role, length) in [
        (Some(Role::Menu), 150.0),
        (Some(Role::ComboBoxList), 150.0),
        (None, 150.0),
        (Some(Role::Popover), 200.0),
    ] {
        let want = |ms| {
            if role == Some(Role::Popover) {
                quad(ms)
            } else {
                linear(ms)
            }
        };
        let ctx = settled(MotionPreference::Full)?;
        // the first pass measures the popup and paints nothing
        pass(&ctx, 1000.0, |ui| popup(ui, "p", role, MARK));
        let mut ms = 10.0;
        while ms < length + 40.0 {
            let drawn = pass(&ctx, 1000.0 + f64::from(ms), |ui| {
                popup(ui, "p", role, MARK)
            });
            let age = ms + 5.0;
            let expected = if age >= length { 1.0 } else { want(age) };
            let got = drawn.opacity(MARK);
            assert!(
                (got - expected).abs() <= 3.0 / 255.0,
                "{role:?} at {ms} ms: {got}, not {expected}"
            );
            if age < length {
                assert!(drawn.repaint, "{role:?} at {ms} ms asks for the next frame");
            }
            ms += 10.0;
        }
        let rest = pass(&ctx, 2000.0, |ui| popup(ui, "p", role, MARK));
        let rest = (
            rest.opacity(MARK),
            pass(&ctx, 2010.0, |ui| popup(ui, "p", role, MARK)).repaint,
        );
        assert_eq!(rest, (1.0, false), "{role:?} at rest");
    }
    Ok(())
}

/// The spec's open trial O8 (`docs/archive/todo_v0.8.3_kde-spec-egui.md`): at 60 and 144 frames a second
/// (passes and `predicted_dt` 1000/60 and 1000/144 ms apart) a menu's and a popover's fade in
/// (K59, K60) shows no step in its first frames, where egui's own opacity, which `appear` divides
/// by, is nearest 0: every drawn pass is within 3/255 of the stated curve at its age, half a
/// frame into the pass. The worst difference of the first three drawn passes is printed.
#[test]
fn a_popup_fades_in_without_a_step_at_60_and_144_frames() -> TestResult {
    let quad = |t: f32| {
        if t < 0.5 {
            2.0 * t * t
        } else {
            1.0 - 2.0 * (1.0 - t) * (1.0 - t)
        }
    };
    for step in [1000.0 / 60.0, 1000.0 / 144.0] {
        for (role, length) in [(Some(Role::Menu), 150.0_f32), (Some(Role::Popover), 200.0)] {
            let at = |ctx: &Context, ms: f64, add: &mut dyn FnMut(&mut egui::Ui)| {
                let input = egui::RawInput {
                    time: Some(ms / 1000.0),
                    predicted_dt: (step / 1000.0) as f32,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, add);
                out.textures_delta.clear();
                Pass {
                    shapes: out.shapes,
                    repaint: false,
                }
            };
            let ctx = kde(MotionPreference::Full)?;
            for n in 0..4 {
                let _ = at(&ctx, f64::from(n) * step, &mut |_| {});
            }
            let _ = at(&ctx, 1000.0, &mut |ui| popup(ui, "p", role, MARK));
            let mut worst_first = 0.0_f32;
            let mut n = 1;
            loop {
                let ms = f64::from(n) * step;
                let age = (ms + step / 2.0) as f32;
                if age >= length + 40.0 {
                    break;
                }
                let drawn = at(&ctx, 1000.0 + ms, &mut |ui| popup(ui, "p", role, MARK));
                let expected = match (age >= length, role) {
                    (true, _) => 1.0,
                    (false, Some(Role::Popover)) => quad(age / length),
                    (false, _) => age / length,
                };
                let off = (drawn.opacity(MARK) - expected).abs();
                if n <= 3 {
                    worst_first = worst_first.max(off);
                }
                assert!(
                    off <= 3.0 / 255.0,
                    "{role:?} at {step} ms a frame, pass {n} ({ms} ms): {off} off {expected}"
                );
                n += 1;
            }
            println!(
                "O8: {role:?} at {step} ms a frame: the first three passes at most {} off ({} / 255)",
                worst_first,
                worst_first * 255.0
            );
        }
    }
    Ok(())
}

/// K97: a closed menu leaves over 600 ms, `QuartOut`, as a picture of what it last showed, above
/// the window's content: 0.0625 of it is left at 300 ms. A popover leaves over 200 ms (K60).
#[test]
fn a_closed_popup_fades_out_as_a_picture() -> TestResult {
    let quart = |t: f32| (1.0 - t).powi(4);
    for (role, length) in [
        (Some(Role::Menu), 600.0_f32),
        (Some(Role::ComboBoxList), 600.0),
        (None, 600.0),
    ] {
        let ctx = settled(MotionPreference::Full)?;
        for ms in [1000.0, 1300.0] {
            pass(&ctx, ms, |ui| popup(ui, "p", role, MARK));
        }
        let place = pass(&ctx, 1310.0, |ui| popup(ui, "p", role, MARK)).rects(MARK);
        for ms in [0.0_f32, 100.0, 300.0, 590.0] {
            let drawn = pass(&ctx, 1320.0 + f64::from(ms), |ui| {
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::ZERO, vec2(30.0, 30.0)),
                    0.0,
                    OTHER,
                );
            });
            let got = drawn.opacity(MARK);
            let want = quart(ms / length);
            assert!(
                (got - want).abs() <= 2.0 / 255.0,
                "{role:?} {ms} ms after: {got}, not {want}"
            );
            assert_eq!(drawn.rects(MARK)[0].1, place[0].1, "where it stood");
            assert!(drawn.repaint, "{role:?} at {ms} ms asks for the next frame");
        }
        assert_eq!(
            pass(&ctx, 1920.0, |_| {}).rects(MARK),
            [],
            "{role:?} is gone"
        );
        assert!(!pass(&ctx, 1930.0, |_| {}).repaint, "{role:?} asks no more");
    }
    let ctx = settled(MotionPreference::Full)?;
    let popover = |ui: &mut egui::Ui| popup(ui, "p", Some(Role::Popover), MARK);
    for ms in [1000.0, 1300.0] {
        pass(&ctx, ms, popover);
    }
    for (ms, want) in [(0.0, 1.0), (50.0, 0.875), (100.0, 0.5)] {
        let got = pass(&ctx, 1310.0 + ms, |_| {}).opacity(MARK);
        assert!((got - want).abs() < 0.01, "{ms} ms after: {got}");
    }
    assert_eq!(pass(&ctx, 1510.0, |_| {}).rects(MARK), []);
    Ok(())
}

/// Curves that go below their start or past their end keep a popup's opacity within 0 to 1 and
/// its colours within their alpha, coming and leaving.
#[test]
fn an_overshooting_curve_keeps_a_popup_s_opacity() -> Result<(), Box<dyn std::error::Error>> {
    for (y1, y2) in [(2.0, 1.0), (-1.0, 1.0)] {
        let ctx = kde(MotionPreference::Full)?;
        let way = format!(
            "{{ duration_ms = 100, delay_ms = 0, timing = {{ cubic_bezier = [0.5, {y1:.1}, 0.5, {y2:.1}] }} }}"
        );
        let patch = native_theme::ThemePatch::from_toml(&format!(
            "[[widgets.menu.rules]]\nstates = []\npanel.transition = {way}\n"
        ))?;
        let theme = Theme::preset(Preset::KdeBreeze).with_patch(patch);
        let mut light = theme.resolve(&ThemeContext::light());
        light.menu.exit_transition = light.menu.panel(native_theme::WidgetState::NONE).transition;
        assert!(light.menu.exit_transition.is_some());
        crate::to_theme(&light, &light, &light, &light)?.install(&ctx);
        for n in 0..4 {
            pass(&ctx, f64::from(n) * STEP_MS, |_| {});
        }
        for n in 0..40 {
            let shown = pass(&ctx, 1000.0 + f64::from(n) * STEP_MS, |ui| {
                if n < 20 {
                    popup(ui, "p", Some(Role::Menu), MARK);
                }
            });
            for clipped in &shown.shapes {
                let egui::Shape::Rect(rect) = &clipped.shape else {
                    continue;
                };
                for [r, g, b, a] in [rect.fill, rect.stroke.color].map(|c| c.to_array()) {
                    assert!(r.max(g).max(b) <= a, "{y1} {n}: {rect:?}");
                }
            }
            if n == 19 {
                assert_eq!(shown.opacity(MARK), 1.0, "{y1}");
            }
            // where the curve of the exit is below its start the menu stands whole
            if y1 < 0.0 && n == 22 {
                assert_eq!(shown.opacity(MARK), 1.0, "{y1}");
            }
        }
        assert_eq!(pass(&ctx, 1500.0, |_| {}).rects(MARK), []);
    }
    Ok(())
}

/// A popup opened again while its picture fades is drawn once, by itself.
#[test]
fn a_popup_opened_again_drops_its_picture() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    let menu = |ui: &mut egui::Ui| popup(ui, "p", Some(Role::Menu), MARK);
    for ms in [1000.0, 1300.0] {
        pass(&ctx, ms, menu);
    }
    assert!(pass(&ctx, 1310.0, |_| {}).opacity(MARK) > 0.9);
    let measured = pass(&ctx, 1350.0, menu).opacity(MARK);
    assert!((0.5..0.9).contains(&measured), "its picture: {measured}");
    let again = pass(&ctx, 1360.0, menu);
    assert!(again.opacity(MARK) < 0.15, "it comes in afresh");
    Ok(())
}

/// A picture whose glyphs and icons are gone is not drawn: another atlas installed in the pass
/// that closes the popup or while it fades, other fonts, another scale, a font atlas cleared.
/// The installed atlas put in again leaves it.
#[test]
fn a_picture_goes_with_what_it_was_painted_with() -> TestResult {
    type Change = fn(&Context);
    let kde_again: Change = |ctx| {
        if let Some(atlas) = crate::ThemeAtlas::from_ctx(ctx) {
            atlas.install(ctx);
        }
    };
    let other: Change = |ctx| {
        let light = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        crate::to_theme(&light, &light, &light, &light)
            .unwrap()
            .install(ctx);
    };
    // not egui's own, which a context with no faces of the system's draws already
    let fonts: Change = |ctx| {
        let mut other = egui::FontDefinitions::default();
        let family = egui::FontFamily::Name("other".into());
        other.families.insert(family, vec!["Hack".to_owned()]);
        ctx.set_fonts(other);
    };
    let scale: Change = |ctx| ctx.set_pixels_per_point(1.5);
    // more large glyphs than the font atlas has room for
    let full: Change = |ctx| {
        for size in (0..12).map(|n| 200.0 + n as f32) {
            let text = ('A'..='Z').collect();
            let font = egui::FontId::proportional(size);
            ctx.fonts_mut(|f| f.layout_no_wrap(text, font, OTHER));
        }
        assert!(ctx.fonts(|f| f.font_atlas_fill_ratio()) > 0.8);
    };
    for (name, change, stays) in [
        ("the same atlas", kde_again, true),
        ("another atlas", other, false),
        ("fonts", fonts, false),
        ("scale", scale, false),
        ("a full font atlas", full, false),
    ] {
        for closing in [true, false] {
            let ctx = settled(MotionPreference::Full)?;
            for ms in [1000.0, 1300.0] {
                pass(&ctx, ms, |ui| popup(ui, "p", Some(Role::Menu), MARK));
            }
            if !closing {
                assert_eq!(pass(&ctx, 1310.0, |_| {}).rects(MARK).len(), 1);
            }
            // a change made in a pass may reach the fonts with the next one
            pass(&ctx, 1320.0, |ui| change(ui.ctx()));
            let after = pass(&ctx, 1330.0, |_| {}).rects(MARK).len();
            assert_eq!(after == 1, stays, "{name}, in the closing pass {closing}");
        }
    }
    Ok(())
}

/// A popup that fades out takes no input: a click where it stood reaches what is under it.
#[test]
fn a_closing_popup_takes_no_input() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    let (inside, under) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
    let window = |ui: &mut egui::Ui, open: bool| {
        let place = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
        let all = ui.interact(place, Id::unique("under"), egui::Sense::click());
        under.set(under.get() + u32::from(all.clicked()));
        if open {
            let at = pos2(50.0, 50.0);
            Popup::new(Id::unique("p"), ui.ctx().clone(), at, ui.layer_id())
                .kind(PopupKind::Menu)
                .show(|ui| {
                    ui.native_set_style(Role::Menu, RoleVariant::Normal);
                    mark(ui, MARK);
                    let button = ui.button("Inside");
                    inside.set(inside.get() + u32::from(button.clicked()));
                });
        }
    };
    let mut place = Rect::NOTHING;
    for ms in [1000.0, 1300.0, 1310.0] {
        let drawn = pass(&ctx, ms, |ui| window(ui, true));
        place = drawn.rects(MARK).first().map_or(place, |(_, rect)| *rect);
    }
    // the button's, below the square
    let at = place.center_bottom() + vec2(0.0, 12.0);
    let click = |from: f64, open: bool| {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for (n, event) in [egui::Event::PointerMoved(at), button(true), button(false)]
            .into_iter()
            .enumerate()
        {
            let input = egui::RawInput {
                time: Some((from + n as f64) / 1000.0),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
                events: vec![event],
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| window(ui, open));
            out.textures_delta.clear();
        }
    };
    click(1320.0, true);
    assert_eq!((inside.get(), under.get()), (1, 0), "the open popup's");
    let fading = pass(&ctx, 1330.0, |ui| window(ui, false));
    assert_eq!(fading.rects(MARK).len(), 1, "still there");
    click(1340.0, false);
    assert_eq!((inside.get(), under.get()), (1, 1), "the window's");
    assert_eq!(
        pass(&ctx, 1350.0, |ui| window(ui, false)).rects(MARK).len(),
        1
    );
    Ok(())
}

/// One pass at `ms` at `scale`, the window's top left corner at device pixel `window` on the
/// screen, `add` filling it.
fn pass_at(
    ctx: &Context,
    ms: f64,
    (scale, window): (f32, Pos2),
    add: impl FnMut(&mut egui::Ui),
) -> Pass {
    let mut input = egui::RawInput {
        time: Some(ms / 1000.0),
        predicted_dt: (STEP_MS / 1000.0) as f32,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
        ..Default::default()
    };
    if let Some(root) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        root.native_pixels_per_point = Some(scale);
        root.inner_rect = Some(Rect::from_min_size(
            (window.to_vec2() / scale).to_pos2(),
            vec2(400.0, 300.0),
        ));
    }
    let mut out = ctx.run_ui(input, add);
    out.textures_delta.clear();
    Pass {
        shapes: out.shapes,
        repaint: false,
    }
}

/// A drop-down's list at `at` in the window's own layer, asked to land on KDE's place (K558).
fn placed_list(ui: &egui::Ui, at: Pos2) {
    let popup = Popup::new(Id::unique("list"), ui.ctx().clone(), at, ui.layer_id())
        .kind(PopupKind::Menu)
        .align(egui::RectAlign::BOTTOM_START);
    let laid = popup.get_popup_rect().map(|rect| rect.min);
    let shown = popup.show(|ui| {
        ui.native_set_style(Role::ComboBoxList, RoleVariant::Normal);
        mark(ui, MARK);
    });
    if let Some((shown, laid)) = shown.zip(laid) {
        crate::place_popup(ui.ctx(), shown.response.layer_id, ui.layer_id(), laid);
    }
}

/// A placed list that closes fades out where it stood, on KDE's place: K558's case at 0.75, the
/// window at device x 76 and the list 10 points in, at device column 83, not egui's 84, open and
/// through its fade.
#[test]
fn a_placed_popup_fades_out_on_kdes_place() -> TestResult {
    let ctx = kde(MotionPreference::Full)?;
    let at = (0.75, pos2(76.0, 50.0));
    let layer = egui::LayerId::new(PopupKind::Menu.order(), Id::unique("list"));
    let mark_x = |pass: &Pass| pass.rects(MARK).first().map(|(_, rect)| rect.min.x);
    let mut open = None;
    for n in 0..8 {
        let drawn = pass_at(&ctx, 1000.0 + f64::from(n) * STEP_MS, at, |ui| {
            placed_list(ui, pos2(10.0, 42.0));
        });
        open = mark_x(&drawn);
    }
    // the list's left edge at device column 83, egui's 84
    let kde = super::place::shift(at.0, at.1.x, 10.0);
    assert!(kde < 0.0, "K558's case moves the list");
    let moved = ctx
        .layer_transform_to_global(layer)
        .map(|t| t.translation.x);
    assert_eq!(moved, Some(kde), "open");
    assert!(open.is_some(), "the open list draws its mark");
    for n in 0..3 {
        let fading = pass_at(&ctx, 1100.0 + f64::from(n) * STEP_MS, at, |_| {});
        assert_eq!(mark_x(&fading), open, "fading, {n} passes after it closed");
    }
    Ok(())
}

/// A popup opened from a placed one, as a submenu from its menu, lands where Qt lays it from
/// the menu's own logical place: K558's rule on its offset in the window without the menu's
/// move, `r(s × (r(W / s) + o))` (the review of round AE, M2: at 0.75 with the window at 76, a
/// menu 10 in and a submenu 30 or so further, egui's place moved by the menu's move is one
/// device pixel off Qt's).
#[test]
fn a_popup_opened_from_a_placed_one_lands_on_kdes_place() -> TestResult {
    const SUB: Color32 = OTHER;
    let ctx = kde(MotionPreference::Full)?;
    let (scale, window) = (0.75_f32, pos2(76.0, 50.0));
    let mut beside = None;
    let mut drawn = Vec::new();
    for n in 0..8 {
        let pass = pass_at(
            &ctx,
            1000.0 + f64::from(n) * STEP_MS,
            (scale, window),
            |ui| {
                let menu = Popup::new(
                    Id::unique("menu"),
                    ui.ctx().clone(),
                    pos2(10.0, 42.0),
                    ui.layer_id(),
                )
                .kind(PopupKind::Menu)
                .align(egui::RectAlign::BOTTOM_START);
                let laid = menu.get_popup_rect().map(|rect| rect.min);
                let shown = menu.show(|ui| {
                    ui.native_set_style(Role::Menu, RoleVariant::Normal);
                    let (rect, row) =
                        ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, MARK);
                    beside = Some(rect.right());
                    let sub = Popup::new(Id::unique("sub"), ui.ctx().clone(), &row, ui.layer_id())
                        .kind(PopupKind::Menu)
                        .align(egui::RectAlign::RIGHT_START);
                    let laid = sub.get_popup_rect().map(|rect| rect.min);
                    let shown = sub.show(|ui| {
                        ui.native_set_style(Role::Menu, RoleVariant::Normal);
                        mark(ui, SUB);
                    });
                    if let Some((shown, laid)) = shown.zip(laid) {
                        crate::place_popup(ui.ctx(), shown.response.layer_id, ui.layer_id(), laid);
                    }
                });
                if let Some((shown, laid)) = shown.zip(laid) {
                    crate::place_popup(ui.ctx(), shown.response.layer_id, ui.layer_id(), laid);
                }
            },
        );
        drawn = pass.rects(SUB);
    }
    let offset = beside.unwrap();
    let qt = |o: f32| (scale * ((window.x / scale + 0.5).floor() + o) + 0.5).floor();
    let menu_moved = super::place::shift(scale, window.x, 10.0);
    assert_ne!(
        qt(offset),
        window.x + (scale * (offset + menu_moved)).round(),
        "the case tells the two apart"
    );
    // the submenu's left edge as drawn: egui's place moved by its layer's move
    let sub = egui::LayerId::new(PopupKind::Menu.order(), Id::unique("sub"));
    let egui_x = ctx.memory(|m| m.area_rect(sub.id)).map(|rect| rect.min.x);
    // egui holds no transform for a layer that is not moved
    let moved = ctx.layer_transform_to_global(sub).map(|t| t.translation.x);
    let column = egui_x.map(|x| match moved {
        Some(moved) => (scale * (x + moved)).round() + window.x,
        None => (scale * x).round() + window.x,
    });
    assert_eq!(
        column,
        Some(qt(offset)),
        "the submenu {offset} in: {drawn:?}, egui's {egui_x:?}, moved {moved:?}"
    );
    Ok(())
}

/// Less motion asked for while a popup fades out, or while a part's fades run, ends them.
#[test]
fn less_motion_ends_what_runs() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    for ms in [1000.0, 1300.0] {
        pass(&ctx, ms, |ui| popup(ui, "p", Some(Role::Menu), MARK));
    }
    assert_eq!(pass(&ctx, 1310.0, |_| {}).rects(MARK).len(), 1);
    let theme = Theme::preset(Preset::KdeBreeze);
    let still = theme.resolve(&ThemeContext::light().with_motion(MotionPreference::Reduced));
    crate::to_theme(&still, &still, &still, &still)?.install(&ctx);
    assert_eq!(pass(&ctx, 1320.0, |_| {}).rects(MARK), []);

    let full = theme.resolve(&ThemeContext::light());
    let body = |r: &native_theme::ResolvedTheme| r.button.body(native_theme::WidgetState::NONE);
    let fades = body(&full).stated_fades().unwrap_or_default().to_vec();
    assert!(!fades.is_empty());
    let hover = native_theme::WidgetState::HOVER;
    let mut runs = Vec::new();
    for (ms, r, state) in [
        (2000.0, &full, hover),
        (2010.0, &full, native_theme::WidgetState::NONE),
        (2040.0, &full, native_theme::WidgetState::NONE),
        (2050.0, &still, native_theme::WidgetState::NONE),
        (2060.0, &full, native_theme::WidgetState::NONE),
    ] {
        pass(&ctx, ms, |ui| {
            let id = Id::unique("part");
            let part = crate::FlagFades::of(ui.ctx(), (id, None), r, &fades, state);
            let motion = crate::Motion::of(r, Some(fades[0].transition), "")
                .ok()
                .flatten();
            let look = if state == hover { 1.0 } else { 0.0 };
            let one = crate::fade(ui.ctx(), id, look, motion);
            runs.push((part.is_drawn(), one > 0.0));
        });
    }
    let expected = [
        (false, true),
        (true, true),
        (true, true),
        (false, false),
        (false, false),
    ];
    assert_eq!(runs, expected);
    Ok(())
}

/// K97: from one widget's tooltip to the next the first is gone at once.
#[test]
fn a_tooltip_that_moves_does_not_fade() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    for ms in [1000.0, 1300.0] {
        pass(&ctx, ms, |ui| popup(ui, "a", None, MARK));
    }
    // the pass that measures the second shows the first as it was
    let measured = pass(&ctx, 1310.0, |ui| popup(ui, "b", None, OTHER));
    assert_eq!(measured.opacity(MARK), 1.0);
    let moved = pass(&ctx, 1320.0, |ui| popup(ui, "b", None, OTHER));
    assert_eq!(moved.rects(MARK), [], "the first is gone");
    assert_eq!(moved.rects(OTHER).len(), 1);
    Ok(())
}

/// For a user who asked for less motion a popup is there whole in the first pass egui paints it
/// in and gone in the pass it closes in.
#[test]
fn less_motion_shows_and_hides_a_popup_at_once() -> TestResult {
    for motion in [MotionPreference::Reduced, MotionPreference::None] {
        let ctx = settled(motion)?;
        for role in [Some(Role::Menu), Some(Role::Popover), None] {
            pass(&ctx, 1000.0, |ui| popup(ui, "p", role, MARK));
            let first = pass(&ctx, 1010.0, |ui| popup(ui, "p", role, MARK));
            assert_eq!(first.opacity(MARK), 1.0, "{motion:?} {role:?}");
            let after = pass(&ctx, 1020.0, |_| {});
            assert_eq!(after.rects(MARK), [], "{motion:?} {role:?}");
        }
    }
    Ok(())
}

/// A popup with no role, an application's own, is left as egui draws it: cubic to its own 100 ms,
/// and gone at once.
#[test]
fn a_popup_of_no_role_is_eguis() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    let plain = |ui: &mut egui::Ui| {
        let at = pos2(50.0, 50.0);
        Popup::new(Id::unique("p"), ui.ctx().clone(), at, ui.layer_id()).show(|ui| mark(ui, MARK));
    };
    pass(&ctx, 1000.0, plain);
    let half = pass(&ctx, 1045.0, plain).opacity(MARK);
    assert!((half - 0.75).abs() < 0.02, "{half}, egui's quadratic_out");
    assert_eq!(pass(&ctx, 1300.0, |_| {}).rects(MARK), []);
    Ok(())
}

/// A window that calls `native_entrance` comes in as kde-breeze's dialog does, over 200 ms,
/// `QuadInOut`, from 36 px below its place (kde-more.md K62), its input at its place; one that
/// does not keeps egui's own fade, and so does each under less motion.
#[test]
fn a_window_enters_as_the_dialog_does() -> TestResult {
    let window = |ui: &mut egui::Ui, themed: bool| {
        egui::Window::new("w").show(ui.ctx(), |ui| {
            if themed {
                ui.native_entrance();
            }
            mark(ui, MARK);
        });
    };
    let ctx = settled(MotionPreference::Full)?;
    let mut place = None;
    for (ms, want) in [(45.0, 0.125), (95.0, 0.5), (145.0, 0.875), (195.0, 1.0)] {
        if place.is_none() {
            // the pass egui measures the window in, then those it stands in
            pass(&ctx, 1000.0, |ui| window(ui, true));
        }
        let drawn = pass(&ctx, 1000.0 + ms, |ui| window(ui, true));
        let (opacity, rect) = drawn.rects(MARK)[0];
        assert!((opacity - want).abs() <= 2.0 / 255.0, "{ms}: {opacity}");
        let at = rect.top() - 36.0 * (1.0 - want);
        let stood = *place.get_or_insert(at);
        assert!((at - stood).abs() < 0.01, "{ms}: {at}, not {stood}");
        if ms < 195.0 {
            assert!(drawn.repaint, "{ms} asks for the next frame");
        }
    }
    let rest = pass(&ctx, 1500.0, |ui| window(ui, true)).rects(MARK)[0];
    assert_eq!(Some(rest.1.top()), place);
    for (motion, themed, want) in [
        (MotionPreference::Full, false, 0.75),
        (MotionPreference::Reduced, true, 1.0),
    ] {
        let ctx = settled(motion)?;
        pass(&ctx, 1000.0, |ui| window(ui, themed));
        let got = pass(&ctx, 1045.0, |ui| window(ui, themed)).rects(MARK)[0];
        assert!((got.0 - want).abs() < 0.02, "{motion:?}: {}", got.0);
        assert_eq!(Some(got.1.top()), place, "{motion:?}");
    }
    Ok(())
}

thread_local! {
    /// What the last pass of a nested viewport drew, for the trial O4.
    static CHILD: std::cell::RefCell<Option<Pass>> = const { std::cell::RefCell::new(None) };
    /// The nested viewport's clock, in ms.
    static CHILD_MS: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// One pass at `ms` of the root of `ctx`, which shows the viewport `child` inside its pass
/// (`Context::show_viewport_immediate`), a window entering as the dialog does in it; what the
/// child drew.
fn nested(ctx: &Context, child: egui::ViewportId, ms: f64) -> Pass {
    CHILD_MS.with(|clock| clock.set(ms));
    pass(ctx, ms, |ui| {
        ui.ctx()
            .show_viewport_immediate(child, egui::ViewportBuilder::default(), |ui, _| {
                egui::Window::new("w").show(ui.ctx(), |ui| {
                    ui.native_entrance();
                    mark(ui, MARK);
                });
            });
    });
    CHILD
        .with(|drawn| drawn.take())
        .expect("the child viewport drew")
}

/// The spec's open trial O4 (`docs/archive/todo_v0.8.3_kde-spec-egui.md`): a layer moved in
/// `on_end_pass` inside a nested viewport. A window with `native_entrance` shown inside
/// `show_viewport_immediate`, its viewport's output read from the renderer, enters as in the
/// root (`a_window_enters_as_the_dialog_does`): its mark at the stated opacity and moved by
/// 36 × (1 − p) along the curve; at rest its tessellated shapes equal, vertex for vertex, those
/// of a run with motion reduced.
#[test]
fn a_window_in_a_nested_viewport_enters_and_rests_as_in_the_root() -> TestResult {
    egui::Context::set_immediate_viewport_renderer(|ctx, mut viewport| {
        let input = egui::RawInput {
            viewport_id: viewport.ids.this,
            viewports: std::iter::once((viewport.ids.this, egui::ViewportInfo::default()))
                .collect(),
            time: Some(CHILD_MS.with(std::cell::Cell::get) / 1000.0),
            predicted_dt: (STEP_MS / 1000.0) as f32,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
        out.textures_delta.clear();
        let repaint = out
            .viewport_output
            .values()
            .any(|viewport| viewport.repaint_delay.is_zero());
        CHILD.with(|drawn| {
            drawn.replace(Some(Pass {
                shapes: out.shapes,
                repaint,
            }))
        });
    });
    let child = egui::ViewportId::from_hash_of("the trial O4's viewport");
    let ctx = settled(MotionPreference::Full)?;
    ctx.set_embed_viewports(false);
    let mut place = None;
    let _ = nested(&ctx, child, 1000.0);
    for (ms, want) in [(45.0, 0.125), (95.0, 0.5), (145.0, 0.875), (195.0, 1.0)] {
        let drawn = nested(&ctx, child, 1000.0 + ms);
        let (opacity, rect) = drawn.rects(MARK)[0];
        assert!((opacity - want).abs() <= 2.0 / 255.0, "{ms}: {opacity}");
        let at = rect.top() - 36.0 * (1.0 - want);
        let stood = *place.get_or_insert(at);
        assert!((at - stood).abs() < 0.01, "{ms}: {at}, not {stood}");
        println!(
            "O4: at {ms} ms the mark at {}, opacity {opacity}",
            rect.top()
        );
    }
    let tessellated = |ctx: &Context, drawn: Pass| {
        ctx.tessellate(drawn.shapes, 1.0)
            .into_iter()
            .filter_map(|clipped| match clipped.primitive {
                egui::epaint::Primitive::Mesh(mesh) => Some(
                    mesh.vertices
                        .iter()
                        .map(|v| (v.pos, v.uv, v.color))
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let rest = nested(&ctx, child, 1500.0);
    assert_eq!(Some(rest.rects(MARK)[0].1.top()), place, "at rest");
    let moving = tessellated(&ctx, rest);
    let still = settled(MotionPreference::Reduced)?;
    still.set_embed_viewports(false);
    for ms in [1000.0, 1045.0, 1500.0] {
        let _ = nested(&still, child, ms);
    }
    let reduced = tessellated(&still, nested(&still, child, 1510.0));
    assert!(!moving.is_empty(), "nothing drawn at rest");
    assert_eq!(moving, reduced, "at rest, as with motion reduced");
    Ok(())
}

/// A layer drawn at no opacity paints nothing from the shape it names on, a custom paint
/// callback neither, which keeps its own opacity at any other.
#[test]
fn a_layer_at_no_opacity_paints_nothing() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    let callback = |ui: &egui::Ui| {
        let rect = Rect::from_min_size(pos2(10.0, 10.0), Vec2::splat(20.0));
        let callback = egui::epaint::PaintCallback {
            rect,
            callback: std::sync::Arc::new(()),
        };
        ui.painter().add(callback);
    };
    let callbacks = |drawn: &Pass| {
        drawn
            .shapes
            .iter()
            .filter(|s| matches!(s.shape, egui::Shape::Callback(_)))
            .count()
    };
    for (opacity, painted) in [(0.0, false), (0.5, true)] {
        let drawn = pass(&ctx, 1000.0, |ui| {
            mark(ui, OTHER);
            let layer = ui.layer_id();
            let from = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
            super::draw_layer_at(ui.ctx(), layer, from, opacity, Vec2::ZERO);
            mark(ui, MARK);
            callback(ui);
        });
        assert_eq!(
            callbacks(&drawn),
            usize::from(painted),
            "{opacity}: the callback"
        );
        // (a rectangle painted clear counts as any colour's)
        assert_eq!(drawn.rects(MARK).len(), usize::from(painted), "{opacity}");
        assert_eq!(drawn.rects(OTHER).len(), 1, "{opacity}: the shape before");
    }
    Ok(())
}

/// What a caller asks of a layer is done to its shapes from the one it names on, and to no
/// other.
#[test]
fn a_layer_is_drawn_at_its_opacity_and_offset() -> TestResult {
    let ctx = settled(MotionPreference::Full)?;
    let drawn = pass(&ctx, 1000.0, |ui| {
        mark(ui, OTHER);
        let layer = ui.layer_id();
        let from = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
        super::draw_layer_at(ui.ctx(), layer, from, 0.5, vec2(0.0, 18.0));
        mark(ui, MARK);
        assert!(from != ShapeIdx(0));
    });
    let (stays, moves) = (drawn.rects(OTHER), drawn.rects(MARK));
    assert_eq!(stays[0].0, 1.0);
    assert!((moves[0].0 - 0.5).abs() < 0.01, "{}", moves[0].0);
    let spacing = ctx.global_style().spacing.item_spacing.y;
    assert_eq!(
        moves[0].1.top(),
        stays[0].1.bottom() + spacing + 18.0,
        "18 below where it was laid"
    );
    Ok(())
}

/// K558's figures: a combo box's list 10 points from the window's left edge, the window at
/// device x 76 at a scale of 0.75 (Qt holds it at 101), lands at device x 83 (`r(0.75 × 111)`),
/// where egui's own place is 76 + r(7.5) = 84; at 1.25, the window at 128 (Qt's 102), at 140,
/// where egui's is 128 + r(12.5) = 141.
#[test]
fn a_popup_lands_where_kdes_qt_puts_it_on_x11() {
    for (scale, window, kde) in [(0.75, 76.0, 83.0), (1.25, 128.0, 140.0)] {
        let shift = super::place::shift(scale, window, 10.0);
        let at = window + (scale * 10.0_f32).round() + shift * scale;
        assert!((at - kde).abs() < 1e-4, "{scale}: {at}, K558's {kde}");
    }
}

/// The install plugin moves a popup's layer by [`super::place::shift`] on each axis under
/// kde-breeze, which states `layout.popup_placement` `GlobalRounded`, where egui knows the
/// window's place on the screen; not without that place, and not under a preset that states no
/// placement (adwaita).
#[test]
fn the_plugin_moves_a_popup_to_kdes_place_where_the_theme_states_it() -> TestResult {
    let adwaita = || -> Result<Context, crate::Unmapped> {
        let ctx = Context::default();
        let light = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        crate::to_theme(&light, &light, &light, &light)?.install(&ctx);
        ctx.set_theme(egui::Theme::Light);
        Ok(ctx)
    };
    for (scale, window) in [(0.75_f32, pos2(76.0, 50.0)), (1.25, pos2(128.0, 83.0))] {
        for (ctx, placed, known) in [
            (kde(MotionPreference::Full)?, true, true),
            (kde(MotionPreference::Full)?, false, false),
            (adwaita()?, false, true),
        ] {
            let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("list"));
            let mut last = Vec::new();
            for n in 0..3 {
                let mut input = egui::RawInput {
                    time: Some(f64::from(n) * STEP_MS / 1000.0),
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
                    ..Default::default()
                };
                if let Some(root) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
                    root.native_pixels_per_point = Some(scale);
                    root.inner_rect = known.then(|| {
                        Rect::from_min_size(
                            (window.to_vec2() / scale).to_pos2(),
                            vec2(400.0, 300.0),
                        )
                    });
                }
                // a list below an opener whose bottom left corner is at (10, 42)
                let opener = Rect::from_min_max(pos2(10.0, 20.0), pos2(90.0, 42.0));
                let mut out = ctx.run_ui(input, |ui| {
                    egui::Area::new(layer.id)
                        .order(egui::Order::Foreground)
                        .fixed_pos(opener.left_bottom())
                        .show(ui.ctx(), |ui| mark(ui, MARK));
                    crate::place_popup(ui.ctx(), layer, ui.layer_id(), opener.left_bottom());
                });
                out.textures_delta.clear();
                last = Pass {
                    shapes: out.shapes,
                    repaint: false,
                }
                .rects(MARK);
            }
            // the list's device column from the window's: K558's 83 − 76 = 7 at 0.75 and
            // 140 − 128 = 12 at 1.25 where placed; egui's 8 and 13 elsewhere
            let column = last.first().map(|(_, rect)| (rect.min.x * scale).round());
            let kde = if scale < 1.0 { 7.0 } else { 12.0 };
            assert_eq!(
                column,
                Some(if placed { kde } else { kde + 1.0 }),
                "{scale}: placed {placed}, the window's place known {known}: {last:?}"
            );
            let want = placed.then(|| {
                vec2(
                    super::place::shift(scale, window.x, 10.0),
                    super::place::shift(scale, window.y, 42.0),
                )
            });
            let moved = ctx.layer_transform_to_global(layer).map(|t| t.translation);
            assert_eq!(
                moved.filter(|by| *by != Vec2::ZERO),
                want.filter(|by| *by != Vec2::ZERO),
                "{scale}: placed {placed}, the window's place known {known}"
            );
            if placed {
                assert!(
                    want.is_some_and(|by| by.x != 0.0),
                    "{scale}: K558's case moves the list on x"
                );
            }
        }
    }
    Ok(())
}
