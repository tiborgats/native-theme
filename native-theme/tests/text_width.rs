//! The replays of K251's measurement: `fonts::qt_bounding_width` against the widths Qt 6.12.1
//! gave
//! - 1198 strings in Noto Sans Regular and Bold at 12, 13 and 18 px at scale 1
//!   (`tests/fixtures/qt-bounding-width.txt`), in the system's face where it is the measured
//!   release (the fixture's header names each face's `head` revision and checksum), and
//!   otherwise skipped with a line that starts [`SKIPPED`];
//! - 1960 strings in the repository's Fira Mono Medium, many of composite glyphs and combining
//!   marks, at 11, 13 and 18 px at scales 1, 1.25 and 2
//!   (`tests/fixtures/qt-bounding-width-fira.txt`), which need no system font.
//!
//! The glyphs and their advances are Qt's shaper's, kept in the fixtures, so no shaper runs
//! here.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use native_theme::FontStyle;
use native_theme::fonts::{ShapedGlyph, SystemFace, qt_bounding_width, system_face};

/// The start of the line a Noto Sans replay prints where it skips, which
/// `scripts/check_release.sh` fails on.
const SKIPPED: &str = "K251 replay skipped:";

/// The pixel sizes of the Noto Sans fixture's three width columns: 9, 10 and 13.5 pt at 96 dpi.
const NOTO_SIZES: [f32; 3] = [12.0, 13.0, 18.0];

/// The scales and pixel sizes of the Fira Mono fixture's nine width columns, in their order.
const FIRA_COLUMNS: [(f32, f32); 9] = [
    (1.0, 11.0),
    (1.0, 13.0),
    (1.0, 18.0),
    (1.25, 11.0),
    (1.25, 13.0),
    (1.25, 18.0),
    (2.0, 11.0),
    (2.0, 13.0),
    (2.0, 18.0),
];

/// One row of a fixture: its first fields, Qt's widths at its columns, the shaped glyphs and
/// the text.
struct Row {
    fields: Vec<String>,
    widths: Vec<u32>,
    glyphs: Vec<ShapedGlyph>,
    text: String,
}

/// The rows of `fixture` whose lines hold `labels` fields, then `widths` widths, the glyphs and
/// the text.
fn rows(fixture: &str, labels: usize, widths: usize) -> Vec<Row> {
    fixture
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.splitn(labels + widths + 2, '\t').collect();
            assert_eq!(fields.len(), labels + widths + 2, "{line:?}");
            let glyphs = fields[labels + widths]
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
                fields: fields[..labels].iter().map(|&f| f.to_owned()).collect(),
                widths: fields[labels..labels + widths]
                    .iter()
                    .map(|field| field.parse().expect("a width"))
                    .collect(),
                glyphs,
                text: fields[labels + widths + 1].to_owned(),
            }
        })
        .collect()
}

const NOTO: &str = include_str!("fixtures/qt-bounding-width.txt");
const FIRA: &str = include_str!("fixtures/qt-bounding-width-fira.txt");

/// The `head` revision and checksum (`fontRevision`, `checkSumAdjustment`) the Noto Sans
/// fixture's header gives the face of `weight`.
fn measured_head(weight: &str) -> (u32, u32) {
    let line = NOTO
        .lines()
        .find(|line| line.starts_with(&format!("# face\t{weight}\t")))
        .expect("the face's line in the header");
    let hex = |name: &str| {
        let field = line
            .split('\t')
            .find_map(|field| field.strip_prefix(name))
            .expect("the field");
        u32::from_str_radix(field.trim_start_matches(" 0x"), 16).expect("a hexadecimal number")
    };
    (hex("fontRevision"), hex("checkSumAdjustment"))
}

/// The system's Noto Sans of `weight` (`"regular"` or `"bold"`), where it is the measured
/// face: of the weight asked, and of the `head` revision and checksum the fixture records.
fn noto_sans(weight: &str) -> Option<SystemFace> {
    let asked = match weight {
        "regular" => 400,
        "bold" => 700,
        other => panic!("a weight the fixture does not use: {other}"),
    };
    let Some(system) = system_face("Noto Sans", asked, FontStyle::Normal) else {
        println!("{SKIPPED} no Noto Sans");
        return None;
    };
    let face = ttf_parser::Face::parse(&system.data, system.index).expect("the system face");
    let head = face
        .raw_face()
        .table(ttf_parser::Tag::from_bytes(b"head"))
        .expect("a head table");
    let number = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().expect("4 bytes"));
    let found = (number(4), number(8));
    let measured = measured_head(weight);
    if found == measured && system.weight == asked {
        Some(system)
    } else {
        println!(
            "{SKIPPED} the system's Noto Sans for {weight} (weight {}) has fontRevision \
             {:#010x} and checkSumAdjustment {:#010x}, not the measured {:#010x} and {:#010x}",
            system.weight, found.0, found.1, measured.0, measured.1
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
    let rows = rows(NOTO, 1, 3);
    let face = noto_sans("regular");
    for (text, qt) in six {
        let row = rows
            .iter()
            .find(|row| row.fields[0] == "regular" && row.text == text)
            .expect("the text's row");
        assert_eq!(row.widths[1], qt, "{text:?} in the fixture");
        if let Some(face) = &face {
            let width = qt_bounding_width(&face.data, face.index, 13.0, 1.0, row.glyphs.clone());
            assert_eq!(width, Some(qt), "{text:?}");
        }
    }
}

/// Every row of the Noto Sans fixture at each of its three sizes, as Qt measured it.
#[test]
fn every_measured_noto_sans_string_is_as_wide_as_qt_measures_it() {
    let rows = rows(NOTO, 1, 3);
    assert_eq!(rows.len(), 2396);
    for weight in ["regular", "bold"] {
        let Some(face) = noto_sans(weight) else {
            continue;
        };
        let mut misses = Vec::new();
        let mut count = 0;
        for row in rows.iter().filter(|row| row.fields[0] == weight) {
            for (size, &qt) in NOTO_SIZES.iter().zip(&row.widths) {
                count += 1;
                let width =
                    qt_bounding_width(&face.data, face.index, *size, 1.0, row.glyphs.clone());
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
        println!("K251 replay: Noto Sans {weight}: {count} of {count} as Qt");
    }
}

/// Every row of the Fira Mono fixture at each of its three scales and three sizes, as Qt
/// measured it: its composites put together as FreeType does at each scale, its combining
/// marks taking no room.
#[test]
fn every_measured_fira_mono_string_is_as_wide_as_qt_measures_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
    let face = std::fs::read(path).expect("the fixture face");
    let rows = rows(FIRA, 0, FIRA_COLUMNS.len());
    assert_eq!(rows.len(), 1960);
    let mut misses = Vec::new();
    let mut count = 0;
    for row in &rows {
        for (&(scale, size), &qt) in FIRA_COLUMNS.iter().zip(&row.widths) {
            count += 1;
            let width = qt_bounding_width(&face, 0, size, scale, row.glyphs.clone());
            if width != Some(qt) {
                misses.push(format!(
                    "{:?} at {size} px, scale {scale}: {width:?}, Qt {qt}",
                    row.text
                ));
            }
        }
    }
    assert_eq!(count, 17_640);
    assert!(
        misses.is_empty(),
        "{} of {count}: {misses:#?}",
        misses.len()
    );
}
