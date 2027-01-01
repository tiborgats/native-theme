//! A header's Hebrew title measured in faces this file makes, whatever fonts the system has
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K1280).

use super::table::sections_are_qts;
use super::*;

/// The fixture face Fira Mono Medium of the core (SIL Open Font License 1.1,
/// `native-theme/tests/fixtures/fonts/FiraMono-LICENSE`): 1000 units to an em, every glyph 600
/// wide, no Hebrew letter.
const FIRA_MONO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../native-theme/tests/fixtures/fonts/FiraMono-Medium.ttf"
);

/// The big-endian number `width` bytes long at `at` in `face`.
fn number(face: &[u8], at: usize, width: usize) -> Result<usize, Box<dyn std::error::Error>> {
    let bytes = face
        .get(at..at.checked_add(width).ok_or("past the face")?)
        .ok_or(format!("no {width} bytes at {at}"))?;
    Ok(bytes
        .iter()
        .fold(0, |number, &byte| (number << 8) | usize::from(byte)))
}

/// Where the table `tag` of `face` starts.
fn table_at(face: &[u8], tag: &[u8; 4]) -> Result<usize, Box<dyn std::error::Error>> {
    let record = (0..number(face, 4, 2)?)
        .map(|i| 12 + 16 * i)
        .find(|&record| face.get(record..record + 4) == Some(tag.as_slice()))
        .ok_or(format!("no table {tag:?}"))?;
    number(face, record + 8, 4)
}

/// `face`, a TrueType face, with the Hebrew letters, its glyphs of U+0515 to U+052F moved to
/// U+05D0 to U+05EA in each format 12 subtable of its character map, and 1200 units to an em; an
/// error where a subtable does not map each of the 27 in a group of its own.
fn hebrew(mut face: Vec<u8>) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let cmap = table_at(&face, b"cmap")?;
    let mut subtables = Vec::new();
    for record in 0..number(&face, cmap + 2, 2)? {
        let subtable = cmap + number(&face, cmap + 4 + 8 * record + 4, 4)?;
        // two records may share one subtable
        if number(&face, subtable, 2)? == 12 && !subtables.contains(&subtable) {
            subtables.push(subtable);
        }
    }
    if subtables.is_empty() {
        return Err("no format 12 subtable".into());
    }
    for subtable in subtables {
        let mut moved = 0;
        for group in 0..number(&face, subtable + 12, 4)? {
            let at = subtable + 16 + 12 * group;
            let (start, end) = (number(&face, at, 4)?, number(&face, at + 4, 4)?);
            if start == end && (0x515..=0x52f).contains(&start) {
                let letter = u32::try_from(start + 0xbb)?.to_be_bytes();
                let codes = face.get_mut(at..at + 8).ok_or("the group")?;
                codes.copy_from_slice(&[letter, letter].concat());
                moved += 1;
            }
        }
        if moved != 27 {
            return Err(format!("{moved} letters moved, not 27").into());
        }
    }
    let per_em = table_at(&face, b"head")? + 18;
    face.get_mut(per_em..per_em + 2)
        .ok_or("the units per em")?
        .copy_from_slice(&1200_u16.to_be_bytes());
    Ok(face)
}

/// kde-more.md K1280's rule, a title's glyphs each in the face that draws it, their advances
/// `trunc(advance x px x 64 / units per em)` summed and rounded up to a whole pixel, at the 13 px
/// Qt takes for 10 pt: with Fira Mono as the header's face, a space or a Latin letter is
/// `trunc(600 x 13 x 64 / 1000)` = 499/64, and a Hebrew letter in the fallback face, which has
/// 1200 units to an em, `trunc(600 x 13 x 64 / 1200)` = 416/64. So "שם הקובץ" is
/// `ceil((7 x 416 + 499) / 64)` = 54 over the empty title; measured in the header's face, which
/// has no such letter, it would be 63.
#[test]
fn a_hebrew_title_is_measured_in_its_fallback_face() -> TestResult {
    let header: std::sync::Arc<[u8]> = std::fs::read(FIRA_MONO)?.into();
    let fallback = egui::FontData::from_owned(hebrew(header.to_vec())?);
    let mut base = egui::FontDefinitions::empty();
    let name = "Hebrew test face";
    base.font_data.insert(name.to_owned(), fallback.into());
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        base.families.insert(family, vec![name.to_owned()]);
    }
    let sizes = [
        ("", 0.0),
        ("שם הקובץ", 54.0),
        // 2 x 416
        ("שם", 13.0),
        // 5 x 499 + 4 x 416
        ("File קובץ", 65.0),
    ];
    sections_are_qts(&sizes, [header.clone(), header], Some(base))
}
