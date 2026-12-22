//! The replay of K251's measurement: `fonts::qt_bounding_width` against the widths Qt 6.12.1
//! gave 1198 strings in Noto Sans Regular and Bold at 12, 13 and 18 px
//! (`tests/fixtures/qt-bounding-width.txt`, whose header names the measurement). The glyphs
//! and their advances are Qt's shaper's, kept in the fixture, so no shaper runs here; the face
//! is the system's, and where it is not the measured static Noto Sans the rows are skipped.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use native_theme::FontStyle;
use native_theme::fonts::{ShapedGlyph, SystemFace, qt_bounding_width, system_face};

/// The pixel sizes of the fixture's three width columns: 9, 10 and 13.5 pt at 96 dpi.
const SIZES: [f32; 3] = [12.0, 13.0, 18.0];

/// One row of the fixture: a weight, Qt's widths at [`SIZES`], the shaped glyphs and the text.
struct Row {
    weight: String,
    widths: [u32; 3],
    glyphs: Vec<ShapedGlyph>,
    text: String,
}

fn rows() -> Vec<Row> {
    let text = include_str!("fixtures/qt-bounding-width.txt");
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.splitn(6, '\t').collect();
            assert_eq!(fields.len(), 6, "{line:?}");
            let width = |field: &str| field.parse::<u32>().expect("a width");
            let glyphs = fields[4]
                .split(' ')
                .map(|glyph| {
                    let parts: Vec<i32> = glyph
                        .split(',')
                        .map(|part| part.parse().expect("a number"))
                        .collect();
                    assert_eq!(parts.len(), 3, "{glyph:?}");
                    ShapedGlyph {
                        glyph_id: u16::try_from(parts[0]).expect("a glyph id"),
                        x_advance: parts[1],
                        x_offset: parts[2],
                    }
                })
                .collect();
            Row {
                weight: fields[0].to_owned(),
                widths: [width(fields[1]), width(fields[2]), width(fields[3])],
                glyphs,
                text: fields[5].to_owned(),
            }
        })
        .collect()
}

/// The system's Noto Sans of `weight` (`"regular"` or `"bold"`), where it is the measured
/// face: static Noto Sans Regular or Bold, without variation axes, of the weight asked.
fn noto_sans(weight: &str) -> Option<SystemFace> {
    let (asked, style) = match weight {
        "regular" => (400, "Regular"),
        "bold" => (700, "Bold"),
        other => panic!("a weight the fixture does not use: {other}"),
    };
    let Some(system) = system_face("Noto Sans", asked, FontStyle::Normal) else {
        println!("skipped: no Noto Sans");
        return None;
    };
    let face = ttf_parser::Face::parse(&system.data, system.index).expect("the system face");
    let named = |id| {
        face.names()
            .into_iter()
            .find(|name| name.name_id == id && name.is_unicode())
            .and_then(|name| name.to_string())
    };
    let family = named(ttf_parser::name_id::FAMILY);
    let subfamily = named(ttf_parser::name_id::SUBFAMILY);
    let measured = family.as_deref() == Some("Noto Sans")
        && subfamily.as_deref() == Some(style)
        && !face.is_variable()
        && system.weight == asked;
    if measured {
        Some(system)
    } else {
        println!(
            "skipped: the system face for {weight} is {family:?} {subfamily:?} (weight {}, variable {}), not static Noto Sans {style}",
            system.weight,
            face.is_variable()
        );
        None
    }
}

/// K250's six texts at 10 pt (13 px) in Noto Sans Regular: 8, 29, 62, 156, 30 and 24 px, as
/// Qt measured them, both in the fixture and from the face.
#[test]
fn kde_s_six_texts_are_as_wide_as_qt_measures_them() {
    let six = [
        ("H", 8),
        ("Echo", 29),
        ("Wide item", 62),
        ("A longer item, number 12", 156),
        ("Wolf", 30),
        ("jiffy", 24),
    ];
    let rows = rows();
    let face = noto_sans("regular");
    for (text, qt) in six {
        let row = rows
            .iter()
            .find(|row| row.weight == "regular" && row.text == text)
            .expect("the text's row");
        assert_eq!(row.widths[1], qt, "{text:?} in the fixture");
        if let Some(face) = &face {
            let width = qt_bounding_width(&face.data, face.index, &[], 13.0, row.glyphs.clone());
            assert_eq!(width, Some(qt), "{text:?}");
        }
    }
}

/// Every row of the fixture at each of its three sizes, as Qt measured it.
#[test]
fn every_measured_string_is_as_wide_as_qt_measures_it() {
    let rows = rows();
    assert_eq!(rows.len(), 2396);
    for weight in ["regular", "bold"] {
        let Some(face) = noto_sans(weight) else {
            continue;
        };
        let mut misses = Vec::new();
        let mut count = 0;
        for row in rows.iter().filter(|row| row.weight == weight) {
            for (size, qt) in SIZES.iter().zip(row.widths) {
                count += 1;
                let width =
                    qt_bounding_width(&face.data, face.index, &[], *size, row.glyphs.clone());
                if width != Some(qt) {
                    misses.push(format!("{:?} at {size} px: {width:?}, Qt {qt}", row.text));
                }
            }
        }
        assert_eq!(count, 3594, "{weight}");
        assert!(
            misses.is_empty(),
            "{weight}: {} of {count}: {misses:#?}",
            misses.len()
        );
        println!("{weight}: {count} of {count} as Qt");
    }
}
