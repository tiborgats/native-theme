//! Which glyphs of a face FreeType's auto-hinter hints as Latin (K251): at a device-pixel ratio
//! of 1 Qt loads outlines through the auto-hinter in light mode, which moves no point sideways
//! in a glyph it files under a script of the Latin writing system, and may in any other.
//! Written from FreeType 2.15.0's behaviour (`afglobal.c`
//! `af_face_globals_compute_style_coverage`, `afshaper.c` `af_shaper_get_coverage`,
//! `afstyles.h`, `afscript.h`, `afranges.c`, `aflatin.c` `af_latin_hints_init`, `afcjk.c`
//! `af_cjk_hints_init`, `afindic.c`, `afdummy.c`; `ftobjs.c` `find_unicode_charmap`, `sfobjs.c`
//! `sfnt_find_encoding`, `ttcmap.c` `tt_face_build_cmaps`) with HarfBuzz 15.2.0 in it, as Qt
//! 6.12.1 runs on the measured system; no code taken from either.
//!
//! The auto-hinter files each glyph under one style, a script and a feature, once per face:
//! first, style by style in its order, each glyph the face's Unicode charmap gives a character
//! of the style's script (by the script's character ranges) and no style has yet; between them,
//! each style of a feature (small capitals, superscripts and the like) the glyphs that feature's
//! substitutions output; then, style by style again, the glyphs the closure of the script's
//! substitutions reaches from the glyphs already filed under the style; then the same for the
//! default script, Latin, with the lookups of the `DFLT` script added; and every glyph still
//! without one the fallback style, CJK. A glyph a character files under a script of the Latin
//! writing system is Latin's whatever comes after (each feature's style is of that system too);
//! one a character files under another stays there, or a feature's style takes it first, which
//! is not told apart here (not Latin's). A glyph no character files is Latin's where the bounds
//! of the closures ([`Gsub`]) show that the first style to take it is of the Latin system, and
//! not Latin's otherwise, also where the face's charmap or `GSUB` does not read, and in a face
//! with a `DMAP` table, whose subtables FreeType reads before the charmap's, and where FreeType
//! would drop the charmap subtable chosen here as broken (its checks at `FT_VALIDATE_DEFAULT`)
//! and take another. Not followed: the checks HarfBuzz makes of the `GSUB` table (`sanitize`;
//! a part it would drop or zero that this reads is read). The filing
//! is FreeType's with HarfBuzz present, which it looks for at run time: without it no
//! substitution files a glyph, and the glyphs no character files are CJK's.

use std::sync::OnceLock;

use ttf_parser::{Face, Tag, cmap};

use super::gsub::{Gsub, u16_at, u32_at};

/// A style's script: its OpenType tags, as HarfBuzz gives them for the script (none for the
/// auto-hinter's own scripts), and the feature the style covers, `None` for its default
/// coverage; in the auto-hinter's order (`afstyles.h`, the tags measured from HarfBuzz 15.2.0's
/// `hb_ot_tags_from_script_and_language`: the K251 measurement harness, `coverage.py`).
type Style = (&'static [[u8; 4]], Option<[u8; 4]>);

const CYRL: &[[u8; 4]] = &[*b"cyrl"];
const GREK: &[[u8; 4]] = &[*b"grek"];
const LATN: &[[u8; 4]] = &[*b"latn"];
const SCRIPT_OWN: &[[u8; 4]] = &[];

/// The auto-hinter's 87 styles.
const STYLES: [Style; 87] = [
    (&[*b"adlm"], None),
    (&[*b"arab"], None),
    (&[*b"armn"], None),
    (&[*b"avst"], None),
    (&[*b"bamu"], None),
    (&[*b"bng3", *b"bng2", *b"beng"], None),
    (&[*b"buhd"], None),
    (&[*b"cakm"], None),
    (&[*b"cans"], None),
    (&[*b"cari"], None),
    (&[*b"cher"], None),
    (&[*b"copt"], None),
    (&[*b"cprt"], None),
    (CYRL, Some(*b"c2cp")),
    (CYRL, Some(*b"c2sc")),
    (CYRL, Some(*b"ordn")),
    (CYRL, Some(*b"pcap")),
    (CYRL, Some(*b"sinf")),
    (CYRL, Some(*b"smcp")),
    (CYRL, Some(*b"subs")),
    (CYRL, Some(*b"sups")),
    (CYRL, Some(*b"titl")),
    (CYRL, None),
    (&[*b"dev3", *b"dev2", *b"deva"], None),
    (&[*b"dsrt"], None),
    (&[*b"ethi"], None),
    (&[*b"geor"], None),
    // geok
    (SCRIPT_OWN, None),
    (&[*b"glag"], None),
    (&[*b"goth"], None),
    (GREK, Some(*b"c2cp")),
    (GREK, Some(*b"c2sc")),
    (GREK, Some(*b"ordn")),
    (GREK, Some(*b"pcap")),
    (GREK, Some(*b"sinf")),
    (GREK, Some(*b"smcp")),
    (GREK, Some(*b"subs")),
    (GREK, Some(*b"sups")),
    (GREK, Some(*b"titl")),
    (GREK, None),
    (&[*b"gjr3", *b"gjr2", *b"gujr"], None),
    (&[*b"gur3", *b"gur2", *b"guru"], None),
    (&[*b"hebr"], None),
    (&[*b"kali"], None),
    (&[*b"khmr"], None),
    // khms
    (SCRIPT_OWN, None),
    (&[*b"knd3", *b"knd2", *b"knda"], None),
    (&[*b"lao "], None),
    (LATN, Some(*b"c2cp")),
    (LATN, Some(*b"c2sc")),
    (LATN, Some(*b"ordn")),
    (LATN, Some(*b"pcap")),
    (LATN, Some(*b"sinf")),
    (LATN, Some(*b"smcp")),
    (LATN, Some(*b"subs")),
    (LATN, Some(*b"sups")),
    (LATN, Some(*b"titl")),
    (LATN, None),
    // latb, latp
    (SCRIPT_OWN, None),
    (SCRIPT_OWN, None),
    (&[*b"lisu"], None),
    (&[*b"mlm3", *b"mlm2", *b"mlym"], None),
    (&[*b"medf"], None),
    (&[*b"mong"], None),
    (&[*b"mym2", *b"mymr"], None),
    (&[*b"nko "], None),
    // none
    (SCRIPT_OWN, None),
    (&[*b"olck"], None),
    (&[*b"orkh"], None),
    (&[*b"osge"], None),
    (&[*b"osma"], None),
    (&[*b"rohg"], None),
    (&[*b"saur"], None),
    (&[*b"shaw"], None),
    (&[*b"sinh"], None),
    (&[*b"sund"], None),
    (&[*b"tml3", *b"tml2", *b"taml"], None),
    (&[*b"tavt"], None),
    (&[*b"tel3", *b"tel2", *b"telu"], None),
    (&[*b"tfng"], None),
    (&[*b"thai"], None),
    (&[*b"vai "], None),
    (&[*b"limb"], None),
    (&[*b"ory3", *b"ory2", *b"orya"], None),
    (&[*b"sylo"], None),
    (&[*b"tibt"], None),
    (&[*b"hani"], None),
];

/// The default script's style, Latin's default coverage (`latn_dflt`; FreeType's default script
/// `AF_SCRIPT_DFLT`, `afglobal.h`).
const DEFAULT_STYLE: u8 = 57;
/// The first style not of the Latin writing system: the Indic ones (`limb`, `orya`, `sylo`,
/// `tibt`, hinted as CJK) and the fallback, CJK's `hani`.
const NOT_LATIN_FROM: u8 = 82;
/// The style of no script (`none_dflt`), whose writing system hints in its own way.
const DUMMY_STYLE: u8 = 66;
/// The `DFLT` script tag, added to the default script's tags in its last pass.
const DFLT: [u8; 4] = *b"DFLT";

/// The characters of each style's script, by the first style whose script's ranges hold them:
/// FreeType 2.15.0's `afranges.c` in the style order of `afstyles.h`, each character under the
/// first style whose script lists it (the ranges of the scripts' non-base characters are within
/// them), checked against FreeType 2.15.0 itself, all characters up to U+3FFFF (the K251
/// measurement harness, `coverage.py`). First character, last character, style.
#[rustfmt::skip]
const RANGES: [(u32, u32, u8); 156] = [
    (0x00020, 0x0007F, 57), (0x000A0, 0x000A9, 57), (0x000AA, 0x000AA, 59), (0x000AB, 0x000B1, 57),
    (0x000B2, 0x000B3, 59), (0x000B4, 0x000B8, 57), (0x000B9, 0x000BA, 59), (0x000BB, 0x002AF, 57),
    (0x002B0, 0x002B8, 59), (0x002B9, 0x002DF, 57), (0x002E0, 0x002E4, 59), (0x002E5, 0x0036F, 57),
    (0x00370, 0x003FF, 39), (0x00400, 0x0052F, 22), (0x00530, 0x0058F, 2), (0x00590, 0x005FF, 42),
    (0x00600, 0x006FF, 1), (0x00750, 0x007FF, 1), (0x00870, 0x008FF, 1), (0x00900, 0x0093B, 23),
    (0x0093D, 0x00950, 23), (0x00953, 0x00963, 23), (0x00966, 0x0097F, 23), (0x00980, 0x009FF, 5),
    (0x00A00, 0x00A7F, 41), (0x00A80, 0x00AFF, 40), (0x00B00, 0x00B7F, 83), (0x00B80, 0x00BFF, 76),
    (0x00C00, 0x00C7F, 78), (0x00C80, 0x00CFF, 46), (0x00D00, 0x00D7F, 61), (0x00D80, 0x00DFF, 74),
    (0x00E00, 0x00E7F, 80), (0x00E80, 0x00EFF, 47), (0x00F00, 0x00FFF, 85), (0x01000, 0x0109F, 64),
    (0x010A0, 0x010CD, 27), (0x010D0, 0x010FF, 26), (0x01100, 0x011FF, 86), (0x01200, 0x0139F, 25),
    (0x013A0, 0x013FF, 10), (0x01400, 0x0167F, 8), (0x01740, 0x0175F, 6), (0x01780, 0x017FF, 44),
    (0x01800, 0x018AF, 63), (0x018B0, 0x018FF, 8), (0x01900, 0x0194F, 82), (0x019E0, 0x019FF, 45),
    (0x01AB0, 0x01ABE, 57), (0x01B80, 0x01BBF, 75), (0x01C50, 0x01C7F, 67), (0x01C80, 0x01C8F, 22),
    (0x01C90, 0x01CBF, 26), (0x01CC0, 0x01CCF, 75), (0x01D00, 0x01D2B, 57), (0x01D2C, 0x01D61, 59),
    (0x01D62, 0x01D6A, 58), (0x01D6B, 0x01D77, 57), (0x01D78, 0x01D78, 59), (0x01D79, 0x01D9A, 57),
    (0x01D9B, 0x01DBF, 59), (0x01DC0, 0x01EFF, 57), (0x01F00, 0x01FFF, 39), (0x02000, 0x0206F, 57),
    (0x02070, 0x0207F, 59), (0x02080, 0x0209C, 58), (0x020A0, 0x020B8, 57), (0x020B9, 0x020B9, 23),
    (0x020BA, 0x020CF, 57), (0x02150, 0x0218F, 57), (0x02C00, 0x02C5F, 28), (0x02C60, 0x02C7B, 57),
    (0x02C7C, 0x02C7C, 58), (0x02C7D, 0x02C7D, 59), (0x02C7E, 0x02C7F, 57), (0x02C80, 0x02CFF, 11),
    (0x02D00, 0x02D2D, 27), (0x02D30, 0x02D7F, 79), (0x02D80, 0x02DDF, 25), (0x02DE0, 0x02DFF, 22),
    (0x02E00, 0x02E7F, 57), (0x02E80, 0x02FDF, 86), (0x02FF0, 0x031FF, 86), (0x03300, 0x09FFF, 86),
    (0x0A4D0, 0x0A4FF, 60), (0x0A500, 0x0A63F, 81), (0x0A640, 0x0A69F, 22), (0x0A6A0, 0x0A6FF, 4),
    (0x0A720, 0x0A76F, 57), (0x0A770, 0x0A770, 59), (0x0A771, 0x0A7F0, 57), (0x0A7F1, 0x0A7F1, 59),
    (0x0A7F2, 0x0A7F7, 57), (0x0A7F8, 0x0A7F9, 59), (0x0A7FA, 0x0A7FF, 57), (0x0A800, 0x0A82F, 84),
    (0x0A880, 0x0A8DF, 72), (0x0A8E0, 0x0A8FF, 23), (0x0A900, 0x0A92F, 43), (0x0A960, 0x0A97F, 86),
    (0x0A9E0, 0x0A9FF, 64), (0x0AA60, 0x0AA7F, 64), (0x0AA80, 0x0AADF, 77), (0x0AB00, 0x0AB2F, 25),
    (0x0AB30, 0x0AB5B, 57), (0x0AB5C, 0x0AB5F, 59), (0x0AB60, 0x0AB68, 57), (0x0AB69, 0x0AB69, 59),
    (0x0AB6A, 0x0AB6F, 57), (0x0AB70, 0x0ABBF, 10), (0x0AC00, 0x0D7FF, 86), (0x0F900, 0x0FAFF, 86),
    (0x0FB00, 0x0FB06, 57), (0x0FB13, 0x0FB17, 2), (0x0FB1D, 0x0FB4F, 42), (0x0FB50, 0x0FDFF, 1),
    (0x0FE10, 0x0FE1F, 86), (0x0FE30, 0x0FE4F, 86), (0x0FE70, 0x0FEFF, 1), (0x0FF00, 0x0FFEF, 86),
    (0x102A0, 0x102DF, 9), (0x10330, 0x1034F, 29), (0x10400, 0x1044F, 24), (0x10450, 0x1047F, 73),
    (0x10480, 0x104AF, 70), (0x104B0, 0x104FF, 69), (0x10780, 0x107BF, 59), (0x10800, 0x1083F, 12),
    (0x10B00, 0x10B3F, 3), (0x10C00, 0x10C4F, 68), (0x10D00, 0x10D3F, 71), (0x10EC0, 0x10EFF, 1),
    (0x11100, 0x1114F, 7), (0x11660, 0x1167F, 63), (0x116D0, 0x116FF, 64), (0x11AB0, 0x11ABF, 8),
    (0x11B00, 0x11B5F, 23), (0x11DF0, 0x11DFF, 5), (0x11FB0, 0x11FBF, 60), (0x11FC0, 0x11FFF, 76),
    (0x16E40, 0x16E9F, 62), (0x1AFF0, 0x1B16F, 86), (0x1D300, 0x1D35F, 86), (0x1D400, 0x1D7FF, 57),
    (0x1DF00, 0x1DFCC, 57), (0x1DFCD, 0x1DFFF, 59), (0x1E000, 0x1E02F, 28), (0x1E030, 0x1E08F, 22),
    (0x1E7E0, 0x1E7FF, 25), (0x1E900, 0x1E95F, 0), (0x1EE00, 0x1EEFF, 1), (0x20000, 0x2A6DF, 86),
    (0x2A700, 0x2EE5D, 86), (0x2F800, 0x2FA1F, 86), (0x30000, 0x3134A, 86), (0x31350, 0x33479, 86),
];

// The `cmap` subtable formats FreeType 2.15.0 reads (`ttcmapc.h`, each of its
// `TT_CONFIG_CMAP_FORMAT_*` set in `ftoption.h`); the one ttf-parser does not; and the two of
// variation sequences, which map no character to a glyph (`tt_cmap14_char_index` gives 0, for
// format 15 too).
const CMAP_FORMATS: [u16; 10] = [0, 2, 4, 6, 8, 10, 12, 13, 14, 15];
const CMAP_MIXED: u16 = 8;
const CMAP_VARIATIONS: [u16; 2] = [14, 15];
// The many-to-one format, read here: its header's bytes and a group's.
const CMAP_MANY_TO_ONE: u16 = 13;
const MANY_TO_ONE_HEADER: usize = 16;
const MANY_TO_ONE_GROUP: usize = 12;
// Platforms and encodings.
const PLATFORM_UNICODE: u16 = 0;
const PLATFORM_ISO: u16 = 2;
const PLATFORM_WINDOWS: u16 = 3;
const UNICODE_32: u16 = 4;
const UNICODE_FULL: u16 = 6;
const WINDOWS_UNICODE: u16 = 1;
const WINDOWS_UCS_4: u16 = 10;

/// The auto-hinter's filing of a face's glyphs.
#[derive(Debug)]
pub(super) struct Coverage {
    /// The style a character files each glyph under (by the face's Unicode charmap), `None` for
    /// one no character files; empty where the face has no Unicode charmap this can read.
    characters: Vec<Option<u8>>,
    /// The glyphs no character files that the closures file under a Latin style for certain,
    /// found when first asked.
    closures: OnceLock<Vec<bool>>,
}

impl Coverage {
    /// The filing of `face`'s glyphs by their characters; the closures' wait for [`Self::latin`].
    pub(super) fn new(face: &Face<'_>) -> Self {
        let count = face.number_of_glyphs();
        let cmap = face.raw_face().table(Tag::from_bytes(b"cmap"));
        // FreeType 2.15.0 maps characters through a `DMAP` table's subtables before the
        // charmap's (`ttload.c` `tt_face_load_cmap`, `ttcmap.c` `tt_face_build_dmaps`), which
        // this does not read
        let dmap = face.raw_face().table(Tag::from_bytes(b"DMAP")).is_some();
        Self {
            characters: cmap
                .filter(|_| !dmap)
                .and_then(|cmap| characters(cmap, count))
                .unwrap_or_default(),
            closures: OnceLock::new(),
        }
    }

    /// Whether the auto-hinter files `glyph` under a style of the Latin writing system for
    /// certain; `gsub` is the face's `GSUB` table.
    pub(super) fn latin(&self, glyph: u16, gsub: Option<&[u8]>) -> bool {
        match self.characters.get(usize::from(glyph)) {
            None => false,
            Some(Some(style)) => latin_style(*style),
            Some(None) => {
                let closures = self
                    .closures
                    .get_or_init(|| closures(&self.characters, gsub));
                closures.get(usize::from(glyph)) == Some(&true)
            }
        }
    }
}

/// Whether the auto-hinter hints `style` as Latin, moving no point sideways in light mode.
fn latin_style(style: u8) -> bool {
    style < NOT_LATIN_FROM && style != DUMMY_STYLE
}

/// The style a character files each of a face's `count` glyphs under, through the Unicode
/// charmap of its `cmap` table `data` that FreeType 2.15.0 chooses (`ftobjs.c`
/// `find_unicode_charmap`, among the subtables of a format it reads whose platform and encoding
/// `sfobjs.c` `sfnt_find_encoding` gives as Unicode: from the last subtable back, the first of
/// UCS-4, Windows' encoding 10, Unicode's encoding 4, or Unicode's encoding 6 of format 13, of
/// any format; else, from the last back again, the first not of format 14 or 15); `None` where
/// the face has none or it does not read, a subtable FreeType might take does not read, FreeType
/// would drop the one chosen as broken and so take another, or ttf-parser reads it otherwise
/// than FreeType ([`freetype_keeps`]), or it is of format 14 or 15, which files no glyph.
///
/// As FreeType does (`af_face_globals_compute_style_coverage`), only the characters of the
/// scripts' ranges are looked up, each through the charmap (`FT_Get_Char_Index` and
/// `FT_Get_Next_Char`, which give a glyph only where it is not glyph 0): [`RANGES`]' 129,509
/// characters, whatever the charmap's own ranges hold; a format-13 subtable, whose groups
/// ttf-parser searches one by one, is read here instead ([`many_to_one`]).
fn characters(data: &[u8], count: u16) -> Option<Vec<Option<u8>>> {
    let records = u16_at(data, 2)?;
    let mut unicode = Vec::new();
    for index in 0..records {
        let at = usize::from(index).checked_mul(8)?.checked_add(4)?;
        if at.checked_add(8)? > data.len() {
            break;
        }
        let platform = u16_at(data, at)?;
        let encoding = u16_at(data, at.checked_add(2)?)?;
        let offset = usize::try_from(u32_at(data, at.checked_add(4)?)?).ok()?;
        if offset == 0 || offset > data.len().checked_sub(2)? {
            continue;
        }
        let format = u16_at(data, offset)?;
        let is_unicode = match platform {
            PLATFORM_UNICODE | PLATFORM_ISO => true,
            PLATFORM_WINDOWS => encoding == WINDOWS_UNICODE || encoding == WINDOWS_UCS_4,
            _ => false,
        };
        if is_unicode && CMAP_FORMATS.contains(&format) {
            let ucs_4 = (platform == PLATFORM_WINDOWS && encoding == WINDOWS_UCS_4)
                || (platform == PLATFORM_UNICODE && encoding == UNICODE_32)
                || (platform == PLATFORM_UNICODE
                    && encoding == UNICODE_FULL
                    && format == CMAP_MANY_TO_ONE);
            unicode.push((index, ucs_4, format, offset));
        }
    }
    let &(index, _, format, offset) = unicode
        .iter()
        .rev()
        .find(|&&(_, ucs_4, _, _)| ucs_4)
        .or_else(|| {
            unicode
                .iter()
                .rev()
                .find(|&&(_, _, format, _)| !CMAP_VARIATIONS.contains(&format))
        })?;
    if format == CMAP_MIXED || CMAP_VARIATIONS.contains(&format) {
        return None;
    }
    freetype_keeps(data.get(offset..)?, format, count)?;
    if format == CMAP_MANY_TO_ONE {
        return many_to_one(data.get(offset..)?, count);
    }
    let subtable = cmap::Table::parse(data)?.subtables.get(index)?;
    let mut styles = vec![None; usize::from(count)];
    for &(first, last, style) in &RANGES {
        for c in first..=last {
            let Some(glyph) = subtable.glyph_index(c) else {
                continue;
            };
            // glyph 0 is no glyph, and one past the face's none of its
            if glyph.0 == 0 {
                continue;
            }
            if let Some(slot) = styles.get_mut(usize::from(glyph.0)) {
                let earliest = slot.map_or(style, |filed: u8| filed.min(style));
                *slot = Some(earliest);
            }
        }
    }
    Some(styles)
}

/// `Some` where FreeType 2.15.0 keeps the subtable of `format` that starts `table` (the `cmap`
/// table from there to its end) as its default validation checks it (`ttcmap.c`
/// `tt_face_build_cmaps_from_table`, the format's `tt_cmapN_validate` at `FT_VALIDATE_DEFAULT`);
/// `None` where it drops it, and where it keeps one ttf-parser 0.25.1 reads otherwise: a
/// format-4 subtable FreeType searches otherwise (`tt_cmap4_char_index`) or ttf-parser cannot
/// read in a face of `glyphs` glyphs ([`segments_kept`]), and every format-2 subtable, whose
/// two-byte codes of a high byte without a sub-header of its own ttf-parser sends through
/// sub-header 0, where FreeType gives no glyph (`tt_cmap2_get_subheader`, `Subtable2`).
fn freetype_keeps(table: &[u8], format: u16, glyphs: u16) -> Option<()> {
    let size = table.len();
    let word = |at: usize| u16_at(table, at).map(usize::from);
    let long = |at: usize| u32_at(table, at).and_then(|value| usize::try_from(value).ok());
    match format {
        0 => {
            let length = word(2)?;
            (length <= size && length >= 262).then_some(())
        }
        4 => segments_kept(table, glyphs),
        6 => {
            let (length, count) = (word(2)?, word(8)?);
            let least = count.checked_mul(2)?.checked_add(10)?;
            (length <= size && length >= least).then_some(())
        }
        10 => {
            let (length, count) = (long(4)?, long(16)?);
            let room = length.checked_sub(20)?;
            (length <= size && room.checked_div(2)? >= count).then_some(())
        }
        12 | CMAP_MANY_TO_ONE => groups(table).map(|_| ()),
        _ => None,
    }
}

/// [`freetype_keeps`] for a format-4 subtable (`tt_cmap4_validate`; its length taken, as
/// FreeType corrects it, to the table's end): room for its segments, each starting before it
/// ends and after the one before ends, each one's glyph ids within the table, and an offset of
/// `0xFFFF` only in a last segment of the character `0xFFFF` alone. Besides, `None` where a
/// segment's glyph ids end more than 65,536 bytes after the subtable's start, past where
/// ttf-parser's 16-bit place of a glyph id reaches (`Subtable4::glyph_index`, which also gives
/// no glyph for a character more than 32,767 after its segment's start, whose ids end past
/// there too), and where a segment has glyph ids in a face of more than `0x8000` glyphs, as
/// ttf-parser gives no glyph for an id of `0x8000` or more taken from them.
fn segments_kept(table: &[u8], glyphs: u16) -> Option<()> {
    /// The bytes from a format-4 subtable's start whose glyph ids ttf-parser reads: its place
    /// of an id is a 16-bit number.
    const TTF_PARSER_REACH: usize = 1 << 16;
    /// The most glyphs a face whose format-4 glyph ids ttf-parser reads may have: it takes an
    /// id from them as a signed 16-bit number.
    const TTF_PARSER_IDS: u16 = 0x8000;
    let length = table.len();
    let segments = usize::from(u16_at(table, 6)? >> 1);
    if length < segments.checked_mul(8)?.checked_add(16)? {
        return None;
    }
    let ends = 14;
    let starts = segments.checked_mul(2)?.checked_add(16)?;
    let offsets = segments.checked_mul(4)?.checked_add(starts)?;
    let glyph_ids = segments.checked_mul(2)?.checked_add(offsets)?;
    let mut last = None;
    for segment in 0..segments {
        let step = segment.checked_mul(2)?;
        let start = u16_at(table, starts.checked_add(step)?)?;
        let end = u16_at(table, step.checked_add(ends)?)?;
        let at = offsets.checked_add(step)?;
        let offset = u16_at(table, at)?;
        if start > end || last.is_some_and(|last| start <= last) {
            return None;
        }
        last = Some(end);
        let alone = segment.checked_add(1) == Some(segments) && start == u16::MAX;
        if offset == u16::MAX && !alone {
            return None;
        }
        if offset != 0 && offset != u16::MAX && !alone {
            let ids = at.checked_add(usize::from(offset))?;
            let room = usize::from(end.checked_sub(start)?)
                .checked_add(1)?
                .checked_mul(2)?;
            let ids_end = ids.checked_add(room)?;
            if ids < glyph_ids || ids_end > length {
                return None;
            }
            if ids_end > TTF_PARSER_REACH || glyphs > TTF_PARSER_IDS {
                return None;
            }
        }
    }
    Some(())
}

/// The groups of a format-12 or format-13 subtable `table`, checked as `tt_cmap12_validate`
/// and `tt_cmap13_validate` check them: `None` where FreeType would drop it (a length short of
/// its groups or past the table, a group that ends before it starts or does not start after
/// the one before ends).
fn groups(table: &[u8]) -> Option<usize> {
    if table.len() < MANY_TO_ONE_HEADER {
        return None;
    }
    let length = usize::try_from(u32_at(table, 4)?).ok()?;
    let groups = usize::try_from(u32_at(table, 12)?).ok()?;
    let room = length.checked_sub(MANY_TO_ONE_HEADER)?;
    if length > table.len() || room.checked_div(MANY_TO_ONE_GROUP)? < groups {
        return None;
    }
    let mut last = None;
    for group in 0..groups {
        let at = group
            .checked_mul(MANY_TO_ONE_GROUP)?
            .checked_add(MANY_TO_ONE_HEADER)?;
        let first = u32_at(table, at)?;
        let end = u32_at(table, at.checked_add(4)?)?;
        if first > end || last.is_some_and(|last| first <= last) {
            return None;
        }
        last = Some(end);
    }
    Some(groups)
}

/// [`characters`] through the format-13 subtable `table`, read as FreeType 2.15.0 reads it
/// (`ttcmap.c`): its groups checked ([`groups`]); each character of a group gives the group's
/// glyph (`tt_cmap13_char_map_binary`, a binary search of the groups in order). So the groups
/// are walked once, each with the scripts' ranges it meets, however many characters they hold.
fn many_to_one(table: &[u8], count: u16) -> Option<Vec<Option<u8>>> {
    let groups = groups(table)?;
    let mut styles = vec![None; usize::from(count)];
    for group in 0..groups {
        let at = group
            .checked_mul(MANY_TO_ONE_GROUP)?
            .checked_add(MANY_TO_ONE_HEADER)?;
        let first = u32_at(table, at)?;
        let end = u32_at(table, at.checked_add(4)?)?;
        let glyph = u32_at(table, at.checked_add(8)?)?;
        // glyph 0 is no glyph, and one past the face's none of its
        if glyph == 0 {
            continue;
        }
        let Some(slot) = usize::try_from(glyph)
            .ok()
            .and_then(|glyph| styles.get_mut(glyph))
        else {
            continue;
        };
        let from = RANGES.partition_point(|&(_, last, _)| last < first);
        for &(_, _, style) in RANGES
            .get(from..)
            .unwrap_or_default()
            .iter()
            .take_while(|&&(start, _, _)| start <= end)
        {
            *slot = Some(slot.map_or(style, |filed: u8| filed.min(style)));
        }
    }
    Some(styles)
}

/// The glyphs no character files that the auto-hinter files under a Latin style for certain:
/// those the bounds of each pass's closure show to be first taken by a Latin style, the passes
/// in the auto-hinter's order. A glyph a pass reaches at most but not for certain may be taken
/// there, or later; it counts for certain only where every style that may take it is Latin.
fn closures(characters: &[Option<u8>], gsub: Option<&[u8]>) -> Vec<bool> {
    let count = characters.len();
    let refused = vec![false; count];
    let Some(mut gsub) = gsub.and_then(|data| Gsub::parse(data, u16::try_from(count).ok()?)) else {
        return refused;
    };
    filed_by_closures(characters, &mut gsub).unwrap_or(refused)
}

/// Where a glyph no character files stands in the passes that come after the characters'.
#[derive(Clone, Copy, Debug, Default)]
struct Unfiled {
    /// A pass has taken it for certain, if no pass before it has.
    taken: bool,
    /// A pass before may have taken it.
    maybe_taken: bool,
    /// A style not of the Latin system may have taken it.
    maybe_not_latin: bool,
}

/// [`closures`] for a `GSUB` that reads; `None` where a pass's lookups do not.
fn filed_by_closures(characters: &[Option<u8>], gsub: &mut Gsub<'_>) -> Option<Vec<bool>> {
    // what each feature's style may take, at most: all it may output
    let mut features = Vec::new();
    for (style, &(tags, feature)) in STYLES.iter().enumerate() {
        let Some(feature) = feature else {
            continue;
        };
        let lookups = gsub.lookups(tags, Some(feature))?;
        if !lookups.is_empty() {
            features.push((style, gsub.outputs_at_most(&lookups)));
        }
    }
    let mut glyphs: Vec<Option<Unfiled>> = characters
        .iter()
        .enumerate()
        .map(|(glyph, filed)| {
            filed.is_none().then(|| Unfiled {
                maybe_taken: features
                    .iter()
                    .any(|(_, outputs)| outputs.get(glyph) == Some(&true)),
                ..Unfiled::default()
            })
        })
        .collect();

    // the default coverage of each script in order, then the default script's again
    let mut default_seeds = None;
    for (style, &(tags, feature)) in STYLES.iter().enumerate() {
        let style = u8::try_from(style).ok()?;
        if feature.is_some() {
            continue;
        }
        let lookups = gsub.lookups(tags, None)?;
        if lookups.is_empty() && style != DEFAULT_STYLE {
            continue;
        }
        let filed: Vec<bool> = characters.iter().map(|&c| c == Some(style)).collect();
        // a feature's style before this one may have taken a glyph of its characters
        let least_seed: Vec<bool> = filed
            .iter()
            .enumerate()
            .map(|(glyph, &filed)| {
                filed
                    && !features.iter().any(|(feature, outputs)| {
                        *feature < usize::from(style) && outputs.get(glyph) != Some(&false)
                    })
            })
            .collect();
        if lookups.is_empty() {
            default_seeds = Some((least_seed, filed));
            continue;
        }
        let least = gsub.reached_at_least(&lookups, &least_seed);
        let most = gsub.reached_at_most(&lookups, &filed)?;
        if style == DEFAULT_STYLE {
            let least_seed = least_seed
                .iter()
                .zip(&least)
                .zip(&glyphs)
                .map(|((&seed, &reached), glyph)| {
                    seed || (reached
                        && glyph.is_some_and(|glyph| !glyph.taken && !glyph.maybe_taken))
                })
                .collect();
            let most_seed = filed.iter().zip(&most).map(|(&a, &b)| a || b).collect();
            default_seeds = Some((least_seed, most_seed));
        }
        pass(&mut glyphs, &least, &most, latin_style(style));
    }

    let (least_seed, most_seed) = default_seeds?;
    let lookups = gsub.lookups(&[*b"latn", DFLT], None)?;
    if !lookups.is_empty() {
        let least = gsub.reached_at_least(&lookups, &least_seed);
        let most = gsub.reached_at_most(&lookups, &most_seed)?;
        pass(&mut glyphs, &least, &most, true);
    }
    // the rest fall back to CJK
    Some(
        glyphs
            .iter()
            .map(|glyph| glyph.is_some_and(|glyph| glyph.taken && !glyph.maybe_not_latin))
            .collect(),
    )
}

/// One pass of a style, Latin's or not, over the glyphs no character files: one in `least`
/// taken for certain unless a pass before took it, one in `most` alone perhaps.
fn pass(glyphs: &mut [Option<Unfiled>], least: &[bool], most: &[bool], latin: bool) {
    for ((glyph, &least), &most) in glyphs.iter_mut().zip(least).zip(most) {
        let Some(glyph) = glyph.as_mut() else {
            continue;
        };
        if glyph.taken || !most {
            continue;
        }
        glyph.maybe_not_latin |= !latin;
        if least {
            glyph.taken = true;
        } else {
            glyph.maybe_taken = true;
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::super::gsub::build::{chained, gsub, lookup, single};
    use super::*;

    /// The style of character `c`: the first whose script's ranges hold it.
    fn character_style(c: u32) -> Option<u8> {
        let at = RANGES.partition_point(|&(_, last, _)| last < c);
        match RANGES.get(at) {
            Some(&(first, _, style)) if first <= c => Some(style),
            _ => None,
        }
    }

    #[test]
    fn a_character_s_style_is_the_first_whose_script_holds_it() {
        for (c, style) in [
            ('A', Some(57)),
            ('\u{AA}', Some(59)),
            ('α', Some(39)),
            ('Ж', Some(22)),
            ('\u{B05}', Some(83)),
            ('中', Some(86)),
            ('→', None),
            ('≥', None),
            ('─', None),
            ('\u{33479}', Some(86)),
            ('\u{3347A}', None),
            ('\u{10FFFF}', None),
        ] {
            assert_eq!(character_style(u32::from(c)), style, "{c:?}");
        }
        assert!(latin_style(57) && latin_style(59) && latin_style(81));
        assert!(!latin_style(66) && !latin_style(82) && !latin_style(86));
    }

    #[test]
    fn the_charmap_files_fira_mono_s_glyphs_by_their_characters() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
        let data = std::fs::read(path).expect("the fixture face");
        let face = Face::parse(&data, 0).unwrap();
        let cmap = face.raw_face().table(Tag::from_bytes(b"cmap")).unwrap();
        let characters = characters(cmap, face.number_of_glyphs()).unwrap();
        assert_eq!(characters.len(), 1485);
        let glyph = |c: char| usize::from(face.glyph_index(c).unwrap().0);
        assert_eq!(characters[glyph('A')], Some(57));
        assert_eq!(characters[glyph('ж')], Some(22));
        assert_eq!(characters[glyph('→')], None);
        assert_eq!(characters[0], None);
        let coverage = Coverage::new(&face);
        let gsub = face.raw_face().table(Tag::from_bytes(b"GSUB"));
        let latin = |c: char| {
            face.glyph_index(c)
                .map(|glyph| coverage.latin(glyph.0, gsub))
        };
        assert_eq!(latin('A'), Some(true));
        assert_eq!(latin('→'), Some(false));
        assert!(!coverage.latin(0, gsub));
        assert!(!coverage.latin(1485, gsub));
    }

    /// Only the scripts' characters are looked up, 129,509 of them, however many the charmap
    /// maps: a format-12 group of every 32-bit code point, from glyph 1 up, files glyph `c + 1`
    /// under the style of character `c` and is read at once; glyph 0 is no glyph.
    #[test]
    fn only_the_scripts_characters_are_looked_up() {
        let characters_in_ranges: u32 = RANGES
            .iter()
            .map(|&(first, last, _)| last - first + 1)
            .sum();
        assert_eq!(characters_in_ranges, 129_509);
        let mut cmap = super::super::gsub::build::words(&[0, 1, 3, 10, 0, 12, 12, 0, 0, 28]);
        cmap.extend([0, 0, 0, 0, 0, 0, 0, 1]);
        cmap.extend([0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 1]);
        let start = std::time::Instant::now();
        let filed = characters(&cmap, 200).unwrap();
        println!("a cmap of every code point read in {:?}", start.elapsed());
        assert_eq!(filed[0x21], Some(57));
        assert_eq!(filed[0xAB], Some(59));
        assert_eq!(filed[0x20], None);
        assert_eq!(filed[0], None);
        // character 0xFFFF maps glyph 0x10000, past a 16-bit glyph id
        let wide = characters(&cmap, u16::MAX).unwrap();
        assert_eq!(wide.len(), usize::from(u16::MAX));
    }

    /// FreeType maps characters through a `DMAP` table before the charmap: a face with one
    /// files no glyph by its characters here (Fira Mono, its `DSIG` table renamed).
    #[test]
    fn a_face_with_a_dmap_table_files_no_glyph_by_characters() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts/FiraMono-Medium.ttf");
        let mut data = std::fs::read(path).expect("the fixture face");
        assert_eq!(&data[12..16], b"DSIG");
        data[12..16].copy_from_slice(b"DMAP");
        let face = Face::parse(&data, 0).unwrap();
        let coverage = Coverage::new(&face);
        assert!(coverage.characters.is_empty());
        let glyph = face.glyph_index('A').unwrap().0;
        assert!(!coverage.latin(glyph, face.raw_face().table(Tag::from_bytes(b"GSUB"))));
    }

    /// A `cmap` of `subtables`, each its platform, its encoding and its bytes.
    fn cmap_of(subtables: &[(u16, u16, Vec<u8>)]) -> Vec<u8> {
        let count = u16::try_from(subtables.len()).unwrap();
        let mut cmap = super::super::gsub::build::words(&[0, count]);
        let mut offset = 4 + 8 * subtables.len();
        for (platform, encoding, bytes) in subtables {
            cmap.extend(super::super::gsub::build::words(&[*platform, *encoding]));
            cmap.extend(u32::try_from(offset).unwrap().to_be_bytes());
            offset += bytes.len();
        }
        for (_, _, bytes) in subtables {
            cmap.extend(bytes);
        }
        cmap
    }

    /// A subtable of `format`, 12 or 13, mapping 'A' to `glyph`.
    fn mapping_a(format: u16, glyph: u32) -> Vec<u8> {
        let mut subtable = super::super::gsub::build::words(&[format, 0]);
        for word in [28, 0, 1, 0x41, 0x41, glyph] {
            subtable.extend(u32::to_be_bytes(word));
        }
        subtable
    }

    /// A subtable of variation sequences, of format 14 or 15, of none.
    fn variations(format: u16) -> Vec<u8> {
        let mut subtable = super::super::gsub::build::words(&[format]);
        subtable.extend(u32::to_be_bytes(10));
        subtable.extend(u32::to_be_bytes(0));
        subtable
    }

    /// The charmap is the one FreeType 2.15.0's `find_unicode_charmap` chooses: from the last
    /// subtable back the first of UCS-4, Unicode's encoding 6 counted as such only in format
    /// 13; else from the last back the first not of format 14 or 15. Format 14 or 15 chosen as
    /// UCS-4 files no glyph: `None`.
    #[test]
    fn the_charmap_is_the_one_freetype_chooses() {
        let filed_a = |subtables: &[(u16, u16, Vec<u8>)]| {
            let filed = characters(&cmap_of(subtables), 10).unwrap();
            assert!(filed.iter().filter(|style| style.is_some()).count() <= 1);
            filed.iter().position(|&style| style == Some(57))
        };
        let full_13 = (0, 6, mapping_a(13, 2));
        let full_12 = (0, 6, mapping_a(12, 2));
        let windows = (3, 1, mapping_a(12, 3));
        let ucs_4 = (3, 10, mapping_a(12, 4));
        assert_eq!(filed_a(&[full_13.clone(), windows.clone()]), Some(2));
        assert_eq!(filed_a(&[full_12.clone(), windows.clone()]), Some(3));
        assert_eq!(filed_a(&[windows.clone(), full_12]), Some(2));
        assert_eq!(filed_a(&[ucs_4.clone(), full_13, windows.clone()]), Some(2));
        assert_eq!(filed_a(&[ucs_4.clone(), windows.clone()]), Some(4));
        for format in [14, 15] {
            assert_eq!(
                filed_a(&[windows.clone(), (0, 5, variations(format))]),
                Some(3)
            );
            assert_eq!(
                characters(
                    &cmap_of(&[(3, 10, variations(format)), windows.clone()]),
                    10
                ),
                None
            );
        }
        assert_eq!(characters(&cmap_of(&[(0, 5, variations(14))]), 10), None);
    }

    /// A `cmap` of one (3, 10) format-13 subtable of `groups`, each its first and last
    /// character and its glyph.
    fn format_13_cmap(groups: &[(u32, u32, u32)]) -> Vec<u8> {
        groups_cmap(13, groups)
    }

    /// A `cmap` of one (3, 10) subtable of `format`, 12 or 13, of `groups`.
    fn groups_cmap(format: u16, groups: &[(u32, u32, u32)]) -> Vec<u8> {
        let mut cmap = super::super::gsub::build::words(&[0, 1, 3, 10, 0, 12, format, 0]);
        let length = u32::try_from(16 + 12 * groups.len()).unwrap();
        let count = u32::try_from(groups.len()).unwrap();
        for word in [length, 0, count] {
            cmap.extend(word.to_be_bytes());
        }
        for &(first, last, glyph) in groups {
            for word in [first, last, glyph] {
                cmap.extend(word.to_be_bytes());
            }
        }
        cmap
    }

    /// A format-13 subtable maps each character of a group to the group's glyph, as FreeType
    /// reads it: glyph 0 and a glyph past the face's file nothing; a group over the ranges of
    /// two styles files its glyph under the first.
    #[test]
    fn a_format_13_charmap_files_each_group_s_glyph() {
        let cmap = format_13_cmap(&[
            (0x20, 0x20, 0),
            (0x41, 0x43, 5),
            (0xA0, 0xAB, 10),
            (0xAA + 0x100, 0xAA + 0x100, 9),
            (0x3B1, 0x3B1, 6),
            (0x4E00, 0x4E00, 7),
            (0xF_FFF0, 0xF_FFFF, 8),
            (0x10_0000, 0x10_0000, 250),
        ]);
        let filed = characters(&cmap, 12).unwrap();
        let mut expected = vec![None; 12];
        expected[5] = Some(57);
        expected[6] = Some(39);
        expected[7] = Some(86);
        expected[9] = Some(57);
        expected[10] = Some(57);
        assert_eq!(filed, expected);
    }

    /// The review's format-13 subtable of 1 MB, 87,381 groups that never match (each starts
    /// after it ends), which FreeType drops as broken, gives `None` at once; 1 MB of groups in
    /// order, a character every other code point, is read once, as a character-by-character
    /// reading files it.
    #[test]
    fn a_format_13_charmap_of_a_megabyte_reads_at_once() {
        const GROUPS: u32 = 87_381;
        let backwards = format_13_cmap(&vec![(2, 1, 5); 87_381]);
        let start = std::time::Instant::now();
        assert_eq!(characters(&backwards, 200), None);
        println!(
            "{} bytes of groups that never match: {:?}",
            backwards.len(),
            start.elapsed()
        );
        let glyph = |group: u32| 1 + group % 199;
        let groups: Vec<_> = (0..GROUPS)
            .map(|group| (2 * group, 2 * group, glyph(group)))
            .collect();
        let ordered = format_13_cmap(&groups);
        let start = std::time::Instant::now();
        let filed = characters(&ordered, 200).unwrap();
        println!(
            "{} bytes of groups in order: {:?}",
            ordered.len(),
            start.elapsed()
        );
        let mut expected = vec![None; 200];
        for &(first, last, style) in &RANGES {
            for c in (first..=last).filter(|c| c % 2 == 0 && c / 2 < GROUPS) {
                let slot: &mut Option<u8> = &mut expected[usize::try_from(glyph(c / 2)).unwrap()];
                *slot = Some(slot.map_or(style, |filed| filed.min(style)));
            }
        }
        assert_eq!(filed, expected);
    }

    /// FreeType's checks of a format-13 subtable (`tt_cmap13_validate`): groups that overlap or
    /// run backwards, and a length past the table or short of the groups, give `None`.
    #[test]
    fn a_format_13_charmap_freetype_drops_gives_none() {
        assert!(characters(&format_13_cmap(&[(0x41, 0x42, 5), (0x50, 0x50, 6)]), 12).is_some());
        assert!(characters(&format_13_cmap(&[(0x41, 0x42, 5), (0x42, 0x50, 6)]), 12).is_none());
        assert!(characters(&format_13_cmap(&[(0x50, 0x50, 5), (0x41, 0x42, 6)]), 12).is_none());
        let mut long = format_13_cmap(&[(0x41, 0x42, 5)]);
        long[19] += 1;
        assert!(characters(&long, 12).is_none());
        let mut short = format_13_cmap(&[(0x41, 0x42, 5)]);
        short[19] -= 1;
        assert!(characters(&short, 12).is_none());
    }

    /// FreeType's checks of a format-12 subtable (`tt_cmap12_validate`), those of format 13: a
    /// (3, 10) subtable of a group out of order, which FreeType drops for the (3, 1) one before
    /// it, gives `None`, not a filing by either.
    #[test]
    fn a_format_12_charmap_freetype_drops_gives_none() {
        let with_windows = |groups: &[(u32, u32, u32)]| {
            let ucs_4 = groups_cmap(12, groups);
            cmap_of(&[(3, 1, mapping_a(12, 3)), (3, 10, ucs_4[12..].to_vec())])
        };
        let ordered = characters(&with_windows(&[(0x41, 0x41, 4), (0x42, 0x42, 5)]), 10).unwrap();
        assert_eq!(
            (ordered[4], ordered[5], ordered[3]),
            (Some(57), Some(57), None)
        );
        assert_eq!(
            characters(&with_windows(&[(0x42, 0x42, 5), (0x41, 0x41, 4)]), 10),
            None
        );
        assert_eq!(
            characters(&with_windows(&[(0x41, 0x42, 4), (0x42, 0x43, 5)]), 10),
            None
        );
    }

    /// FreeType's checks of a format-4 subtable (`tt_cmap4_validate`): segments that overlap,
    /// which FreeType keeps but searches otherwise, and glyph ids past the table, which it drops,
    /// give `None`; an offset of `0xFFFF` only in the closing segment.
    #[test]
    fn a_format_4_charmap_freetype_drops_or_searches_otherwise_gives_none() {
        // segments A..C (delta 0xFFBF: A -> 0, B -> 1, C -> 2) and the closing 0xFFFF
        let cmap = |format_4: [u16; 16]| {
            let mut cmap = super::super::gsub::build::words(&[0, 1, 3, 1, 0, 12]);
            cmap.extend(super::super::gsub::build::words(&format_4));
            characters(&cmap, 3)
        };
        let segments = [
            4, 32, 0, 4, 4, 1, 0, 0x43, 0xFFFF, 0, 0x41, 0xFFFF, 0xFFBF, 1, 0, 0,
        ];
        assert!(cmap(segments).is_some());
        let mut overlapping = segments;
        overlapping[10] = 0x43;
        overlapping[11] = 0x42;
        overlapping[8] = 0x44;
        assert!(cmap(overlapping).is_none());
        let mut past = segments;
        past[14] = 4;
        assert!(cmap(past).is_none());
        let mut missing = segments;
        missing[14] = 0xFFFF;
        assert!(cmap(missing).is_none());
        let mut closing = segments;
        closing[15] = 0xFFFF;
        assert!(cmap(closing).is_some());
    }

    /// A `cmap` of one format-4 subtable (Windows, Unicode): a segment of `count` characters
    /// from `A` whose glyph ids are `ids` and then 0, taken from an id array, and the closing
    /// segment.
    fn id_array_cmap(count: u16, ids: &[u16]) -> Vec<u8> {
        let mut format_4 = vec![
            4,
            0,
            0,
            4,
            4,
            1,
            0,
            0x40 + count,
            0xFFFF,
            0,
            0x41,
            0xFFFF,
            0,
            1,
            4,
            0,
        ];
        let mut array = vec![0; usize::from(count)];
        array[..ids.len()].copy_from_slice(ids);
        format_4.extend(array);
        let mut cmap = super::super::gsub::build::words(&[0, 1, 3, 1, 0, 12]);
        cmap.extend(super::super::gsub::build::words(&format_4));
        cmap
    }

    /// A format-4 subtable ttf-parser reads otherwise than FreeType gives `None` (the fonts
    /// review of round 6, should 4): glyph ids from an id array in a face of more than `0x8000`
    /// glyphs, and an id array ending more than 65,536 bytes after the subtable's start; one
    /// that ends there, and an id array in a face of `0x8000` glyphs, read.
    #[test]
    fn a_format_4_charmap_ttf_parser_reads_otherwise_gives_none() {
        let filed = characters(&id_array_cmap(2, &[1, 2]), 0x8000).unwrap();
        assert_eq!((filed[1], filed[2]), (Some(57), Some(57)));
        assert_eq!(characters(&id_array_cmap(2, &[1, 2]), 0x8001), None);
        // the ids start 32 bytes in, two bytes a character
        assert!(characters(&id_array_cmap(32_752, &[1, 2]), 3).is_some());
        assert_eq!(characters(&id_array_cmap(32_753, &[1, 2]), 3), None);
    }

    /// A format-2 subtable, which ttf-parser reads otherwise than FreeType where a high byte
    /// has no sub-header of its own, gives `None`, though FreeType keeps it: its length its
    /// real 530 bytes (3 words, 256 keys, one sub-header and its 2 glyph ids).
    #[test]
    fn a_format_2_charmap_gives_none() {
        let mut format_2 = vec![2, 530, 0];
        format_2.extend([0; 256]);
        format_2.extend([0x41, 2, 0, 2, 1, 2]);
        let mut cmap = super::super::gsub::build::words(&[0, 1, 3, 1, 0, 12]);
        cmap.extend(super::super::gsub::build::words(&format_2));
        assert_eq!(characters(&cmap, 3), None);
    }

    /// A character mapped to glyph 0 files nothing, as FreeType takes glyph 0 for no glyph: a
    /// format-4 segment of `A` to `C` whose delta maps `A` to glyph 0.
    #[test]
    fn a_character_of_glyph_zero_files_nothing() {
        // segments A..C (delta 0xFFBF: A -> 0, B -> 1, C -> 2) and the closing 0xFFFF
        let format_4 = [
            4, 32, 0, 4, 4, 1, 0, 0x43, 0xFFFF, 0, 0x41, 0xFFFF, 0xFFBF, 1, 0, 0,
        ];
        let mut cmap = super::super::gsub::build::words(&[0, 1, 3, 1, 0, 12]);
        cmap.extend(super::super::gsub::build::words(&format_4));
        let filed = characters(&cmap, 3).unwrap();
        assert_eq!(filed, [None, Some(57), Some(57)]);
    }

    /// Glyphs 1 and 11 of Latin characters, 3 of a CJK one; under `latn`, 1 to 2 and 7, 1 to 6
    /// in a context; under `hani`, 3 to 4, 6 and 7; under `DFLT`, 11 to 10.
    fn table() -> Vec<u8> {
        gsub(
            &[(*b"DFLT", &[2]), (*b"hani", &[1]), (*b"latn", &[0])],
            &[
                (*b"liga", &[0, 1, 2]),
                (*b"ccmp", &[3, 6, 7]),
                (*b"locl", &[5]),
            ],
            &[
                lookup(1, &[single(&[(1, 2)])]),
                lookup(6, &[chained(&[1], 4)]),
                lookup(1, &[single(&[(1, 7)])]),
                lookup(1, &[single(&[(3, 4)])]),
                lookup(1, &[single(&[(1, 6)])]),
                lookup(1, &[single(&[(11, 10)])]),
                lookup(1, &[single(&[(3, 6)])]),
                lookup(1, &[single(&[(3, 7)])]),
            ],
        )
    }

    fn filed(characters: &[Option<u8>], table: Option<&[u8]>) -> Vec<usize> {
        closures(characters, table)
            .iter()
            .enumerate()
            .filter_map(|(glyph, &latin)| latin.then_some(glyph))
            .collect()
    }

    #[test]
    fn the_closures_file_a_glyph_as_latin_where_a_latin_style_takes_it_first_for_certain() {
        let mut characters = vec![None; 12];
        characters[1] = Some(57);
        characters[11] = Some(57);
        characters[3] = Some(86);
        let table = table();
        // 2 and 7 Latin's for certain, 10 the default script's; 4 CJK's; 6, reached by Latin's
        // only in a context, CJK's for certain; 5 reached by none, the fallback's
        assert_eq!(filed(&characters, Some(&table)), [2, 7, 10]);
        assert_eq!(filed(&characters, None), [0_usize; 0]);
        assert_eq!(filed(&characters, Some(&table[..20])), [0_usize; 0]);
    }

    #[test]
    fn a_glyph_a_feature_s_style_may_take_first_seeds_nothing_for_certain() {
        // Cyrillic small capitals (style 18, before Latin's 57) output glyph 1: Latin's closure
        // then reaches 2 and 7 at most, the default script's too, and only 10 stays certain
        let mut characters = vec![None; 12];
        characters[1] = Some(57);
        characters[11] = Some(57);
        characters[9] = Some(22);
        let table = gsub(
            &[(*b"DFLT", &[2]), (*b"cyrl", &[3]), (*b"latn", &[0])],
            &[
                (*b"liga", &[0]),
                (*b"ccmp", &[]),
                (*b"locl", &[1]),
                (*b"smcp", &[2]),
            ],
            &[
                lookup(1, &[single(&[(1, 2)])]),
                lookup(1, &[single(&[(11, 10)])]),
                lookup(1, &[single(&[(9, 1)])]),
            ],
        );
        assert_eq!(filed(&characters, Some(&table)), [10]);
    }
}
