//! The replays of K251's measurement: `fonts::qt_bounding_width` against the widths Qt 6.12.1
//! gave
//! - 1198 strings in Noto Sans Regular and Bold at 12, 13 and 18 px at scale 1
//!   (`tests/fixtures/qt-bounding-width.txt`), in the system's face where it is the measured
//!   release (the fixture's header names each face's `head` revision and checksum), and
//!   otherwise skipped with a line that starts [`SKIPPED`];
//! - 2778 strings in the repository's Fira Mono Medium, many of composite glyphs and combining
//!   marks, 818 of characters FreeType's auto-hinter does not hint as Latin, at 11, 13 and 18 px
//!   at scales 1, 1.25 and 2 (`tests/fixtures/qt-bounding-width-fira.txt`), which need no
//!   system font;
//! - with `fonts::qt_bounding_width_items`, 53, 51 and 52 texts in Noto Sans Regular, Bold and
//!   Italic, most of several items (Latin, Greek and Cyrillic; a U+200F), at 12, 13 and 18 px at
//!   scales 1 and 1.25 (`tests/fixtures/qt-bounding-width-items.txt`, M45), skipped as the first
//!   where the system's face is not the measured one; and their items, which
//!   `fonts::qt_text_items` gives without a font;
//! - with `fonts::TextWidthFace::at_default_instance`, 5 strings in Adwaita Sans Regular, a face
//!   with variation axes drawn at its default instance, at 12, 13 and 18 px at scales 1 and 1.25,
//!   with their natural widths (`tests/fixtures/qt-width-adwaita.txt`, M45), skipped as the first;
//!
//! and the auto-hinter's filing of each glyph of those faces as FreeType 2.15.0 gives it
//! (`tests/fixtures/autofit-*.txt`): at scale 1 a glyph it does not hint as Latin is refused.
//!
//! The replays of K257's and K258's measurement: `fonts::qt_natural_width` and
//! `fonts::qt_space_advance` against the widths and the space's advances Qt 6.12.1 gave
//! - 1198 strings in Noto Sans Regular and Bold at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt at
//!   scales 1, 1.25 and 2 (`tests/fixtures/qt-natural-width.txt`), in the system's face where
//!   it is the measured release, skipped as K251's otherwise;
//! - 300 of those strings in the repository's Fira Mono Medium at the same sizes and scales
//!   (`tests/fixtures/qt-natural-width-fira.txt`), which need no system font.
//!
//! The replay of K350's measurement (`tests/fixtures/qt-pen-x.txt`): `fonts::qt_advance` against
//! the advances Qt gave four texts in Noto Sans at 7 to 14 pt, in the system's face where it is
//! K251's; `fonts::qt_centred_pen_x`, `fonts::qt_push_button_with_icon_x` and
//! `fonts::qt_tool_button_with_icon_x` against where Qt started the pen and laid the icon in 2720
//! controls at scales 1, 1.25, 1.5 and 2, from Qt's advances and natural widths, which need no
//! font.
//!
//! The replay of probe QU's measurement (`tests/fixtures/qt-mnemonic-line.txt`, kde-more.md K667
//! to K673): `fonts::qt_mnemonic_line` and `fonts::qt_line_ascent` against the lines and the
//! ascents Qt drew in its seven faces, in the system's faces where each is the file QU measured,
//! skipped as K251's otherwise; and the two functions on the repository's Fira Mono with its
//! tables changed (`hhea`'s pair, table tags that do not rise).
//!
//! The glyphs and their advances are Qt's shaper's, kept in the fixtures, so no shaper runs
//! here; K350's "Ok", which no fixture shapes, is laid from the face's own advances.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use native_theme::FontStyle;
use native_theme::fonts::{
    MnemonicLineHost, QtMnemonicLine, ShapedGlyph, SystemFace, TextWidthFace, qt_advance,
    qt_bounding_width, qt_centred_pen_x, qt_font_height, qt_line_ascent, qt_mnemonic_line,
    qt_natural_width, qt_push_button_with_icon_x, qt_space_advance, qt_strip_mnemonics,
    qt_text_end, qt_text_items, qt_tool_button_with_icon_x, system_face,
};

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

/// The `head` revision and checksum (`fontRevision`, `checkSumAdjustment`) the header of
/// `fixture` gives the face of `label`.
fn measured_head(fixture: &str, label: &str) -> (u32, u32) {
    let line = fixture
        .lines()
        .find(|line| line.starts_with(&format!("# face\t{label}\t")))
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
    measured_face(NOTO, weight)
}

/// The system's face of `label` in the header of `fixture` (`"regular"`, `"bold"` and
/// `"italic"` Noto Sans, `"adwaita"` Adwaita Sans Regular), where it is the measured face: of the
/// family, weight and style asked, and of the `head` revision and checksum the fixture records.
fn measured_face(fixture: &str, label: &str) -> Option<SystemFace> {
    let (family, asked, style) = match label {
        "regular" => ("Noto Sans", 400, FontStyle::Normal),
        "bold" => ("Noto Sans", 700, FontStyle::Normal),
        "italic" => ("Noto Sans", 400, FontStyle::Italic),
        "adwaita" => ("Adwaita Sans", 400, FontStyle::Normal),
        other => panic!("a face the fixtures do not use: {other}"),
    };
    let Some(system) = system_face(family, asked, style) else {
        println!("{SKIPPED} no {family}");
        return None;
    };
    let found = head_revision_and_adjustment(&system);
    let measured = measured_head(fixture, label);
    if found == measured && system.weight == asked && system.style == style {
        Some(system)
    } else {
        println!(
            "{SKIPPED} the system's {family} for {label} (weight {}, {:?}) has fontRevision \
             {:#010x} and checkSumAdjustment {:#010x}, not the measured {:#010x} and {:#010x}",
            system.weight, system.style, found.0, found.1, measured.0, measured.1
        );
        None
    }
}

/// A system face's `head` `fontRevision` and `checkSumAdjustment`.
fn head_revision_and_adjustment(system: &SystemFace) -> (u32, u32) {
    let face = ttf_parser::Face::parse(&system.data, system.index).expect("the system face");
    let head = face
        .raw_face()
        .table(ttf_parser::Tag::from_bytes(b"head"))
        .expect("a head table");
    let number = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().expect("4 bytes"));
    (number(4), number(8))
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

/// The cost of one call at a scale of 1, printed: "A longer item, number 12" in the system's
/// Noto Sans Regular at 13 px, 1000 times in a kept [`TextWidthFace`] (the first call, which
/// files the face's glyphs by their characters, apart), and 20 times through
/// `qt_bounding_width`, which reads the face anew each time; then a glyph no character maps,
/// which the closures file, the same ways.
#[test]
fn the_cost_of_a_call_at_scale_one() {
    let Some(face) = noto_sans("regular") else {
        return;
    };
    let rows = rows(NOTO, 1, 3);
    let row = rows
        .iter()
        .find(|row| row.fields[0] == "regular" && row.text == "A longer item, number 12")
        .expect("the text's row");
    let unmapped = unmapped_latin_glyph(
        &face.data,
        face.index,
        include_str!("fixtures/autofit-noto-sans-regular.txt"),
    );
    let alone = qt_bounding_width(&face.data, face.index, 13.0, 1.0, [unmapped]);
    assert!(alone.is_some());
    for (label, glyphs, width) in [
        ("the text", row.glyphs.clone(), Some(156)),
        ("the unmapped glyph", vec![unmapped], alone),
    ] {
        let start = std::time::Instant::now();
        let kept = TextWidthFace::new(&face.data[..], face.index).expect("a face");
        assert_eq!(kept.qt_bounding_width(13.0, 1.0, glyphs.clone()), width);
        let first = start.elapsed();
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            assert_eq!(kept.qt_bounding_width(13.0, 1.0, glyphs.clone()), width);
        }
        let kept_call = start.elapsed() / 1000;
        let start = std::time::Instant::now();
        for _ in 0..20 {
            let anew = qt_bounding_width(&face.data, face.index, 13.0, 1.0, glyphs.clone());
            assert_eq!(anew, width);
        }
        println!(
            "K251 cost of {label}: a kept face's first call {first:?}, then {kept_call:?} a \
             call; qt_bounding_width {:?} a call",
            start.elapsed() / 20
        );
    }
}

/// The first glyph of `face` with an advance that no character of its charmap maps and that
/// the auto-hinter files under a Latin style (`styles`, FreeType's own filing).
fn unmapped_latin_glyph(face: &[u8], index: u32, styles: &str) -> ShapedGlyph {
    let parsed = ttf_parser::Face::parse(face, index).expect("the face");
    let mut mapped = vec![false; usize::from(parsed.number_of_glyphs())];
    for subtable in parsed.tables().cmap.expect("a cmap").subtables {
        subtable.codepoints(|c| {
            if let Some(glyph) = subtable.glyph_index(c) {
                mapped[usize::from(glyph.0)] = true;
            }
        });
    }
    let styles = self::styles(styles);
    (1..parsed.number_of_glyphs())
        .find_map(|glyph_id| {
            let advance = parsed.glyph_hor_advance(ttf_parser::GlyphId(glyph_id))?;
            (advance != 0
                && !mapped[usize::from(glyph_id)]
                && hinted_as_latin(styles[usize::from(glyph_id)]))
            .then_some(ShapedGlyph {
                glyph_id,
                x_advance: i32::from(advance),
                x_offset: 0,
            })
        })
        .expect("a glyph no character maps")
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
        let kept = TextWidthFace::new(&face.data[..], face.index).expect("a face");
        let mut misses = Vec::new();
        let mut count = 0;
        for row in rows.iter().filter(|row| row.fields[0] == weight) {
            for (size, &qt) in NOTO_SIZES.iter().zip(&row.widths) {
                count += 1;
                let width = kept.qt_bounding_width(*size, 1.0, row.glyphs.clone());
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

const ITEMS: &str = include_str!("fixtures/qt-bounding-width-items.txt");

/// The scales the items fixture was measured at, each giving three widths.
const ITEMS_SCALES: [f32; 2] = [1.0, 1.25];

/// Every row of the items fixture at each of its three sizes and two scales, as Qt measured it,
/// its glyphs split into Qt's items (M45, K323): its strings of one face, "Echo Ελλάδα" 77
/// at 13 px and 67 in Italic at 12 px among them, and texts of Latin, Greek and Cyrillic and with
/// a U+200F; the same glyphs as one item miss where Qt split the text.
#[test]
fn every_measured_text_of_several_items_is_as_wide_as_qt_measures_it() {
    let rows = rows(ITEMS, 2, 6);
    assert_eq!(rows.len(), 156);
    for label in ["regular", "bold", "italic"] {
        let Some(face) = measured_face(ITEMS, label) else {
            continue;
        };
        let kept = TextWidthFace::new(&face.data[..], face.index).expect("a face");
        let (mut misses, mut count, mut one_item_misses) = (Vec::new(), 0, 0);
        for row in rows.iter().filter(|row| row.fields[0] == label) {
            let counts: Vec<usize> = row.fields[1]
                .split(',')
                .map(|count| count.parse().expect("a glyph count"))
                .collect();
            assert_eq!(
                counts.iter().sum::<usize>(),
                row.glyphs.len(),
                "{:?}",
                row.text
            );
            let mut rest = &row.glyphs[..];
            let items: Vec<&[ShapedGlyph]> = counts
                .iter()
                .map(|&count| {
                    let (item, after) = rest.split_at(count);
                    rest = after;
                    item
                })
                .collect();
            for (column, (scale, size)) in ITEMS_SCALES
                .iter()
                .flat_map(|scale| NOTO_SIZES.iter().map(move |size| (*scale, *size)))
                .enumerate()
            {
                count += 1;
                let qt = row.widths[column];
                let width = kept.qt_bounding_width_items(
                    size,
                    scale,
                    items.iter().map(|item| item.iter().copied()),
                );
                if width != Some(qt) {
                    misses.push(format!(
                        "{:?} at {size} px, scale {scale}: {width:?}, Qt {qt}",
                        row.text
                    ));
                }
                let whole = kept.qt_bounding_width(size, scale, row.glyphs.clone());
                if counts.len() == 1 {
                    assert_eq!(whole, width, "{:?} of one item", row.text);
                } else if whole != Some(qt) {
                    one_item_misses += 1;
                }
            }
        }
        assert!(
            misses.is_empty(),
            "{label}: {} of {count}: {misses:#?}",
            misses.len()
        );
        assert!(one_item_misses > 0, "{label}");
        println!(
            "M45 replay: Noto Sans {label}: {count} of {count} as Qt; as one item, \
             {one_item_misses} missed"
        );
    }
}

/// `fonts::qt_text_items` splits every text of the items fixture as Qt split it, without a font:
/// as many items as the fixture's counts, and, where each character is one glyph (a mark Qt
/// composed with its letter is not), each item as many characters as its glyphs.
#[test]
fn every_measured_text_is_split_into_qt_s_items() {
    let rows = rows(ITEMS, 2, 6);
    let mut glyph_for_glyph = 0;
    for row in &rows {
        let counts: Vec<usize> = row.fields[1]
            .split(',')
            .map(|count| count.parse().expect("a glyph count"))
            .collect();
        let items = qt_text_items(&row.text).expect(&row.text);
        assert_eq!(items.len(), counts.len(), "{:?}", row.text);
        if row.text.chars().count() == row.glyphs.len() {
            glyph_for_glyph += 1;
            let chars: Vec<usize> = items
                .iter()
                .map(|item| row.text[item.clone()].chars().count())
                .collect();
            assert_eq!(chars, counts, "{:?}", row.text);
        }
    }
    assert_eq!(rows.len(), 156);
    assert_eq!(glyph_for_glyph, 148);
}

/// A bidi control in a text (M45, K323): "a", U+200F, "b" in Noto Sans Regular is 13, 14 and
/// 20 px wide at 12, 13 and 18 px, at scales 1 and 1.25, as Qt measured it: Qt lays U+200F out as
/// an item of its own, the space glyph at no advance, and "b" in a third, each item boxed from its
/// own start, which `fonts::qt_bounding_width_items` gives and one item does not. Its natural
/// width, 15, 16 and 22 as Qt measured it (K323's `out_a2a6_m45_x1.txt` and `_x1.25.txt`), is
/// `fonts::qt_natural_width`'s of the same glyphs, the control's adding no advance.
#[test]
fn a_right_to_left_mark_is_an_item_of_its_own() {
    let rows = rows(ITEMS, 2, 6);
    let marked = rows
        .iter()
        .find(|row| row.fields[0] == "regular" && row.text == "a\u{200f}b")
        .expect("the text's row");
    assert_eq!(marked.fields[1], "1,1,1");
    assert_eq!(marked.widths, [13, 14, 20, 13, 14, 20]);
    let Some(face) = measured_face(ITEMS, "regular") else {
        return;
    };
    let kept = TextWidthFace::new(&face.data[..], face.index).expect("a face");
    let items: Vec<[ShapedGlyph; 1]> = marked.glyphs.iter().map(|glyph| [*glyph]).collect();
    for scale in ITEMS_SCALES {
        for ((&size, &qt), natural) in NOTO_SIZES.iter().zip(&marked.widths).zip([15, 16, 22]) {
            assert_eq!(
                kept.qt_bounding_width_items(size, scale, items.clone()),
                Some(qt),
                "{size} px, scale {scale}"
            );
            assert_ne!(
                kept.qt_bounding_width(size, scale, marked.glyphs.clone()),
                Some(qt),
                "{size} px, scale {scale}, one item"
            );
            assert_eq!(
                kept.qt_natural_width(size, scale, marked.glyphs.clone(), Some('b')),
                Some(natural),
                "{size} px, scale {scale}"
            );
        }
    }
}

const ADWAITA: &str = include_str!("fixtures/qt-width-adwaita.txt");

/// The scales the Adwaita Sans fixture was measured at, each giving its six widths.
const ADWAITA_SCALES: [f32; 2] = [1.0, 1.25];

/// K323's 15 figures in Adwaita Sans Regular, a face with variation axes (`fvar`) drawn at its
/// default instance (M45, K323): its five strings at 12, 13 and 18 px, each at scales 1 and 1.25,
/// both widths as Qt measured them (`tests/fixtures/qt-width-adwaita.txt`), in a face read by
/// `TextWidthFace::at_default_instance` for its own weight, width and slant; `TextWidthFace::new`
/// refuses the face, and `at_default_instance` any other weight, width or slant. The face's axes
/// are the fixture header's (`opsz`, `wght`), the axes `at_default_instance` takes. Skipped as
/// K251's replay where the system's face is not the measured one.
#[test]
fn adwaita_sans_at_its_default_instance_is_as_wide_as_qt_measures_it() {
    let rows = rows(ADWAITA, 1, 6);
    assert_eq!(rows.len(), 5);
    let Some(face) = measured_face(ADWAITA, "adwaita") else {
        return;
    };
    let data = &face.data[..];
    let parsed = ttf_parser::Face::parse(data, face.index).expect("the face");
    let axes: Vec<String> = parsed
        .variation_axes()
        .into_iter()
        .map(|axis| {
            format!(
                "{}\t{}\t{}\t{}",
                axis.tag, axis.min_value, axis.def_value, axis.max_value
            )
        })
        .collect();
    let header: Vec<&str> = ADWAITA
        .lines()
        .filter_map(|line| line.strip_prefix("# axis\t"))
        .collect();
    assert_eq!(axes, header, "the face's axes against the fixture's header");
    assert!(TextWidthFace::new(data, face.index).is_none());
    for (weight, width, style) in [
        (700, 5, FontStyle::Normal),
        (400, 4, FontStyle::Normal),
        (400, 5, FontStyle::Italic),
        (400, 5, FontStyle::Oblique),
    ] {
        assert!(
            TextWidthFace::at_default_instance(data, face.index, weight, width, style).is_none(),
            "{weight} {width} {style:?}"
        );
    }
    let kept = TextWidthFace::at_default_instance(data, face.index, 400, 5, FontStyle::Normal)
        .expect("the default instance");
    let (mut count, mut misses) = (0, Vec::new());
    for row in &rows {
        // the shaper made one glyph of "o" and U+0301, a cluster that starts with "o"
        let end = qt_text_end(row.text.trim_end_matches('\u{301}'));
        for scale in ADWAITA_SCALES {
            for (column, &size) in NOTO_SIZES.iter().enumerate() {
                count += 1;
                let widths = (
                    kept.qt_bounding_width(size, scale, row.glyphs.clone()),
                    kept.qt_natural_width(size, scale, row.glyphs.clone(), end),
                );
                let qt = (Some(row.widths[column]), Some(row.widths[column + 3]));
                if widths != qt {
                    misses.push(format!(
                        "{:?} at {size} px, scale {scale}: {widths:?}, Qt {qt:?}",
                        row.text
                    ));
                }
            }
        }
    }
    assert!(
        misses.is_empty(),
        "{} of {count}: {misses:#?}",
        misses.len()
    );
    assert_eq!(count, 30);
    println!("K323 replay: Adwaita Sans at its default instance: {count} of {count} as Qt");
}

/// Every row of the Fira Mono fixture at each of its three scales and three sizes, as Qt
/// measured it: its composites put together as FreeType does at each scale, its combining
/// marks taking no room; at a scale of 1, a row holding a glyph FreeType's auto-hinter does not
/// hint as Latin (`tests/fixtures/autofit-fira-mono.txt`) refused.
#[test]
fn every_measured_fira_mono_string_is_as_wide_as_qt_measures_it() {
    let face = fira_mono();
    let styles = styles(FIRA_STYLES);
    let rows = rows(FIRA, 0, FIRA_COLUMNS.len());
    assert_eq!(rows.len(), 2778);
    let kept = TextWidthFace::new(&face[..], 0).expect("the face");
    let mut misses = Vec::new();
    let (mut count, mut refused) = (0, 0);
    for row in &rows {
        let not_latin = row.glyphs.iter().any(|glyph| {
            glyph.x_advance != 0 && !hinted_as_latin(styles[usize::from(glyph.glyph_id)])
        });
        for (&(scale, size), &qt) in FIRA_COLUMNS.iter().zip(&row.widths) {
            count += 1;
            #[allow(clippy::float_cmp, reason = "the fixture's scales are exact")]
            let expected = if not_latin && scale == 1.0 {
                refused += 1;
                None
            } else {
                Some(qt)
            };
            let width = kept.qt_bounding_width(size, scale, row.glyphs.clone());
            if width != expected {
                misses.push(format!(
                    "{:?} at {size} px, scale {scale}: {width:?}, expected {expected:?}, Qt {qt}",
                    row.text
                ));
            }
        }
    }
    assert_eq!((count, refused), (25_002, 2_337));
    assert!(
        misses.is_empty(),
        "{} of {count}: {misses:#?}",
        misses.len()
    );
    println!(
        "K251 replay: Fira Mono: {} of {count} as Qt, {refused} refused at scale 1",
        count - refused
    );
}

/// Fira Mono's glyphs whose box Qt gives otherwise than the rule at a scale of 1
/// (`tests/fixtures/qt-boxed-otherwise-fira.txt`: 49 simple glyphs and a composite at 11 px, 13
/// at 13 px, 13 at 18 px), each alone at its size: refused.
#[test]
fn fira_mono_glyphs_qt_boxes_otherwise_at_scale_one_are_refused() {
    let face = fira_mono();
    let parsed = ttf_parser::Face::parse(&face, 0).expect("the face");
    let mut counts = Vec::new();
    for line in include_str!("fixtures/qt-boxed-otherwise-fira.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let (size, ids) = line.split_once('\t').expect("two fields");
        let size: f32 = size.parse().expect("a size");
        let ids: Vec<u16> = ids
            .split(' ')
            .map(|id| id.parse().expect("a glyph id"))
            .collect();
        for &glyph_id in &ids {
            let advance = parsed
                .glyph_hor_advance(ttf_parser::GlyphId(glyph_id))
                .expect("an advance");
            let glyph = ShapedGlyph {
                glyph_id,
                x_advance: i32::from(advance),
                x_offset: 0,
            };
            let width = qt_bounding_width(&face, 0, size, 1.0, [glyph]);
            assert_eq!(width, None, "glyph {glyph_id} at {size} px");
        }
        counts.push(ids.len());
    }
    assert_eq!(counts, [50, 13, 13]);
}

/// The repository's Fira Mono Medium.
fn fira_mono() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
    std::fs::read(path).expect("the fixture face")
}

const FIRA_STYLES: &str = include_str!("fixtures/autofit-fira-mono.txt");

/// The first style of the auto-hinter not hinted as Latin, and the one of no script (the style
/// fixtures' header).
const NOT_LATIN_FROM: u16 = 82;
const DUMMY_STYLE: u16 = 66;

/// Whether the auto-hinter hints `style` as Latin.
fn hinted_as_latin(style: u16) -> bool {
    style < NOT_LATIN_FROM && style != DUMMY_STYLE
}

/// Each glyph's style in a fixture of the auto-hinter's styles, by glyph id.
fn styles(fixture: &str) -> Vec<u16> {
    fixture
        .lines()
        .filter(|line| !line.starts_with('#'))
        .enumerate()
        .map(|(id, line)| {
            let (glyph, style) = line.split_once('\t').expect("two fields");
            assert_eq!(glyph.parse::<usize>().expect("a glyph id"), id, "{line:?}");
            style.parse().expect("a style")
        })
        .collect()
}

/// At a scale of 1, each glyph of `face` with an advance alone at `size` px: a width where
/// FreeType's auto-hinter files it under a style it hints as Latin (`styles`, FreeType's own
/// filing), `None` where it does not. The counts of the glyphs of each kind.
fn refuses_what_the_auto_hinter_hints_otherwise(
    face: &[u8],
    index: u32,
    size: f32,
    styles: &[u16],
) -> (usize, usize) {
    let parsed = ttf_parser::Face::parse(face, index).expect("the face");
    assert_eq!(usize::from(parsed.number_of_glyphs()), styles.len());
    let kept = TextWidthFace::new(face, index).expect("the face");
    let (mut latin, mut other, mut misses) = (0, 0, Vec::new());
    for (id, &style) in styles.iter().enumerate().skip(1) {
        let glyph_id = u16::try_from(id).expect("a glyph id");
        let advance = parsed
            .glyph_hor_advance(ttf_parser::GlyphId(glyph_id))
            .expect("an advance");
        if advance == 0 {
            continue;
        }
        let glyph = ShapedGlyph {
            glyph_id,
            x_advance: i32::from(advance),
            x_offset: 0,
        };
        let hinted_as_latin = hinted_as_latin(style);
        if hinted_as_latin {
            latin += 1;
        } else {
            other += 1;
        }
        let width = kept.qt_bounding_width(size, 1.0, [glyph]);
        if width.is_some() != hinted_as_latin {
            misses.push(format!("glyph {id}, style {style}: {width:?}"));
        }
    }
    assert!(
        misses.is_empty(),
        "{} of {}: {misses:#?}",
        misses.len(),
        latin + other
    );
    (latin, other)
}

/// Fira Mono's glyphs at a scale of 1 as FreeType 2.15.0's auto-hinter files them
/// (`tests/fixtures/autofit-fira-mono.txt`): those of a Latin style measured, the others
/// (arrows, box drawing, `≥`, glyphs no character and no substitution reaches) `None`.
#[test]
fn fira_mono_glyphs_the_auto_hinter_hints_otherwise_are_refused_at_scale_one() {
    let face = fira_mono();
    let styles = styles(FIRA_STYLES);
    let counts = refuses_what_the_auto_hinter_hints_otherwise(&face, 0, 11.0, &styles);
    assert_eq!(counts, (1169, 288));
}

/// Noto Sans Regular's and Bold's glyphs at a scale of 1 as FreeType 2.15.0's auto-hinter files
/// them (`tests/fixtures/autofit-noto-sans-*.txt`), in the system's face where it is the
/// measured release.
#[test]
fn noto_sans_glyphs_the_auto_hinter_hints_otherwise_are_refused_at_scale_one() {
    for (weight, fixture) in [
        (
            "regular",
            include_str!("fixtures/autofit-noto-sans-regular.txt"),
        ),
        ("bold", include_str!("fixtures/autofit-noto-sans-bold.txt")),
    ] {
        let Some(face) = noto_sans(weight) else {
            continue;
        };
        let styles = styles(fixture);
        let (latin, other) =
            refuses_what_the_auto_hinter_hints_otherwise(&face.data, face.index, 13.0, &styles);
        println!("Noto Sans {weight}: {latin} glyphs hinted as Latin, {other} refused");
    }
}

const NATURAL: &str = include_str!("fixtures/qt-natural-width.txt");
const NATURAL_FIRA: &str = include_str!("fixtures/qt-natural-width-fira.txt");

/// The sizes of the natural-width fixtures' nine width columns, in points at 96 dpi.
const NATURAL_POINTS: [f32; 9] = [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0];

/// The scales the natural-width fixtures were measured at, each giving their widths.
const NATURAL_SCALES: [f32; 3] = [1.0, 1.25, 2.0];

/// The pixel size of `points` at 96 dpi, as a connector hands it over.
fn pixels(points: f32) -> f32 {
    points * 96.0 / 72.0
}

/// The fields after `# <kind>\t<face>\t` of a natural-width fixture's header line.
fn header<'a>(fixture: &'a str, kind: &str, face: &str) -> Vec<&'a str> {
    fixture
        .lines()
        .find_map(|line| line.strip_prefix(&format!("# {kind}\t{face}\t")))
        .expect("the header line")
        .split('\t')
        .collect()
}

/// The space's glyph and Qt's advance of it at the nine sizes, from a natural-width fixture.
fn space(fixture: &str, face: &str) -> (u16, Vec<u32>) {
    let fields = header(fixture, "space", face);
    let glyph = fields[0]
        .strip_prefix("glyph ")
        .expect("the glyph")
        .parse()
        .expect("a glyph id");
    let advances = fields[1]
        .split(' ')
        .map(|advance| advance.parse().expect("an advance"))
        .collect();
    (glyph, advances)
}

/// Every row of a natural-width fixture of `face` at each size and scale: the text's width as
/// Qt measured it, but `None` at a scale of 1 where the text's last glyph has an outline
/// FreeType's auto-hinter does not hint as Latin (`styles`), whose overhang that would move.
/// The counts of the widths compared and refused.
fn replay_natural(
    face: &[u8],
    index: u32,
    rows: &[&Row],
    styles: Option<&[u16]>,
) -> (usize, usize) {
    let parsed = ttf_parser::Face::parse(face, index).expect("the face");
    let kept = TextWidthFace::new(face, index).expect("a face");
    let (mut count, mut refused, mut misses) = (0, 0, Vec::new());
    for row in rows {
        let last = row.glyphs.last().expect("a glyph");
        let not_latin = styles.is_some_and(|styles| {
            parsed
                .glyph_bounding_box(ttf_parser::GlyphId(last.glyph_id))
                .is_some()
                && !hinted_as_latin(styles[usize::from(last.glyph_id)])
        });
        let end = qt_text_end(&qt_strip_mnemonics(&row.text));
        for scale in NATURAL_SCALES {
            for (&points, &qt) in NATURAL_POINTS.iter().zip(&row.widths) {
                count += 1;
                #[allow(clippy::float_cmp, reason = "the fixture's scales are exact")]
                let expected = if not_latin && scale == 1.0 {
                    refused += 1;
                    None
                } else {
                    Some(qt)
                };
                let width = kept.qt_natural_width(pixels(points), scale, row.glyphs.clone(), end);
                if width != expected {
                    misses.push(format!(
                        "{:?} at {points} pt, scale {scale}: {width:?}, expected {expected:?}",
                        row.text
                    ));
                }
            }
        }
    }
    assert!(
        misses.is_empty(),
        "{} of {count}: {misses:#?}",
        misses.len()
    );
    (count, refused)
}

/// Every row of the Noto Sans natural-width fixture at each of its nine sizes and three scales,
/// as Qt measured it (K257).
#[test]
fn every_measured_noto_sans_natural_width_is_qt_s() {
    for weight in ["regular", "bold"] {
        assert_eq!(
            header(NATURAL, "face", weight),
            header(NOTO, "face", weight),
            "the face K251 measured"
        );
    }
    let rows = rows(NATURAL, 1, NATURAL_POINTS.len());
    assert_eq!(rows.len(), 2396);
    for (weight, styles) in [
        (
            "regular",
            include_str!("fixtures/autofit-noto-sans-regular.txt"),
        ),
        ("bold", include_str!("fixtures/autofit-noto-sans-bold.txt")),
    ] {
        let Some(face) = noto_sans(weight) else {
            continue;
        };
        let rows: Vec<&Row> = rows.iter().filter(|row| row.fields[0] == weight).collect();
        let styles = self::styles(styles);
        let (count, refused) = replay_natural(&face.data, face.index, &rows, Some(&styles));
        assert_eq!((count, refused), (32_346, 0), "{weight}");
        println!("K257 replay: Noto Sans {weight}: {count} of {count} as Qt");
    }
}

/// The texts that show nothing, `""` and `"&"`, of each face of a natural-width fixture: Qt
/// measured them 0 wide at every size.
fn nothing_shown_is_zero_wide(fixture: &str, faces: usize) {
    let lines: Vec<Vec<&str>> = fixture
        .lines()
        .filter_map(|line| line.strip_prefix("# text\t"))
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(lines.len(), 2 * faces);
    for line in lines {
        assert!(["''", "'&'"].contains(&line[1]), "{line:?}");
        assert_eq!(line[2], "0 0 0 0 0 0 0 0 0", "{line:?}");
    }
}

/// The Noto Sans space's advance at the nine sizes, as Qt gives it (K258: 2, 3, 3, 3, 4, 4, 4,
/// 5 and 5 in Regular), and what a text that shows nothing measures: 0.
#[test]
fn noto_sans_space_advance_is_qt_s() {
    assert_eq!(space(NATURAL, "regular").1, [2, 3, 3, 3, 4, 4, 4, 5, 5]);
    nothing_shown_is_zero_wide(NATURAL, 2);
    for weight in ["regular", "bold"] {
        let Some(face) = noto_sans(weight) else {
            continue;
        };
        let (glyph, advances) = space(NATURAL, weight);
        for (&points, &qt) in NATURAL_POINTS.iter().zip(&advances) {
            let advance = qt_space_advance(&face.data, face.index, pixels(points), glyph);
            assert_eq!(advance, Some(qt), "{weight} at {points} pt");
        }
        for scale in NATURAL_SCALES {
            let width = qt_natural_width(&face.data, face.index, 13.0, scale, [], None);
            assert_eq!(width, Some(0), "{weight}");
        }
    }
}

/// Every row of the Fira Mono natural-width fixture at each of its nine sizes and three scales,
/// as Qt measured it (K257), and its space's advance (K258).
#[test]
fn every_measured_fira_mono_natural_width_is_qt_s() {
    let face = fira_mono();
    let styles = styles(FIRA_STYLES);
    let rows = rows(NATURAL_FIRA, 1, NATURAL_POINTS.len());
    assert_eq!(rows.len(), 300);
    let rows: Vec<&Row> = rows.iter().collect();
    let (count, refused) = replay_natural(&face, 0, &rows, Some(&styles));
    assert_eq!((count, refused), (8_100, 0));
    println!("K257 replay: Fira Mono: {count} of {count} as Qt");

    let (glyph, advances) = space(NATURAL_FIRA, "medium");
    for (&points, &qt) in NATURAL_POINTS.iter().zip(&advances) {
        let advance = qt_space_advance(&face, 0, pixels(points), glyph);
        assert_eq!(advance, Some(qt), "{points} pt");
    }
    nothing_shown_is_zero_wide(NATURAL_FIRA, 1);
    assert_eq!(qt_natural_width(&face, 0, 13.0, 1.0, [], None), Some(0));
}

/// `fonts::qt_advance` on the repository's Fira Mono, which needs no system font: a text that
/// ends in a space takes no overhang (K263), so its natural width as Qt measured it is its
/// advance rounded up to a whole pixel, at each of the nine sizes (56 rows of
/// `tests/fixtures/qt-natural-width-fira.txt`); every one of those advances is 600 units, Fira
/// Mono having no kerning, so the shaper's adjustment is pinned by one made up: "H" at 13 px is
/// 600 × 13 / 1000 = 7.8 px, 499/64 cut, and with the shaper's advance 580 the adjustment −20
/// units is −16.64/64 px, rounded to −17, so 482; `None` for glyph 0, a sum below 0 and a size
/// of no pixel.
#[test]
fn fira_mono_advances_are_the_natural_widths_of_texts_ending_in_a_space() {
    let face = fira_mono();
    let rows = rows(NATURAL_FIRA, 1, NATURAL_POINTS.len());
    let spaced: Vec<&Row> = rows.iter().filter(|row| row.text.ends_with(' ')).collect();
    assert_eq!(spaced.len(), 56);
    let mut count = 0;
    for row in spaced {
        for (&points, &qt) in NATURAL_POINTS.iter().zip(&row.widths) {
            count += 1;
            let advance = qt_advance(&face, 0, pixels(points), row.glyphs.clone());
            assert_eq!(
                advance.map(|advance| advance.div_ceil(64)),
                Some(qt),
                "{:?} at {points} pt",
                row.text
            );
        }
    }
    assert_eq!(count, 504);
    let h = ShapedGlyph {
        glyph_id: 43,
        x_advance: 600,
        x_offset: 0,
    };
    assert_eq!(qt_advance(&face, 0, 13.0, [h]), Some(499));
    let kerned = ShapedGlyph {
        x_advance: 580,
        ..h
    };
    assert_eq!(qt_advance(&face, 0, 13.0, [kerned]), Some(482));
    let unknown = ShapedGlyph { glyph_id: 0, ..h };
    assert_eq!(qt_advance(&face, 0, 13.0, [h, unknown]), None);
    let back = ShapedGlyph {
        x_advance: -5_000,
        ..h
    };
    assert_eq!(qt_advance(&face, 0, 13.0, [h, back]), None);
    assert_eq!(qt_advance(&face, 0, 0.0, [h]), None);
}

/// The mnemonics stripped as Qt shows a label (K257): each `&` dropped and the character after
/// it kept, a final `&` dropped; the measured strings that hold one.
#[test]
fn mnemonics_are_stripped_as_qt_shows_them() {
    for (text, shown) in [
        ("&File", "File"),
        ("E&xit", "Exit"),
        ("Save && Close", "Save & Close"),
        ("Trailing&", "Trailing"),
        ("&&", "&"),
        ("Tab &1", "Tab 1"),
        ("&", ""),
        ("", ""),
        ("Wolf", "Wolf"),
    ] {
        assert_eq!(qt_strip_mnemonics(text), shown, "{text:?}");
    }
    let rows = rows(NATURAL, 1, NATURAL_POINTS.len());
    for (text, glyphs) in [("&File", 4), ("Save && Close", 12), ("&&", 1)] {
        let row = rows
            .iter()
            .find(|row| row.fields[0] == "regular" && row.text == text)
            .expect("the text's row");
        assert_eq!(row.glyphs.len(), glyphs, "{text:?}");
        assert_eq!(qt_strip_mnemonics(text).chars().count(), glyphs, "{text:?}");
    }
}

const PEN: &str = include_str!("fixtures/qt-pen-x.txt");

/// The fields after the kind of each line of the pen fixture of `kind`.
fn pen_lines(kind: &str) -> Vec<Vec<&'static str>> {
    PEN.lines()
        .filter_map(|line| line.strip_prefix(kind)?.strip_prefix('\t'))
        .map(|line| line.split('\t').collect())
        .collect()
}

/// K350's advances (`QFontMetricsF::horizontalAdvance` x 64) of "H", "Ok", "Apply" and "First"
/// in Noto Sans Regular at 7, 9, 10, 10.5, 11, 12, 13.5 and 14 pt, as Qt gave them, and their
/// natural widths as K257's rule gives them, in the system's face where it is K251's. "Ok", which
/// no fixture shapes, is laid from the face's own glyphs and advances, no pair adjusted.
#[test]
fn k350_s_advances_are_qt_s() {
    let texts = pen_lines("advance");
    assert_eq!(texts.len(), 40);
    let nine: Vec<&str> = texts
        .iter()
        .filter(|fields| fields[0] == "Noto Sans" && fields[1] == "9")
        .map(|fields| fields[3])
        .collect();
    assert_eq!(nine, ["569", "1009", "2023", "1557"]);
    let Some(face) = noto_sans("regular") else {
        return;
    };
    let parsed = ttf_parser::Face::parse(&face.data, face.index).expect("the face");
    let kept = TextWidthFace::new(&face.data, face.index).expect("a face");
    let natural = rows(NATURAL, 1, NATURAL_POINTS.len());
    let mut count = 0;
    for fields in texts.iter().filter(|fields| fields[0] == "Noto Sans") {
        let (points, text): (f32, &str) = (fields[1].parse().expect("a size"), fields[2]);
        let (advance, width): (u32, u32) = (
            fields[3].parse().expect("an advance"),
            fields[4].parse().expect("a width"),
        );
        let glyphs: Vec<ShapedGlyph> = natural
            .iter()
            .find(|row| row.fields[0] == "regular" && row.text == text)
            .map_or_else(
                || {
                    text.chars()
                        .map(|c| {
                            let id = parsed.glyph_index(c).expect("a glyph");
                            ShapedGlyph {
                                glyph_id: id.0,
                                x_advance: i32::from(
                                    parsed.glyph_hor_advance(id).expect("an advance"),
                                ),
                                x_offset: 0,
                            }
                        })
                        .collect()
                },
                |row| row.glyphs.clone(),
            );
        let px = pixels(points);
        assert_eq!(
            kept.qt_advance(px, glyphs.clone()),
            Some(advance),
            "{fields:?}"
        );
        assert_eq!(
            qt_advance(&face.data, face.index, px, glyphs.clone()),
            Some(advance),
            "{fields:?}"
        );
        let natural_width = kept.qt_natural_width(px, 1.0, glyphs, qt_text_end(text));
        assert_eq!(natural_width, Some(width), "{fields:?}");
        count += 1;
    }
    assert_eq!(count, 32);
    println!("K350 replay: Noto Sans: {count} of {count} advances as Qt");
}

/// K350's 2720 controls at scales 1, 1.25, 1.5 and 2, from Qt's advances and natural widths: the
/// pen of a centred text (`QLabel`, `QPushButton`, a `QTabBar` tab) and of a `QPushButton` and a
/// `QToolButton` with a 16 px icon 4 from the text, and that icon's first device column,
/// `floor(icon_x × s + 0.5)`. The fixture's ranges are the pens, in whole 1/64 device px, that
/// draw the control's very pixels: at 1 and 2, where the rule's pen falls on such a step, it lies
/// in the range; at 1.25 and 1.5 it falls between two steps and lies in the range or less than one
/// step below it (K350 drew the rule's own pen there: the control's pixels in each case).
#[test]
fn k350_s_pens_and_icons_are_qt_s() {
    let texts: std::collections::HashMap<(&str, &str, &str), (u32, u32)> = pen_lines("advance")
        .into_iter()
        .map(|fields| {
            (
                (fields[0], fields[1], fields[2]),
                (
                    fields[3].parse().expect("an advance"),
                    fields[4].parse().expect("a width"),
                ),
            )
        })
        .collect();
    let cases = pen_lines("case");
    assert_eq!(cases.len(), 2720);
    let number = |field: &str| -> f32 { field.parse().expect("a number") };
    let mut misses = Vec::new();
    for fields in &cases {
        let scale = f64::from(number(fields[0]));
        let (advance, natural) = texts[&(fields[2], fields[3], fields[4])];
        let (box_x, width) = (number(fields[5]), number(fields[6]));
        let (icon_x, pen) = match fields[1] {
            "label" | "push_button" | "tab" => (None, qt_centred_pen_x(box_x, width, advance)),
            "push_button_icon" => {
                let (icon_x, pen) = qt_push_button_with_icon_x(width, 16.0, 4.0, natural, advance);
                (Some(icon_x), pen)
            }
            "tool_button_icon" => {
                let (icon_x, pen) = qt_tool_button_with_icon_x(width, 16.0, 4.0, natural);
                (Some(icon_x), pen)
            }
            other => panic!("a control the fixture does not hold: {other}"),
        };
        let device = scale * f64::from(pen) * 64.0;
        let (first, last) = (f64::from(number(fields[7])), f64::from(number(fields[8])));
        let inside = if matches!(fields[0], "1" | "2") {
            first <= device && device <= last
        } else {
            first - 1.0 < device && device <= last
        };
        if !inside {
            misses.push(format!("{fields:?}: pen {pen}, {device} / 64 device px"));
        }
        if let Some(icon_x) = icon_x {
            let column = format!("{}", (f64::from(icon_x) * scale + 0.5).floor());
            if column != fields[9] {
                misses.push(format!("{fields:?}: icon at {icon_x}, column {column}"));
            }
        }
    }
    assert!(
        misses.is_empty(),
        "{} of {}: {misses:#?}",
        misses.len(),
        cases.len()
    );
    println!(
        "K350 replay: {} of {} pens and icons as Qt",
        cases.len(),
        cases.len()
    );
}

/// The check of a line of probe QU's fixture, shared with `fonts::text_width::mnemonic_line`'s
/// tests.
mod qt_mnemonic_line_replay {
    include!("support/qt_mnemonic_line_replay.rs");
}

/// Probe QU's records (kde-more.md K667 to K673).
const QU: &str = include_str!("fixtures/qt-mnemonic-line.txt");

/// Probe QU's seven faces as the files Qt drew them from (kde-more.md section 41, "Faces
/// measured", probe Q23): the fixture's name, the family, the file's length in bytes, and its
/// `head` table's `fontRevision` and `checkSumAdjustment`.
const QU_FACES: [(&str, &str, usize, u32, u32); 7] = [
    ("noto-sans", "Noto Sans", 621_572, 0x0002_03d7, 0x54de_c665),
    (
        "dejavu-sans",
        "DejaVu Sans",
        759_720,
        0x0002_5eb8,
        0x8133_ec23,
    ),
    (
        "liberation-sans",
        "Liberation Sans",
        410_820,
        0x0002_1999,
        0x20a5_55de,
    ),
    ("hack", "Hack", 309_408, 0x0003_00c5, 0xcd77_e18a),
    ("cantarell", "Cantarell", 167_244, 0x0000_4f9e, 0xd863_0d92),
    (
        "adwaita-sans",
        "Adwaita Sans",
        879_796,
        0x0004_0042,
        0x4cfd_0caf,
    ),
    (
        "liberation-serif",
        "Liberation Serif",
        393_692,
        0x0002_1999,
        0xaa22_7e73,
    ),
];

/// The system's Regular face of `family`, where it is the file QU measured: of the length, the
/// `head` revision and the checksum adjustment `QU_FACES` gives, at index 0: the three together
/// identify the file (the adjustment tracks the file's 32-bit word sum where the tool that wrote
/// the file recomputed it, not every byte).
fn qu_face(family: &str, bytes: usize, revision: u32, checksum: u32) -> Option<SystemFace> {
    let Some(system) = system_face(family, 400, FontStyle::Normal) else {
        println!("{SKIPPED} no {family} for probe QU's lines");
        return None;
    };
    let (found_revision, found_checksum) = head_revision_and_adjustment(&system);
    let found = (
        system.data.len(),
        found_revision,
        found_checksum,
        system.index,
    );
    if found == (bytes, revision, checksum, 0) {
        Some(system)
    } else {
        println!(
            "{SKIPPED} the system's {family} for probe QU's lines is {} bytes, index {}, \
             fontRevision {:#010x} and checkSumAdjustment {:#010x}, not the measured {bytes} \
             bytes, index 0, {revision:#010x} and {checksum:#010x}",
            found.0, found.3, found.1, found.2
        );
        None
    }
}

/// Probe QU's lines (kde-more.md K667 to K671) through `fonts::qt_mnemonic_line` and its faces'
/// ascents (K672) through `fonts::qt_line_ascent`, from the system's faces where each is the file
/// QU measured, skipped as K251's otherwise: every one of a face's 35 sizes has Qt's ascent, and
/// every line of the face (1408 sweep images, and its widget and kern lines) is drawn as QU read
/// it, so the tables the two functions read from the real files give QU's figures.
#[test]
fn qu_s_lines_are_drawn_from_the_system_s_faces() {
    use qt_mnemonic_line_replay::{Drawing, check, kind};
    let records: Vec<Vec<&str>> = QU
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect();
    let mut replayed = 0;
    let mut refused = Vec::new();
    let mut faces = 0;
    for (name, family, bytes, revision, checksum) in QU_FACES {
        let Some(face) = qu_face(family, bytes, revision, checksum) else {
            continue;
        };
        faces += 1;
        let figures: Vec<&Vec<&str>> = records
            .iter()
            .filter(|fields| fields[0] == "figures" && fields[1] == name)
            .collect();
        assert_eq!(figures.len(), 35, "{name}");
        for fields in figures {
            let px: f32 = fields[2].parse().unwrap();
            let ascent: f32 = fields[6].parse().unwrap();
            assert_eq!(
                qt_line_ascent(&face.data, face.index, px),
                Some(ascent / 64.0),
                "{name} at {px} px"
            );
        }
        let mut sweep = 0;
        for fields in records
            .iter()
            .filter(|fields| fields[0] == "line" && fields[3] == name)
        {
            let at = Drawing::of(fields);
            assert_eq!(at.face, name);
            let drawn = qt_mnemonic_line(
                &face.data,
                face.index,
                at.px as f32,
                at.scale,
                at.host,
                at.baseline,
                at.piece,
            )
            .unwrap_or_else(|| panic!("{} at {}: no line", fields[1], at.scale));
            if check(fields, drawn).is_none() {
                refused.push(format!("{} {} at {}", name, fields[1], at.scale));
            }
            sweep += usize::from(kind(fields) == "sweep");
            replayed += 1;
        }
        assert_eq!(sweep, 1408, "{name}");
    }
    if faces == QU_FACES.len() {
        assert_eq!(replayed, 10_160);
        // K670's title, its band starting at its edge on a half (K1027): refused
        assert_eq!(refused, ["liberation-sans widget title V at 1.25"]);
    }
    println!(
        "QU replay: {replayed} lines of {faces} of {} faces drawn as Qt, {} cut refused ({})",
        QU_FACES.len(),
        refused.len(),
        refused.join(", ")
    );
}

/// `fonts::qt_font_height` gives the font heights (`QFontMetrics::height`) kde-more.md K173
/// measured, Noto Sans and Hack at 11, 12, 13, 14, 15, 16, 18, 19 and 21 px, and those K793 read
/// beside the rich-text discs at other sizes (Noto Sans 23, 37, 38 and 43 at 17, 27, 28 and 32 px;
/// Cantarell 13 at 11 px), from the system's faces where each is the file probe QU measured,
/// skipped as K251's otherwise.
#[test]
fn the_font_height_is_qt_s_from_the_system_s_faces() {
    let measured: [(&str, &[(f32, u32)]); 3] = [
        (
            "Noto Sans",
            &[
                (11.0, 15),
                (12.0, 17),
                (13.0, 18),
                (14.0, 19),
                (15.0, 20),
                (16.0, 22),
                (18.0, 24),
                (19.0, 26),
                (21.0, 28),
                (17.0, 23),
                (27.0, 37),
                (28.0, 38),
                (32.0, 43),
            ],
        ),
        (
            "Hack",
            &[
                (11.0, 13),
                (12.0, 14),
                (13.0, 15),
                (14.0, 16),
                (15.0, 18),
                (16.0, 19),
                (18.0, 21),
                (19.0, 22),
                (21.0, 24),
            ],
        ),
        ("Cantarell", &[(11.0, 13)]),
    ];
    let mut checked = 0;
    for (family, sizes) in measured {
        let (_, _, bytes, revision, checksum) = QU_FACES
            .into_iter()
            .find(|entry| entry.1 == family)
            .unwrap();
        let Some(face) = qu_face(family, bytes, revision, checksum) else {
            continue;
        };
        for &(px, height) in sizes {
            assert_eq!(
                qt_font_height(&face.data, face.index, px),
                Some(height),
                "{family} at {px} px"
            );
            checked += 1;
        }
    }
    println!("K173 and K793 font heights: {checked} of 23 checked");
}

/// The offset of the table directory's record of `tag` in `face`.
fn table_record(face: &[u8], tag: &[u8; 4]) -> usize {
    let count = usize::from(u16::from_be_bytes([face[4], face[5]]));
    (0..count)
        .map(|i| 12 + 16 * i)
        .find(|&at| &face[at..at + 4] == tag)
        .expect("the table's record")
}

/// The offset of table `tag` in `face`.
fn table_offset(face: &[u8], tag: &[u8; 4]) -> usize {
    let at = table_record(face, tag) + 8;
    usize::try_from(u32::from_be_bytes(face[at..at + 4].try_into().unwrap())).unwrap()
}

/// Through the public functions, the repository's Fira Mono (OS/2 of 96 bytes, `USE_TYPO_METRICS`
/// set, the typo pair 935 and -265): OS/2's pair is taken over `hhea`'s; with OS/2 cut to 77
/// bytes `hhea`'s is (K175), its ascender 900 and descender -90 here: at 13 px the ascent is 900
/// units cut to 748/64 px, and the descent, 74/64 px, bounds the line's place to 10/64 px below
/// the baseline, 1 pixel otherwise (`ceil(underlinePos)`, 62/64 px; K667). A face whose table
/// records' tags no longer rise, though it parses, is refused by both.
#[test]
fn fira_mono_s_tables_are_read_as_qt_reads_them_through_the_public_functions() {
    let face = fira_mono();
    let line = |face: &[u8]| {
        qt_mnemonic_line(
            face,
            0,
            13.0,
            1.25,
            MnemonicLineHost::Control,
            20.0,
            2.0..9.5,
        )
    };
    let top = |face: &[u8]| line(face).map(|line| line.top);
    assert_eq!(qt_line_ascent(&face, 0, 13.0), Some(777.0 / 64.0));
    assert_eq!(top(&face), Some(1.25 * 21.0));
    let hhea = table_offset(&face, b"hhea");
    let mut changed = face.clone();
    changed[hhea + 4..hhea + 6].copy_from_slice(&900_i16.to_be_bytes());
    changed[hhea + 6..hhea + 8].copy_from_slice(&(-90_i16).to_be_bytes());
    assert_eq!(qt_line_ascent(&changed, 0, 13.0), Some(777.0 / 64.0));
    assert_eq!(line(&changed), line(&face));
    let mut hhea_only = changed.clone();
    let length = table_record(&face, b"OS/2") + 12;
    hhea_only[length..length + 4].copy_from_slice(&77_u32.to_be_bytes());
    assert_eq!(qt_line_ascent(&hhea_only, 0, 13.0), Some(748.0 / 64.0));
    assert_eq!(top(&hhea_only), Some(1.25 * (20.0 + 10.0 / 64.0)));
    let mut unsorted = face.clone();
    unsorted[12..16].copy_from_slice(b"zzzz");
    assert!(ttf_parser::Face::parse(&unsorted, 0).is_ok());
    assert_eq!(qt_line_ascent(&unsorted, 0, 13.0), None);
    assert_eq!(line(&unsorted), None);
}
