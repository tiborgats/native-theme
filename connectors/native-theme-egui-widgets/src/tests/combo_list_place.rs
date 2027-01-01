//! Where a drop-down's open list stands against its field, `combo_box.list`'s margin and
//! `combo_box.edit_list_as_plain` (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K132,
//! K909, K981).

use super::*;

use native_theme_egui::native_theme::MotionPreference;

/// The field of a drop-down 200 wide under `theme`, `editable` or plain, and its open list; the
/// list above the field where `low`, in a window with no room below it.
fn opened(theme: &NtTheme, editable: bool, low: bool) -> Result<(egui::Rect, egui::Rect), String> {
    let ctx = installed_atlas(&atlas_of(theme, |c| {
        c.with_motion(MotionPreference::Reduced)
    }));
    let mut words = "Row 1".to_owned();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 400.0));
    let mut frame = |input: egui::RawInput| {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..input
        };
        response(&ctx, input, |ui| {
            ui.add_space(if low { 340.0 } else { 40.0 });
            let row = ui.horizontal(|ui| {
                ui.add_space(40.0);
                let combo = ComboBox::from_id_salt("list").width(200.0);
                if editable {
                    return combo
                        .show_editable(ui, &mut words, 3, |i| format!("Row {i}"))
                        .response;
                }
                let combo = combo.selected_text("Row 1");
                combo.show_index(ui, &mut 1, 3, |i| format!("Row {i}"))
            });
            row.inner
        })
        .1
    };
    let field = frame(idle());
    egui::Popup::open_id(&ctx, field.id.with("popup"));
    for _ in 0..4 {
        let _ = frame(idle());
    }
    let field = frame(idle());
    let list = ctx.memory(|m| m.area_rect(field.id.with("popup")));
    Ok((field.rect, list.ok_or("no list")?))
}

/// The list's distance from the field: its left edge's, its right edge's, and its near edge's,
/// below the field or above it, each counted away from the field.
fn apart((field, list): (egui::Rect, egui::Rect), low: bool) -> [f32; 3] {
    let near = if low {
        field.top() - list.bottom()
    } else {
        list.top() - field.bottom()
    };
    [
        field.left() - list.left(),
        list.right() - field.right(),
        near,
    ]
}

fn near(got: [f32; 3], want: [f32; 3]) -> bool {
    got.iter()
        .zip(want)
        .all(|(got, want)| (got - want).abs() < 0.05)
}

/// K909, K981: both lists at the widget's x and as wide as it, 1 over its near edge. The plain
/// box's field is 1 inside the widget, the editable one's the whole widget. Without the readers
/// the plain list would be as wide as its frame, the editable one 1 off the widget.
#[test]
fn breezes_lists_stand_at_the_widgets_edges() -> TestResult {
    let theme = NtTheme::preset(Preset::KdeBreeze);
    for low in [false, true] {
        let plain = apart(opened(&theme, false, low)?, low);
        assert!(near(plain, [1.0, 1.0, 0.0]), "low {low}: {plain:?}");
        let edit = apart(opened(&theme, true, low)?, low);
        assert!(near(edit, [0.0, 0.0, -1.0]), "low {low}: {edit:?}");
    }
    Ok(())
}

/// The margin is counted from the field, and from the editable box's own where the theme does
/// not state that its list stands as a plain one's.
#[test]
fn a_list_stands_in_its_stated_room() -> TestResult {
    for as_plain in [false, true] {
        let theme = patched_theme(
            Preset::KdeBreeze,
            &format!(
                "[widgets.combo_box]\nedit_list_as_plain = {as_plain}\n\n\
                 [[widgets.combo_box.rules]]\nstates = []\n\
                 list.margin = {{ top = 3.0, right = -4.0, bottom = 5.0, left = -6.0 }}\n"
            ),
        );
        for (low, down) in [(false, 3.0), (true, 5.0)] {
            let plain = apart(opened(&theme, false, low)?, low);
            assert!(near(plain, [6.0, 4.0, down]), "low {low}: {plain:?}");
            let edit = apart(opened(&theme, true, low)?, low);
            let inside = if as_plain { 1.0 } else { 0.0 };
            let want = [6.0 - inside, 4.0 - inside, down - inside];
            assert!(near(edit, want), "{as_plain} low {low}: {edit:?}");
        }
    }
    Ok(())
}

/// A theme that states no margin leaves the list where egui lays it, at the field and as wide.
#[test]
fn a_silent_theme_lays_the_list_at_the_field() -> TestResult {
    let theme = NtTheme::preset(Preset::Adwaita);
    for editable in [false, true] {
        for low in [false, true] {
            let got = apart(opened(&theme, editable, low)?, low);
            assert!(near(got, [0.0; 3]), "{editable} {low}: {got:?}");
        }
    }
    Ok(())
}
