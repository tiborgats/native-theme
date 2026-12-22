//! The language KDE's Qt hands its shaper on Unix (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
//! K260): the BCP 47 name of the system locale, which Qt makes from the environment as
//! qtbase v6.12.1 does (`qlocale_unix.cpp` `QSystemLocale::fallbackLocale`, `qlocale.cpp`
//! `qt_splitLocaleName`, `QLocaleId::fromName`, `QLocalePrivate::bcp47Name`; read for behaviour,
//! nothing taken from them).

use std::sync::OnceLock;

/// The name Qt gives the C locale (`QLocalePrivate::bcp47Name`).
const C_LOCALE: &str = "en-POSIX";

/// The BCP 47 language KDE's Qt hands HarfBuzz to shape every text with on Unix (K260): the
/// name of the system locale (`QLocale().bcp47Name()`, with no `QLocale::setDefault`), which
/// turns on a face's `locl` substitutions for that language: under a Serbian or a Macedonian
/// locale Noto Sans draws б in its local form, a little wider (measured: under en, bg and ru
/// nothing changes). A caller that measures a text as Qt does
/// ([`qt_bounding_width`](super::qt_bounding_width), [`qt_natural_width`](super::qt_natural_width))
/// shapes it in this language: with harfrust, `UnicodeBuffer::set_language` of it parsed. Read
/// from the environment once, as Qt reads it once.
///
/// The locale is the first set of `LC_ALL`, `LC_MESSAGES` and `LANG`; where none is set, or it
/// is `C` or `POSIX`, the C locale, `en-POSIX`. Otherwise the first entry of `LANGUAGE` (up to
/// a `:`) takes its place where it names another language, or another script or territory
/// than the locale names. The name is read as Qt reads one: its parts split at `_`, `-`, `.`
/// and `@`, a language of two or three letters, then a script of four letters or a territory,
/// then a territory; the codeset and a modifier (`.UTF-8`, `@latin`) are not read. A name whose
/// language is not two or three ASCII letters is the C locale. The tag is the
/// language in lower case, the script capitalised and the territory in upper case, joined by
/// `-`: `sr-RS` for `sr_RS.UTF-8`.
///
/// Two steps are Qt's tables', which this does not hold, and are taken more simply:
/// - Qt compares the two languages by its codes, where `srp` is `sr`, and makes a code it does
///   not know the C locale; here two codes are the same language where they are the same
///   letters, and every code of two or three letters is kept.
/// - Qt's name drops the script and the territory that are the language's likely ones
///   (CLDR's likely subtags: `sr` for `sr_RS`, `en` for `en_US`; not measured for others);
///   here they are kept. HarfBuzz (harfrust 0.15.0 `tag.rs` `tags_from_language`, `tag_table.rs`)
///   chooses a face's language system by the language alone but for the Chinese languages, whose
///   script and territory it reads (`zh-TW`, `zh-HK`, `zh-Hant`), and those Qt keeps where they
///   are not the likely ones; so both names choose the same language systems where Qt's likely
///   subtags are CLDR's.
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
    let known = Name::parse(&locale);
    let first = set("LANGUAGE").map(|language| {
        let end = language.find(':').unwrap_or(language.len());
        language.get(..end).unwrap_or_default().to_owned()
    });
    let chosen = match first {
        Some(maybe) if !maybe.is_empty() && Name::parse(&maybe).contradicts(&known) => {
            Name::parse(&maybe)
        }
        _ => known,
    };
    chosen.tag()
}

/// A locale name's parts as Qt splits it; no language for a name Qt reads as the C locale.
#[derive(Debug, Default, PartialEq, Eq)]
struct Name {
    language: Option<String>,
    script: Option<String>,
    territory: Option<String>,
}

impl Name {
    /// `name` split as `qt_splitLocaleName` splits it.
    fn parse(name: &str) -> Self {
        let mut tags = name.split(['_', '-', '.', '@']);
        let valid = |tag: &&str| !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric());
        let Some(language) = tags
            .next()
            .filter(valid)
            .filter(|tag| (2..=3).contains(&tag.len()))
            .filter(|tag| tag.chars().all(|c| c.is_ascii_alphabetic()))
        else {
            return Self::default();
        };
        let mut out = Self {
            language: Some(language.to_ascii_lowercase()),
            ..Self::default()
        };
        if let Some(tag) = tags.next().filter(valid) {
            if tag.len() == 4 && tag.chars().all(|c| c.is_ascii_alphabetic()) {
                out.script = Some(capitalised(tag));
                out.territory = tags.next().filter(valid).map(str::to_ascii_uppercase);
            } else {
                out.territory = Some(tag.to_ascii_uppercase());
            }
        }
        out
    }

    /// Whether this name, from `LANGUAGE`, names another language than `known`, or a script or
    /// territory other than `known`'s (`contradicts` in `qlocale_unix.cpp`).
    fn contradicts(&self, known: &Self) -> bool {
        let differs = |mine: &Option<String>, theirs: &Option<String>| {
            mine.as_ref()
                .is_some_and(|mine| Some(mine) != theirs.as_ref())
        };
        self.language.is_none()
            || self.language != known.language
            || differs(&self.script, &known.script)
            || differs(&self.territory, &known.territory)
    }

    /// The BCP 47 tag of this name; the C locale's where it names no language.
    fn tag(&self) -> String {
        let Some(language) = &self.language else {
            return C_LOCALE.to_owned();
        };
        [
            Some(language),
            self.script.as_ref(),
            self.territory.as_ref(),
        ]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("-")
    }
}

/// `tag` with its first letter in upper case and the rest in lower case, as a script code is
/// written.
fn capitalised(tag: &str) -> String {
    let lower = tag.to_ascii_lowercase();
    let mut chars = lower.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_ascii_uppercase().to_string() + chars.as_str()
    })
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

    /// K260's five locales, set in `LANG` and `LC_ALL` (measured: Qt's `bcp47Name()` en, bg,
    /// sr, mk, ru, each the language of these tags).
    #[test]
    fn the_measured_locales_give_their_language() {
        for (locale, tag) in [
            ("en_US.UTF-8", "en-US"),
            ("bg_BG.UTF-8", "bg-BG"),
            ("sr_RS.UTF-8", "sr-RS"),
            ("mk_MK.UTF-8", "mk-MK"),
            ("ru_RU.UTF-8", "ru-RU"),
        ] {
            assert_eq!(language(&[("LANG", locale), ("LC_ALL", locale)]), tag);
        }
    }

    /// `LC_ALL` before `LC_MESSAGES` before `LANG`, an empty one as unset; none, `C` or
    /// `POSIX` the C locale.
    #[test]
    fn lc_all_comes_before_lc_messages_before_lang() {
        let all = ("LC_ALL", "sr_RS.UTF-8");
        let messages = ("LC_MESSAGES", "mk_MK.UTF-8");
        let lang = ("LANG", "bg_BG.UTF-8");
        assert_eq!(language(&[lang, messages, all]), "sr-RS");
        assert_eq!(language(&[lang, messages]), "mk-MK");
        assert_eq!(language(&[lang, ("LC_ALL", ""), messages]), "mk-MK");
        assert_eq!(language(&[lang]), "bg-BG");
        assert_eq!(language(&[("LC_NUMERIC", "sr_RS"), lang]), "bg-BG");
        assert_eq!(language(&[]), "en-POSIX");
        assert_eq!(language(&[("LANG", "C")]), "en-POSIX");
        assert_eq!(
            language(&[("LANG", "POSIX"), ("LANGUAGE", "sr")]),
            "en-POSIX"
        );
    }

    /// `LANGUAGE`'s first entry takes the locale's place where it names another language, or
    /// another script or territory; where it agrees with what the locale names, the locale
    /// stays.
    #[test]
    fn language_s_first_entry_where_it_contradicts() {
        let lang = ("LANG", "en_US.UTF-8");
        assert_eq!(language(&[lang, ("LANGUAGE", "sr:en")]), "sr");
        assert_eq!(language(&[lang, ("LANGUAGE", "en:sr")]), "en-US");
        assert_eq!(language(&[lang, ("LANGUAGE", "en_GB:en")]), "en-GB");
        assert_eq!(language(&[lang, ("LANGUAGE", "en_US")]), "en-US");
        assert_eq!(language(&[lang, ("LANGUAGE", "")]), "en-US");
        assert_eq!(language(&[lang, ("LANGUAGE", ":sr")]), "en-US");
    }

    /// A name read as Qt splits it: the codeset and the modifier not read, a script of four
    /// letters, the cases normalised; a name without a language of two or three letters the
    /// C locale.
    #[test]
    fn a_name_is_split_as_qt_splits_it() {
        for (locale, tag) in [
            ("sr_RS@latin", "sr-RS"),
            ("zh_TW.Big5", "zh-TW"),
            ("ZH_hant_tw", "zh-Hant-TW"),
            ("de", "de"),
            ("ast_ES.UTF-8", "ast-ES"),
            ("english", "en-POSIX"),
            ("_US", "en-POSIX"),
            ("é_FR", "en-POSIX"),
        ] {
            assert_eq!(language(&[("LANG", locale)]), tag, "{locale:?}");
        }
    }

    /// The process's language is read once.
    #[test]
    fn the_process_s_language_is_read_once() {
        assert!(std::ptr::eq(qt_shaping_language(), qt_shaping_language()));
    }
}
