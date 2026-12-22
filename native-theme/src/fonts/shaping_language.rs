//! The language KDE's Qt hands its shaper on Unix (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
//! K260): the BCP 47 name of the system locale, which Qt makes from the environment as
//! qtbase v6.12.1 does (`qlocale_unix.cpp` `QSystemLocale::fallbackLocale` and `contradicts`,
//! `qlocale.cpp` `qt_splitLocaleName`, `QLocaleId::fromName`, `QLocalePrivate::codeToLanguage`,
//! `QLocaleData::findLocaleIndex`, `QLocaleId::withLikelySubtagsAdded` and
//! `withLikelySubtagsRemoved`, `QLocalePrivate::bcp47Name`; read for behaviour, nothing taken
//! from them), with Qt's tables (`qt_locales`).

mod qt_locales;

use std::sync::OnceLock;

use qt_locales::{FINELY, Finely, LANGUAGES, Pair, SCRIPTS, TERRITORIES};

/// The name Qt gives the C locale (`QLocalePrivate::bcp47Name`).
const C_LOCALE: &str = "en-POSIX";

/// The BCP 47 language to shape every text in on Unix as KDE's Qt shapes it (K260): one that
/// makes harfrust choose the OpenType language systems HarfBuzz chooses for the name of the
/// system locale, which Qt hands it (`QLocale().bcp47Name()`, with no `QLocale::setDefault`).
/// The language turns on a face's `locl` substitutions: under a Serbian or a Macedonian locale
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
///   then a script where the part is one of Qt's script codes in its own case (`Hant`, not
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

/// [`qt_shaping_language`]'s rule over the environment `var` gives.
fn shaping_language(var: impl Fn(&str) -> Option<String>) -> String {
    let set = |name: &str| var(name).filter(|value| !value.is_empty());
    let Some(locale) = set("LC_ALL")
        .or_else(|| set("LC_MESSAGES"))
        .or_else(|| set("LANG"))
    else {
        return C_LOCALE.to_owned();
    };
    if locale == "C" || locale == "POSIX" {
        return C_LOCALE.to_owned();
    }
    let first =
        set("LANGUAGE").map(|language| language.split(':').next().unwrap_or_default().to_owned());
    match first {
        Some(maybe) if contradicts(&maybe, &locale) => tag(&maybe),
        _ => tag(&locale),
    }
}

/// Whether `maybe`, from `LANGUAGE`, names another language than `known`, or a script or a
/// territory other than `known`'s (`contradicts` in `qlocale_unix.cpp`).
fn contradicts(maybe: &str, known: &str) -> bool {
    if maybe.is_empty() {
        return false;
    }
    let maybe = Id::from_name(maybe);
    let known = Id::from_name(known);
    let agrees = |mine: Option<&str>, theirs: Option<&str>| mine.is_none() || mine == theirs;
    !(maybe.language == known.language
        && agrees(maybe.territory, known.territory)
        && agrees(maybe.script, known.script))
}

/// The tag [`qt_shaping_language`] gives for the locale Qt names `name`.
fn tag(name: &str) -> String {
    let id = Id::from_name(name);
    let Some(code) = id
        .language
        .and_then(|index| LANGUAGES.get(index))
        .filter(|language| language.3)
        .map(language_code)
    else {
        return C_LOCALE.to_owned();
    };
    match FINELY.iter().find(|finely| finely.language == code) {
        Some(finely) => {
            let (script, territory) = finely.reduced(finely.locale(id.script, id.territory));
            [Some(code), script, territory]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("-")
        }
        None => code.to_owned(),
    }
}

/// A locale as Qt reads a name (`QLocaleId`): a language (an index into [`LANGUAGES`]; `None`
/// for the C locale), a script and a territory Qt knows, `None` where it reads none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Id {
    language: Option<usize>,
    script: Option<&'static str>,
    territory: Option<&'static str>,
}

impl Id {
    /// The C locale.
    const C: Self = Self {
        language: None,
        script: None,
        territory: None,
    };

    /// `name` read as `QLocaleId::fromName` reads it.
    fn from_name(name: &str) -> Self {
        let Some((language, script, territory)) = split(name) else {
            return Self::C;
        };
        if territory.is_some_and(|territory| territory.eq_ignore_ascii_case("POSIX")) {
            return Self::C;
        }
        let Some(language) = language_index(language) else {
            return Self::C;
        };
        Self {
            language: Some(language),
            script: script.and_then(known_script),
            territory: territory.and_then(known_territory),
        }
    }
}

/// `name`'s language, script and territory as `qt_splitLocaleName` splits it; `None` where
/// it has no language of two or three ASCII letters or digits.
fn split(name: &str) -> Option<(&str, Option<&str>, Option<&str>)> {
    /// The part read next.
    enum Next {
        Language,
        Script,
        Territory,
    }
    let mut rest = name;
    let mut next = Some(Next::Language);
    let (mut language, mut script, mut territory) = (None, None, None);
    while let Some(part) = next.take().filter(|_| !rest.is_empty()) {
        let (tag, after) = match rest.split_once(['_', '-', '.', '@']) {
            Some((tag, after)) => (tag, Some(after)),
            None => (rest, None),
        };
        if tag.is_empty() || !tag.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            break;
        }
        rest = after.unwrap_or_default();
        match part {
            Next::Language => {
                if !(2..=3).contains(&tag.len()) {
                    return None;
                }
                language = Some(tag);
                next = after.map(|_| Next::Script);
            }
            Next::Script if SCRIPTS.contains(&tag) => {
                script = Some(tag);
                next = after.map(|_| Next::Territory);
            }
            Next::Script | Next::Territory => territory = Some(tag),
        }
    }
    language.map(|language| (language, script, territory))
}

/// The index in [`LANGUAGES`] of the language whose code `code` is, as
/// `QLocalePrivate::codeToLanguage` finds it: a two-letter code among the part 1 codes, then
/// the old codes; a three-letter one among the part 2B codes, then the part 3 codes.
fn language_index(code: &str) -> Option<usize> {
    let code = code.to_ascii_lowercase();
    let find =
        |part: fn(&(&'static str, &'static str, &'static str, bool)) -> &'static str,
         code: &str| { LANGUAGES.iter().position(|language| part(language) == code) };
    match code.len() {
        2 => find(|language| language.0, &code).or_else(|| {
            let current = match code.as_str() {
                "no" => "nb",
                "tl" => "fil",
                "sh" => "sr",
                "mo" => "ro",
                "iw" => "he",
                "in" => "id",
                "ji" => "yi",
                _ => return None,
            };
            LANGUAGES
                .iter()
                .position(|language| language_code(language) == current)
        }),
        3 => find(|language| language.1, &code).or_else(|| find(|language| language.2, &code)),
        _ => None,
    }
}

/// The code Qt names a language with (`QLocaleId::name`): its part 1 code, else its part 2B
/// code, else its part 3 code.
fn language_code(language: &(&'static str, &'static str, &'static str, bool)) -> &'static str {
    [language.0, language.1]
        .into_iter()
        .find(|code| !code.is_empty())
        .unwrap_or(language.2)
}

/// `tag` where it is one of Qt's scripts but its "any script" (`QLocalePrivate::codeToScript`
/// of a script `split` found, which is in Qt's own case).
fn known_script(tag: &str) -> Option<&'static str> {
    SCRIPTS
        .iter()
        .skip(1)
        .copied()
        .find(|script| *script == tag)
}

/// `tag` in upper case where it is one of Qt's territories but its "any territory"
/// (`QLocalePrivate::codeToTerritory`).
fn known_territory(tag: &str) -> Option<&'static str> {
    TERRITORIES
        .iter()
        .skip(1)
        .copied()
        .find(|territory| territory.eq_ignore_ascii_case(tag))
}

/// A script and a territory, `None` where none.
type Subtags = (Option<&'static str>, Option<&'static str>);

/// `Some` of `code`, `None` where it is empty.
fn stated(code: &'static str) -> Option<&'static str> {
    Some(code).filter(|code| !code.is_empty())
}

impl Finely {
    /// The script and the territory `withLikelySubtagsAdded` gives this language with
    /// `script` and `territory`: the first of its likely subtags whose script and territory
    /// sought are each any or the one given, with the given ones kept where it seeks any. Each
    /// of these languages has likely subtags for any script and territory, which every id
    /// matches, so the other languages' ones are never reached.
    fn likely_added(&self, (script, territory): Subtags) -> Subtags {
        self.likely
            .iter()
            .find(|((sought_script, sought_territory), _)| {
                let accepts = |sought: &'static str, given: Option<&str>| {
                    stated(sought).is_none_or(|sought| Some(sought) == given)
                };
                accepts(sought_script, script) && accepts(sought_territory, territory)
            })
            .map_or(
                (script, territory),
                |((sought_script, sought_territory), (to_script, to_territory))| {
                    (
                        script
                            .filter(|_| sought_script.is_empty())
                            .or(stated(to_script)),
                        territory
                            .filter(|_| sought_territory.is_empty())
                            .or(stated(to_territory)),
                    )
                },
            )
    }

    /// The first of Qt's locales of this language that has `script` and `territory`, where
    /// stated (`findLocaleIndexById`).
    fn find(&self, (script, territory): Subtags) -> Option<Pair> {
        self.locales
            .iter()
            .copied()
            .find(|(locale_script, locale_territory)| {
                script.is_none_or(|script| script == *locale_script)
                    && territory.is_none_or(|territory| territory == *locale_territory)
            })
    }

    /// Qt's locale of this language for `script` and `territory` (`findLocaleIndex`): the
    /// locale of the likely subtags, else the first that has them, else those of each with the
    /// territory and then the script left out, else Qt's first locale of the language.
    fn locale(&self, script: Option<&'static str>, territory: Option<&'static str>) -> Pair {
        let given = (script, territory);
        let added = self.likely_added(given);
        let mut candidates = vec![added, given];
        if territory.is_some() {
            candidates.extend([self.likely_added((script, None)), (script, None)]);
        }
        if script.is_some() {
            candidates.extend([self.likely_added((None, territory)), (None, territory)]);
        }
        candidates
            .into_iter()
            .find_map(|candidate| self.find(candidate))
            .or_else(|| self.locales.first().copied())
            .unwrap_or_default()
    }

    /// The script and the territory Qt names `locale` with (`withLikelySubtagsRemoved`): none
    /// where the language's likely subtags give the locale's, else the territory alone, else
    /// the script alone, where those give them, else both.
    fn reduced(&self, (script, territory): Pair) -> Subtags {
        let (script, territory) = (stated(script), stated(territory));
        let full = self.likely_added((script, territory));
        if self.likely_added((None, None)) == full {
            (None, None)
        } else if territory.is_some() && self.likely_added((None, territory)) == full {
            (None, territory)
        } else if script.is_some() && self.likely_added((script, None)) == full {
            (script, None)
        } else {
            full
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
            ("C", "en-POSIX"),
            ("POSIX", "en-POSIX"),
        ] {
            assert_eq!(of(locale), tag, "{locale:?}");
        }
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

    /// Every language Chinese and Romanian have likely subtags for any script and territory,
    /// last, so `Finely::likely_added` never needs another language's.
    #[test]
    fn each_finely_split_language_has_likely_subtags_for_anything() {
        for finely in FINELY {
            assert_eq!(
                finely.likely.last().map(|(sought, _)| *sought),
                Some(("", ""))
            );
            assert!(
                LANGUAGES
                    .iter()
                    .any(|language| language.3 && language_code(language) == finely.language)
            );
        }
    }

    /// The sweep (`tests/fixtures/qt-shaping-language.txt`, locale names and their tags only,
    /// generated from CLDR v48.2 and the ISO 639-3 table through an emulation of the rules Qt
    /// 6.12.1 applies, `kde-measure/shaping-language/cldr/gen_fixture.py`): every name it lists
    /// gives its tag; every code it lists (a name of two or three lowercase letters), with each
    /// territory and each script of [`TERRITORIES`] and [`SCRIPTS`], and Chinese's and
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
        let fine = |code: &str| {
            language_index(code)
                .and_then(|index| LANGUAGES.get(index))
                .map(language_code)
                .is_some_and(|language| FINELY.iter().any(|finely| finely.language == language))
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
        // 555 codes with 405 subtags each, 7 with 37,466 pairs, and the 4,896 names listed
        assert_eq!(checked, 491_933);
    }

    /// The process's language is read once.
    #[test]
    fn the_process_s_language_is_read_once() {
        assert!(std::ptr::eq(qt_shaping_language(), qt_shaping_language()));
    }
}
