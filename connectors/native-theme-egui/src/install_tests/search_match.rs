//! A search's matches on the theme's colour (`colors.find_highlight`, `crate::highlight_matches`).

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Rect, pos2, vec2};
use native_theme::{Preset, ResolvedTheme, ThemeContext};

use super::{TestResult, pass, patched};

const PINK: Color32 = Color32::from_rgb(255, 0, 255);

fn stated() -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
    let theme = patched(
        Preset::KdeBreeze,
        "[colors]\nfind_highlight = \"#ff00ff\"\n",
    )?;
    Ok(theme.resolve(&ThemeContext::light()))
}

/// `text` in two sections, the second from byte `at` on in red.
fn job(text: &str, at: usize) -> LayoutJob {
    let font = FontId::proportional(14.0);
    let mut job = LayoutJob::default();
    let (first, second) = text.split_at(at);
    job.append(first, 5.0, TextFormat::simple(font.clone(), Color32::BLACK));
    job.append(second, 0.0, TextFormat::simple(font, Color32::RED));
    job
}

/// Each section's text, colour and ground.
fn sections(job: &LayoutJob) -> Vec<(&str, Color32, Color32)> {
    job.sections
        .iter()
        .map(|s| {
            let text = &job.text[s.byte_range.start.0..s.byte_range.end.0];
            (text, s.format.color, s.format.background)
        })
        .collect()
}

/// Each match is on the stated colour whatever its case, through a change of the text's own
/// format and beside a letter of two bytes, the letters in their own colour; the rest is on
/// nothing, and the sections still cover the text. Without the reader nothing is highlighted.
#[test]
fn a_searchs_matches_are_on_the_stated_colour() -> TestResult {
    let r = stated()?;
    let mut highlighted = job("Öl FOo, fo", 5);
    crate::highlight_matches(&r, &mut highlighted, "fo");
    let none = Color32::TRANSPARENT;
    let want = [
        ("Öl ", Color32::BLACK, none),
        ("F", Color32::BLACK, PINK),
        ("O", Color32::RED, PINK),
        ("o, ", Color32::RED, none),
        ("fo", Color32::RED, PINK),
    ];
    assert_eq!(sections(&highlighted), want);
    let spaces: Vec<f32> = highlighted
        .sections
        .iter()
        .map(|s| s.leading_space)
        .collect();
    assert_eq!(spaces, [5.0, 0.0, 0.0, 0.0, 0.0]);
    Ok(())
}

/// The colour is painted: the galley of a label of the highlighted text has it, that of the same
/// text without a match has not.
#[test]
fn a_highlighted_label_is_painted_on_the_colour() -> TestResult {
    let r = stated()?;
    for (query, want) in [("world", true), ("moon", false), ("", false)] {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 100.0))),
            ..Default::default()
        };
        let out = pass(&ctx, input, |ui| {
            let mut text = job("Hello world", 6);
            crate::highlight_matches(&r, &mut text, query);
            ui.label(text);
        });
        let painted = out.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => text.galley.rows.iter().any(|row| {
                let mut vertices = row.visuals.mesh.vertices.iter();
                vertices.any(|vertex| vertex.color == PINK)
            }),
            _ => false,
        });
        assert_eq!(painted, want, "{query:?}");
    }
    Ok(())
}

/// A theme that states no colour leaves the text as it is.
#[test]
fn a_silent_theme_highlights_nothing() -> TestResult {
    let r = patched(Preset::Adwaita, "")?.resolve(&ThemeContext::light());
    assert_eq!(r.colors.find_highlight, None, "the case");
    let mut text = job("Hello world", 6);
    crate::highlight_matches(&r, &mut text, "world");
    assert_eq!(text, job("Hello world", 6));
    Ok(())
}
