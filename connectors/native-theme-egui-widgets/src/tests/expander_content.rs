//! The box of an expander's open content (`expander.content`).

use super::*;

use native_theme_egui::native_theme::{Color, Edges, ExpanderRule, Paint, PartPatch, ThemePatch};

/// The parts of an expander of `theme`, open or not, where its body began, and the red boxes
/// drawn.
type Shown = (Parts, egui::Pos2, Vec<egui::epaint::RectShape>);

fn show(theme: &NtTheme, open: bool) -> Result<Shown, String> {
    let ctx = installed_still(theme);
    let mut body = egui::Pos2::ZERO;
    let mut drawn = Vec::new();
    let mut parts = None;
    for i in 0..3 {
        let (out, header) = response(&ctx, at(f64::from(i)), |ui| {
            let expander = Expander::new("Details").open(Some(open));
            let shown = expander.show(ui, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(80.0, 30.0), egui::Sense::hover());
                rect.min
            });
            body = shown.body_returned.unwrap_or(body);
            shown.header_response
        });
        parts = Parts::of(&header);
        drawn = rects(&out);
    }
    drawn.retain(|shape| shape.fill == egui::Color32::RED);
    Ok((parts.ok_or("no parts")?, body, drawn))
}

/// The open content's box fills from the header's foot to the frame's line, in the frame's lower
/// corners, its body its padding in on each side and no gap above it; a closed expander has none.
/// Without the code the frame's fill shows under a body at `content_indent`.
#[test]
fn an_expanders_content_has_its_own_box() -> TestResult {
    let content = PartPatch::new()
        .fill(Paint::Solid(Color::new(1.0, 0.0, 0.0, 1.0)))
        .padding(Edges::new(16.0, 12.0, 10.0, 14.0));
    let patch = ThemePatch::new().expander(ExpanderRule::new().content(content));
    let theme = NtTheme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .with_transform(|r| r.expander.frame_enabled = Some(true));
    let (parts, body, drawn) = show(&theme, true)?;
    let [header, frame] = ["header", "frame"].map(|name| parts.get(name));
    let (header, frame) = (header.ok_or("no header")?, frame.ok_or("no frame")?);
    let [ground] = &drawn[..] else {
        return Err(format!("one box: {drawn:?}").into());
    };
    let line = header.left() - frame.left();
    let case = format!("{ground:?} under {header:?} in {frame:?}, the body at {body:?}");
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(ground.rect.top(), header.bottom()), "{case}");
    assert!(near(ground.rect.bottom(), frame.bottom() - line), "{case}");
    assert!(near(ground.rect.left(), frame.left() + line), "{case}");
    assert!(near(ground.rect.right(), frame.right() - line), "{case}");
    assert!(near(body.x, ground.rect.left() + 14.0), "{case}");
    assert!(near(body.y, header.bottom() + 16.0), "{case}");
    assert!(
        near(ground.rect.bottom(), body.y + 30.0 + 10.0),
        "the padding below: {case}"
    );
    assert_eq!(
        (ground.corner_radius.nw, ground.corner_radius.ne),
        (0, 0),
        "{case}"
    );
    let (_, _, closed) = show(&theme, false)?;
    assert!(closed.is_empty(), "{closed:?}");
    Ok(())
}
