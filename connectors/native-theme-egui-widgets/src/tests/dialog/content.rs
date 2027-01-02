//! Where a dialog's texts stand by what its body holds (`DialogTextAlign::StartWithContent`).

use super::*;

use native_theme_egui::native_theme::DialogTextAlign;

/// What is under the title: a text of so many lines, and whether a button.
type Body = (usize, bool);

/// The title, the body's text and the panel of a dialog 500 wide at least, whose texts lead from
/// 3 lines on, holding each of `bodies` in turn.
fn places(bodies: &[Body]) -> Result<Vec<[egui::Rect; 3]>, Box<dyn std::error::Error>> {
    let theme = NtTheme::preset(Preset::KdeBreeze).with_transform(|r| {
        r.dialog.text_align = Some(DialogTextAlign::StartWithContent { body_lines: 3 });
        r.dialog.panel.min_size = [Some(500.0), None];
    });
    let ctx = installed(&theme);
    let mut found = Vec::new();
    let mut ms = 0.0;
    for (lines, button) in bodies {
        let text = vec!["line"; *lines].join("\n");
        let mut last = None;
        for _ in 0..4 {
            ms += 1000.0;
            let input = egui::RawInput {
                time: Some(ms / 1000.0),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                focused: true,
                ..Default::default()
            };
            let mut panel = None;
            let out = pass(&ctx, input, |ui| {
                let dialog = Dialog::new(egui::Id::unique("dialog")).title("Title");
                let body = |ui: &mut egui::Ui| {
                    if !text.is_empty() {
                        ui.label(text.as_str());
                    }
                    if *button {
                        let _ = ui.button("Own");
                    }
                };
                let shown = dialog.show(ui.ctx(), body, |ui| {
                    let _ = buttons(ui, "Yes", "No");
                });
                panel = shown.map(|shown| shown.response.rect);
            });
            last = Some(Frame { out, panel });
        }
        let frame = last.ok_or("no pass")?;
        let title = frame.text("Title").ok_or("no title")?;
        let text = frame.text(&text).unwrap_or(title);
        found.push([title, text, frame.place()?]);
    }
    Ok(found)
}

/// With a text of fewer lines than stated, and with the title alone, the texts are centred; with
/// as many lines, and with a control of the application's, they lead; and they change with the
/// body of a dialog that is open. Without the code they lead in each.
#[test]
fn the_texts_stand_by_what_the_body_holds() -> TestResult {
    let bodies = [
        ((1, false), true),
        ((3, false), false),
        ((2, false), true),
        ((1, true), false),
        ((0, false), true),
    ];
    let given = bodies.map(|(body, _)| body);
    for ((body, centred), [title, text, panel]) in bodies.into_iter().zip(places(&given)?) {
        for (what, rect) in [("title", title), ("text", text)] {
            let case = format!("{body:?}, {what}: {rect:?} in {panel:?}");
            let off = (rect.center().x - panel.center().x).abs();
            assert_eq!(off < 1.0, centred, "{case}");
            if !centred {
                assert!(rect.left() < panel.left() + 30.0, "{case}");
            }
        }
    }
    Ok(())
}
