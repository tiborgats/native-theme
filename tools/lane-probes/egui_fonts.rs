//! RW4 (the 0.8.4 Windows specification's §7; backlog 5961): what the egui
//! connector finds for the system UI font on Windows, and a catalogue of the
//! Segoe font files to tell the faces of the three toolkits apart. Copied by
//! os-probe.yml's `font-lookup` job into the egui lane as
//! `connectors/native-theme-egui/examples/probe_fonts.rs` and run there with
//! the lane's own Cargo.lock:
//!
//! ```text
//! cargo run -p native-theme-egui --example probe_fonts -- <out.txt>
//! ```
//!
//! Writes, as `key = value` lines: the body text style native-theme resolves
//! from the system (`Theme::from_system`); for each family asked (the Segoe
//! UI Variable names, Segoe UI and the body's family) at weights 400, 600 and
//! 700, the face `native_theme::fonts::system_face` gives (the one the egui
//! connector registers: family, weight, index, size, its name table's
//! family, typographic family and full name) and, with skrifa, that face's
//! advances of the sample at 14 px at `wght` = the weight asked (the
//! connector's `weight_coords`); then every face of every
//! `%WINDIR%\Fonts\seg*` file: its name table's names, its `fvar` axes and
//! named instances, units per em, and the sample's glyph ids and advances at
//! 14 px at the default location and at each named instance.
use std::fmt::Write as _;
use std::path::Path;

use skrifa::instance::{Location, LocationRef, Size};
use skrifa::string::StringId;
use skrifa::{FontRef, MetadataProvider, Tag};

const SAMPLE: &str = "Hamburgefonstiv 0123";
const WEIGHTS: [u16; 3] = [400, 600, 700];
const FAMILIES: [&str; 5] = [
    "Segoe UI Variable",
    "Segoe UI Variable Text",
    "Segoe UI Variable Display",
    "Segoe UI Variable Small",
    "Segoe UI",
];

fn name(font: &FontRef<'_>, id: StringId) -> String {
    font.localized_strings(id)
        .english_or_first()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "absent".to_owned())
}

fn names(font: &FontRef<'_>) -> String {
    format!(
        "family {:?} subfamily {:?} full {:?} typographic family {:?} typographic subfamily {:?}",
        name(font, StringId::FAMILY_NAME),
        name(font, StringId::SUBFAMILY_NAME),
        name(font, StringId::FULL_NAME),
        name(font, StringId::TYPOGRAPHIC_FAMILY_NAME),
        name(font, StringId::TYPOGRAPHIC_SUBFAMILY_NAME),
    )
}

fn advances(font: &FontRef<'_>, location: LocationRef<'_>) -> String {
    let charmap = font.charmap();
    let metrics = font.glyph_metrics(Size::new(14.0), location);
    let mut total = 0.0_f32;
    let glyphs: Vec<String> = SAMPLE
        .chars()
        .map(|ch| match charmap.map(ch) {
            Some(gid) => {
                let advance = metrics.advance_width(gid);
                if let Some(a) = advance {
                    total += a;
                }
                match advance {
                    Some(a) => format!("{ch}:{}+{a}", gid.to_u32()),
                    None => format!("{ch}:{}+none", gid.to_u32()),
                }
            }
            None => format!("{ch}:unmapped"),
        })
        .collect();
    let global = font.metrics(Size::new(14.0), location);
    format!(
        "sum {total} ascent {} descent {} cap {:?} x {:?} glyphs [{}]",
        global.ascent,
        global.descent,
        global.cap_height,
        global.x_height,
        glyphs.join(" ")
    )
}

fn at_weight(font: &FontRef<'_>, weight: u16) -> Location {
    font.axes()
        .location([(Tag::new(b"wght"), f32::from(weight))])
}

fn catalogue(out: &mut String) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_owned());
    let dir = Path::new(&windir).join("Fonts");
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) => {
            let _ = writeln!(
                out,
                "catalogue.error = {:?}",
                format!("{}: {error}", dir.display())
            );
            return;
        }
    };
    let mut files: Vec<std::path::PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.to_ascii_lowercase().starts_with("seg"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    for file in files {
        let label = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?")
            .to_owned();
        let data = match std::fs::read(&file) {
            Ok(data) => data,
            Err(error) => {
                let _ = writeln!(out, "file.{label:?}.error = {:?}", error.to_string());
                continue;
            }
        };
        let _ = writeln!(out, "file.{label:?}.bytes = {}", data.len());
        for index in 0..32_u32 {
            let Ok(font) = FontRef::from_index(&data, index) else {
                break;
            };
            let key = format!("file.{label:?}.{index}");
            let _ = writeln!(out, "{key}.names = {:?}", names(&font));
            let units = font
                .metrics(Size::unscaled(), LocationRef::default())
                .units_per_em;
            let _ = writeln!(out, "{key}.units_per_em = {units}");
            let axes: Vec<String> = font
                .axes()
                .iter()
                .map(|a| {
                    format!(
                        "{} {}..{}..{}",
                        a.tag(),
                        a.min_value(),
                        a.default_value(),
                        a.max_value()
                    )
                })
                .collect();
            let _ = writeln!(out, "{key}.axes = {axes:?}");
            let _ = writeln!(
                out,
                "{key}.default = {:?}",
                advances(&font, LocationRef::default())
            );
            for (i, instance) in font.named_instances().iter().enumerate() {
                let coords: Vec<String> = instance.user_coords().map(|c| c.to_string()).collect();
                let location = instance.location();
                let _ = writeln!(
                    out,
                    "{key}.instance.{i} = {:?}",
                    format!(
                        "{} coords [{}] {}",
                        name(&font, instance.subfamily_name_id()),
                        coords.join(", "),
                        advances(&font, (&location).into())
                    )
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
    let mut out = String::new();
    let _ = writeln!(out, "toolkit = \"egui\"");
    let mut families: Vec<String> = FAMILIES.iter().map(|s| (*s).to_owned()).collect();
    match native_theme::Theme::from_system() {
        Ok(theme) => {
            let resolved = theme.resolve(theme.context());
            let body = &resolved.typography.body;
            let _ = writeln!(out, "theme.body.family = {:?}", body.family);
            let _ = writeln!(out, "theme.body.size_px = {}", body.size_px);
            let _ = writeln!(out, "theme.body.weight = {}", body.weight);
            let _ = writeln!(out, "theme.body.line_height = {}", body.line_height);
            let family = body.family.to_string();
            if !families.contains(&family) {
                families.push(family);
            }
        }
        Err(error) => {
            let _ = writeln!(out, "theme.error = {:?}", error.to_string());
        }
    }
    for family in &families {
        for weight in WEIGHTS {
            let key = format!("lookup.{family:?}.{weight}");
            match native_theme::fonts::system_face(family, weight, native_theme::FontStyle::Normal)
            {
                Some(face) => {
                    let _ = writeln!(
                        out,
                        "{key}.system_face = {:?}",
                        format!(
                            "family {:?} weight {} index {} bytes {}",
                            face.family,
                            face.weight,
                            face.index,
                            face.data.len()
                        )
                    );
                    match FontRef::from_index(&face.data, face.index) {
                        Ok(font) => {
                            let _ = writeln!(out, "{key}.names = {:?}", names(&font));
                            let location = at_weight(&font, weight);
                            let _ = writeln!(
                                out,
                                "{key}.at_wght = {:?}",
                                advances(&font, (&location).into())
                            );
                        }
                        Err(error) => {
                            let _ = writeln!(out, "{key}.parse_error = {:?}", error.to_string());
                        }
                    }
                }
                None => {
                    let _ = writeln!(out, "{key}.system_face = \"none\"");
                }
            }
        }
    }
    catalogue(&mut out);
    if let Err(error) = std::fs::write(&path, &out) {
        eprintln!("{path}: {error}");
        std::process::exit(1);
    }
}
