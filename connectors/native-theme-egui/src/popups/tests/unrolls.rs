//! A menu and a drop-down's list that unroll from the edge they opened at (`PanelUnroll`, windows.md
//! E73, E75).

use super::*;

use egui::containers::menu::{MenuState, SubMenu};
use native_theme::{PanelUnroll, Timing, Transition};

/// Half the height cut off for 20 ms, then ever less over 100.
fn half(moves: bool) -> Option<PanelUnroll> {
    unroll(0.5, moves, 20)
}

fn unroll(hidden: f32, moves: bool, delay_ms: u32) -> Option<PanelUnroll> {
    let transition = Transition {
        duration_ms: 100,
        delay_ms,
        timing: Timing::Linear,
    };
    Some(PanelUnroll::new(hidden, moves, transition))
}

/// windows-11 light, whose menus and lists fade in by no transition, with the unrollings of a
/// `menu` (its own and a submenu's) and of a `list` (as it comes and as it goes), installed, past
/// its first passes.
fn windows(
    motion: MotionPreference,
    menu: [Option<PanelUnroll>; 2],
    list: [Option<PanelUnroll>; 2],
) -> Result<Context, crate::Unmapped> {
    let theme = Theme::preset(Preset::Windows11).with_transform(move |r| {
        [r.menu.unroll, r.menu.submenu_unroll] = menu;
        [r.combo_box.list_unroll, r.combo_box.list_exit_unroll] = list;
        r.combo_box.list_exit_transition = None;
    });
    let light = theme.resolve(&ThemeContext::light().with_motion(motion));
    let ctx = Context::default();
    crate::to_theme(&light, &light, &light, &light)?.install(&ctx);
    ctx.set_theme(egui::Theme::Light);
    for n in 0..4 {
        pass(&ctx, f64::from(n) * STEP_MS, |_| {});
    }
    Ok(ctx)
}

/// How far the mark is moved down from `rest` in `drawn`, at its whole opacity, and the heights
/// between which it is shown, from `panel`'s top and as parts of its height.
fn seen(drawn: &Pass, rest: Rect, panel: Rect) -> [f32; 3] {
    let whole = |fill: Color32| fill.r() > 250 && fill.g() == 0 && fill.b() > 250;
    let clipped = drawn
        .shapes
        .iter()
        .find(|clipped| matches!(&clipped.shape, egui::Shape::Rect(r) if whole(r.fill)))
        .expect("the mark at its whole opacity");
    let moved = drawn.rects(MARK)[0].1.min.y - rest.min.y;
    let part = |y: f32| ((y - panel.min.y) / panel.height()).clamp(0.0, 1.0);
    [
        moved / panel.height(),
        part(clipped.clip_rect.min.y),
        part(clipped.clip_rect.max.y),
    ]
}

fn near(got: [f32; 3], want: [f32; 3]) -> bool {
    got.into_iter()
        .zip(want)
        .all(|(got, want)| (got - want).abs() < 0.01)
}

fn panel_of(ctx: &Context, id: Id) -> Rect {
    egui::AreaState::load(ctx, id).expect("an area").rect()
}

/// A menu that opened downwards begins with half its height out of its top edge, its far end
/// first, and comes down to its place; a list stands in its place and is cut from below. Both are
/// whole at the end, opaque from the first frame, and under less motion whole at once. Without the
/// code each has its whole height at once, and fades in by egui's own way.
#[test]
fn a_panel_unrolls_from_its_opening_edge() -> TestResult {
    for (role, moves) in [(Role::Menu, true), (Role::ComboBoxList, false)] {
        for motion in [MotionPreference::Full, MotionPreference::Reduced] {
            let ctx = windows(motion, [half(moves), None], [half(moves), None])?;
            let show = |ms| pass(&ctx, ms, |ui| popup(ui, "p", Some(role), MARK));
            // the pass egui measures it in, and its place at rest
            show(1000.0);
            let begun = show(1005.0);
            let on_its_way = show(1065.0);
            let whole = show(1125.0);
            let panel = panel_of(&ctx, Id::unique("p"));
            let rest = whole.rects(MARK)[0].1;
            let still = [0.0, 0.0, 1.0];
            for (drawn, part) in [(&begun, 0.5), (&on_its_way, 0.25), (&whole, 0.0)] {
                let got = seen(drawn, rest, panel);
                let want = match (motion, moves) {
                    (MotionPreference::Full, true) => [-part, 0.0, 1.0],
                    (MotionPreference::Full, false) => [0.0, 0.0, 1.0 - part],
                    _ => still,
                };
                // what moved past the opening edge is cut there
                assert!(
                    near(got, want),
                    "{role:?} {motion:?}: {got:?}, not {want:?}"
                );
            }
            // egui asks for its own fade's frames, here `Style::animation_time`, 167 ms, and a
            // request lasts for the pass after it too
            show(1200.0);
            assert!(!show(1210.0).repaint, "{role:?} asks no more");
        }
    }
    Ok(())
}

/// A list that opened upwards, above its field, is cut from above, and one that moves comes up out
/// of its bottom edge. Without the pivot's read both would be cut at the other end.
#[test]
fn a_panel_above_its_opener_unrolls_upwards() -> TestResult {
    for moves in [false, true] {
        let ctx = windows(MotionPreference::Full, [None; 2], [half(moves), None])?;
        let show = |ms| {
            pass(&ctx, ms, |ui| {
                let at = pos2(50.0, 250.0);
                Popup::new(Id::unique("p"), ui.ctx().clone(), at, ui.layer_id())
                    .kind(PopupKind::Popup)
                    .align(egui::RectAlign::TOP_START)
                    .show(|ui| {
                        ui.native_set_style(Role::ComboBoxList, RoleVariant::Normal);
                        mark(ui, MARK);
                    });
            })
        };
        show(1000.0);
        let begun = show(1005.0);
        let rest = show(1125.0).rects(MARK)[0].1;
        let got = seen(&begun, rest, panel_of(&ctx, Id::unique("p")));
        let want = if moves {
            [0.5, 0.0, 1.0]
        } else {
            [0.0, 0.5, 1.0]
        };
        assert!(near(got, want), "moves {moves}: {got:?}, not {want:?}");
    }
    Ok(())
}

/// A closed list rolls up from the whole of it, gone at the end of its way; closed while it still
/// unrolls it goes on from where it stood. Without the code it is gone at once.
#[test]
fn a_closed_list_rolls_up() -> TestResult {
    for (closes, parts) in [(1300.0, [0.0, 0.4, 0.8]), (1065.0, [0.25, 0.525, 0.8])] {
        let list = [half(false), unroll(0.8, false, 0)];
        let ctx = windows(MotionPreference::Full, [None; 2], list)?;
        let show = |ms| {
            pass(&ctx, ms, |ui| {
                popup(ui, "p", Some(Role::ComboBoxList), MARK)
            })
        };
        show(1000.0);
        show(1005.0);
        let rest = show(closes).rects(MARK)[0].1;
        let panel = panel_of(&ctx, Id::unique("p"));
        let closed = closes + 10.0;
        for (ms, part) in [0.0, 50.0, 99.9].into_iter().zip(parts) {
            let drawn = pass(&ctx, closed + ms, |_| {});
            let got = seen(&drawn, rest, panel);
            assert!(near(got, [0.0, 0.0, 1.0 - part]), "{closes} {ms}: {got:?}");
            assert!(drawn.repaint);
        }
        assert_eq!(pass(&ctx, closed + 100.0, |_| {}).rects(MARK), []);
    }
    Ok(())
}

/// A submenu unrolls by its own part where the theme states one, and as a menu where it states
/// none. Without the open item's read it would take the menu's.
#[test]
fn a_submenu_unrolls_by_its_own() -> TestResult {
    for (own, part) in [(unroll(0.8, true, 20), 0.8), (None, 0.5)] {
        let ctx = windows(MotionPreference::Full, [half(true), own], [None; 2])?;
        let mut button = None;
        let mut show = |ms: f64| {
            pass(&ctx, ms, |ui| {
                let at = pos2(50.0, 50.0);
                Popup::new(Id::unique("p"), ui.ctx().clone(), at, ui.layer_id())
                    .kind(PopupKind::Menu)
                    .show(|ui| {
                        ui.native_set_style(Role::Menu, RoleVariant::Normal);
                        let shown = ui.menu_button("more", |ui| {
                            ui.native_set_style(Role::Menu, RoleVariant::Normal);
                            mark(ui, MARK);
                        });
                        button = Some(shown.response.id);
                    });
            })
        };
        show(1000.0);
        show(1010.0);
        show(1300.0);
        let sub = SubMenu::id_from_widget_id(button.expect("a row"));
        let show = |ms: f64| {
            pass(&ctx, ms, |ui| {
                let at = pos2(50.0, 50.0);
                MenuState::mark_shown(ui.ctx(), sub);
                MenuState::from_id(ui.ctx(), Id::unique("p"), |state| {
                    state.open_item = Some(sub);
                });
                Popup::new(Id::unique("p"), ui.ctx().clone(), at, ui.layer_id())
                    .kind(PopupKind::Menu)
                    .show(|ui| {
                        ui.native_set_style(Role::Menu, RoleVariant::Normal);
                        ui.menu_button("more", |ui| {
                            ui.native_set_style(Role::Menu, RoleVariant::Normal);
                            mark(ui, MARK);
                        });
                    });
            })
        };
        show(1310.0);
        let begun = show(1315.0);
        let rest = show(1500.0).rects(MARK)[0].1;
        let got = seen(&begun, rest, panel_of(&ctx, sub));
        let want = [-part, 0.0, 1.0];
        assert!(near(got, want), "{got:?}, not {want:?}");
    }
    Ok(())
}

/// A part that is not finite is noted at its home and unrolls nothing, and so does a way no curve
/// can be drawn of.
#[test]
fn an_unrolling_egui_cannot_draw_is_noted() -> TestResult {
    let light = Theme::preset(Preset::Windows11)
        .with_transform(|r| {
            r.menu.unroll = unroll(f32::NAN, true, 0);
            r.combo_box.list_exit_unroll = unroll(0.5, false, 0).map(|mut stated| {
                stated.transition.timing = Timing::CubicBezier(1.5, 0.0, 0.5, 1.0);
                stated
            });
        })
        .resolve(&ThemeContext::light());
    let atlas = crate::to_theme(&light, &light, &light, &light)?;
    for note in [
        crate::Note::ValueSanitised {
            path: "menu.unroll.hidden",
        },
        crate::Note::Unmapped {
            path: "combo_box.list_exit_unroll.transition",
        },
    ] {
        assert!(atlas.notes().contains(&note), "{note:?}");
    }
    Ok(())
}
