//! RW4 (the 0.8.4 Windows specification's §7; backlog 5961): what gpui finds
//! for the system UI font on Windows. Copied by os-probe.yml's `font-lookup`
//! job into the gpui lane as
//! `connectors/native-theme-gpui/examples/probe_fonts.rs` and run there with
//! the lane's own Cargo.lock:
//!
//! ```text
//! cargo run -p native-theme-gpui --example probe_fonts -- <out.txt>
//! ```
//!
//! Writes, as `key = value` lines: the body text style native-theme resolves
//! from the system (`Theme::from_system`); gpui's font names that contain
//! "Segoe"; then for each family asked (the Segoe UI Variable names, Segoe UI,
//! gpui's `.SystemUIFont` and the body's family) at weights 400, 600 and 700:
//! the `FontId` `resolve_font` gives, the family of the font cached directly
//! under that id (none when the id was reached through a fallback), units
//! per em, ascent, descent, cap and x height at 14 px, the advances of the
//! sample's letters at 14 px, and a laid-out line of the sample at 12, 14,
//! 20, 28, 40 and 68 px: its width and, per run, the run's `FontId`, that
//! font's family and the glyph ids with their x positions.
extern crate gpui_kit as gpui;

use std::fmt::Write as _;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{App, Context, FontWeight, TextRun, TextSystem, Window, WindowOptions, div, font, px};

const SAMPLE: &str = "Hamburgefonstiv 0123";
const WEIGHTS: [u16; 3] = [400, 600, 700];
const SIZES: [f32; 6] = [12.0, 14.0, 20.0, 28.0, 40.0, 68.0];
const FAMILIES: [&str; 6] = [
    "Segoe UI Variable",
    "Segoe UI Variable Text",
    "Segoe UI Variable Display",
    "Segoe UI Variable Small",
    "Segoe UI",
    ".SystemUIFont",
];

struct Probe;

impl Render for Probe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn body_style(out: &mut String) -> Option<String> {
    match native_theme::Theme::from_system() {
        Ok(theme) => {
            let resolved = theme.resolve(theme.context());
            let body = &resolved.typography.body;
            let _ = writeln!(out, "theme.body.family = {:?}", body.family);
            let _ = writeln!(out, "theme.body.size_px = {}", body.size_px);
            let _ = writeln!(out, "theme.body.weight = {}", body.weight);
            let _ = writeln!(out, "theme.body.line_height = {}", body.line_height);
            Some(body.family.to_string())
        }
        Err(error) => {
            let _ = writeln!(out, "theme.error = {:?}", error.to_string());
            None
        }
    }
}

fn family_of(ts: &TextSystem, id: gpui::FontId) -> String {
    ts.get_font_for_id(id)
        .map(|f| format!("{:?} weight {}", f.family.to_string(), f.weight.0))
        .unwrap_or_else(|| "none cached directly".to_owned())
}

fn probe(window: &mut Window, cx: &mut App, families: &[String], out: &mut String) {
    let ts: Arc<TextSystem> = cx.text_system().clone();
    let mut names: Vec<String> = ts
        .all_font_names()
        .into_iter()
        .filter(|n| n.contains("Segoe"))
        .collect();
    names.sort();
    let _ = writeln!(out, "all_font_names_segoe = {names:?}");
    for family in families {
        for weight in WEIGHTS {
            let key = format!("lookup.{:?}.{weight}", family);
            let mut asked = font(family.clone());
            asked.weight = FontWeight(f32::from(weight));
            let id = ts.resolve_font(&asked);
            let _ = writeln!(out, "{key}.font_id = {}", id.0);
            let _ = writeln!(out, "{key}.direct = {}", family_of(&ts, id));
            let _ = writeln!(out, "{key}.units_per_em = {}", ts.units_per_em(id));
            let size = px(14.0);
            let _ = writeln!(
                out,
                "{key}.at_14 = ascent {} descent {} cap {} x {}",
                f32::from(ts.ascent(id, size)),
                f32::from(ts.descent(id, size)),
                f32::from(ts.cap_height(id, size)),
                f32::from(ts.x_height(id, size)),
            );
            let advances: Vec<String> = SAMPLE
                .chars()
                .map(|ch| match ts.advance(id, size, ch) {
                    Ok(a) => format!("{ch}:{}", f32::from(a.width)),
                    Err(e) => format!("{ch}:error {e}"),
                })
                .collect();
            let _ = writeln!(out, "{key}.advances_14 = {advances:?}");
            for size in SIZES {
                let run = TextRun {
                    len: SAMPLE.len(),
                    font: asked.clone(),
                    color: gpui::black(),
                    ..Default::default()
                };
                let line = window
                    .text_system()
                    .layout_line(SAMPLE, px(size), &[run], None);
                let runs: Vec<String> = line
                    .runs
                    .iter()
                    .map(|r| {
                        let glyphs: Vec<String> = r
                            .glyphs
                            .iter()
                            .map(|g| format!("{}@{}", g.id.0, f32::from(g.position.x)))
                            .collect();
                        format!(
                            "font_id {} ({}) glyphs [{}]",
                            r.font_id.0,
                            family_of(&ts, r.font_id),
                            glyphs.join(" ")
                        )
                    })
                    .collect();
                let _ = writeln!(
                    out,
                    "{key}.line_{size} = width {} ascent {} descent {} runs {runs:?}",
                    f32::from(line.width),
                    f32::from(line.ascent),
                    f32::from(line.descent),
                );
            }
        }
    }
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: probe_fonts <out.txt>");
        std::process::exit(2);
    };
    let mut head = String::new();
    let _ = writeln!(head, "toolkit = \"gpui\"");
    let mut families: Vec<String> = FAMILIES.iter().map(|s| (*s).to_owned()).collect();
    if let Some(body) = body_style(&mut head)
        && !families.contains(&body)
    {
        families.push(body);
    }
    if let Err(error) = std::fs::write(&path, &head) {
        eprintln!("{path}: {error}");
        std::process::exit(1);
    }
    gpui_kit::application().run(move |cx: &mut App| {
        let opening = cx.open_window(WindowOptions::default(), move |window, cx| {
            let mut out = head.clone();
            probe(window, cx, &families, &mut out);
            if let Err(error) = std::fs::write(&path, &out) {
                eprintln!("{path}: {error}");
            }
            cx.defer(|cx| cx.quit());
            cx.new(|_| Probe)
        });
        opening.detach();
    });
}
