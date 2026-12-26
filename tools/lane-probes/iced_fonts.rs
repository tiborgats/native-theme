//! RW4 (the 0.8.4 Windows specification's §7; backlog 5961): what iced finds
//! for the system UI font on Windows. Copied by os-probe.yml's `font-lookup`
//! job into the iced lane as
//! `connectors/native-theme-iced/examples/probe_fonts.rs` and run there with
//! the lane's own Cargo.lock:
//!
//! ```text
//! cargo run -p native-theme-iced --example probe_fonts -- <out.txt>
//! ```
//!
//! Writes, as `key = value` lines: the body text style native-theme resolves
//! from the system (`Theme::from_system`), the connector's `font` and
//! `system_font_family` for it and the line iced's cosmic-text shapes with
//! that font; every face of iced's font database with "Segoe" in a family or
//! PostScript name (all its family names, weight, style, stretch, index and
//! file); then for each family asked (the Segoe UI Variable names, Segoe UI
//! and the body's family) at weights 400, 600 and 700: the face fontdb's
//! query picks, and the sample shaped by cosmic-text at 12, 14, 20, 28, 40
//! and 68 px: the line's width and each glyph's face, glyph id, x and
//! advance.
use std::fmt::Write as _;

use iced::advanced::graphics::text::cosmic_text::{
    Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, fontdb,
};
use iced::advanced::graphics::text::{font_system, to_attributes};

const SAMPLE: &str = "Hamburgefonstiv 0123";
const WEIGHTS: [u16; 3] = [400, 600, 700];
const SIZES: [f32; 6] = [12.0, 14.0, 20.0, 28.0, 40.0, 68.0];
const FAMILIES: [&str; 5] = [
    "Segoe UI Variable",
    "Segoe UI Variable Text",
    "Segoe UI Variable Display",
    "Segoe UI Variable Small",
    "Segoe UI",
];

fn source_text(source: &fontdb::Source) -> String {
    match source {
        fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => {
            path.display().to_string()
        }
        fontdb::Source::Binary(_) => "binary".to_owned(),
    }
}

fn face_text(fs: &FontSystem, id: fontdb::ID) -> String {
    match fs.db().face(id) {
        Some(face) => {
            let families: Vec<&str> = face
                .families
                .iter()
                .map(|(name, _)| name.as_str())
                .collect();
            format!(
                "{} {:?} weight {} {:?} {:?} index {} in {}",
                face.post_script_name,
                families,
                face.weight.0,
                face.style,
                face.stretch,
                face.index,
                source_text(&face.source)
            )
        }
        None => "no face".to_owned(),
    }
}

fn shape(fs: &mut FontSystem, attrs: &Attrs<'_>, size: f32) -> String {
    let mut buffer = Buffer::new(fs, Metrics::new(size, size));
    buffer.set_size(fs, None, None);
    buffer.set_text(fs, SAMPLE, attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(fs, false);
    let mut lines = Vec::new();
    for run in buffer.layout_runs() {
        let mut faces: Vec<fontdb::ID> = Vec::new();
        let glyphs: Vec<String> = run
            .glyphs
            .iter()
            .map(|g| {
                if !faces.contains(&g.font_id) {
                    faces.push(g.font_id);
                }
                format!("{}@{}+{}", g.glyph_id, g.x, g.w)
            })
            .collect();
        let faces: Vec<String> = faces.iter().map(|id| face_text(fs, *id)).collect();
        lines.push(format!(
            "width {} faces {faces:?} glyphs [{}]",
            run.line_w,
            glyphs.join(" ")
        ));
    }
    lines.join(" / ")
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: probe_fonts <out.txt>");
        std::process::exit(2);
    };
    let mut out = String::new();
    let _ = writeln!(out, "toolkit = \"iced\"");
    let mut families: Vec<String> = FAMILIES.iter().map(|s| (*s).to_owned()).collect();
    let mut connector_font = None;
    let mut body_size = None;
    match native_theme::Theme::from_system() {
        Ok(theme) => {
            let resolved = theme.resolve(theme.context());
            let body = &resolved.typography.body;
            let _ = writeln!(out, "theme.body.family = {:?}", body.family);
            let _ = writeln!(out, "theme.body.size_px = {}", body.size_px);
            let _ = writeln!(out, "theme.body.weight = {}", body.weight);
            let _ = writeln!(out, "theme.body.line_height = {}", body.line_height);
            let font = native_theme_iced::font(body);
            let _ = writeln!(out, "connector.font = {:?}", format!("{font:?}"));
            let drawn = native_theme_iced::system_font_family(body);
            let _ = writeln!(
                out,
                "connector.system_font_family = {:?}",
                format!("{drawn:?}")
            );
            if let Ok(font) = font {
                connector_font = Some(font);
            }
            body_size = Some(body.size_px);
            let family = body.family.to_string();
            if !families.contains(&family) {
                families.push(family);
            }
        }
        Err(error) => {
            let _ = writeln!(out, "theme.error = {:?}", error.to_string());
        }
    }

    let mut guard = match font_system().write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let fs = guard.raw();
    let _ = writeln!(out, "font_system.locale = {:?}", fs.locale());
    let mut segoe: Vec<String> = fs
        .db()
        .faces()
        .filter(|face| {
            face.post_script_name.contains("Segoe")
                || face.families.iter().any(|(name, _)| name.contains("Segoe"))
        })
        .map(|face| face_text(fs, face.id))
        .collect();
    segoe.sort();
    for (i, face) in segoe.iter().enumerate() {
        let _ = writeln!(out, "db.segoe.{i} = {face:?}");
    }

    if let (Some(font), Some(size)) = (connector_font, body_size) {
        let attrs = to_attributes(font);
        let _ = writeln!(
            out,
            "connector.shaped_at_body = {:?}",
            shape(fs, &attrs, size)
        );
    }

    for family in &families {
        for weight in WEIGHTS {
            let key = format!("lookup.{family:?}.{weight}");
            let query = fontdb::Query {
                families: &[Family::Name(family)],
                weight: Weight(weight),
                stretch: fontdb::Stretch::Normal,
                style: fontdb::Style::Normal,
            };
            let picked = match fs.db().query(&query) {
                Some(id) => face_text(fs, id),
                None => "none".to_owned(),
            };
            let _ = writeln!(out, "{key}.query = {picked:?}");
            let attrs = Attrs::new()
                .family(Family::Name(family))
                .weight(Weight(weight));
            for size in SIZES {
                let _ = writeln!(out, "{key}.line_{size} = {:?}", shape(fs, &attrs, size));
            }
        }
    }
    drop(guard);
    if let Err(error) = std::fs::write(&path, &out) {
        eprintln!("{path}: {error}");
        std::process::exit(1);
    }
}
