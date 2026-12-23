//! The language KDE's Qt hands its shaper on Unix (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
//! K260): the BCP 47 name of the system locale, `QLocale().bcp47Name()`, which Qt 6.12.1 makes
//! from the environment, over Qt's tables (`qt_locales`). Written from a description of Qt's
//! behaviour alone, its rules, tables and examples (`prep/clean-room-qt-shaping-language.md` in
//! the 0.8.3 work folder, part A, every rule measured on Qt 6.12.1: 1001 of 1001 environments and
//! names); no code of Qt's was read for it.

mod qt_locales;

use std::sync::OnceLock;

use qt_locales::{FINELY, LANGUAGES, Language, Pair, SCRIPTS, TERRITORIES};

/// The BCP 47 name Qt gives its C locale, the one it takes for `C` and `POSIX`.
const C_LOCALE: &str = "en-POSIX";

/// The old two-letter codes Qt reads and the languages it reads them as, by the codes it names
/// them with (the description's section 4).
const LEGACY: &[(&str, &str)] = &[
    ("no", "nb"),
    ("tl", "fil"),
    ("sh", "sr"),
    ("mo", "ro"),
    ("iw", "he"),
    ("in", "id"),
    ("ji", "yi"),
];

/// A locale: a language Qt knows, and a script and a territory, empty where none.
type Id = (&'static Language, Pair);

/// The BCP 47 language to shape every text in on Unix as KDE's Qt shapes it (K260): one that
/// makes harfrust choose the OpenType language systems HarfBuzz chooses for the name of the
/// system locale, which Qt hands it (`QLocale().bcp47Name()`, with no `QLocale::setDefault`).
/// It is not Qt's name itself: it is that name where the language is Chinese or Romanian, and
/// the language alone otherwise (`de` where Qt's name is `de-AT`), which gives the same language
/// systems (below). The language turns on a face's `locl` substitutions: under a Serbian or a Macedonian locale
/// Noto Sans draws б in its local form, a little wider (measured: under en, bg and ru nothing
/// changes). A caller that measures a text as Qt does
/// ([`qt_bounding_width`](super::qt_bounding_width), [`qt_natural_width`](super::qt_natural_width))
/// shapes it in this language: with harfrust, `UnicodeBuffer::set_language` of it parsed. Read
/// from the environment once, as Qt reads it once.
///
/// The locale is named as Qt names it:
/// - The first set of `LC_ALL`, `LC_MESSAGES` and `LANG`; where none is set, or it is `C` or
///   `POSIX`, the C locale. Otherwise the first entry of `LANGUAGE` (up to a `:`) takes its
///   place where it names another language than the locale, or another script or territory
///   than the locale names (as Qt reads both).
/// - The name split at `_`, `-`, `.` and `@`: a language of two or three letters or digits,
///   each letter read in small case and a digit d as the letter d places after `p`, as Qt reads
///   them (`3r_RS` reads `sr`, `2o_MD` `ro`), then a script where the part is one of Qt's script codes in its own case (`Hant`, not
///   `hant`), then a territory; one part after the language that is not a script is the
///   territory, and nothing after it is read (`.UTF-8`, `@latin`). A territory `POSIX`, or a
///   language that is not one of Qt's codes, is the C locale (`cmn`, `ber`); so is a language
///   Qt holds no locale data for (`ae`). Qt's codes include the three-letter ones of its
///   languages (`srp` is `sr`) and the old `no`, `tl`, `sh`, `mo`, `iw`, `in` and `ji` (`nb`,
///   `fil`, `sr`, `ro`, `he`, `id`, `yi`). A script or a territory Qt does not know is none.
/// - Qt's locale for it, the nearest of the locales it holds data for, by CLDR's likely
///   subtags, named without the script and the territory that are its language's likely ones:
///   `sr` for `sr_RS`, `en` for `en_US`, `zh-TW` for `zh_TW` and for `zh_Hant`.
///
/// The C locale's language is `en-POSIX`. Of the rest, the tag is Qt's name where the language
/// is Chinese or Romanian, the two whose harfrust language systems follow the script or the
/// territory in a locale of Qt's (harfrust 0.15.0, 0.5.2 and 0.3.2 `tags_from_language` and
/// its tables: `zh-TW`, `zh-HK`, `zh-MO` and `zh-Hant-MY` Traditional Chinese, `ro-MD`
/// Moldavian), and its language alone otherwise. There harfrust reads only the language; and
/// HarfBuzz takes a three-letter language its table lacks as the language system of its own
/// name in every tag, where harfrust does so only for the language alone (`ast` for Qt's
/// `ast-ES`, `nds` for `nds-NL`). Over every code Qt knows, alone, with each of its
/// territories and with each of its scripts, and Chinese and Romanian with each script and
/// territory together, the tag gives the language systems HarfBuzz gives Qt's name, in each of
/// those harfrust releases.
#[must_use]
pub fn qt_shaping_language() -> &'static str {
    static LANGUAGE: OnceLock<String> = OnceLock::new();
    LANGUAGE.get_or_init(|| {
        shaping_language(|name| {
            std::env::var_os(name).map(|value| value.to_string_lossy().into_owned())
        })
    })
}

/// [`qt_shaping_language`]'s tag for the environment `var` gives.
fn shaping_language(var: impl Fn(&str) -> Option<String>) -> String {
    match system_locale(var) {
        Some(locale @ (language, _)) if FINELY.contains(&code(language)) => bcp47_name(locale),
        Some((language, _)) => code(language).to_owned(),
        None => C_LOCALE.to_owned(),
    }
}

/// The locale Qt takes as the system's in the environment `var` gives, `None` for its C locale.
///
/// The name is the first of `LC_ALL`, `LC_MESSAGES` and `LANG` that is set and not empty; none,
/// or one that is exactly `C` or `POSIX`, is the C locale. Otherwise the first entry of
/// `LANGUAGE` takes the name's place unless it is empty or agrees with the name ([`agrees`]).
fn system_locale(var: impl Fn(&str) -> Option<String>) -> Option<Id> {
    let set = |name: &str| var(name).filter(|value| !value.is_empty());
    let name = set("LC_ALL")
        .or_else(|| set("LC_MESSAGES"))
        .or_else(|| set("LANG"))?;
    if name == "C" || name == "POSIX" {
        return None;
    }
    let named = parse(&name);
    let entries = var("LANGUAGE").unwrap_or_default();
    let first = entries
        .split_once(':')
        .map_or(entries.as_str(), |(first, _)| first);
    let taken = if first.is_empty() {
        named
    } else {
        let entry = parse(first);
        if agrees(entry, named) { named } else { entry }
    };
    taken.and_then(choose)
}

/// Whether `LANGUAGE`'s first entry agrees with the locale's name, both as parsed: the same
/// language (the C locale counting as one), and the script and the territory the entry names,
/// where it names them, the name's.
fn agrees(entry: Option<Id>, name: Option<Id>) -> bool {
    match (entry, name) {
        (None, None) => true,
        (Some((language, (script, territory))), Some((named, (named_script, named_territory)))) => {
            code(language) == code(named)
                && (script.is_empty() || script == named_script)
                && (territory.is_empty() || territory == named_territory)
        }
        _ => false,
    }
}

/// A locale name as Qt reads it, `None` for its C locale.
///
/// The name is split into tags at `_`, `-`, `.` and `@`; a tag is valid when it is not empty
/// and holds ASCII letters and digits alone. The first tag is the language ([`language`]): one
/// that is not valid, not two or three long, or names no language Qt knows, is the C locale. A
/// valid second tag that is one of Qt's script codes, case and all, is the script (`Zzzz` none),
/// and a valid third tag then the territory tag; any other valid second tag is the territory
/// tag. An invalid tag ends the name; nothing after the territory tag is read. A territory tag
/// `POSIX` in any case is the C locale; otherwise it is the territory where it is two or three
/// long and one of Qt's territory codes in any case (`ZZ` none), and none else.
fn parse(name: &str) -> Option<Id> {
    let valid =
        |tag: &&str| !tag.is_empty() && tag.bytes().all(|byte| byte.is_ascii_alphanumeric());
    let mut tags = name.split(['_', '-', '.', '@']);
    let first = tags
        .next()
        .filter(|tag| valid(tag) && (2..=3).contains(&tag.len()))?;
    let (script, territory) = match tags.next().filter(valid) {
        None => ("", None),
        Some(tag) => match script(tag) {
            Some(script) => (script, tags.next().filter(valid)),
            None => ("", Some(tag)),
        },
    };
    if territory.is_some_and(|tag| tag.eq_ignore_ascii_case("POSIX")) {
        return None;
    }
    Some((
        language(first)?,
        (script, territory.map_or("", self::territory)),
    ))
}

/// The script a tag names: one of Qt's script codes in its own case, empty for its "any
/// script" `Zzzz`; `None` where the tag is not one of them.
fn script(tag: &str) -> Option<&'static str> {
    let (any, known) = SCRIPTS.split_first()?;
    if tag == *any {
        Some("")
    } else {
        known.iter().find(|script| **script == tag).copied()
    }
}

/// The territory a territory tag names: one of Qt's territory codes in any case, where the tag
/// is two or three long; empty for its "any territory" `ZZ` and for every other tag.
fn territory(tag: &str) -> &'static str {
    let Some((_, known)) = TERRITORIES.split_first() else {
        return "";
    };
    if !(2..=3).contains(&tag.len()) {
        return "";
    }
    known
        .iter()
        .find(|territory| territory.eq_ignore_ascii_case(tag))
        .map_or("", |territory| territory)
}

/// The language a valid tag of two or three letters or digits names, `None` where Qt knows
/// none. Each letter reads in small case and a digit d as the letter d places after `p` (`3r`
/// reads `sr`, `2o` `ro`, `32p` `srp`); two letters are an ISO 639-1 code, else one of
/// [`LEGACY`]'s; three are an ISO 639-2B code, else an ISO 639-3 one, but `und`.
fn language(tag: &str) -> Option<&'static Language> {
    let read = tag
        .bytes()
        .map(|byte| match byte.checked_sub(b'0') {
            Some(digit) if byte.is_ascii_digit() => b'p'.checked_add(digit),
            _ => Some(byte.to_ascii_lowercase()),
        })
        .collect::<Option<Vec<u8>>>()?;
    let by = |part: fn(&Language) -> &'static str| {
        LANGUAGES
            .iter()
            .find(|language| part(language).as_bytes() == read.as_slice())
    };
    match read.len() {
        2 => by(|(part1, ..)| part1).or_else(|| {
            let (_, named) = LEGACY
                .iter()
                .find(|(old, _)| old.as_bytes() == read.as_slice())?;
            LANGUAGES.iter().find(|language| code(language) == *named)
        }),
        3 if read.as_slice() != b"und" => {
            by(|(_, part2b, ..)| part2b).or_else(|| by(|(_, _, part3, ..)| part3))
        }
        _ => None,
    }
}

/// The code Qt names a language by: its ISO 639-1 code, else its ISO 639-2B code, else its
/// ISO 639-3 code.
fn code(language: &Language) -> &'static str {
    let (part1, part2b, part3, ..) = *language;
    if !part1.is_empty() {
        part1
    } else if !part2b.is_empty() {
        part2b
    } else {
        part3
    }
}

/// A script and a territory of `language` with its likely subtags added, CLDR's lookup (UTS #35,
/// "Likely Subtags"): the target of the first of the language's pairs that seeks the script and
/// the territory, the territory alone, the script alone or nothing, with the script and the
/// territory given in place of the target's where the pair seeks none; as given where no pair
/// does. Every language has a pair for the language alone, so "any language"'s are never sought.
fn likely_added(language: &Language, (script, territory): Pair) -> Pair {
    let (.., likely) = *language;
    [(script, territory), ("", territory), (script, ""), ("", "")]
        .into_iter()
        .find_map(|key| likely.iter().find(|(sought, _)| *sought == key))
        .map_or(
            (script, territory),
            |((sought_script, sought_territory), (given_script, given_territory))| {
                (
                    if sought_script.is_empty() && !script.is_empty() {
                        script
                    } else {
                        given_script
                    },
                    if sought_territory.is_empty() && !territory.is_empty() {
                        territory
                    } else {
                        given_territory
                    },
                )
            },
        )
}

/// The locale Qt holds data for that it takes for a parsed one, `None` (the C locale) where it
/// holds none in the language.
///
/// The first that fits of: the locale with its likely subtags added; the locale as parsed;
/// where it has a territory, the locale without it, its likely subtags added, then as it is;
/// where it has a script, the locale without it likewise; and else the language's first
/// locale, its default. A locale fits the first of the language's locales, in Qt's order, whose
/// script and territory equal the ones it has.
fn choose((language, (script, territory)): Id) -> Option<Id> {
    let (.., locales, _) = *language;
    let default = *locales.first()?;
    let search = |(script, territory): Pair| {
        locales
            .iter()
            .find(|(held_script, held_territory)| {
                (script.is_empty() || *held_script == script)
                    && (territory.is_empty() || *held_territory == territory)
            })
            .copied()
    };
    let fits = |pair: Pair| search(likely_added(language, pair)).or_else(|| search(pair));
    let held = fits((script, territory))
        .or_else(|| {
            (!territory.is_empty())
                .then(|| fits((script, "")))
                .flatten()
        })
        .or_else(|| {
            (!script.is_empty())
                .then(|| fits(("", territory)))
                .flatten()
        })
        .unwrap_or(default);
    Some((language, held))
}

/// The BCP 47 name Qt gives a locale it holds: the language's code, then the script and the
/// territory of the shortest of the language alone, with the territory and with the script
/// whose likely form is the locale's own, the whole locale where none is; joined by `-`.
fn bcp47_name((language, (script, territory)): Id) -> String {
    let full = likely_added(language, (script, territory));
    let (script, territory) = [("", ""), ("", territory), (script, "")]
        .into_iter()
        .find(|pair| likely_added(language, *pair) == full)
        .unwrap_or((script, territory));
    let mut name = code(language).to_owned();
    for part in [script, territory] {
        if !part.is_empty() {
            name.push('-');
            name.push_str(part);
        }
    }
    name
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
    use super::*;

    /// The language of an environment of `vars`.
    fn language(vars: &[(&str, &str)]) -> String {
        shaping_language(|name| {
            vars.iter()
                .find(|(var, _)| *var == name)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    /// The tag of the locale `LANG` names alone.
    fn of(locale: &str) -> String {
        language(&[("LANG", locale)])
    }

    /// Qt's `bcp47Name()` of the environment of `vars`.
    fn name(vars: &std::collections::HashMap<&str, &str>) -> String {
        system_locale(|var| vars.get(var).map(|value| (*value).to_owned()))
            .map_or_else(|| C_LOCALE.to_owned(), bcp47_name)
    }

    /// K260's five locales, set in `LANG` and `LC_ALL`: Qt's `bcp47Name()`, measured.
    #[test]
    fn the_measured_locales_give_their_language() {
        for (locale, tag) in [
            ("en_US.UTF-8", "en"),
            ("bg_BG.UTF-8", "bg"),
            ("sr_RS.UTF-8", "sr"),
            ("mk_MK.UTF-8", "mk"),
            ("ru_RU.UTF-8", "ru"),
        ] {
            assert_eq!(language(&[("LANG", locale), ("LC_ALL", locale)]), tag);
        }
    }

    /// The locales round 7 names: Chinese by its territory, Serbian's modifier not read, the
    /// C locale under both its names.
    #[test]
    fn the_named_locales_give_qt_s_language_systems() {
        for (locale, tag) in [
            ("zh_CN", "zh"),
            ("zh_TW", "zh-TW"),
            ("zh_HK", "zh-HK"),
            ("sr_RS", "sr"),
            ("sr_RS@latin", "sr"),
            ("mk_MK", "mk"),
            ("en_US", "en"),
            ("de_AT", "de"),
            ("C", "en-POSIX"),
            ("POSIX", "en-POSIX"),
        ] {
            assert_eq!(of(locale), tag, "{locale:?}");
        }
        let austrian = std::collections::HashMap::from([("LANG", "de_AT")]);
        assert_eq!(name(&austrian), "de-AT");
    }

    /// `LC_ALL` before `LC_MESSAGES` before `LANG`, an empty one as unset; none, `C` or
    /// `POSIX` the C locale.
    #[test]
    fn lc_all_comes_before_lc_messages_before_lang() {
        let all = ("LC_ALL", "sr_RS.UTF-8");
        let messages = ("LC_MESSAGES", "mk_MK.UTF-8");
        let lang = ("LANG", "bg_BG.UTF-8");
        assert_eq!(language(&[lang, messages, all]), "sr");
        assert_eq!(language(&[lang, messages]), "mk");
        assert_eq!(language(&[lang, ("LC_ALL", ""), messages]), "mk");
        assert_eq!(language(&[lang]), "bg");
        assert_eq!(language(&[("LC_NUMERIC", "sr_RS"), lang]), "bg");
        assert_eq!(language(&[]), "en-POSIX");
        assert_eq!(language(&[("LANG", "C")]), "en-POSIX");
        assert_eq!(
            language(&[("LANG", "POSIX"), ("LANGUAGE", "sr")]),
            "en-POSIX"
        );
    }

    /// `LANGUAGE`'s first entry takes the locale's place where it names another language, or
    /// another script or territory, as Qt reads them; where it agrees with what the locale
    /// names, the locale stays.
    #[test]
    fn language_s_first_entry_where_it_contradicts() {
        let lang = ("LANG", "en_US.UTF-8");
        assert_eq!(language(&[lang, ("LANGUAGE", "sr:en")]), "sr");
        assert_eq!(language(&[lang, ("LANGUAGE", "en:sr")]), "en");
        assert_eq!(language(&[lang, ("LANGUAGE", "en_US")]), "en");
        assert_eq!(language(&[lang, ("LANGUAGE", "")]), "en");
        assert_eq!(language(&[lang, ("LANGUAGE", ":sr")]), "en");
        assert_eq!(language(&[lang, ("LANGUAGE", "eng")]), "en");
        let taiwan = ("LANG", "zh_TW.UTF-8");
        assert_eq!(language(&[taiwan, ("LANGUAGE", "zh_HK")]), "zh-HK");
        assert_eq!(language(&[taiwan, ("LANGUAGE", "zho:en")]), "zh-TW");
        assert_eq!(language(&[taiwan, ("LANGUAGE", "zh_XX")]), "zh-TW");
        assert_eq!(language(&[taiwan, ("LANGUAGE", "zh_Hans")]), "zh");
        assert_eq!(language(&[taiwan, ("LANGUAGE", "xx")]), "en-POSIX");
        let serbian = ("LANG", "sr_RS.UTF-8");
        assert_eq!(language(&[serbian, ("LANGUAGE", "srp")]), "sr");
        assert_eq!(language(&[serbian, ("LANGUAGE", "sh")]), "sr");
    }

    /// Every language has likely subtags for the language alone, its last pair, so "any
    /// language"'s are never sought; every pair's target has a script and a territory; and
    /// Chinese and Romanian are languages Qt holds locales of.
    #[test]
    fn every_language_has_likely_subtags_for_anything() {
        for language in LANGUAGES {
            let (.., likely) = *language;
            assert_eq!(
                likely.last().map(|(sought, _)| *sought),
                Some(("", "")),
                "{}",
                code(language)
            );
            for (_, (script, territory)) in likely {
                assert!(
                    !script.is_empty() && !territory.is_empty(),
                    "{}",
                    code(language)
                );
            }
        }
        for finely in FINELY {
            let held = LANGUAGES
                .iter()
                .find(|language| code(language) == *finely)
                .map(|(.., locales, _)| locales.len());
            assert!(held.is_some_and(|held| held > 0), "{finely}");
        }
    }

    /// Every locale Qt holds is its own likely form, and each language's first locale is the
    /// one its likely subtags for the language alone give (the description's D5).
    #[test]
    fn every_held_locale_is_its_own_likely_form() {
        for language in LANGUAGES {
            let (.., locales, _) = *language;
            for locale in locales {
                assert_eq!(
                    likely_added(language, *locale),
                    *locale,
                    "{}",
                    code(language)
                );
            }
            if let Some(default) = locales.first() {
                assert_eq!(likely_added(language, ("", "")), *default);
            }
        }
    }

    /// The review's names, a digit in the language code reading as a letter (`3r` `sr`, `2o`
    /// `ro`, `32p` `srp`), as Qt 6.12.1 reads them, measured.
    #[test]
    fn a_digit_in_a_language_code_reads_as_a_letter() {
        for (locale, tag) in [("3r_RS", "sr"), ("2o_MD", "ro-MD"), ("32p", "sr")] {
            assert_eq!(of(locale), tag, "{locale:?}");
            let vars = std::collections::HashMap::from([("LANG", locale)]);
            assert_eq!(name(&vars), tag, "{locale:?}");
        }
    }

    /// Every environment of `tests/fixtures/qt-shaping-language-env.txt` (the description's
    /// 186, measured on Qt 6.12.1) gives the `bcp47Name()` Qt gives.
    #[test]
    fn every_environment_gives_qt_s_name() {
        let fixture = include_str!("../../tests/fixtures/qt-shaping-language-env.txt");
        let mut rows = 0_usize;
        for line in fixture.lines().filter(|line| !line.starts_with('#')) {
            let mut fields = line.split('\t');
            let expected = fields.next().unwrap();
            let vars: std::collections::HashMap<&str, &str> = fields
                .map(|field| field.split_once('=').expect(line))
                .collect();
            assert_eq!(name(&vars), expected, "{line:?}");
            rows += 1;
        }
        assert_eq!(rows, 186);
    }

    /// The sweep (`tests/fixtures/qt-shaping-language.txt`, locale names and their tags only,
    /// generated from CLDR v48.2 and the ISO 639-3 table through the rules Qt 6.12.1 applies, as
    /// measured on it, `kde-measure/shaping-language/cldr/gen_fixture_desc.py`): every name it
    /// lists gives its tag; every code it lists (a name of two or three lowercase letters), with
    /// each territory and each script of [`TERRITORIES`] and [`SCRIPTS`], and Chinese's and
    /// Romanian's codes with each script and territory together, gives the code's tag where the
    /// name has no line of its own; and every other code of two or three letters is the C
    /// locale, alone and with a territory.
    #[test]
    fn every_locale_gives_the_fixture_s_tag() {
        let fixture = include_str!("../../tests/fixtures/qt-shaping-language.txt");
        let mut listed = std::collections::HashMap::new();
        for line in fixture.lines().filter(|line| !line.starts_with('#')) {
            let pair = line.split_once(' ');
            assert!(pair.is_some(), "{line:?}");
            if let Some((name, tag)) = pair {
                assert!(listed.insert(name, tag).is_none(), "{name:?} twice");
            }
        }
        let is_code = |name: &str| {
            (2..=3).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_lowercase())
        };
        let fine = |tag: &str| {
            super::language(tag).is_some_and(|language| FINELY.contains(&code(language)))
        };
        let mut checked = 0_usize;
        let mut fine_codes = Vec::new();
        for (code, tag) in listed.iter().filter(|(name, _)| is_code(name)) {
            let mut locales: Vec<String> = TERRITORIES
                .iter()
                .chain(SCRIPTS)
                .map(|subtag| format!("{code}_{subtag}"))
                .collect();
            if fine(code) {
                fine_codes.push(*code);
                for script in SCRIPTS {
                    locales.extend(
                        TERRITORIES
                            .iter()
                            .map(|territory| format!("{code}_{script}_{territory}")),
                    );
                }
            }
            for locale in locales {
                let expected = listed.get(locale.as_str()).unwrap_or(tag);
                assert_eq!(of(&locale), *expected, "{locale:?}");
                checked += 1;
            }
        }
        for (locale, tag) in &listed {
            assert_eq!(of(locale), *tag, "{locale:?}");
            checked += 1;
        }
        fine_codes.sort_unstable();
        assert_eq!(fine_codes, ["chi", "mo", "ro", "ron", "rum", "zh", "zho"]);
        let known: std::collections::HashSet<&str> = listed
            .keys()
            .copied()
            .filter(|name| is_code(name))
            .collect();
        let letters = || 'a'..='z';
        let two = letters().flat_map(|a| letters().map(move |b| [a, b].iter().collect()));
        let three = letters().flat_map(|a| {
            letters().flat_map(move |b| letters().map(move |c| [a, b, c].iter().collect()))
        });
        for code in two.chain(three) {
            let code: String = code;
            if !known.contains(code.as_str()) {
                assert_eq!(of(&code), C_LOCALE, "{code:?}");
                assert_eq!(of(&format!("{code}_TW")), C_LOCALE, "{code:?}");
            }
        }
        // 555 codes with 405 subtags each, 7 with 37,466 pairs, and the 4,990 names listed
        assert_eq!(checked, 492_027);
    }

    /// The process's language is read once.
    #[test]
    fn the_process_s_language_is_read_once() {
        assert!(std::ptr::eq(qt_shaping_language(), qt_shaping_language()));
    }
}
