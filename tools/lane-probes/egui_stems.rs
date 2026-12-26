//! RW3 (1), after W-96: whether egui draws Segoe UI Variable at the weight the
//! connector asks for. The egui connector registers the variable face once
//! and sets `FontTweak::coords` to `wght` = the weight asked
//! (`native-theme-egui/src/fonts.rs`, `face_data` and `weight_coords`);
//! epaint 0.38 rasterizes with vello_cpu at the face's location. This draws
//! the same text through epaint's own `Fonts` (the atlas egui uploads) from:
//! the variable face at `wght` 400, 600 and 700 (as the connector sets it),
//! the variable face at 600 with no coordinates (what a dropped axis would
//! draw), and the static Segoe UI faces at 400, 600 and 700, each found by
//! `native_theme::fonts::system_face` as the connector finds them. Copied by
//! os-probe.yml's `egui-stems` job into the egui lane as
//! `connectors/native-theme-egui/examples/probe_stems.rs` and run there:
//!
//! ```text
//! cargo run -p native-theme-egui --example probe_stems -- <out dir>
//! ```
//!
//! Writes `stems.txt` (`key = value` lines): per face and size (14 and 100
//! px, pixels per point 1, epaint's default text options), the galley's
//! width, and per glyph of "lIHno" its atlas box, its ink (the sum of the
//! atlas alpha over the box, divided by 255) and its stem: the sum of alpha
//! / 255 along the box's middle row ("l", "I") or along the row a quarter
//! down ("H", "n"), which is the stroke width in pixels for a vertical stem.
//! And `<face>-<size>.pgm`, the glyphs' alpha side by side (binary PGM).
use std::fmt::Write as _;
use std::sync::Arc;

use egui::epaint::text::{FontData, FontDefinitions, Fonts, Tag, TextOptions, VariationCoords};
use egui::{Color32, FontFamily, FontId};

const TEXT: &str = "lIHno";
const SIZES: [f32; 2] = [14.0, 100.0];

struct Face {
    label: &'static str,
    family: &'static str,
    weight: u16,
    coords: Option<f32>,
}

const FACES: [Face; 7] = [
    Face {
        label: "variable_400",
        family: "Segoe UI Variable",
        weight: 400,
        coords: Some(400.0),
    },
    Face {
        label: "variable_600",
        family: "Segoe UI Variable",
        weight: 600,
        coords: Some(600.0),
    },
    Face {
        label: "variable_700",
        family: "Segoe UI Variable",
        weight: 700,
        coords: Some(700.0),
    },
    Face {
        label: "variable_600_no_coords",
        family: "Segoe UI Variable",
        weight: 600,
        coords: None,
    },
    Face {
        label: "static_400",
        family: "Segoe UI",
        weight: 400,
        coords: None,
    },
    Face {
        label: "static_600",
        family: "Segoe UI",
        weight: 600,
        coords: None,
    },
    Face {
        label: "static_700",
        family: "Segoe UI",
        weight: 700,
        coords: None,
    },
];

fn alpha(image: &egui::ColorImage, x: usize, y: usize) -> u32 {
    let width = image.width();
    image
        .pixels()
        .get(y * width + x)
        .map(|p| u32::from(p.a()))
        .unwrap_or_default()
}

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: probe_stems <out dir>");
        std::process::exit(2);
    };
    let dir = std::path::PathBuf::from(dir);
    if let Err(error) = std::fs::create_dir_all(&dir) {
        eprintln!("{}: {error}", dir.display());
        std::process::exit(1);
    }
    let mut out = String::new();
    let mut defs = FontDefinitions::empty();
    let mut present: Vec<&Face> = Vec::new();
    for face in &FACES {
        match native_theme::fonts::system_face(
            face.family,
            face.weight,
            native_theme::FontStyle::Normal,
        ) {
            Some(found) => {
                let _ = writeln!(
                    out,
                    "{}.face = {:?}",
                    face.label,
                    format!(
                        "family {:?} weight {} index {} bytes {} coords {}",
                        found.family,
                        found.weight,
                        found.index,
                        found.data.len(),
                        match face.coords {
                            Some(w) => format!("wght {w}"),
                            None => "none".to_owned(),
                        }
                    )
                );
                let mut data = FontData::from_blob(Arc::new(Arc::clone(&found.data)), found.index);
                data.index = found.index;
                if let Some(w) = face.coords {
                    data.tweak.coords = VariationCoords::new([(Tag::new(b"wght"), w)]);
                }
                defs.font_data.insert(face.label.to_owned(), Arc::new(data));
                defs.families.insert(
                    FontFamily::Name(face.label.into()),
                    vec![face.label.to_owned()],
                );
                present.push(face);
            }
            None => {
                let _ = writeln!(out, "{}.face = \"none\"", face.label);
            }
        }
    }
    let options = TextOptions::default();
    let _ = writeln!(
        out,
        "text_options = {:?}",
        format!(
            "hinting {} subpixel_binning {} transfer {:?}",
            options.font_hinting, options.subpixel_binning, options.color_transfer_function
        )
    );
    let mut fonts = Fonts::new(options, defs);
    let mut galleys = Vec::new();
    for face in &present {
        for size in SIZES {
            let galley = fonts.with_pixels_per_point(1.0).layout_no_wrap(
                TEXT.to_owned(),
                FontId::new(size, FontFamily::Name(face.label.into())),
                Color32::WHITE,
            );
            galleys.push((face.label, size, galley));
        }
    }
    // The atlas after every glyph is in it.
    let image = fonts.image();
    let _ = writeln!(out, "atlas = \"{} x {}\"", image.width(), image.height());
    for (label, size, galley) in &galleys {
        let key = format!("{label}.{size}");
        let _ = writeln!(out, "{key}.width = {}", galley.rect.width());
        let mut strip: Vec<(usize, usize, usize, usize)> = Vec::new();
        for placed in &galley.rows {
            for glyph in &placed.row.glyphs {
                let [x0, y0] = glyph.uv_rect.min;
                let [x1, y1] = glyph.uv_rect.max;
                let (x0, y0, x1, y1) = (
                    usize::from(x0),
                    usize::from(y0),
                    usize::from(x1),
                    usize::from(y1),
                );
                if x1 <= x0 || y1 <= y0 {
                    let _ = writeln!(out, "{key}.{} = \"empty\"", glyph.chr);
                    continue;
                }
                let mut ink = 0_u32;
                for y in y0..y1 {
                    for x in x0..x1 {
                        ink += alpha(&image, x, y);
                    }
                }
                let row = match glyph.chr {
                    'H' | 'n' => y0 + (y1 - y0) / 4,
                    _ => y0 + (y1 - y0) / 2,
                };
                let stem: u32 = (x0..x1).map(|x| alpha(&image, x, row)).sum();
                let profile: Vec<String> = (x0..x1)
                    .map(|x| alpha(&image, x, row).to_string())
                    .collect();
                let _ = writeln!(
                    out,
                    "{key}.{} = \"box {} x {} pos {:.3} advance {:.5} ink {:.3} stem {:.3} at row {} profile [{}]\"",
                    glyph.chr,
                    x1 - x0,
                    y1 - y0,
                    glyph.pos.x,
                    glyph.advance_width,
                    f64::from(ink) / 255.0,
                    f64::from(stem) / 255.0,
                    row - y0,
                    profile.join(" ")
                );
                strip.push((x0, y0, x1, y1));
            }
        }
        let width: usize = strip.iter().map(|(x0, _, x1, _)| x1 - x0 + 2).sum();
        let height = strip
            .iter()
            .map(|(_, y0, _, y1)| y1 - y0)
            .max()
            .unwrap_or_default();
        if width > 0 && height > 0 {
            let mut pgm = format!("P5\n{width} {height}\n255\n").into_bytes();
            for y in 0..height {
                for (x0, y0, x1, y1) in &strip {
                    for x in *x0..*x1 {
                        let value = if y0 + y < *y1 {
                            alpha(&image, x, y0 + y)
                        } else {
                            0
                        };
                        pgm.push(u8::try_from(value).unwrap_or(u8::MAX));
                    }
                    pgm.extend_from_slice(&[0, 0]);
                }
            }
            let path = dir.join(format!("{label}-{size}.pgm"));
            if let Err(error) = std::fs::write(&path, &pgm) {
                let _ = writeln!(out, "{key}.pgm_error = {:?}", error.to_string());
            }
        }
    }
    let path = dir.join("stems.txt");
    if let Err(error) = std::fs::write(&path, &out) {
        eprintln!("{}: {error}", path.display());
        std::process::exit(1);
    }
}
