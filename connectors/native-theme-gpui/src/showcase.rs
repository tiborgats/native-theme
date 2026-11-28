//! Layer 2 of the theme contracts: the showcase exercises every builder
//! (spec §6a.4).
//!
//! Test-only. A builder nobody demonstrates is a builder nobody has looked at,
//! which is how `geometry::dialog` carried a wrong radius and
//! `geometry::menu_item` a wrong doc comment for two releases. The showcase's
//! files are read with `include_str!` -- paths known at compile time, so no
//! test has to find a file at run time -- and so are the two modules whose
//! surface it must cover, because a list written out here would be one more
//! thing to forget: the names come from the `pub fn` lines of `geometry.rs`
//! and `variants.rs` themselves. The list of showcase files *is* written out,
//! because `include_str!` needs a literal; `the_gates_read_every_showcase_file`
//! holds it to the directory.
//!
//! What counts as exercising a builder is a reference to it by path in code,
//! with or without an argument list: the showcase passes several of them as
//! function items (`.native(cx, geometry::button)`), which is a call at one
//! remove. Comments and string literals are removed first, because the
//! showcase names builders in both -- every widget's Widget Info says which
//! builder shaped it -- and a note about a builder is not a use of it. That is
//! the opposite of what `scripts/check_widget_coverage.py` does with the same
//! files, and for the opposite reason: a widget is often reached through an
//! extension method and its name appears only in the section label, while a
//! builder is always called by path.

/// Every `.rs` file of the showcase, as (path under
/// `examples/showcase-gpui/`, contents). Each gate reads them one at a time,
/// so a line number it reports is a line number in the file it names.
const SHOWCASE_FILES: &[(&str, &str)] = &[
    ("app.rs", include_str!("../examples/showcase-gpui/app.rs")),
    (
        "chrome.rs",
        include_str!("../examples/showcase-gpui/chrome.rs"),
    ),
    ("demo.rs", include_str!("../examples/showcase-gpui/demo.rs")),
    (
        "elements.rs",
        include_str!("../examples/showcase-gpui/elements.rs"),
    ),
    ("host.rs", include_str!("../examples/showcase-gpui/host.rs")),
    (
        "info/buttons.rs",
        include_str!("../examples/showcase-gpui/info/buttons.rs"),
    ),
    (
        "info/charts.rs",
        include_str!("../examples/showcase-gpui/info/charts.rs"),
    ),
    (
        "info/chrome.rs",
        include_str!("../examples/showcase-gpui/info/chrome.rs"),
    ),
    (
        "info/data.rs",
        include_str!("../examples/showcase-gpui/info/data.rs"),
    ),
    (
        "info/feedback.rs",
        include_str!("../examples/showcase-gpui/info/feedback.rs"),
    ),
    (
        "info/icons.rs",
        include_str!("../examples/showcase-gpui/info/icons.rs"),
    ),
    (
        "info/inputs.rs",
        include_str!("../examples/showcase-gpui/info/inputs.rs"),
    ),
    (
        "info/layout.rs",
        include_str!("../examples/showcase-gpui/info/layout.rs"),
    ),
    (
        "info/leaves.rs",
        include_str!("../examples/showcase-gpui/info/leaves.rs"),
    ),
    (
        "info/mod.rs",
        include_str!("../examples/showcase-gpui/info/mod.rs"),
    ),
    (
        "info/overlays.rs",
        include_str!("../examples/showcase-gpui/info/overlays.rs"),
    ),
    (
        "info/registry.rs",
        include_str!("../examples/showcase-gpui/info/registry.rs"),
    ),
    (
        "info/text.rs",
        include_str!("../examples/showcase-gpui/info/text.rs"),
    ),
    (
        "info/theme_map.rs",
        include_str!("../examples/showcase-gpui/info/theme_map.rs"),
    ),
    (
        "info/typography.rs",
        include_str!("../examples/showcase-gpui/info/typography.rs"),
    ),
    (
        "inspector.rs",
        include_str!("../examples/showcase-gpui/inspector.rs"),
    ),
    ("main.rs", include_str!("../examples/showcase-gpui/main.rs")),
    (
        "pages/basic.rs",
        include_str!("../examples/showcase-gpui/pages/basic.rs"),
    ),
    (
        "pages/buttons.rs",
        include_str!("../examples/showcase-gpui/pages/buttons.rs"),
    ),
    (
        "pages/charts.rs",
        include_str!("../examples/showcase-gpui/pages/charts.rs"),
    ),
    (
        "pages/data.rs",
        include_str!("../examples/showcase-gpui/pages/data.rs"),
    ),
    (
        "pages/feedback.rs",
        include_str!("../examples/showcase-gpui/pages/feedback.rs"),
    ),
    (
        "pages/icons.rs",
        include_str!("../examples/showcase-gpui/pages/icons.rs"),
    ),
    (
        "pages/inputs.rs",
        include_str!("../examples/showcase-gpui/pages/inputs.rs"),
    ),
    (
        "pages/layout.rs",
        include_str!("../examples/showcase-gpui/pages/layout.rs"),
    ),
    (
        "pages/mod.rs",
        include_str!("../examples/showcase-gpui/pages/mod.rs"),
    ),
    (
        "pages/overlays.rs",
        include_str!("../examples/showcase-gpui/pages/overlays.rs"),
    ),
    (
        "pages/theme_map.rs",
        include_str!("../examples/showcase-gpui/pages/theme_map.rs"),
    ),
    (
        "pages/typography.rs",
        include_str!("../examples/showcase-gpui/pages/typography.rs"),
    ),
    (
        "speech.rs",
        include_str!("../examples/showcase-gpui/speech.rs"),
    ),
    (
        "support.rs",
        include_str!("../examples/showcase-gpui/support.rs"),
    ),
    (
        "tests.rs",
        include_str!("../examples/showcase-gpui/tests.rs"),
    ),
];

/// The showcase's own test module.
///
/// Everything in it is test code: it builds widgets and calls builders for
/// reasons that have nothing to do with a demo, so the gates that measure
/// what the showcase shows its reader leave it out. The gates that ask what
/// the showcase does *at all* -- which builders it calls, which colours it
/// paints -- read it too.
const TEST_MODULE: &str = "tests.rs";

/// The showcase files that hold demos: every one but the test module.
fn demo_files() -> impl Iterator<Item = (&'static str, &'static str)> {
    SHOWCASE_FILES
        .iter()
        .copied()
        .filter(|(path, _)| *path != TEST_MODULE)
}

/// The functions the 0.8.0 builders hand the theme's values to, which
/// [`text_builders`] follows from next/builders.rs.
const GEOMETRY: &str = include_str!("geometry.rs");
/// The module whose public surface the showcase must cover beside
/// next/geometry.rs's builders.
const VARIANTS: &str = include_str!("variants.rs");

/// The 0.8.0 model's builders, `next::geometry`, whose notes
/// `NEXT_GEOMETRY_NOTES` holds.
const NEXT_GEOMETRY: &str = include_str!("next/geometry.rs");

/// The 0.8.0 model's variants, `next::variants`.
const NEXT_VARIANTS: &str = include_str!("next/variants.rs");

/// The bodies of the 0.8.0 builders and variants, which `next::geometry`'s
/// `builders!` entries and `next::variants`' functions call by their names.
const NEXT_BUILDERS: &str = include_str!("next/builders.rs");

/// The builders `next/geometry.rs` declares: each `pub fn` and each entry
/// `name -> Type;` of its `builders!` invocation, which declares one apiece,
/// the entries' doc comments aside.
fn next_builder_fns(source: &str) -> Vec<&str> {
    let mut names = public_fns(source);
    let invoked = source
        .split_once("\nbuilders! {\n")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .map_or("", |(entries, _)| entries);
    names.extend(
        invoked
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("//"))
            .filter_map(|line| line.split_once(" -> "))
            .map(|(name, _)| name),
    );
    names
}

/// The fewest builders [`next_builder_fns`] reads from `next/geometry.rs`:
/// the 51 entries of its `builders!` invocation and its 11 explicit
/// functions, so a scan that reads none of either fails the tests that
/// walk them.
const LEAST_NEXT_BUILDERS: usize = 62;

/// The fewest builders of next/geometry.rs [`text_builders`] finds to set a
/// font's text: the 18 it found among geometry.rs's 0.7.2 builders, which
/// bore the same names, before they went.
const LEAST_TEXT_BUILDERS: usize = 18;

/// Every `.rs` file of the example is one the gates read.
#[test]
fn the_gates_read_every_showcase_file() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/showcase-gpui");
    let mut on_disk = Vec::new();
    collect_rs(&dir, &dir, &mut on_disk);
    on_disk.sort();
    let mut listed: Vec<String> = SHOWCASE_FILES
        .iter()
        .map(|(p, _)| (*p).to_string())
        .collect();
    listed.sort();
    assert!(
        !on_disk.is_empty(),
        "no showcase files found under {}",
        dir.display()
    );
    assert_eq!(
        listed, on_disk,
        "SHOWCASE_FILES and the example directory disagree"
    );
}

/// Every `.rs` file under `dir`, as a path relative to `root` written with
/// `/`, appended to `out`.
fn collect_rs(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(root, &path, out);
        } else if path.extension().is_some_and(|e| e == "rs")
            && let Ok(rel) = path.strip_prefix(root)
        {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The names of a module's top-level `pub fn` items, in source order.
///
/// Only column-zero declarations, which is every public builder: one nested
/// inside a function or a test module is not part of the module's surface.
fn public_fns(source: &str) -> Vec<&str> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .map(|rest| {
            let end = match rest.find(|c: char| !c.is_alphanumeric() && c != '_') {
                Some(ix) => ix,
                None => rest.len(),
            };
            &rest[..end]
        })
        .collect()
}

/// `source` with its `//` line comments and its string literals removed, the
/// code around them untouched and its line breaks kept.
///
/// Scanning has to know where a string begins and ends either way: the
/// showcase holds URLs and a raw string of Rust source with doc comments in
/// it, and a `//` inside either is not a comment -- dropping the rest of those
/// lines would hide the code that follows them.
///
/// A removed span leaves its newlines behind, so a line number in the result
/// is a line number in the file: `the_showcase_hardcodes_no_style_values`
/// names the line it found something on, and the showcase holds a multi-line
/// raw string.
fn without_comments_or_strings(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(next) = rest.find(['/', '"', 'r', '\'']) {
        let (before, from) = rest.split_at(next);
        out.push_str(before);
        if let Some(after) = from.strip_prefix("//") {
            rest = match after.find('\n') {
                Some(ix) => &after[ix..],
                None => "",
            };
        } else if let Some(len) = char_literal_len(from) {
            // Kept as written: a char literal is code, and `'"'` or `'/'`
            // would otherwise open a string or a comment that never closes.
            out.push_str(&from[..len]);
            rest = &from[len..];
        } else if let Some(body) = from.strip_prefix('"') {
            let end = end_of_string(body, "\"");
            push_newlines_of(&mut out, &body[..end]);
            rest = &body[end..];
        } else if let Some(hashes) = raw_string_hashes(from) {
            let open = hashes + 2;
            let close = format!("\"{}", "#".repeat(hashes));
            let end = match from[open..].find(&close) {
                Some(ix) => open + ix + close.len(),
                None => from.len(),
            };
            push_newlines_of(&mut out, &from[..end]);
            rest = &from[end..];
        } else {
            let end = char_len(from);
            out.push_str(&from[..end]);
            rest = &from[end..];
        }
    }
    out.push_str(rest);
    out
}

/// Keep the line breaks of a span that is being removed, so what follows it
/// stays on the line it is written on.
fn push_newlines_of(out: &mut String, removed: &str) {
    out.extend(removed.chars().filter(|c| *c == '\n'));
}

/// The number of `#`s of a raw string starting at `from`, or `None` if `from`
/// does not start one.
fn raw_string_hashes(from: &str) -> Option<usize> {
    let after_r = from.strip_prefix('r')?;
    let hashes = after_r.len() - after_r.trim_start_matches('#').len();
    after_r[hashes..].starts_with('"').then_some(hashes)
}

/// The byte length of the char literal starting at `from`, or `None` when the
/// `'` opens a lifetime instead.
///
/// `'a`, `'_` and `'static` are lifetimes and must fall through untouched;
/// `'"'` and `'/'` are literals whose contents would otherwise be read as the
/// start of a string or a comment. `scripts/check_widget_coverage.py` draws
/// the same distinction, and the same way.
fn char_literal_len(from: &str) -> Option<usize> {
    let body = from.strip_prefix('\'')?;
    if let Some(escaped) = body.strip_prefix('\\') {
        // `'\n'`, `'\''`, `'\u{2026}'`: past the escape's own first character,
        // then to the closing quote.
        let skip = char_len(escaped);
        let end = escaped[skip..].find('\'')?;
        return Some("'\\".len() + skip + end + "'".len());
    }
    let first = body.chars().next()?;
    body[first.len_utf8()..]
        .starts_with('\'')
        .then_some("'".len() + first.len_utf8() + "'".len())
}

/// The byte length of the first character of `s`, or 0 when it is empty.
fn char_len(s: &str) -> usize {
    match s.chars().next() {
        Some(c) => c.len_utf8(),
        None => 0,
    }
}

/// The offset just past the closing `delim` of a string body, escapes honoured.
fn end_of_string(body: &str, delim: &str) -> usize {
    let mut ix = 0;
    while ix < body.len() {
        let tail = &body[ix..];
        if tail.starts_with('\\') {
            ix += tail.chars().take(2).map(char::len_utf8).sum::<usize>();
        } else if tail.starts_with(delim) {
            return ix + delim.len();
        } else {
            ix += char_len(tail);
        }
    }
    ix
}

/// Whether `haystack` references `module::name` as a path of its own.
///
/// Both ends are checked. After the name, so that `geometry::input` is not
/// satisfied by `geometry::input_height`; before the module, so that it is not
/// satisfied by `my_geometry::input` either. A `:` before the module is fine
/// and deliberate: `native_theme_gpui::geometry::input` is the same builder,
/// written out.
fn references(haystack: &str, module: &str, name: &str) -> bool {
    let path = format!("{module}::{name}");
    haystack.match_indices(&path).any(|(ix, _)| {
        let before_is_boundary = haystack[..ix]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let after_is_boundary = haystack[ix + path.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        before_is_boundary && after_is_boundary
    })
}

/// Spec §6a.4: every builder of `next::geometry` and every public `variants`
/// function is exercised by the showcase.
#[test]
fn the_showcase_exercises_every_builder() {
    let sources: Vec<String> = SHOWCASE_FILES
        .iter()
        .map(|(_, text)| without_comments_or_strings(text))
        .collect();
    let mut missing = Vec::new();
    let mut checked = 0usize;
    let mut variants = public_fns(VARIANTS);
    variants.extend(public_fns(NEXT_VARIANTS));
    variants.sort_unstable();
    variants.dedup();
    for (module, declared, least) in [
        (
            "geometry",
            next_builder_fns(NEXT_GEOMETRY),
            LEAST_NEXT_BUILDERS,
        ),
        ("variants", variants, 1),
    ] {
        assert!(
            declared.len() >= least,
            "{} builders found for {module}, at least {least} expected, so this test \
             would pass vacuously",
            declared.len()
        );
        for name in declared {
            checked += 1;
            if !sources
                .iter()
                .any(|source| references(source, module, name))
            {
                missing.push(format!("{module}::{name}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{} of {checked} builders are never used in examples/showcase-gpui/, \
         so nothing demonstrates them: {}",
        missing.len(),
        missing.join(", ")
    );
}

/// The showcase's helpers that read the 0.7.2 theme, gone with the move to
/// the 0.8.0 model, which no showcase file names again.
const OLD_MODEL_READS: &[&str] = &[
    "old_native",
    "old_resolved",
    "native_value",
    "native_geometry",
    "native_color",
    "native_info",
    "keep_old_beside_next",
    "GEOMETRY_NOTES",
    "OldModel",
    "resolved_theme",
    "OldChoice",
    "OldResolved",
    "keep_system",
    "keep_preset",
    "unread_font",
    "old_resolution_context",
    "resolution_context_for_test",
];

/// The 0.7.2 model's reads and installs of a theme, which no showcase file
/// reads through a path other than the 0.8.0 model's ([`is_next_path`]): the
/// desktop's theme (`SystemTheme`, `apply_system_theme`, the connector's
/// `from_system`), a preset loaded or resolved (`Theme::preset`,
/// `Theme::from_toml`, the connector's `from_preset`, `resolve_with`,
/// `into_resolved`, `ResolutionContext`, the resolved `native_theme::Resolved`,
/// `ResolvedTheme` and its `ResolvedFontSpec`), its modes (`ThemeMode`,
/// `ColorMode`), the connector's installs of it (`to_theme`,
/// `apply_accessibility`), and the pipeline's preset guess
/// (`platform_preset_name`). Each is matched as a whole path, wherever it
/// stands: after `::` (`native_theme::Theme::preset`), at a crate root
/// (`native_theme_gpui::ResolvedTheme`), or bare and imported by a `use`.
/// What the connector's own 0.7.2 widgets still hand the showcase until M5
/// (`TabIndicatorSide`, `ResolvedPadding`) and what reads no theme (the
/// preset list, the icon loaders' `Rgba`, `detect`, `fonts`) are not reads.
const OLD_MODEL_THEME_READS: &[&str] = &[
    "SystemTheme",
    "apply_system_theme",
    "Theme::preset",
    "Theme::from_toml",
    "from_preset",
    "from_system",
    "resolve_with",
    "into_resolved",
    "ResolutionContext",
    "native_theme::Resolved",
    "ResolvedTheme",
    "ResolvedFontSpec",
    "ThemeMode",
    "ColorMode",
    "to_theme",
    "apply_accessibility",
    "platform_preset_name",
];

/// The 0.7.2 model's reads that no path makes 0.8.0's, refused wherever they
/// stand: the installed theme (`ActiveNativeTheme::native`, `.native(`, its
/// `Native<'_>` view, `NativeTheme::resolved` as `.resolved(`) and the
/// connector's 0.7.2 install, `native_theme_gpui::apply(`.
const OLD_MODEL_LITERAL_READS: &[&str] = &[
    "ActiveNativeTheme::native",
    ".native(",
    "Native<'",
    ".resolved(",
    "native_theme_gpui::apply(",
];

/// Whether `c` can stand in an identifier.
fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Every offset at which `code` holds `pattern` as a whole: no identifier
/// character before a pattern that begins with one, none after a pattern
/// that ends with one.
fn whole_matches(code: &str, pattern: &str) -> Vec<usize> {
    let starts_ident = pattern.chars().next().is_some_and(is_ident_char);
    let ends_ident = pattern.chars().next_back().is_some_and(is_ident_char);
    code.match_indices(pattern)
        .map(|(at, _)| at)
        .filter(|&at| {
            let before_ok = !starts_ident
                || code
                    .get(..at)
                    .and_then(|t| t.chars().next_back())
                    .is_none_or(|c| !is_ident_char(c));
            let after_ok = !ends_ident
                || code
                    .get(at + pattern.len()..)
                    .and_then(|t| t.chars().next())
                    .is_none_or(|c| !is_ident_char(c));
            before_ok && after_ok
        })
        .collect()
}

/// One name a `use` declaration brings in: the declaration's span, the
/// item's full path and the name it binds.
struct UseItem {
    span: std::ops::Range<usize>,
    path: Vec<String>,
    binds: String,
}

/// Every item of every `use` declaration in `code`, in source order.
fn use_items(code: &str) -> Vec<UseItem> {
    let mut out = Vec::new();
    for at in whole_matches(code, "use") {
        let head = code.get(..at).unwrap_or("").trim_end_matches([' ', '\t']);
        let head_ok = head.ends_with("pub")
            || head
                .chars()
                .next_back()
                .is_none_or(|c| matches!(c, '\n' | ';' | '{' | '}' | ')'));
        let tail = code.get(at + "use".len()..).unwrap_or("");
        if !head_ok || !tail.starts_with([' ', '\n']) {
            continue;
        }
        let Some(len) = tail.find(';') else { continue };
        let tree = tail
            .get(..len)
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let span = at..at + "use".len() + len;
        let mut items = Vec::new();
        use_tree_items(&tree, &[], &mut items);
        out.extend(items.into_iter().map(|(path, binds)| UseItem {
            span: span.clone(),
            path,
            binds,
        }));
    }
    out
}

/// The parts of `tree`, a `use` tree, split at its top-level commas and
/// trimmed.
fn top_level_parts(tree: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut from = 0usize;
    for (ix, c) in tree.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(tree.get(from..ix).unwrap_or(""));
                from = ix + 1;
            }
            _ => {}
        }
    }
    parts.push(tree.get(from..).unwrap_or(""));
    parts
        .into_iter()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect()
}

/// The segments of `path`, a written path such as `a :: b::c`.
fn path_segments(path: &str) -> impl Iterator<Item = String> + '_ {
    path.split("::")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// The (full path, bound name) of every item of `tree`, under `prefix`.
fn use_tree_items(tree: &str, prefix: &[String], out: &mut Vec<(Vec<String>, String)>) {
    for part in top_level_parts(tree) {
        let part = part.trim_start_matches("::");
        if let Some(open) = part.find('{') {
            let mut path = prefix.to_vec();
            path.extend(path_segments(part.get(..open).unwrap_or("")));
            let inner = part
                .get(open + 1..)
                .and_then(|t| t.trim_end().strip_suffix('}'))
                .unwrap_or("");
            use_tree_items(inner, &path, out);
            continue;
        }
        let (named, alias) = match part.split_once(" as ") {
            Some((named, alias)) => (named, Some(alias.trim())),
            None => (part, None),
        };
        let mut path = prefix.to_vec();
        path.extend(path_segments(named));
        if path.last().is_some_and(|leaf| leaf == "self") {
            path.pop();
        }
        let binds = alias
            .map(str::to_string)
            .or_else(|| path.last().cloned())
            .unwrap_or_default();
        out.push((path, binds));
    }
}

/// Whether `path` is the 0.8.0 model's -- it passes through a `next` module
/// -- or gpui-component's own, whose `Theme` and `ThemeMode` the 0.7.2
/// model's names share.
fn is_next_path<S: AsRef<str>>(path: &[S]) -> bool {
    path.iter().any(|s| s.as_ref() == "next")
        || path.first().is_some_and(|s| s.as_ref() == "gpui_component")
}

/// The path written right before offset `at` of `code`, as segments: the
/// `a::b::` that qualifies whatever begins at `at`.
fn written_qualifier(code: &str, at: usize) -> Vec<String> {
    let mut head = code.get(..at).unwrap_or("");
    let mut segments = Vec::new();
    while let Some(rest) = head.strip_suffix("::") {
        let segment = trailing_ident(rest);
        if segment.is_empty() {
            break;
        }
        segments.push(segment.to_string());
        head = rest.get(..rest.len() - segment.len()).unwrap_or("");
    }
    segments.reverse();
    segments
}

/// The full path of the name written at offset `at` of `code` as `written`:
/// its written qualifier, and its first segment resolved through the
/// nearest `use` before it that binds that name.
fn full_path(code: &str, uses: &[UseItem], at: usize, written: &str) -> Vec<String> {
    let mut path = written_qualifier(code, at);
    path.extend(written.split("::").map(str::to_string));
    let first = path.first().cloned().unwrap_or_default();
    match uses
        .iter()
        .rfind(|item| item.span.end <= at && item.binds == first)
    {
        Some(item) => {
            let mut full = item.path.clone();
            full.extend(path.into_iter().skip(1));
            full
        }
        None => path,
    }
}

/// What `code`, a showcase file's code, reads of the 0.7.2 model, as (offset,
/// what it reads): a name of [`OLD_MODEL_THEME_READS`] through a path that is
/// not 0.8.0's, in code or imported by a `use` (with the first segment of a
/// longer name, as `use native_theme::Theme;` for `Theme::preset`); a read of
/// [`OLD_MODEL_LITERAL_READS`]; a `.resolve(` that is 0.7.2's -- 0.8.0's
/// `Theme::resolve` takes a `&ThemeContext` (`next/preset.rs`), 0.7.2's a
/// `ColorMode` (`ThemeSpec::resolve`, `model/mod.rs`) or nothing
/// (`ThemeVariant::resolve`, `resolve/mod.rs`), so its argument does not
/// begin with `&`; a 0.7.2 builder of `old_builders` / `old_variants` called
/// other than through `next::`; and a `use` of one of them or of a whole
/// 0.7.2 `geometry` or `variants` module's items (`::*`).
fn old_model_reads(
    code: &str,
    old_builders: &[&str],
    old_variants: &[&str],
) -> Vec<(usize, String)> {
    let uses = use_items(code);
    let in_use = |at: usize| uses.iter().any(|item| item.span.contains(&at));
    let mut findings = Vec::new();
    for name in OLD_MODEL_THEME_READS {
        for at in whole_matches(code, name) {
            if !in_use(at) && !is_next_path(&full_path(code, &uses, at, name)) {
                findings.push((at, format!("reads or installs a 0.7.2 theme, {name}")));
            }
        }
    }
    for item in &uses {
        if is_next_path(&item.path) {
            continue;
        }
        let joined = item.path.join("::");
        let leaf = item.path.last().map_or("", String::as_str);
        let imports_a_read = OLD_MODEL_THEME_READS.iter().any(|name| {
            let segments: Vec<&str> = name.split("::").collect();
            let ends_with_it = item.path.len() >= segments.len()
                && item
                    .path
                    .iter()
                    .rev()
                    .zip(segments.iter().rev())
                    .all(|(have, want)| have == want);
            let its_type = segments.len() > 1
                && segments
                    .first()
                    .is_some_and(|first| *first == leaf && first.starts_with(char::is_uppercase));
            ends_with_it || its_type
        });
        if imports_a_read {
            findings.push((item.span.start, format!("imports a 0.7.2 name, {joined}")));
        }
        let module = item
            .path
            .len()
            .checked_sub(2)
            .and_then(|ix| item.path.get(ix));
        let builders = match module.map(String::as_str) {
            Some("geometry") => old_builders,
            Some("variants") => old_variants,
            _ => &[],
        };
        if module.is_some_and(|m| m == "geometry" || m == "variants")
            && (leaf == "*" || builders.contains(&leaf))
        {
            findings.push((
                item.span.start,
                format!("imports the 0.7.2 builders {joined}"),
            ));
        }
    }
    for pattern in OLD_MODEL_LITERAL_READS {
        for at in whole_matches(code, pattern) {
            findings.push((at, format!("reads the installed 0.7.2 theme, {pattern}")));
        }
    }
    for (at, m) in code.match_indices(".resolve(") {
        let argument = code.get(at + m.len()..).unwrap_or("").trim_start();
        if !argument.starts_with('&') {
            findings.push((
                at,
                "resolves a 0.7.2 theme, .resolve( without a &ThemeContext".to_string(),
            ));
        }
    }
    for (module, names) in [("geometry", old_builders), ("variants", old_variants)] {
        for name in names {
            for at in old_path_offsets(code, module, name) {
                findings.push((at, format!("calls the 0.7.2 builder {module}::{name}")));
            }
        }
    }
    findings.sort();
    findings
}

/// Every offset at which `code` names `module::name` of the 0.7.2 model: a
/// path of its own, as [`references`] reads one, with no `next::` before the
/// module.
fn old_path_offsets(code: &str, module: &str, name: &str) -> Vec<usize> {
    whole_matches(code, &format!("{module}::{name}"))
        .into_iter()
        .filter(|&at| !code.get(..at).unwrap_or("").ends_with("next::"))
        .collect()
}

/// The gpui showcase reads no 0.7.2 theme: no file of it, the tests
/// included, names a helper of [`OLD_MODEL_READS`] or a read or install of
/// [`OLD_MODEL_THEME_READS`] or [`OLD_MODEL_LITERAL_READS`], or calls or
/// imports a 0.7.2 builder that reads the theme -- a `geometry::` builder,
/// each named as its 0.8.0 one in next/geometry.rs is,
/// or a `variants::` one but `ghost_button`, which reads gpui-component's
/// theme alone (variants.rs declares no other now) -- other than through
/// `next::` ([`old_model_reads`]). Comments and strings are not read: a note
/// may name what the 0.7.2 model did.
#[test]
fn the_showcase_reads_no_0_7_2_theme() {
    let old_variants: Vec<&str> = public_fns(VARIANTS)
        .into_iter()
        .filter(|name| *name != "ghost_button")
        .collect();
    let old_builders = next_builder_fns(NEXT_GEOMETRY);
    assert!(
        old_builders.len() >= LEAST_NEXT_BUILDERS,
        "{} builders found in next/geometry.rs, at least {LEAST_NEXT_BUILDERS} expected, \
         so this test would pass vacuously",
        old_builders.len()
    );
    let mut findings = Vec::new();
    for (file, raw) in SHOWCASE_FILES {
        let code = without_comments_or_strings(raw);
        let starts = line_offsets(&code);
        for name in OLD_MODEL_READS {
            if mentions(&code, name) {
                findings.push(format!("{file}: names {name}"));
            }
        }
        for (at, what) in old_model_reads(&code, &old_builders, &old_variants) {
            findings.push(format!("{file}:{}: {what}", line_at(&starts, at)));
        }
    }
    assert!(
        findings.is_empty(),
        "the gpui showcase still reads the 0.7.2 theme:\n  {}",
        findings.join("\n  ")
    );
}

/// [`old_path_offsets`] takes a 0.7.2 path, spelt out or not, and no
/// `next::` path, longer name or longer module.
#[test]
fn names_old_path_tells_the_models_apart() {
    let code = "let a = variants::toolbar_button(cx);\n\
                let b = native_theme_gpui::variants::default_button(n, cx);\n\
                let c = next::variants::bordered_button(r, cx);\n\
                let d = my_variants::switch_color(n);\n";
    assert!(!old_path_offsets(code, "variants", "toolbar_button").is_empty());
    assert!(!old_path_offsets(code, "variants", "default_button").is_empty());
    assert!(old_path_offsets(code, "variants", "bordered_button").is_empty());
    assert!(old_path_offsets(code, "variants", "switch_color").is_empty());
    let longer = "let e = variants::toolbar_button_from(s, cx);\n";
    assert!(old_path_offsets(longer, "variants", "toolbar_button").is_empty());
}

/// [`old_model_reads`] refuses each 0.7.2 read, however it is written, and
/// takes its 0.8.0 or gpui-component namesake: one refused and one taken
/// snippet per pattern.
#[test]
fn old_model_reads_refuses_each_pattern() {
    let builders = ["toolbar_button"];
    let variants = ["default_button"];
    let refused = [
        "let t = native_theme::Theme::preset(\"x\")?;",
        "use native_theme::Theme;\nfn f() { let t = Theme::preset(\"x\"); }",
        "use native_theme_gpui::Theme as Old;",
        "let t = native_theme::theme::Theme::from_toml(s);",
        "let t = native_theme_gpui::from_preset(p, cx);",
        "let t = native_theme_gpui::from_system();",
        "let s = native_theme::SystemTheme::from_system();",
        "apply_system_theme(&s, cx);",
        "let r = v.resolve_with(m, &c);",
        "let r = v.into_resolved(c);",
        "let c = native_theme::ResolutionContext::default();",
        "fn f(r: &native_theme::Resolved) {}",
        "fn f(r: &native_theme::ResolvedTheme) {}",
        "fn f(r: &native_theme_gpui::ResolvedTheme) {}",
        "use native_theme_gpui::{ColorMode, ResolvedTheme};",
        "fn f(r: &ResolvedTheme) {}",
        "fn f(f: &native_theme::theme::ResolvedFontSpec) {}",
        "let m = native_theme::ThemeMode::default();",
        "let m = native_theme_gpui::ColorMode::Dark;",
        "let t = native_theme_gpui::to_theme(r, n, cx);",
        "native_theme_gpui::apply_accessibility(&p, cx);",
        "let p = native_theme::platform_preset_name();",
        "let n = ActiveNativeTheme::native(cx);",
        "let n = cx.native();",
        "fn f(n: Native<'_>) {}",
        "let r = cx.native_theme()?.resolved(cx);",
        "native_theme_gpui::apply(&r, cx);",
        "let r = theme.resolve(native_theme::ColorMode::Dark);",
        "variant.resolve();",
        "let b = variants::default_button(cx);",
        "let b = native_theme_gpui::geometry::toolbar_button(n);",
        "use native_theme_gpui::geometry::{toolbar_button};",
        "use native_theme_gpui::geometry::*;",
        "use native_theme_gpui::variants::{default_button, ghost_button};",
        "use native_theme_gpui::variants::*;",
    ];
    for code in refused {
        assert!(
            !old_model_reads(code, &builders, &variants).is_empty(),
            "takes a 0.7.2 read: {code}"
        );
    }
    let taken = [
        "let t = native_theme::next::Theme::preset(p);",
        "use native_theme::next::{Preset, Theme};\nfn f() { let t = Theme::preset(p); }",
        "let t = NextTheme::preset(p).resolve(&ctx);",
        "let t = native_theme::next::Theme::from_system();",
        "use native_theme::next::{ResolvedTheme as NextTheme, WidgetState};",
        "fn f(r: &native_theme::next::ResolvedTheme) {}",
        "use gpui_component::theme::Theme;",
        "fn f() -> gpui_component::theme::ThemeMode { m }",
        "enum AppColorMode { System }\nlet a = SetColorMode(m);",
        "let t = native_theme_gpui::next::to_theme(&r);",
        "native_theme_gpui::next::apply(&r, cx);",
        "let r = cx.native_theme()?.next_resolved(cx);",
        "let r = system\n    .resolve(\n        &ctx);",
        "let b = next::variants::default_button(r, cx);",
        "let b = native_theme_gpui::next::geometry::toolbar_button(r);",
        "use native_theme_gpui::variants::{ghost_button};",
        "use native_theme_gpui::next::geometry::{toolbar_button};",
        "let n = cx.native_theme();",
    ];
    for code in taken {
        assert_eq!(
            old_model_reads(code, &builders, &variants),
            Vec::new(),
            "refuses a 0.8.0 or gpui-component read: {code}"
        );
    }
}

// ---------------------------------------------------------------------------
// Geometry lines come from one table
// ---------------------------------------------------------------------------
//
// Showcase spec §3.3 and §5.2. A widget's "geometry" line is not written by
// hand: `WidgetInfo::next_geometry` takes it from `NEXT_GEOMETRY_NOTES` in
// `info/mod.rs`, which says what each builder carries, and
// `next_native_info` applies a builder and records it in one call. Two
// things can still drift. The table can fall behind the builders -- a
// builder added has no line, one renamed or removed leaves a line about
// nothing -- and a `next_native_info` call takes the builder it applies and
// the name it records as two separate arguments, which nothing but this ties
// together.

/// The showcase file that holds `NEXT_GEOMETRY_NOTES`.
const NEXT_GEOMETRY_NOTES_FILE: &str = "info/mod.rs";

/// The declaration of the table, `NEXT_GEOMETRY_NOTES`, up to the `[` its
/// entries follow, which `next_native_value` and `WidgetInfo::next_geometry`
/// take a widget's geometry line from.
const NEXT_GEOMETRY_NOTES_OPEN: &str = "pub const NEXT_GEOMETRY_NOTES: &[(&str, &str)] = &[";

/// The byte offset of `inner` in `outer`, which it is a slice of.
fn offset_in(outer: &str, inner: &str) -> usize {
    (inner.as_ptr() as usize).saturating_sub(outer.as_ptr() as usize)
}

/// The text of the file that holds `NEXT_GEOMETRY_NOTES`, or nothing if
/// `SHOWCASE_FILES` has lost it -- which `next_geometry_note_entries`
/// reports.
fn geometry_notes_source() -> &'static str {
    SHOWCASE_FILES
        .iter()
        .find(|(path, _)| *path == NEXT_GEOMETRY_NOTES_FILE)
        .map_or("", |(_, text)| *text)
}

/// Every `NEXT_GEOMETRY_NOTES` entry as the line it is on, the builder it
/// names and its text as written, and a line for every part of the table that
/// could not be read: every geometry line a widget can show.
///
/// An entry is read as a tuple whose first element is a string literal,
/// wherever rustfmt breaks its lines; anything else in the array is reported,
/// so an entry the parse cannot see is never silently missing. The text is
/// `""` for an entry that has none, which leaves nothing to cite.
fn next_geometry_note_entries(info: &str) -> (Vec<(usize, &str, &str)>, Vec<String>) {
    note_table_entries(info, NEXT_GEOMETRY_NOTES_OPEN)
}

/// The entries of the table `table_open` declares, as
/// [`next_geometry_note_entries`] reads them.
fn note_table_entries<'a>(
    info: &'a str,
    table_open: &str,
) -> (Vec<(usize, &'a str, &'a str)>, Vec<String>) {
    let starts = line_offsets(info);
    let mut entries = Vec::new();
    let mut unreadable = Vec::new();
    let Some(open) = info.find(table_open) else {
        unreadable.push(format!(
            "{NEXT_GEOMETRY_NOTES_FILE}: no `{table_open}` found"
        ));
        return (entries, unreadable);
    };
    let bracket = open + table_open.len() - 1;
    let Some(table) = call_args(info, bracket) else {
        unreadable.push(format!(
            "{NEXT_GEOMETRY_NOTES_FILE}:{}: the table never closes",
            line_at(&starts, bracket)
        ));
        return (entries, unreadable);
    };
    for entry in table {
        let at = offset_in(info, entry) + (entry.len() - entry.trim_start().len());
        let line = line_at(&starts, at);
        let args = info
            .get(at..)
            .filter(|rest| rest.starts_with('('))
            .and_then(|_| call_args(info, at));
        let name = args
            .as_ref()
            .and_then(|args| args.first().copied())
            .and_then(unquote);
        match name {
            Some(name) => {
                let text = args
                    .as_ref()
                    .and_then(|args| args.get(1))
                    .map_or("", |text| text.trim());
                entries.push((line, name, text));
            }
            None => unreadable.push(format!(
                "{NEXT_GEOMETRY_NOTES_FILE}:{line}: not a (\"builder\", \"what\") entry: {}",
                entry.trim()
            )),
        }
    }
    (entries, unreadable)
}

/// The offset of the `(` of every call of the function `name` in `raw` that
/// is code: not inside a comment or a string, not the tail of a longer
/// identifier, and not the function's own declaration.
fn code_calls(raw: &str, name: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < raw.len() {
        let Some(rest) = raw.get(at..) else {
            break;
        };
        if let Some(after) = rest.strip_prefix("//") {
            at += 2 + after.find('\n').unwrap_or(after.len());
            continue;
        }
        if let Some(len) = char_literal_len(rest) {
            at += len;
            continue;
        }
        if let Some(hashes) = raw_string_hashes(rest) {
            let close = format!("\"{}", "#".repeat(hashes));
            let from = hashes + 2;
            at += match rest.get(from..).and_then(|t| t.find(&close)) {
                Some(ix) => from + ix + close.len(),
                None => rest.len(),
            };
            continue;
        }
        if let Some(body) = rest.strip_prefix('"') {
            at += 1 + end_of_string(body, "\"");
            continue;
        }
        let before = raw.get(..at).unwrap_or("");
        let starts_a_name = before
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if starts_a_name
            && rest
                .strip_prefix(name)
                .is_some_and(|after| after.starts_with('('))
            && !before.trim_end().ends_with("fn")
        {
            out.push(at + name.len());
            at += name.len();
            continue;
        }
        at += char_len(rest);
    }
    out
}

/// The builders of next/geometry.rs that no geometry line records, so no
/// `NEXT_GEOMETRY_NOTES` entry describes, each with why.
const UNNOTED_BUILDERS: &[(&str, &str)] = &[
    (
        "toolbar_button_icon_color",
        "an Icon's colour in a state, which the demo records on the Button's \
         `icon colour` line with the builder's name (demo.rs, tool_icon_tinted), \
         not on a geometry line",
    ),
    (
        "ghost_button_icon_color",
        "an Icon's colour in a state, which the demo records on the Button's \
         `icon colour` line with the builder's name (demo.rs, tool_icon_tinted), \
         not on a geometry line",
    ),
];

/// Spec §3.3: every builder of next/geometry.rs has an entry in
/// `NEXT_GEOMETRY_NOTES`, the table of the 0.8.0 model's builders
/// (`next::geometry`); the table has no entry for anything but a builder of
/// next/geometry.rs, nor two for one builder -- the value builders as well
/// as the refinements, because an icon size or a gap is recorded through
/// `next_native_value` too. The builders of [`UNNOTED_BUILDERS`] aside.
#[test]
fn every_geometry_builder_has_a_note() {
    let builders = next_builder_fns(NEXT_GEOMETRY);
    assert!(
        builders.len() >= LEAST_NEXT_BUILDERS
            && builders.contains(&"button")
            && builders.contains(&"input_fill"),
        "next/geometry.rs's builders could not be read, at least {LEAST_NEXT_BUILDERS} \
         expected, so this test would pass vacuously: {builders:?}"
    );
    let (next_entries, mut findings) = next_geometry_note_entries(geometry_notes_source());
    let next_noted: Vec<(usize, &str)> = next_entries
        .into_iter()
        .map(|(line, name, _)| (line, name))
        .collect();
    assert!(
        !next_noted.is_empty(),
        "NEXT_GEOMETRY_NOTES has no entry, so this test would pass vacuously for it"
    );
    for (name, _) in UNNOTED_BUILDERS {
        if !builders.contains(name) {
            findings.push(format!(
                "UNNOTED_BUILDERS names geometry::{name}, which next/geometry.rs does not declare"
            ));
        }
    }

    for builder in &builders {
        if UNNOTED_BUILDERS.iter().any(|(name, _)| name == builder) {
            continue;
        }
        if !next_noted.iter().any(|(_, name)| name == builder) {
            let at = NEXT_GEOMETRY
                .lines()
                .position(|l| {
                    l.strip_prefix("pub fn ")
                        .and_then(|rest| rest.strip_prefix(builder))
                        .is_some_and(|rest| rest.starts_with(['(', '<']))
                        || l.trim()
                            .split_once(" -> ")
                            .is_some_and(|(name, _)| name == *builder)
                })
                .map_or_else(
                    || "next/geometry.rs".to_string(),
                    |ix| format!("next/geometry.rs:{}", ix + 1),
                );
            findings.push(format!(
                "{at}: geometry::{builder} has no NEXT_GEOMETRY_NOTES entry"
            ));
        }
    }
    for (ix, (line, name)) in next_noted.iter().enumerate() {
        if !builders.contains(name) {
            findings.push(format!(
                "{NEXT_GEOMETRY_NOTES_FILE}:{line}: a NEXT_GEOMETRY_NOTES entry for geometry::{name}, \
                 which next/geometry.rs does not declare"
            ));
        } else if next_noted
            .iter()
            .take(ix)
            .any(|(_, earlier)| earlier == name)
        {
            findings.push(format!(
                "{NEXT_GEOMETRY_NOTES_FILE}:{line}: a second NEXT_GEOMETRY_NOTES entry for geometry::{name}"
            ));
        }
    }

    assert!(
        findings.is_empty(),
        "NEXT_GEOMETRY_NOTES and next/geometry.rs disagree, so a widget's geometry line \
         would describe the wrong builder or none:\n  {}",
        findings.join("\n  ")
    );
}

/// The builders of next/geometry.rs whose refinement sets a font's text:
/// each whose body in next/builders.rs calls `text`, the function of
/// geometry.rs that `coloured_text` hands a font to as well, or calls another
/// function of either file that does, public or not (`toggle` is
/// `button_label`'s, `input` is `geometry::input_from`'s), in the order
/// next/geometry.rs declares them.
fn text_builders() -> Vec<&'static str> {
    let sources = [GEOMETRY, NEXT_BUILDERS];
    let codes: Vec<String> = sources.iter().map(|raw| blanked(raw)).collect();
    let items: Vec<(&str, &str)> = sources
        .iter()
        .zip(&codes)
        .flat_map(|(raw, code)| {
            fn_items(raw, code)
                .into_iter()
                .map(move |f| (f.name, code.get(f.body).unwrap_or("")))
        })
        .collect();
    // A method of the same name (`input.text(state)`) is not the function.
    let calls = |body: &str, callee: &str| {
        body.match_indices(&format!("{callee}(")).any(|(at, _)| {
            body.get(..at)
                .and_then(|t| t.chars().next_back())
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
        })
    };
    let mut found: Vec<&str> = vec!["text"];
    loop {
        let mut more: Vec<&str> = items
            .iter()
            .filter(|(name, _)| !found.contains(name))
            .filter(|(_, body)| found.iter().any(|callee| calls(body, callee)))
            .map(|(name, _)| *name)
            .collect();
        more.dedup();
        if more.is_empty() {
            break;
        }
        found.extend(more);
    }
    next_builder_fns(NEXT_GEOMETRY)
        .into_iter()
        .filter(|name| found.contains(name))
        .collect()
}

/// The words that list a font's parts. `size` is not among them: a note
/// uses it as a verb too (`text_area`'s "the rows its state holds size it").
const FONT_PART_WORDS: &[&str] = &["family", "weight", "style"];

/// What geometry.rs's `text` sets of a font, as a note names it whole.
const WHOLE_FONT: &str = "family, size, weight and style";

/// A line for each `entries` note of a builder in `builders` that lists its
/// font's parts -- names one of [`FONT_PART_WORDS`] -- without naming all of
/// them as [`WHOLE_FONT`] does.
fn understated_font_notes(entries: &[(usize, &str, &str)], builders: &[&str]) -> Vec<String> {
    entries
        .iter()
        .filter(|(_, name, text)| {
            builders.contains(name)
                && FONT_PART_WORDS.iter().any(|word| mentions(text, word))
                && !text.contains(WHOLE_FONT)
        })
        .map(|(line, name, _)| {
            format!(
                "{NEXT_GEOMETRY_NOTES_FILE}:{line}: geometry::{name} sets its font's {WHOLE_FONT} \
                 (geometry.rs, text), but its note names only some of them"
            )
        })
        .collect()
}

/// A builder that sets a font's text sets all of it -- geometry.rs's `text`
/// gives the family, size, weight and style (and `coloured_text` the colour) --
/// so its `NEXT_GEOMETRY_NOTES` entry, where it lists the font's parts at all (it
/// names the family, the weight or the style), lists every one: a note that
/// names a size and a weight alone hides the family the KDE reader states
/// for the menu, toolbar and title-bar fonts (M9-039). A note naming the
/// font spec alone (`input.font`) names all of it. A note naming the size
/// alone is not caught: `size` is a verb in a note too.
#[test]
fn every_text_builders_note_names_the_whole_font() {
    let builders = text_builders();
    assert!(
        builders.len() >= LEAST_TEXT_BUILDERS,
        "{} builders of next/geometry.rs found to set a font's text, at least \
         {LEAST_TEXT_BUILDERS} expected, so this test would pass vacuously: {builders:?}",
        builders.len()
    );
    let (entries, unreadable) = next_geometry_note_entries(geometry_notes_source());
    assert!(
        unreadable.is_empty(),
        "NEXT_GEOMETRY_NOTES could not be read:\n  {}",
        unreadable.join("\n  ")
    );
    let findings = understated_font_notes(&entries, &builders);
    assert!(
        findings.is_empty(),
        "a text builder's note understates the font it carries:\n  {}",
        findings.join("\n  ")
    );
}

/// The rule behind `every_text_builders_note_names_the_whole_font`, on
/// planted notes: one naming the family alone, the weight alone or the
/// style alone is caught; one naming all four, one naming the font spec
/// alone, and one of a builder that sets no text are not.
#[test]
fn the_font_note_rule_does_its_job() {
    let builders = ["toggle", "link"];
    let planted = [
        (1, "toggle", "\"button.font's family on the Toggle\""),
        (2, "toggle", "\"button.font's weight on the Toggle\""),
        (3, "link", "\"link.font's style, and no underline\""),
        (4, "link", "\"link.font's family, size, weight and style\""),
        (5, "link", "\"link.font, including its colour\""),
        (6, "button", "\"button.font.weight but not its size\""),
    ];
    let caught: Vec<usize> = understated_font_notes(&planted, &builders)
        .iter()
        .filter_map(|line| {
            line.strip_prefix(&format!("{NEXT_GEOMETRY_NOTES_FILE}:"))
                .and_then(|rest| rest.split(':').next())
                .and_then(|n| n.parse().ok())
        })
        .collect();
    assert_eq!(
        caught,
        [1, 2, 3],
        "the font-note rule caught the wrong notes"
    );
}

/// The reader behind `every_text_builders_note_names_the_whole_font`: the
/// builders that call geometry.rs's `text` directly and through
/// `button_label`, and not `button`, which sets the weight alone.
#[test]
fn the_text_builder_reader_does_its_job() {
    let builders = text_builders();
    for name in [
        "button_label",
        "toggle",
        "title_bar",
        "toolbar",
        "link",
        "tooltip",
    ] {
        assert!(
            builders.contains(&name),
            "geometry::{name} sets a font's text, but the reader missed it: {builders:?}"
        );
    }
    for name in ["button", "tooltip_content", "icon_size_small"] {
        assert!(
            !builders.contains(&name),
            "geometry::{name} sets no font's text, but the reader took it: {builders:?}"
        );
    }
}

/// The tooltip builders' notes name what geometry.rs sets beyond the font
/// and the colours: `next::geometry::tooltip` draws the edge
/// `tooltip.panel.stroke.width` wide over upstream's `border_1`, and
/// `shadow_md`'s layers in `colors.shadow` where `tooltip.panel` states no
/// shadows; `next::geometry::tooltip_content` subtracts that width on each
/// side, which a `1px border` would misstate under any other (material-3
/// states 0) (M9-038, M9-039).
#[test]
fn the_tooltip_notes_name_the_edge_and_the_shadow() {
    let (entries, unreadable) = next_geometry_note_entries(geometry_notes_source());
    assert!(
        unreadable.is_empty(),
        "NEXT_GEOMETRY_NOTES could not be read:\n  {}",
        unreadable.join("\n  ")
    );
    let note = |builder: &str| {
        entries
            .iter()
            .find(|(_, name, _)| *name == builder)
            .map_or("", |(_, _, text)| *text)
    };
    let tooltip = note("tooltip");
    let missing: Vec<&str> = [
        "tooltip.panel.stroke.width",
        "border_1",
        "shadow_md",
        "colors.shadow",
        "tooltip.panel states no shadows",
    ]
    .into_iter()
    .filter(|part| !tooltip.contains(part))
    .collect();
    assert!(
        missing.is_empty(),
        "next::geometry::tooltip's note does not name {missing:?}: {tooltip}"
    );
    let content = note("tooltip_content");
    assert!(
        content.contains("tooltip.panel.stroke.width on each side")
            && !content.contains("1px border"),
        "next::geometry::tooltip_content's note does not subtract tooltip.panel.stroke.width on each side: {content}"
    );
}

/// Spec §5.2: every `next_native_info(w, cx, next::geometry::X, "Y", info)`
/// and `next_native_value(cx, next::geometry::X, "Y", info)` records the
/// builder it applies, `X == Y`, and every `next_built(cx, next::geometry::X,
/// "Y")`, whose value records it later, too.
#[test]
fn native_info_names_the_builder_it_applies() {
    let mut findings = Vec::new();
    let mut calls = 0usize;
    for (file, raw) in SHOWCASE_FILES {
        let starts = line_offsets(raw);
        // Each call and the index of its builder argument.
        let opens = [
            ("next_native_info", 2),
            ("next_native_value", 1),
            ("next_built", 1),
        ]
        .into_iter()
        .flat_map(|(name, at)| {
            code_calls(raw, name)
                .into_iter()
                .map(move |open| (open, at))
        });
        for (open, at) in opens {
            calls += usize::from(*file != TEST_MODULE);
            let args = call_args(raw, open).unwrap_or_default();
            let applied = args.get(at).map(|a| a.trim());
            let recorded = args.get(at + 1).map(|a| a.trim());
            // `next_native_info` and `next_native_value` hand their own
            // builder and name on.
            if *file == NEXT_GEOMETRY_NOTES_FILE
                && applied == Some("build")
                && recorded == Some("name")
            {
                continue;
            }
            let builder = applied
                .and_then(|a| a.rsplit_once("geometry::"))
                .map(|(_, builder)| builder);
            if builder.is_none() || builder != recorded.and_then(unquote) {
                findings.push(format!(
                    "{file}:{}: applies {} but records {}",
                    line_at(&starts, open),
                    applied.unwrap_or("?"),
                    recorded.unwrap_or("?")
                ));
            }
        }
    }
    assert!(
        calls > 0,
        "no native_info call found outside the test module, so this test would pass \
         vacuously for every widget the showcase shows"
    );
    assert!(
        findings.is_empty(),
        "a native_info call records a builder other than the one it applies, so \
         its geometry line describes a refinement the widget did not take:\n  {}",
        findings.join("\n  ")
    );
}

/// Every call in `raw` that records a builder on the 0.8.0 model, which takes
/// its line from `NEXT_GEOMETRY_NOTES`: a `.next_geometry(` method call, and
/// a `next_native_info`, `next_native_value` or `next_built` call, as the
/// line it is on, what it is, and the name it records when that is a single
/// string literal. `next_native_info` and `next_native_value` hand their own
/// `name` on, which yields `None`.
fn next_geometry_line_calls(raw: &str) -> Vec<(usize, &'static str, Option<&str>)> {
    let starts = &line_offsets(raw);
    let method = method_calls(raw, "next_geometry").into_iter().map(|open| {
        let literal = call_args(raw, open)
            .filter(|args| args.len() == 1)
            .and_then(|args| args.first().copied())
            .and_then(unquote);
        (line_at(starts, open), ".next_geometry", literal)
    });
    let applied = [
        ("next_native_info", 3),
        ("next_native_value", 2),
        ("next_built", 2),
    ]
    .into_iter()
    .flat_map(|(name, at)| {
        code_calls(raw, name).into_iter().map(move |open| {
            let literal = call_args(raw, open)
                .and_then(|args| args.get(at).copied())
                .and_then(|arg| unquote(arg.trim()));
            (line_at(starts, open), name, literal)
        })
    });
    method.chain(applied).collect()
}

/// Spec §3.3: a builder recorded (`.next_geometry("x")`, `next_native_info`,
/// `next_native_value`) names a `NEXT_GEOMETRY_NOTES` entry, so
/// "(no NEXT_GEOMETRY_NOTES entry)" never reaches the inspector.
///
/// The test module is left out: it names a builder that does not exist on
/// purpose, to see that line.
#[test]
fn every_recorded_builder_has_a_note() {
    let (next_entries, next_unreadable) = next_geometry_note_entries(geometry_notes_source());
    assert!(
        next_unreadable.is_empty() && !next_entries.is_empty(),
        "NEXT_GEOMETRY_NOTES could not be read, so no builder recorded on the 0.8.0 \
         model can be checked against it:\n  {}",
        next_unreadable.join("\n  ")
    );
    let mut findings = Vec::new();
    let mut next_recorded = 0usize;
    for (file, raw) in demo_files() {
        for (line, call, literal) in next_geometry_line_calls(raw) {
            next_recorded += usize::from(literal.is_some());
            if let Some(name) = literal
                && !next_entries.iter().any(|(_, noted, _)| *noted == name)
            {
                findings.push(format!(
                    "{file}:{line}: {call} records \"{name}\", which names no \
                     NEXT_GEOMETRY_NOTES entry"
                ));
            }
        }
    }
    assert!(
        next_recorded > 0,
        "no builder recorded found outside the test module, so this test would pass \
         vacuously"
    );
    assert!(
        findings.is_empty(),
        "a widget records a builder NEXT_GEOMETRY_NOTES does not describe, so its \
         geometry line reads \"(no NEXT_GEOMETRY_NOTES entry)\":\n  {}",
        findings.join("\n  ")
    );
}

/// Whether `code` -- with comments and strings removed -- names the builder
/// `name` of the 0.8.0 model, `next::geometry::<name>`, or (`next` false) of
/// 0.7.2's, `geometry::<name>` with no `next::` before it.
fn names_builder(code: &str, name: &str, next: bool) -> bool {
    let path = format!("geometry::{name}");
    code.match_indices(path.as_str()).any(|(at, m)| {
        let head = code.get(..at).unwrap_or("");
        let whole = head
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
            && code
                .get(at + m.len()..)
                .and_then(|t| t.chars().next())
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        whole && head.ends_with("next::") == next
    })
}

/// Every note has a caller of its model in a demo: a `NEXT_GEOMETRY_NOTES`
/// entry a `next::geometry::<name>`. A note whose builder no demo calls any
/// more describes nothing the inspector can show, and goes.
#[test]
fn every_geometry_note_has_a_caller_of_its_model() {
    let (next_entries, mut findings) = next_geometry_note_entries(geometry_notes_source());
    assert!(
        !next_entries.is_empty(),
        "NEXT_GEOMETRY_NOTES has no entry, so this test would pass vacuously"
    );
    let code: Vec<String> = demo_files()
        .map(|(_, raw)| without_comments_or_strings(raw))
        .collect();
    for (line, name, _) in next_entries {
        if !code.iter().any(|text| names_builder(text, name, true)) {
            findings.push(format!(
                "{NEXT_GEOMETRY_NOTES_FILE}:{line}: the NEXT_GEOMETRY_NOTES entry for {name}, \
                 which no demo calls as next::geometry::{name}"
            ));
        }
    }
    assert!(
        findings.is_empty(),
        "a geometry note describes a builder no demo calls through its model:\n  {}",
        findings.join("\n  ")
    );
}

/// [`names_builder`] tells the two models' paths apart and takes no longer
/// name for the one asked for.
#[test]
fn names_builder_tells_the_models_apart() {
    let code = "let a = geometry::button(&n); let b = next::geometry::input_fill(&r, false);\n\
                use native_theme_gpui::next::geometry::button_disabled;\n\
                let c = geometry::button_label(&n);";
    assert!(names_builder(code, "button", false));
    assert!(!names_builder(code, "button", true));
    assert!(names_builder(code, "input_fill", true));
    assert!(!names_builder(code, "input_fill", false));
    assert!(names_builder(code, "button_disabled", true));
    assert!(!names_builder(code, "input", true));
    assert!(names_builder(code, "button_label", false));
    assert!(!names_builder(code, "button_label", true));
}

/// The parsers above have to see what they are meant to: a table entry in
/// either of rustfmt's layouts, and a call that is code but not one that is
/// text, a comment, a longer name, a path or the declaration.
#[test]
fn the_geometry_note_parsers_do_their_jobs() {
    let names = |(entries, _): (Vec<(usize, &'static str, &'static str)>, Vec<String>)| {
        entries
            .into_iter()
            .map(|(line, name, _)| (line, name))
            .collect::<Vec<_>>()
    };
    let table = "pub const NEXT_GEOMETRY_NOTES: &[(&str, &str)] = &[\n\
                 \x20   (\"button\", \"a, b (c)\"),\n\
                 \x20   (\n\
                 \x20       \"input\",\n\
                 \x20       \"d\",\n\
                 \x20   ),\n\
                 \x20   \"stray\",\n\
                 ];\n";
    assert_eq!(
        names(next_geometry_note_entries(table)),
        vec![(2, "button"), (3, "input")]
    );
    assert_eq!(
        next_geometry_note_entries(table).1,
        vec!["info/mod.rs:7: not a (\"builder\", \"what\") entry: \"stray\"".to_string()]
    );

    let source = "pub fn next_native_info<W>(w: W) -> W { w }\n\
                  fn next_native_info(w: W) -> W { w }\n\
                  // next_native_info(w, cx, next::geometry::button, \"input\", info)\n\
                  let s = \"next_native_info(w)\";\n\
                  my_next_native_info(w);\n\
                  let w = next_native_info(w, cx, next::geometry::button, \"button\", &mut info);\n";
    let calls = code_calls(source, "next_native_info");
    let starts = line_offsets(source);
    let lines: Vec<usize> = calls.iter().map(|&at| line_at(&starts, at)).collect();
    assert_eq!(lines, vec![6]);

    let next = "pub fn next_geometry(self, builder: &'static str) -> Self {\n\
                \x20   *info = std::mem::take(info).next_geometry(name);\n\
                }\n\
                // info.next_geometry(\"commented\")\n\
                let a = info.next_geometry(\"button_disabled\");\n\
                let b = next_native_info(w, cx, next::geometry::button, \"button\", &mut info);\n\
                let c = next_native_value(cx, next::geometry::icon_size_small, \"icon_size_small\", &mut info);\n\
                let d = info.geometry(\"button\");\n\
                let e = info::next_built(cx, next::geometry::dialog, \"dialog\");\n";
    assert_eq!(
        next_geometry_line_calls(next),
        vec![
            (2, ".next_geometry", None),
            (5, ".next_geometry", Some("button_disabled")),
            (6, "next_native_info", Some("button")),
            (7, "next_native_value", Some("icon_size_small")),
            (9, "next_built", Some("dialog")),
        ]
    );
    let table = "pub const OTHER_NOTES: &[(&str, &str)] = &[\n\
                 \x20   (\"button\", \"a\"),\n\
                 ];\n\
                 pub const NEXT_GEOMETRY_NOTES: &[(&str, &str)] = &[\n\
                 \x20   (\"toggle\", \"b\"),\n\
                 ];\n";
    assert_eq!(
        names(next_geometry_note_entries(table)),
        vec![(5, "toggle")]
    );
}

// ---------------------------------------------------------------------------
// Shared scanning helpers
// ---------------------------------------------------------------------------

/// The byte offset at which each line of `text` begins.
fn line_offsets(text: &str) -> Vec<usize> {
    let mut out = vec![0usize];
    for (ix, ch) in text.char_indices() {
        if ch == '\n' {
            out.push(ix + 1);
        }
    }
    out
}

/// The offset just past the `)` that closes the call whose `(` is at `open`.
///
/// `code` has had its strings and comments removed, so the only parentheses
/// left are code -- except inside a char literal (`')'` is one in this
/// showcase), which is stepped over rather than counted.
fn end_of_call(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut at = open;
    while at < code.len() {
        let rest = code.get(at..)?;
        if let Some(len) = char_literal_len(rest) {
            at += len;
            continue;
        }
        match rest.chars().next() {
            Some('(') => depth += 1,
            Some(')') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
        at += char_len(rest);
    }
    None
}

/// The leading identifier of `s`, or `""`.
fn leading_ident(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    s.get(..end).unwrap_or("")
}

/// Whether `haystack` uses `ident` as an identifier of its own.
fn mentions(haystack: &str, ident: &str) -> bool {
    if ident.is_empty() {
        return false;
    }
    let mut from = 0usize;
    while let Some(ix) = haystack.get(from..).and_then(|t| t.find(ident)) {
        let at = from + ix;
        let before_ok = haystack
            .get(..at)
            .and_then(|t| t.chars().next_back())
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let after_ok = haystack
            .get(at + ident.len()..)
            .and_then(|t| t.chars().next())
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if before_ok && after_ok {
            return true;
        }
        from = at + ident.len();
    }
    false
}

/// `raw` with every comment, string literal and char literal blanked to
/// spaces, its length and line breaks kept: an offset into the result is an
/// offset into `raw`, and whatever a search finds in it is code.
fn blanked(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut at = 0usize;
    while let Some(rest) = raw.get(at..).filter(|rest| !rest.is_empty()) {
        let len = if let Some(after) = rest.strip_prefix("//") {
            2 + after.find('\n').unwrap_or(after.len())
        } else if let Some(len) = char_literal_len(rest) {
            len
        } else if let Some(hashes) = raw_string_hashes(rest) {
            let close = format!("\"{}", "#".repeat(hashes));
            let from = hashes + 2;
            match rest.get(from..).and_then(|t| t.find(&close)) {
                Some(ix) => from + ix + close.len(),
                None => rest.len(),
            }
        } else if let Some(body) = rest.strip_prefix('"') {
            1 + end_of_string(body, "\"")
        } else {
            let len = char_len(rest);
            out.push_str(rest.get(..len).unwrap_or(""));
            at += len;
            continue;
        };
        for c in rest.get(..len).unwrap_or(rest).chars() {
            if c == '\n' {
                out.push('\n');
            } else {
                for _ in 0..c.len_utf8() {
                    out.push(' ');
                }
            }
        }
        at += len;
    }
    out
}

/// The identifier `s` ends with, or `""`.
fn trailing_ident(s: &str) -> &str {
    let start = s
        .char_indices()
        .rfind(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
        .map(|(ix, c)| ix + c.len_utf8())
        .unwrap_or_default();
    s.get(start..).unwrap_or("")
}

/// The offset just past the `}` that closes the block whose `{` is at `open`
/// in `code`, a [`blanked`] text.
fn block_end(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (ix, c) in code.get(open..)?.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(open + ix + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// One function of a showcase file.
struct FnItem<'a> {
    /// The offset of its `fn`.
    at: usize,
    name: &'a str,
    /// Its body, from the `{` to just past the `}`.
    body: std::ops::Range<usize>,
}

/// Every function with a body in `raw`, whose [`blanked`] text is `code`, in
/// source order: free functions, methods and functions nested in either.
fn fn_items<'a>(raw: &'a str, code: &str) -> Vec<FnItem<'a>> {
    let mut out = Vec::new();
    for (at, _) in code.match_indices("fn ") {
        if code
            .get(..at)
            .and_then(|t| t.chars().next_back())
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        let rest = code.get(at + 3..).unwrap_or("");
        let name_at = at + 3 + (rest.len() - rest.trim_start().len());
        let name = leading_ident(raw.get(name_at..).unwrap_or(""));
        if name.is_empty() {
            continue;
        }
        let mut open = name_at + name.len();
        if code.get(open..).is_some_and(|t| t.starts_with('<')) {
            // Generics, `F: Fn(A) -> B` among them: a `>` after a `-` closes
            // nothing.
            let mut depth = 0usize;
            let mut prev = ' ';
            for (ix, c) in code.get(open..).unwrap_or("").char_indices() {
                match c {
                    '<' => depth += 1,
                    '>' if prev != '-' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            open += ix + 1;
                            break;
                        }
                    }
                    _ => {}
                }
                prev = c;
            }
        }
        if !code.get(open..).is_some_and(|t| t.starts_with('(')) {
            continue;
        }
        let Some(close) = end_of_call(code, open) else {
            continue;
        };
        // The body opens at the first `{` outside brackets; a `;` there first
        // is a declaration without one. `-> [Tag; 3]` has a `;` inside them.
        let mut depth = 0usize;
        let mut body_open = None;
        for (ix, c) in code.get(close..).unwrap_or("").char_indices() {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth = depth.saturating_sub(1),
                '{' if depth == 0 => {
                    body_open = Some(close + ix);
                    break;
                }
                ';' if depth == 0 => break,
                _ => {}
            }
        }
        let Some(body_open) = body_open else {
            continue;
        };
        let Some(body_end) = block_end(code, body_open) else {
            continue;
        };
        out.push(FnItem {
            at,
            name,
            body: body_open..body_end,
        });
    }
    out
}

/// Whether the function whose `fn` is at `at` in `code` is `pub` or
/// `pub(crate)`.
fn is_public(code: &str, at: usize) -> bool {
    let before = code.get(..at).unwrap_or("").trim_end();
    before.ends_with("pub") || before.ends_with("pub(crate)")
}

// ---------------------------------------------------------------------------
// Every widget reports itself
// ---------------------------------------------------------------------------
//
// Showcase spec §5.3 and §10.1. A widget the pointer can rest on and learn
// nothing from is what per-instance Widget Info exists to end: each is built
// by a `demo::` or `chrome::` helper that wraps it with `.info(`. Two rules
// keep that so. Outside those two files no gpui-component widget is
// constructed at all; and every public helper in them that constructs one
// -- in its own body or in a private function of its file it calls, however
// indirectly -- also calls `.info(` in one of those bodies. The inspector is the named exemption from the first
// rule (spec §4.4); the test module and the `info/` files, which build no
// demo, are not read by it.
//
// What a widget is comes from upstream, not from a list here: a type
// gpui-component or gpui-base draws -- one it implements `RenderOnce`,
// `Render`, `Element` or `IntoElement` for, or derives `IntoElement` on. A
// type upstream names `…State` is not one: it is a widget's model, such as
// `InputState` or `ListState`, which the view keeps across frames and hands
// to the helper that builds the widget, so constructing it puts nothing on
// screen. Which names a file can mean by those types comes from its own
// `use gpui_component::…` and `use gpui_base::…` items, read the way
// `scripts/check_widget_coverage.py` reads them (`toolkit_roots`): `Tag`
// imported by name, or reached through an imported module (`form::Form`) or
// the crate itself (`gpui_component::tag::Tag`).
//
// A constructor is any associated function called on such a type,
// `Tag::new(` and `Tag::primary(` alike. The few calls of one that put no
// widget on screen are listed in `NOT_WIDGET_CONSTRUCTORS`, each with the
// upstream code that shows it. Two shapes are not read: a constructor passed
// as a function item (`.map(Tag::new)`), and a free function that returns a
// widget (`h_resizable(`), which spec §10.1 does not count as a constructor.

/// The files whose helpers build the widgets and report them (spec §5.3).
const HELPER_FILES: &[&str] = &["demo.rs", "chrome.rs"];

/// The inspector, whose content is built without `.info()` so that the
/// pointer can move into it without replacing what it shows (spec §4.4): the
/// one module the first rule exempts by name.
const UNREPORTED_MODULE: &str = "inspector.rs";

/// The directory of the files that say what a widget reports.
const INFO_DIR: &str = "info/";

/// The crates whose widgets report themselves, as a `use` item names them.
const WIDGET_CRATES: &[&str] = &["gpui_component", "gpui_base"];

/// The traits whose implementors upstream draws.
const DRAWN_TRAITS: &[&str] = &["RenderOnce", "Render", "Element", "IntoElement"];

/// Calls of a widget type's associated functions outside the helpers that put
/// no widget on screen, as (file, `Type::function`, why).
const NOT_WIDGET_CONSTRUCTORS: &[(&str, &str, &str)] = &[(
    "pages/feedback.rs",
    "Kbd::format",
    "the shortcut tooltip's text: a String, the keystroke as a Kbd draws it (kbd.rs, Kbd::format)",
)];

/// Whether `file` is one the first rule of `every_widget_reports_itself`
/// leaves out: a helper file, the inspector, the test module, or an info file.
fn exempt_from_the_first_rule(file: &str) -> bool {
    HELPER_FILES.contains(&file)
        || file == UNREPORTED_MODULE
        || file == TEST_MODULE
        || file.starts_with(INFO_DIR)
}

/// Every `.rs` file under `dir`, appended to `out`.
fn collect_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The types `source` implements one of `DRAWN_TRAITS` for, or derives
/// `IntoElement` on.
fn drawn_types(source: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut deriving = false;
    for line in source.lines().map(str::trim_start) {
        if line.starts_with("#[derive(") && line.contains("IntoElement") {
            deriving = true;
            continue;
        }
        if deriving {
            if line.starts_with("#[") || line.starts_with("//") {
                continue;
            }
            deriving = false;
            let declared = ["struct ", "enum "]
                .iter()
                .find_map(|kw| line.split_once(kw).map(|(_, rest)| leading_ident(rest)));
            if let Some(name) = declared.filter(|n| !n.is_empty()) {
                out.push(name);
            }
            continue;
        }
        let Some(rest) = line.strip_prefix("impl") else {
            continue;
        };
        let Some((head, ty)) = rest.split_once(" for ") else {
            continue;
        };
        let trait_name = head
            .split_whitespace()
            .last()
            .and_then(|t| t.rsplit("::").next())
            .unwrap_or("");
        if !DRAWN_TRAITS.contains(&trait_name) {
            continue;
        }
        let path = ty
            .trim_start()
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
            .next()
            .unwrap_or("");
        let name = path.rsplit("::").next().unwrap_or("");
        if !name.is_empty() {
            out.push(name);
        }
    }
    out
}

/// The widget types of gpui-component and gpui-base, read from their
/// sources: every drawn type but the `…State` models.
fn upstream_widget_types(roots: &[(String, PathBuf)]) -> BTreeSet<String> {
    let mut files = Vec::new();
    for (name, root) in roots {
        if WIDGET_CRATES.iter().any(|c| c.replace('_', "-") == *name) {
            collect_sources(root, &mut files);
        }
    }
    let mut out = BTreeSet::new();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        out.extend(
            drawn_types(&text)
                .into_iter()
                .filter(|name| !name.ends_with("State"))
                .map(str::to_string),
        );
    }
    out
}

/// The names the `use` items of `code`, a [`blanked`] file, bring in from a
/// widget crate: types, and modules a path can start from.
fn toolkit_names(code: &str) -> BTreeSet<&str> {
    let mut out = BTreeSet::new();
    for krate in WIDGET_CRATES {
        let open = format!("use {krate}::");
        for (at, _) in code.match_indices(&open) {
            if code
                .get(..at)
                .and_then(|t| t.chars().next_back())
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            let from = at + open.len();
            let Some(end) = code.get(from..).and_then(|t| t.find(';')) else {
                continue;
            };
            out.extend(
                code.get(from..from + end)
                    .unwrap_or("")
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .filter(|w| !w.is_empty() && !matches!(*w, "self" | "as" | "crate" | "super")),
            );
        }
    }
    out
}

/// Every call of an associated function of a type in `widgets` in `code`, a
/// [`blanked`] file, that the file's `use` items resolve to a widget crate:
/// the offset of the type and `Type::function`.
fn widget_constructions(code: &str, widgets: &BTreeSet<String>) -> Vec<(usize, String)> {
    let names = toolkit_names(code);
    let mut out = Vec::new();
    for (sep, _) in code.match_indices("::") {
        let after = code.get(sep + 2..).unwrap_or("");
        let function = leading_ident(after);
        let is_call = after
            .get(function.len()..)
            .is_some_and(|t| t.trim_start().starts_with('('));
        if function.is_empty()
            || !function.starts_with(|c: char| c.is_lowercase() || c == '_')
            || !is_call
        {
            continue;
        }
        let before = code.get(..sep).unwrap_or("");
        let ty = trailing_ident(before);
        if !ty.starts_with(char::is_uppercase) || !widgets.contains(ty) {
            continue;
        }
        let ty_at = sep - ty.len();
        // The first segment of the path the type is written with, if any.
        let mut root = None;
        let mut head = code.get(..ty_at).unwrap_or("");
        while let Some(path) = head.strip_suffix("::") {
            let segment = trailing_ident(path);
            if segment.is_empty() {
                break;
            }
            root = Some(segment);
            head = path.get(..path.len() - segment.len()).unwrap_or("");
        }
        let resolves = match root {
            None => names.contains(ty),
            Some(root) => WIDGET_CRATES.contains(&root) || names.contains(root),
        };
        if resolves {
            out.push((ty_at, format!("{ty}::{function}")));
        }
    }
    out
}

/// Whether `body`, [`blanked`] code, wraps something in `.info(ui, id, info)`
/// -- by method or by path -- rather than calling the `ButtonVariants::info()`
/// that takes nothing.
fn reports(body: &str) -> bool {
    body.contains("InfoExt::info(")
        || body.match_indices(".info(").any(|(at, call)| {
            body.get(at + call.len()..)
                .is_some_and(|rest| !rest.trim_start().starts_with(')'))
        })
}

/// The body of `item` and of every private function of the same file it
/// calls by name, directly or through another: what a public helper builds
/// includes the parts it delegates to.
fn reached_bodies(
    code: &str,
    items: &[FnItem<'_>],
    item: &FnItem<'_>,
) -> Vec<std::ops::Range<usize>> {
    let mut reached = vec![item.body.clone()];
    let mut ix = 0;
    while let Some(body) = reached.get(ix).cloned() {
        ix += 1;
        let text = code.get(body.clone()).unwrap_or("");
        for callee in items.iter().filter(|f| !is_public(code, f.at)) {
            let called = text.match_indices(callee.name).any(|(at, _)| {
                let before = text.get(..at).unwrap_or("");
                let after = text.get(at + callee.name.len()..).unwrap_or("");
                after.starts_with('(')
                    && !before.ends_with(|c: char| {
                        c.is_alphanumeric() || c == '_' || c == '.' || c == ':'
                    })
                    && trailing_ident(before.trim_end()) != "fn"
            });
            if called && !reached.contains(&callee.body) {
                reached.push(callee.body.clone());
            }
        }
    }
    reached
}

/// What `every_widget_reports_itself` finds in `files`, given upstream's
/// `widgets`: the widgets nothing reports, the `exempt` entries that match no
/// call any more, how many constructions the helper files hold, and how many
/// public helpers construct a widget -- themselves or through a private
/// function of their file (`reached_bodies`).
fn unreported_widgets(
    files: &[(&str, &str)],
    widgets: &BTreeSet<String>,
    exempt: &[(&str, &str, &str)],
) -> (Vec<String>, Vec<String>, usize, usize) {
    let mut findings = Vec::new();
    let mut stale = Vec::new();
    let mut in_helpers = 0usize;
    let mut helpers = 0usize;
    let mut exempted = BTreeSet::new();
    for &(file, raw) in files {
        let code = blanked(raw);
        let starts = line_offsets(raw);
        let built = widget_constructions(&code, widgets);
        if HELPER_FILES.contains(&file) {
            in_helpers += built.len();
            let items = fn_items(raw, &code);
            for item in items.iter().filter(|item| is_public(&code, item.at)) {
                let bodies = reached_bodies(&code, &items, item);
                let inside: BTreeSet<&str> = built
                    .iter()
                    .filter(|(at, _)| bodies.iter().any(|body| body.contains(at)))
                    .map(|(_, call)| call.as_str())
                    .collect();
                if inside.is_empty() {
                    continue;
                }
                helpers += 1;
                let reported = bodies
                    .iter()
                    .any(|body| reports(code.get(body.clone()).unwrap_or("")));
                if !reported {
                    findings.push(format!(
                        "{file}:{}: `{}` builds {} and never calls .info(",
                        line_at(&starts, item.at),
                        item.name,
                        inside.into_iter().collect::<Vec<_>>().join(", ")
                    ));
                }
            }
        } else if !exempt_from_the_first_rule(file) {
            for (at, call) in built {
                if exempt.iter().any(|(f, c, _)| *f == file && *c == call) {
                    exempted.insert((file, call));
                    continue;
                }
                findings.push(format!(
                    "{file}:{}: {call}( builds a widget outside demo.rs and chrome.rs, \
                     so nothing reports it",
                    line_at(&starts, at)
                ));
            }
        }
    }
    for (file, call, _) in exempt {
        if files.iter().any(|(f, _)| f == file) && !exempted.contains(&(*file, (*call).to_string()))
        {
            stale.push(format!(
                "NOT_WIDGET_CONSTRUCTORS lists {call} in {file}, which no longer calls it"
            ));
        }
    }
    (findings, stale, in_helpers, helpers)
}

/// Spec §10.1: no gpui-component widget is built outside `demo.rs` and
/// `chrome.rs`, and every public helper there that builds one reports it.
#[test]
fn every_widget_reports_itself() {
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the upstream sources could not be located, so no widget type is known: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let widgets = upstream_widget_types(&roots);
    assert!(
        widgets.contains("Tag") && widgets.contains("Button"),
        "the upstream sources yielded {} widget types, not Tag and Button among \
         them, so this test cannot recognise a widget",
        widgets.len()
    );
    let (findings, stale, in_helpers, helpers) =
        unreported_widgets(SHOWCASE_FILES, &widgets, NOT_WIDGET_CONSTRUCTORS);
    assert!(
        in_helpers > 0 && helpers > 0,
        "no widget construction found in demo.rs or chrome.rs ({in_helpers}), or \
         no public helper building one ({helpers}), so this test would pass \
         vacuously"
    );
    assert!(
        findings.is_empty(),
        "a widget is built where nothing reports it (spec §5.3, §10.1): build it \
         in a demo:: or chrome:: helper that calls .info(:\n  {}",
        findings.join("\n  ")
    );
    assert!(
        stale.is_empty(),
        "NOT_WIDGET_CONSTRUCTORS exempts a call the showcase no longer makes; \
         remove the entry:\n  {}",
        stale.join("\n  ")
    );
}

/// The scanners behind `every_widget_reports_itself` see what they must: a
/// constructor by name, through a module and through the crate, but not one
/// in a comment or a string, not a type the file does not import from a
/// widget crate, and not a `…State`; and a public helper that builds without
/// reporting, but not a private part or a helper that reports.
#[test]
fn the_widget_scanners_do_their_jobs() {
    let upstream = "#[derive(IntoElement)]\n\
                    /// A tag.\n\
                    pub struct Tag {}\n\
                    impl RenderOnce for Label {}\n\
                    impl<D: ListDelegate> Render for ListState<D> {}\n\
                    impl gpui::Element for Form {}\n\
                    impl Styled for Button {}\n";
    let widgets: BTreeSet<String> = drawn_types(upstream)
        .into_iter()
        .filter(|name| !name.ends_with("State"))
        .map(str::to_string)
        .collect();
    assert_eq!(
        widgets.iter().map(String::as_str).collect::<Vec<_>>(),
        vec!["Form", "Label", "Tag"]
    );

    let page = r#"use gpui_component::{form, label::Label};
fn page() {
    let a = Tag::primary();
    // Label::new("commented")
    let s = "Label::new(quoted)";
    let b = Label::new("x");
    let c = form::Form::horizontal();
    let d = gpui_component::tag::Tag::new();
    let e = other::Label::new("y");
    let f = ListState::new(d);
}
"#;
    let code = blanked(page);
    let starts = line_offsets(page);
    let found: Vec<(usize, String)> = widget_constructions(&code, &widgets)
        .into_iter()
        .map(|(at, call)| (line_at(&starts, at), call))
        .collect();
    assert_eq!(
        found,
        vec![
            (6, "Label::new".to_string()),
            (7, "Form::horizontal".to_string()),
            (8, "Tag::new".to_string()),
        ]
    );

    let helpers = r#"use gpui_component::{tag::Tag, label::Label};
pub(crate) fn reported(ui: &Ui, id: &'static str) -> Stateful<Div> {
    Tag::primary().info(ui, id, info::tag())
}
pub(crate) fn by_path(ui: &Ui, id: &'static str) -> Stateful<Div> {
    InfoExt::info(Tag::primary(), ui, id, info::tag())
}
fn part() -> Label {
    Label::new("part")
}
pub(crate) fn unreported() -> Tag {
    Tag::primary().info()
}
pub(crate) fn plain() -> Div {
    div()
}
pub(crate) fn delegates() -> Div {
    div().child(part())
}
fn inner(ui: &Ui, id: &'static str) -> Stateful<Div> {
    Label::new("inner").info(ui, id, info::label())
}
pub(crate) fn through(ui: &Ui, id: &'static str) -> Stateful<Div> {
    inner(ui, id)
}
"#;
    let (findings, stale, in_helpers, helpers) =
        unreported_widgets(&[("demo.rs", helpers), ("pages/p.rs", page)], &widgets, &[]);
    assert_eq!((in_helpers, helpers), (5, 5));
    assert!(stale.is_empty(), "{stale:?}");
    assert_eq!(
        findings,
        vec![
            "demo.rs:11: `unreported` builds Tag::primary and never calls .info(".to_string(),
            "demo.rs:17: `delegates` builds Label::new and never calls .info(".to_string(),
            "pages/p.rs:6: Label::new( builds a widget outside demo.rs and chrome.rs, so \
             nothing reports it"
                .to_string(),
            "pages/p.rs:7: Form::horizontal( builds a widget outside demo.rs and chrome.rs, \
             so nothing reports it"
                .to_string(),
            "pages/p.rs:8: Tag::new( builds a widget outside demo.rs and chrome.rs, so \
             nothing reports it"
                .to_string(),
        ]
    );
    let exempt = [
        ("pages/p.rs", "Label::new", "a sample"),
        ("pages/p.rs", "Tag::gone", "stale"),
    ];
    let (findings, stale, _, _) = unreported_widgets(&[("pages/p.rs", page)], &widgets, &exempt);
    assert!(
        !findings.iter().any(|f| f.contains("Label::new")),
        "{findings:?}"
    );
    assert_eq!(
        stale,
        vec![
            "NOT_WIDGET_CONSTRUCTORS lists Tag::gone in pages/p.rs, which no longer calls it"
                .to_string()
        ]
    );
}

/// Where `text`, a slice of `raw`, starts, or `fallback` if it is not a
/// slice of `raw`.
fn written_at(raw: &str, text: &str, fallback: usize) -> usize {
    let at = offset_in(raw, text);
    if text.as_ptr() >= raw.as_ptr() && at + text.len() <= raw.len() {
        at
    } else {
        fallback
    }
}

// ---------------------------------------------------------------------------
// The Theme Map has one swatch per ThemeColor field
// ---------------------------------------------------------------------------
//
// The Theme Map shows every field of gpui-component's `ThemeColor`, one
// swatch per `ThemeToken` variant (demo.rs), whose row claims the field it
// shows (`info::theme_map::row`). The enum and the row are the showcase's;
// the field list is upstream's, and a patch release that adds a field --
// or removes one, as `ThemeColor::tiles` went -- is what this catches.

/// The file and struct upstream declares the colour fields in.
const THEME_COLOR_FILE: &str = "theme/theme_color.rs";
const THEME_COLOR_OPEN: &str = "pub struct ThemeColor {";

/// The showcase's token enum, and the function whose arms claim its fields.
const THEME_TOKEN_OPEN: &str = "pub(crate) enum ThemeToken {";
const THEME_ROW_OPEN: &str = "pub fn row(";

/// The `pub` fields of the struct that opens at `open` in `source`.
fn struct_fields<'a>(source: &'a str, open: &str) -> Vec<&'a str> {
    let code = blanked(source);
    let Some(start) = code.find(open) else {
        return Vec::new();
    };
    let brace = start + open.len() - 1;
    let Some(end) = block_end(&code, brace) else {
        return Vec::new();
    };
    code.get(brace + 1..end - 1)
        .unwrap_or("")
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("pub "))
        .filter_map(|rest| {
            let start = offset_in(&code, rest);
            source.get(start..start + leading_ident(rest).len())
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The variants of the enum that opens at `open` in `source`.
fn enum_variants<'a>(source: &'a str, open: &str) -> Vec<&'a str> {
    let code = blanked(source);
    let Some(start) = code.find(open) else {
        return Vec::new();
    };
    let brace = start + open.len() - 1;
    let Some(end) = block_end(&code, brace) else {
        return Vec::new();
    };
    code.get(brace + 1..end - 1)
        .unwrap_or("")
        .split(',')
        .filter_map(|variant| {
            // Past its attributes, each on a line of its own.
            let line = variant
                .lines()
                .map(str::trim)
                .rfind(|l| !l.is_empty() && !l.starts_with('#'))?;
            let start = offset_in(&code, line);
            source.get(start..start + leading_ident(line).len())
        })
        .filter(|v| !v.is_empty())
        .collect()
}

/// Every arm `ThemeToken::X =>` of the function that opens at `open` in
/// `source`, with the field the first `claim(` after it names: `(X, field)`,
/// `field` empty where the arm has none that can be read.
fn token_rows<'a>(source: &'a str, open: &str) -> Vec<(&'a str, &'a str)> {
    let code = blanked(source);
    let Some(start) = code.find(open) else {
        return Vec::new();
    };
    let Some(brace) = code
        .get(start..)
        .and_then(|t| t.find('{'))
        .map(|ix| start + ix)
    else {
        return Vec::new();
    };
    let Some(end) = block_end(&code, brace) else {
        return Vec::new();
    };
    let arms: Vec<usize> = code
        .get(brace..end)
        .unwrap_or("")
        .match_indices("ThemeToken::")
        .map(|(ix, m)| brace + ix + m.len())
        .filter(|&at| {
            let name = leading_ident(code.get(at..).unwrap_or(""));
            code.get(at + name.len()..)
                .is_some_and(|t| t.trim_start().starts_with("=>"))
        })
        .collect();
    let claims: Vec<usize> = claim_opens(source)
        .into_iter()
        .map(|(open, _)| open)
        .collect();
    arms.iter()
        .enumerate()
        .map(|(ix, &at)| {
            let next = arms.get(ix + 1).copied().unwrap_or(end);
            let variant = leading_ident(source.get(at..).unwrap_or(""));
            let field = claims
                .iter()
                .find(|&&c| c > at && c < next)
                .and_then(|&c| call_args(source, c))
                .and_then(|args| args.get(1).copied())
                .and_then(unquote)
                .unwrap_or("");
            (variant, field)
        })
        .collect()
}

/// Where `name`, a slice of the file `path` whose text is `text`, is
/// written: `path:line`.
fn written_in(path: &str, text: &str, name: &str) -> String {
    let at = written_at(text, name, text.len());
    format!("{path}:{}", line_at(&line_offsets(text), at))
}

/// What `every_theme_color_field_has_one_theme_token` finds: `fields` are
/// upstream's, read from `(path, text)`, `variants` the enum's and `rows`
/// the claims of its arms, each read from its own file likewise.
fn theme_token_findings(
    (fields_path, fields_text, fields): (&str, &str, &[&str]),
    (variants_path, variants_text, variants): (&str, &str, &[&str]),
    (rows_path, rows_text, rows): (&str, &str, &[(&str, &str)]),
) -> Vec<String> {
    let mut findings = Vec::new();
    for variant in variants {
        let at = written_in(variants_path, variants_text, variant);
        match rows.iter().filter(|(v, _)| v == variant).count() {
            1 => {}
            0 => findings.push(format!(
                "{at}: ThemeToken::{variant} has no row claiming a field"
            )),
            n => findings.push(format!("{at}: ThemeToken::{variant} has {n} rows")),
        }
    }
    for (variant, field) in rows {
        let at = written_in(rows_path, rows_text, variant);
        if !variants.contains(variant) {
            findings.push(format!(
                "{at}: a row for ThemeToken::{variant}, which the enum does not declare"
            ));
        } else if field.is_empty() {
            findings.push(format!(
                "{at}: the row of ThemeToken::{variant} claims no field that can be read"
            ));
        } else if !fields.contains(field) {
            findings.push(format!(
                "{at}: ThemeToken::{variant} shows `{field}`, which ThemeColor does not declare"
            ));
        }
    }
    for field in fields {
        let at = written_in(fields_path, fields_text, field);
        let shown: Vec<&str> = rows
            .iter()
            .filter(|(v, f)| f == field && variants.contains(v))
            .map(|(v, _)| *v)
            .collect();
        match shown.as_slice() {
            [_] => {}
            [] => findings.push(format!(
                "{at}: ThemeColor::{field} has no ThemeToken, so the Theme Map leaves it out"
            )),
            many => findings.push(format!(
                "{at}: ThemeColor::{field} is shown by {} ThemeTokens: {}",
                many.len(),
                many.join(", ")
            )),
        }
    }
    findings
}

/// The Theme Map shows every upstream `ThemeColor` field exactly once, and
/// nothing else (showcase spec §7.3).
#[test]
fn every_theme_color_field_has_one_theme_token() {
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the vendored sources could not be located, so nothing was checked: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let upstream = roots
        .iter()
        .find(|(name, _)| name == "gpui-component")
        .map(|(_, root)| root.join(THEME_COLOR_FILE));
    let text = upstream
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok());
    assert!(
        text.is_some(),
        "gpui-component's {THEME_COLOR_FILE} could not be read, so nothing was checked"
    );
    let text = text.unwrap_or_default();
    let upstream_path = upstream.as_deref().map(shorten).unwrap_or_default();
    let fields = struct_fields(&text, THEME_COLOR_OPEN);
    let source = |path: &str| {
        SHOWCASE_FILES
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, text)| *text)
            .unwrap_or_default()
    };
    let (demo, theme_map) = (source("demo.rs"), source(THEME_MAP_INFO));
    let variants = enum_variants(demo, THEME_TOKEN_OPEN);
    let rows = token_rows(theme_map, THEME_ROW_OPEN);
    assert!(
        !fields.is_empty() && !variants.is_empty() && !rows.is_empty(),
        "{} ThemeColor fields, {} ThemeToken variants and {} rows were read, so \
         this test would pass vacuously",
        fields.len(),
        variants.len(),
        rows.len()
    );
    let findings = theme_token_findings(
        (&upstream_path, &text, &fields),
        ("demo.rs", demo, &variants),
        (THEME_MAP_INFO, theme_map, &rows),
    );
    assert!(
        findings.is_empty(),
        "the Theme Map and gpui-component's ThemeColor ({} fields) disagree:\n  {}",
        fields.len(),
        findings.join("\n  ")
    );
}

/// The readers behind the Theme Map gate see a struct's fields, an enum's
/// variants past their doc comments and attributes, and each arm's claimed
/// field; the findings name the line of each.
#[test]
fn the_theme_token_readers_do_their_jobs() {
    let upstream = "pub struct ThemeColor {\n\
                    \x20   /// The background.\n\
                    \x20   pub background: Hsla,\n\
                    \x20   #[serde(default)]\n\
                    \x20   pub border: Hsla,\n\
                    \x20   pub tiles: Hsla,\n\
                    }\n";
    let fields = struct_fields(upstream, THEME_COLOR_OPEN);
    assert_eq!(fields, vec!["background", "border", "tiles"]);
    let tokens = "pub(crate) enum ThemeToken {\n\
                  \x20   /// Behind everything.\n\
                  \x20   Background,\n\
                  \x20   #[doc(hidden)]\n\
                  \x20   Border,\n\
                  \x20   Ring,\n\
                  }\n";
    let variants = enum_variants(tokens, THEME_TOKEN_OPEN);
    assert_eq!(variants, vec!["Background", "Border", "Ring"]);
    let rows = "pub fn row(t: &Theme, token: ThemeToken) -> Row {\n\
                \x20   match token {\n\
                \x20       ThemeToken::Background => (claim(\"value\", \"background\", t.background, \"c.rs:1\"), |i| i),\n\
                \x20       ThemeToken::Border => (\n\
                \x20           claim(\"value\", \"border\", t.border, \"c.rs:2\"),\n\
                \x20           |i| i.config(\"x\", \"ThemeToken::Ring is elsewhere\"),\n\
                \x20       ),\n\
                \x20       ThemeToken::Ring => (claim(\"value\", \"background\", t.ring, \"c.rs:3\"), |i| i),\n\
                \x20   }\n\
                }\n";
    let read = token_rows(rows, THEME_ROW_OPEN);
    assert_eq!(
        read,
        vec![
            ("Background", "background"),
            ("Border", "border"),
            ("Ring", "background")
        ]
    );
    assert_eq!(
        theme_token_findings(
            ("theme_color.rs", upstream, &fields),
            ("demo.rs", tokens, &variants),
            ("info/theme_map.rs", rows, &read),
        ),
        vec![
            "theme_color.rs:3: ThemeColor::background is shown by 2 ThemeTokens: \
             Background, Ring"
                .to_string(),
            "theme_color.rs:6: ThemeColor::tiles has no ThemeToken, so the Theme Map \
             leaves it out"
                .to_string(),
        ]
    );
}

// ---------------------------------------------------------------------------
// A colour claim is read at the line it cites
// ---------------------------------------------------------------------------
//
// Widget-info spec section 4. A panel says which theme field a widget reads,
// which is a statement about a *dependency's* source: nothing in this crate
// can keep it true on its own. Each claim therefore carries the line it was
// read at, and this opens that line and requires the field to be there.
//
// A line and not a symbol, although `file.rs, Symbol` is the form the prose
// notes use. `ButtonVariant::text_color` holds `Self::Link => link` and
// `Self::Text => foreground.opacity(0.9)` two lines apart
// (`button.rs:1078-1079`), so a symbol-scoped check finds `foreground` inside
// that function and passes Button (Link)'s claim of it. Only a line separates
// variants that share a function. The cost is drift -- an insertion earlier
// in a file moves every later line -- so a failure prints what the cited line
// *now* says, which is what tells "the field moved" from "the claim was
// wrong".
//
// The vendored paths come from `cargo metadata`, run from the test rather
// than from a build script: a test runs after the build, so it can simply ask
// cargo, and a published crate does not gain a build script to locate a
// *dev*-dependency's source.
//
// A claim is a `claim("role", "field", value, "cite")` call in one of the
// `info/` files (showcase spec §3.2 and §10.2), and a note is a
// `.config`/`.not_themeable`/`.instance` call; each is read into a `Claim` or
// a `Prose`, so the gates below ask their questions of both alike.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The crates a citation may name, by package name.
const CITED_CRATES: &[&str] = &[
    "gpui-component",
    "gpui-base",
    "gpui-pre",
    "gpui-pre-wgpu",
    "native-theme",
    "egui",
];

/// The cited crates a citation reaches only by naming them
/// (`native-theme/icons.rs`): their `icons.rs`, `lib.rs` and the like would
/// otherwise join every bare name's candidates, which say nothing about them.
const NAMED_ONLY: &[&str] = &["gpui-pre-wgpu", "native-theme", "egui"];

/// Set once the citation pass has finished, so an uncited claim fails too
/// (spec section 6.6). Until then the count is reported.
const REQUIRE_CITATIONS: bool = true;

/// The arguments of the call whose `(` is at `open`, split at depth-0 commas.
///
/// Scans the source as written, because what matters here -- the field a
/// claim names and the line it cites -- are string literals.
fn call_args(raw: &str, open: usize) -> Option<Vec<&str>> {
    let mut depth = 0usize;
    let mut at = open;
    let mut last = open + 1;
    let mut out = Vec::new();
    while at < raw.len() {
        let rest = raw.get(at..)?;
        if let Some(after) = rest.strip_prefix("//") {
            at += 2 + after.find('\n').unwrap_or(after.len());
            continue;
        }
        if let Some(len) = char_literal_len(rest) {
            at += len;
            continue;
        }
        if let Some(hashes) = raw_string_hashes(rest) {
            let close = format!("\"{}", "#".repeat(hashes));
            let from = hashes + 2;
            at += match rest.get(from..).and_then(|t| t.find(&close)) {
                Some(ix) => from + ix + close.len(),
                None => rest.len(),
            };
            continue;
        }
        if let Some(body) = rest.strip_prefix('"') {
            at += 1 + end_of_string(body, "\"");
            continue;
        }
        match rest.chars().next() {
            Some('(' | '[' | '{') => depth += 1,
            Some(')' | ']' | '}') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    // A trailing comma before the close leaves only
                    // whitespace here; that is not an argument.
                    let tail = raw.get(last..at)?;
                    if !tail.trim().is_empty() {
                        out.push(tail);
                    }
                    return Some(out);
                }
            }
            Some(',') if depth == 1 => {
                out.push(raw.get(last..at)?);
                last = at + 1;
            }
            _ => {}
        }
        at += char_len(rest);
    }
    None
}

/// The contents of a Rust string literal, or `None` if `text` is not one.
fn unquote(text: &str) -> Option<&str> {
    text.trim().strip_prefix('"')?.strip_suffix('"')
}

/// The 1-based line that byte offset `at` falls on.
fn line_at(starts: &[usize], at: usize) -> usize {
    starts.partition_point(|&s| s <= at)
}

/// One colour claim of one panel.
struct Claim<'a> {
    file: &'a str,
    line: usize,
    widget: &'a str,
    /// The call it is written with.
    call: ClaimCall,
    role: &'a str,
    field: &'a str,
    /// The value expression, as written: the colour, or an `Option` of it
    /// for a `stated_claim` or an `edge_claim`.
    value: &'a str,
    /// An `edge_claim`'s width, as written.
    width: Option<&'a str>,
    /// The file's text before the claim, where a binding its value reads
    /// is bound.
    before: &'a str,
    cited_at: &'a str,
}

/// The calls a colour claim is written with (`info/mod.rs`): `claim` with
/// its colour, `stated_claim` with a colour the theme may leave unstated,
/// and `edge_claim` with the colour of a line and the width it is drawn at,
/// each of which claims nothing where there is nothing to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClaimCall {
    Claim,
    Stated,
    Edge,
}

impl ClaimCall {
    const ALL: [Self; 3] = [Self::Claim, Self::Stated, Self::Edge];

    fn name(self) -> &'static str {
        match self {
            Self::Claim => "claim",
            Self::Stated => "stated_claim",
            Self::Edge => "edge_claim",
        }
    }

    /// The one shape a gate can read (spec §3.2): the role, the field and
    /// the citation string literals.
    fn shape(self) -> &'static str {
        match self {
            Self::Claim => r#"claim("role", "field", value, "cite")"#,
            Self::Stated => r#"stated_claim("role", "field", colour, "cite")"#,
            Self::Edge => r#"edge_claim("role", "field", colour, width, "cite")"#,
        }
    }
}

/// The `(` of every claim call in `raw` that is code, in the order they are
/// written, with the call it opens. The call in the body of each helper is
/// the helper's own, passing its arguments on, not a claim of a panel, and
/// is left out.
fn claim_opens(raw: &str) -> Vec<(usize, ClaimCall)> {
    let helpers = [ClaimCall::Stated, ClaimCall::Edge].map(ClaimCall::name);
    let mut out: Vec<(usize, ClaimCall)> = ClaimCall::ALL
        .iter()
        .flat_map(|&call| {
            code_calls(raw, call.name())
                .into_iter()
                .map(move |open| (open, call))
        })
        .filter(|&(open, _)| !helpers.contains(&enclosing_fn(raw, open)))
        .collect();
    out.sort_by_key(|(open, _)| *open);
    out
}

/// Every claim call in `raw` that is code: the line it is on, the call, and
/// its arguments.
fn claim_calls(raw: &str) -> Vec<(usize, ClaimCall, Vec<&str>)> {
    let starts = line_offsets(raw);
    claim_opens(raw)
        .into_iter()
        .map(|(open, call)| {
            (
                line_at(&starts, open),
                call,
                call_args(raw, open).unwrap_or_default(),
            )
        })
        .collect()
}

/// A claim call's arguments as a gate reads them.
struct ClaimArgs<'a> {
    role: &'a str,
    field: &'a str,
    value: &'a str,
    width: Option<&'a str>,
    cited: &'a str,
}

/// A claim call's role, field, value, width and citation, or `None` unless
/// it is in `call`'s shape (`ClaimCall::shape`): the arguments it takes, the
/// role, the field and the citation string literals. The value and the
/// width are returned as written, for `value_reads_field`.
fn claim_literals<'a>(call: ClaimCall, args: &[&'a str]) -> Option<ClaimArgs<'a>> {
    let (role, field, value, width, cited) = match (call, args) {
        (ClaimCall::Claim | ClaimCall::Stated, &[role, field, value, cited]) => {
            (role, field, value, None, cited)
        }
        (ClaimCall::Edge, &[role, field, value, width, cited]) => {
            (role, field, value, Some(width.trim()), cited)
        }
        _ => return None,
    };
    Some(ClaimArgs {
        role: unquote(role)?,
        field: unquote(field)?,
        value: value.trim(),
        width,
        cited: unquote(cited)?,
    })
}

/// The helpers a claim's value may be built with in place of naming its
/// field, each for a reason:
///
/// - `opaque(` (info/icons.rs): a recoloured icon's colour is the
///   foreground the icons were recoloured with when their set was loaded
///   (`Showcase::icon_cache_fg`), with the alpha dropped as the SVG drops
///   it; that copy is passed in, not read off the theme where it is used.
/// - `.input_background(`: upstream's `Theme::input_background()`, which
///   paints input in dark mode and background in light (theme/mod.rs:493-498);
///   the one claim built with it (info/buttons.rs, `disabled_fill`) is the
///   dark-mode arm and names input.
///
/// The showcase's own `input_background(` and `ghost_hover(` need no entry:
/// they return claims whose own values name their fields.
const VALUE_HELPERS: &[&str] = &["opaque(", ".input_background("];

/// Whether a claim's `value` reads the `field` it names -- `t.<field>`,
/// `t.colors.<field>`, `base.tokens.colors.<field>`, or the field through
/// any other path -- or is built with one of `VALUE_HELPERS`. A swatch whose
/// value reads another field shows a colour its field line does not name.
fn value_reads_field(value: &str, field: &str) -> bool {
    let code = without_comments_or_strings(value);
    let named = code.match_indices('.').any(|(at, _)| {
        let rest = code.get(at + 1..).unwrap_or("");
        leading_ident(rest) == field
    });
    named || VALUE_HELPERS.iter().any(|helper| code.contains(helper))
}

/// The helpers a claim in the 0.8.0 form reads its home's property with
/// (`info/mod.rs`), by the property: the part's or the text's value where the
/// theme states it. At a state other than `NONE` the helper's `state_` form
/// may stand in its place, which reads the value only where a rule states it
/// for that state, as 0.7.2's soft option of a state. A text's `color` and an
/// icon's (`expander.arrow(NONE).color`) each have a helper of their own,
/// and so has a focus ring's stroke (`focus_ring.stroke.color`).
const HOME_PROPERTIES: &[(&str, &str)] = &[
    ("fill", "fill_of"),
    ("stroke.color", "stroke_color_of"),
    ("color", "text_color_of"),
    ("color", "icon_color_of"),
    ("color", "ring_stroke_color_of"),
];

/// Whether a claim's `field` is in the 0.8.0 form: a home as the table of
/// homes (`native-theme/tests/next_homes.toml`) writes it, a query home
/// `<widget>.<part>(<state>).<property>` or a global's path
/// (`colors.window.background`). A field of the 0.7.2 form is one
/// identifier, an upstream token's or a 0.7.2 leaf's name.
fn is_home(field: &str) -> bool {
    field.contains('.')
}

/// The widget, the part, the state's `WidgetState` bits and the property of
/// a query home, `<widget>.<part>(<state>).<property>`, its state the bits
/// joined by `|` (`NONE` at rest); `None` for a home of another form, a
/// global's path or a query with axis values (`NONE; variant=Primary`),
/// which no claim reads yet.
fn query_home(field: &str) -> Option<(&str, &str, Vec<&str>, &str)> {
    let (head, rest) = field.split_once('(')?;
    let (query, property) = rest.split_once(").")?;
    let (widget, part) = head.split_once('.')?;
    let name = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    let bit = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c == '_');
    let states: Vec<&str> = query.split('|').collect();
    (name(widget) && name(part) && states.iter().all(|s| bit(s)))
        .then_some((widget, part, states, property))
}

/// The arguments of every call of the function `name` in `code`, a value
/// with its comments, strings and whitespace removed: `name(` where `name`
/// is not the tail of a longer name, a method or a path's last segment.
fn calls_of<'a>(code: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("{name}(");
    code.match_indices(open.as_str())
        .filter(|(at, _)| {
            code.get(..*at)
                .and_then(|t| t.chars().next_back())
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.' || c == ':'))
        })
        .filter_map(|(at, _)| {
            let args = code.get(at + open.len()..)?;
            let mut depth = 1usize;
            let end = args.char_indices().find_map(|(i, c)| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(i)
            })?;
            args.get(..end)
        })
        .collect()
}

/// Whether `arg`, a helper's argument, is the query of `widget`'s `part` at
/// exactly the `WidgetState` bits `states`, sorted, on a theme reached by a
/// plain path: `&r.button.body(WidgetState::HOVER|WidgetState::CHECKED)`.
fn queries(arg: &str, widget: &str, part: &str, states: &[String]) -> bool {
    let arg = arg.trim_start_matches('&').trim_end_matches(',');
    let call = format!(".{widget}.{part}(");
    let Some(at) = arg.find(call.as_str()) else {
        return false;
    };
    let receiver = arg.get(..at).unwrap_or("");
    let path = !receiver.is_empty()
        && receiver
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    let Some(query) = arg
        .get(at + call.len()..)
        .and_then(|rest| rest.strip_suffix(')'))
    else {
        return false;
    };
    let mut bits: Vec<String> = query
        .trim_end_matches(',')
        .split('|')
        .map(str::to_string)
        .collect();
    bits.sort();
    path && bits == states
}

/// What is wrong with a value of a claim in the 0.8.0 form, if anything: a
/// query home's value calls its property's helper (`HOME_PROPERTIES`) on that
/// widget's part queried at that state, a global's value reads its path.
fn home_value_finding(value: &str, field: &str) -> Option<String> {
    let code: String = without_comments_or_strings(value)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if !field.contains('(') {
        let path = format!(".{field}");
        let read = code.match_indices(path.as_str()).any(|(at, m)| {
            code.get(at + m.len()..)
                .and_then(|t| t.chars().next())
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
        });
        return (!read && !reads_field_part(&code, field)).then(|| {
            format!(
                "its value `{value}` reads no `{path}`, nor calls a helper of \
                 HOME_PROPERTIES on the part it names"
            )
        });
    }
    let Some((widget, part, states, property)) = query_home(field) else {
        return Some(
            "it is no home the gate reads: <widget>.<part>(<state>).<property>, \
             the state's bits joined by `|`, or a global's path"
                .to_string(),
        );
    };
    let mut helpers: Vec<String> = Vec::new();
    for (_, helper) in HOME_PROPERTIES.iter().filter(|(p, _)| *p == property) {
        helpers.push(helper.to_string());
        if states != ["NONE"] {
            helpers.push(format!("state_{helper}"));
        }
    }
    if helpers.is_empty() {
        return Some(format!("no helper of HOME_PROPERTIES reads `{property}`"));
    }
    let mut wanted: Vec<String> = states.iter().map(|s| format!("WidgetState::{s}")).collect();
    wanted.sort();
    let read = helpers.iter().any(|helper| {
        calls_of(&code, helper)
            .iter()
            .any(|arg| queries(arg, widget, part, &wanted))
    });
    (!read).then(|| {
        format!(
            "its value `{value}` calls none of {} on `.{widget}.{part}({})`",
            helpers.join(", "),
            wanted.join(" | ")
        )
    })
}

/// Whether `code`, a value with its comments, strings and whitespace
/// removed, reads the home `field` of a part a widget holds as a field and
/// does not query by state, `<widget>.<part>.<property>`
/// (`popover.panel.stroke.color`): it calls the property's helper
/// (`HOME_PROPERTIES`) on exactly that part, reached by a plain path,
/// `&r.popover.panel`.
fn reads_field_part(code: &str, field: &str) -> bool {
    HOME_PROPERTIES.iter().any(|(property, helper)| {
        let Some((widget, part)) = field
            .strip_suffix(&format!(".{property}"))
            .and_then(|head| head.split_once('.'))
        else {
            return false;
        };
        if part.contains('.') {
            return false;
        }
        let tail = format!(".{widget}.{part}");
        calls_of(code, helper).iter().any(|arg| {
            arg.trim_start_matches('&')
                .trim_end_matches(',')
                .strip_suffix(tail.as_str())
                .is_some_and(|receiver| {
                    !receiver.is_empty()
                        && receiver
                            .chars()
                            .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
                })
        })
    })
}

/// Whether `haystack` names the home `home` as a whole: not the tail of a
/// longer path or name, nor the head of one.
fn mentions_home(haystack: &str, home: &str) -> bool {
    haystack.match_indices(home).any(|(at, m)| {
        let before = haystack.get(..at).and_then(|t| t.chars().next_back());
        let after = haystack.get(at + m.len()..).and_then(|t| t.chars().next());
        before.is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
            && after.is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
    })
}

/// `text` with each line's `//` comment, doc comments included, removed: a
/// `//` inside a string literal is kept, and the strings are kept.
fn without_line_comments(text: &str) -> String {
    text.lines()
        .map(|line| {
            let mut in_string = false;
            let mut escaped = false;
            let mut previous = None;
            let mut end = line.len();
            for (ix, c) in line.char_indices() {
                if in_string {
                    match c {
                        _ if escaped => escaped = false,
                        '\\' => escaped = true,
                        '"' => in_string = false,
                        _ => {}
                    }
                } else if c == '"' {
                    in_string = true;
                } else if c == '/' && previous == Some('/') {
                    end = ix.saturating_sub(1);
                    break;
                }
                previous = Some(c);
            }
            line.get(..end).unwrap_or(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether the cited `span` names the home `home` in code, not in a comment:
/// spelt whole ([`mentions_home`]), or, for a global's path (`colors.focus_ring`), read
/// in code at that path off a binding of a 0.8.0 theme, one of the names
/// the connector gives it ([`THEME_BINDINGS`]), `r.colors.focus_ring`, the
/// binding no field of a longer path and no longer name after it -- a
/// global has no query for its reader to spell.
fn names_home(span: &str, home: &str) -> bool {
    if mentions_home(&without_line_comments(span), home) {
        return true;
    }
    if home.contains('(') {
        return false;
    }
    let code = without_comments_or_strings(span);
    let path = format!(".{home}");
    code.match_indices(path.as_str()).any(|(at, m)| {
        let head = code.get(..at).unwrap_or("");
        let binding = head
            .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
            .len();
        let after = code.get(at + m.len()..).and_then(|t| t.chars().next());
        head.get(binding..)
            .is_some_and(|name| THEME_BINDINGS.contains(&name))
            && !head.get(..binding).is_some_and(|t| t.ends_with('.'))
            && after.is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
    })
}

/// The names the connector binds a 0.8.0 theme to, `r` and `resolved`, off
/// which [`names_home`] takes a global read at its path.
const THEME_BINDINGS: &[&str] = &["r", "resolved"];

/// Whether `code` reads `field` through a path, `.<field>`.
fn reads_path(code: &str, field: &str) -> bool {
    code.match_indices('.').any(|(at, _)| {
        let rest = code.get(at + 1..).unwrap_or("");
        leading_ident(rest) == field
    })
}

/// Whether a claim's `value` reads a binding named after its `field` that
/// the code `before` it binds from that field, as a stated soft option is
/// read: the closure of `….<field>.map(|<field>| claim(..))`, or the pattern
/// of `if let Some(<field>) = s.<field>` (one of a tuple's, `if let
/// (Some(<field>), ..) = (s.<field>, ..)`). The last binding of that name
/// before the claim is the one read; one bound otherwise -- `let <field> =
/// s.<another>` -- is a colour its field line does not name.
fn value_reads_bound_field(before: &str, value: &str, field: &str) -> bool {
    if !mentions(&without_comments_or_strings(value), field) {
        return false;
    }
    let code = without_comments_or_strings(before);
    let last = |binder: String| {
        code.match_indices(binder.as_str())
            .map(|(at, _)| at)
            .filter(|&at| {
                // The name, not a longer one ending in it.
                code.get(..at)
                    .and_then(|t| t.chars().next_back())
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
            })
            .last()
    };
    let closure = last(format!("|{field}|"));
    let pattern = last(format!("Some({field})"));
    match (closure, pattern) {
        // A closure's receiver: the expression back to the arm, statement or
        // block it starts in.
        (Some(at), p) if p.is_none_or(|p| p < at) => {
            let head = code.get(..at).unwrap_or("");
            let from = ["=>", ";", "{"]
                .iter()
                .filter_map(|mark| head.rfind(mark))
                .max()
                .unwrap_or(0);
            reads_path(head.get(from..).unwrap_or(""), field)
        }
        // A pattern's scrutinee: the expression after its `=`, up to the
        // block it opens.
        (_, Some(at)) => {
            let tail = code.get(at..).unwrap_or("");
            let Some(eq) = tail.find('=') else {
                return false;
            };
            let scrutinee = tail.get(eq..).unwrap_or("");
            let end = scrutinee.find('{').unwrap_or(scrutinee.len());
            reads_path(scrutinee.get(..end).unwrap_or(""), field)
        }
        _ => false,
    }
}

/// The connector's public Looks, from the `pub use` lines of
/// `widgets/mod.rs`: what a theme-drawn control paints, per state, which the
/// widget draws from and its Widget Info prints from.
fn connector_looks() -> Vec<&'static str> {
    include_str!("widgets/mod.rs")
        .lines()
        .filter_map(|line| line.trim().strip_prefix("pub use "))
        .flat_map(|names| names.split(|c: char| !(c.is_alphanumeric() || c == '_')))
        .filter(|name| name.ends_with("Look"))
        .collect()
}

/// The fields a claim's `value` reads off a connector Look bound in the
/// function the claim is in, the code `before` it: `<name>.<field>`, where
/// `<name>` is bound by `let <name> =` or `let Some(<name>) =` to an
/// expression that builds a Look (`CheckboxLook::radio(..)`) or fades one
/// (`.faded_over(..)`, a Look's), or, bound by no `let`, is a parameter
/// typed as one (`look: &CheckboxLook`). The last binding of the name is
/// the one read.
///
/// A theme-drawn control's info claims its colours from the Look the widget
/// draws from, never from the leaf by hand (the M9 rulings' drawn-value
/// class): the swatch is then the colour painted -- a disabled control's
/// faded -- and no `.<field>` names the leaf. The claim still names the leaf
/// the Look reads, and cites the line it reads it at; the showcase's
/// `a_theme_drawn_controls_info_prints_its_look` holds each swatch to the
/// Look's field.
fn look_fields_read(before: &str, value: &str) -> Vec<String> {
    let looks = connector_looks();
    let code = without_comments_or_strings(before);
    let code = code
        .rfind("fn ")
        .and_then(|at| code.get(at..))
        .unwrap_or(&code);
    let builds_a_look = |expr: &str| {
        expr.contains(".faded_over(")
            || looks.iter().any(|look| expr.contains(&format!("{look}::")))
    };
    let is_look = |name: &str| {
        let bound = [format!("let {name} ="), format!("let Some({name}) =")]
            .iter()
            .filter_map(|binder| code.rfind(binder.as_str()).map(|at| at + binder.len()))
            .max();
        match bound {
            Some(from) => {
                let expr = code.get(from..).unwrap_or("");
                builds_a_look(
                    expr.get(..expr.find(';').unwrap_or(expr.len()))
                        .unwrap_or(""),
                )
            }
            None => looks.iter().any(|look| {
                code.contains(&format!("{name}: &{look}"))
                    || code.contains(&format!("{name}: {look}"))
            }),
        }
    };
    let value = without_comments_or_strings(value);
    value
        .match_indices('.')
        .filter_map(|(at, _)| {
            let name = trailing_ident(value.get(..at).unwrap_or(""));
            let starts_a_path = value
                .get(..at.saturating_sub(name.len()))
                .and_then(|t| t.chars().next_back())
                .is_none_or(|c| c != '.');
            let field = leading_ident(value.get(at + 1..).unwrap_or(""));
            (!name.is_empty() && !field.is_empty() && starts_a_path && is_look(name))
                .then(|| field.to_string())
        })
        .collect()
}

/// The methods a note is written with (spec §3.2).
const NOTE_METHODS: &[&str] = &["config", "not_themeable", "instance"];

/// Every `.config(`, `.not_themeable(` and `.instance(` call in `raw` that is
/// code and has two arguments, the first a string literal: the line its text
/// starts on, the `what`, and the text as written. And the line of every
/// two-argument call whose `what` is not a literal -- a note in a shape
/// spec §3.2 does not allow, which the prose gate reports rather than skips,
/// since a note nothing reads is a citation nothing checks.
///
/// The text is taken as written, not only when it is a literal: a note built
/// with `format!` cites upstream just as well, and `prose_citations` finds a
/// citation inside the literal either way. A call with another number of
/// arguments is some other type's method of the same name, not a note.
fn note_calls(raw: &str) -> (Vec<(usize, &str, &str)>, Vec<usize>) {
    let starts = line_offsets(raw);
    let mut out = Vec::new();
    let mut unreadable = Vec::new();
    for name in NOTE_METHODS {
        for open in method_calls(raw, name) {
            let Some(args) = call_args(raw, open) else {
                continue;
            };
            let &[what, text] = args.as_slice() else {
                continue;
            };
            let Some(what) = unquote(what) else {
                unreadable.push(line_at(&starts, open));
                continue;
            };
            let text = text.trim();
            out.push((line_at(&starts, offset_in(raw, text)), what, text));
        }
    }
    out.sort_by_key(|(line, _, _)| *line);
    unreadable.sort_unstable();
    (out, unreadable)
}

/// The `(` of every call of the method `name` in `raw` that is code: a
/// [`code_calls`] match with a `.` before it, wherever rustfmt breaks the
/// chain.
fn method_calls(raw: &str, name: &str) -> Vec<usize> {
    code_calls(raw, name)
        .into_iter()
        .filter(|&open| {
            raw.get(..open.saturating_sub(name.len()))
                .is_some_and(|before| before.trim_end().ends_with('.'))
        })
        .collect()
}

/// The name of the last function declared above byte offset `at`, or `"?"`:
/// what a message calls the widget a claim or a note belongs to, since each
/// kind's claims sit in a function of its own (spec §3.4).
fn enclosing_fn(raw: &str, at: usize) -> &str {
    raw.get(..at)
        .unwrap_or("")
        .lines()
        .rev()
        .map(str::trim_start)
        .filter(|l| {
            l.starts_with("fn ") || l.starts_with("pub fn ") || l.starts_with("pub(crate) fn ")
        })
        .find_map(fn_name_on)
        .unwrap_or("?")
}

/// A note's text: the file and line it is written on, the function it is in
/// -- the widget whose info it belongs to -- and the text as written.
type Prose<'a> = (&'a str, usize, &'a str, &'a str);

/// Every colour claim of the showcase, and every note's text.
fn showcase_claims() -> (Vec<Claim<'static>>, Vec<Prose<'static>>) {
    let mut claims = Vec::new();
    let mut prose = Vec::new();
    for (file, raw) in SHOWCASE_FILES {
        let (c, p) = claims_in(file, raw);
        claims.extend(c);
        prose.extend(p);
    }
    (claims, prose)
}

/// Every colour claim of one showcase file, and every note's text.
///
/// The test module is read too. Its claims are written to exercise the
/// model, but a claim anywhere in the showcase is a statement about upstream
/// and has to be as true as one on a page.
fn claims_in<'a>(file: &'a str, raw: &'a str) -> (Vec<Claim<'a>>, Vec<Prose<'a>>) {
    let mut claims = Vec::new();
    let mut prose = Vec::new();
    for (line, call, args) in claim_calls(raw) {
        let Some(ClaimArgs {
            role,
            field,
            value,
            width,
            cited,
        }) = claim_literals(call, &args)
        else {
            continue;
        };
        let widget = args
            .first()
            .map_or("?", |arg| enclosing_fn(raw, offset_in(raw, arg)));
        let before = args
            .first()
            .map_or("", |arg| raw.get(..offset_in(raw, arg)).unwrap_or(""));
        claims.push(Claim {
            file,
            line,
            widget,
            call,
            role,
            field,
            value,
            width,
            before,
            cited_at: cited,
        });
    }
    for (line, _, text) in note_calls(raw).0 {
        prose.push((file, line, enclosing_fn(raw, offset_in(raw, text)), text));
    }
    (claims, prose)
}

/// A citation `<file>.rs:<line>` or `<file>.rs:<from>-<to>`.
fn parse_citation(text: &str) -> Option<(&str, usize, usize)> {
    let (path, span) = text.rsplit_once(':')?;
    if !path.ends_with(".rs") {
        return None;
    }
    match span.split_once('-') {
        Some((a, b)) => Some((path, a.parse().ok()?, b.parse().ok()?)),
        None => {
            let n: usize = span.parse().ok()?;
            Some((path, n, n))
        }
    }
}

/// Every file a citation could name, across the crates searched.
///
/// A citation gives a path, not always a crate. One that starts with a
/// crate's name is that crate's file alone: `gpui-component/button/button.rs`.
/// One that names a directory is the file at that path in each crate, or,
/// where none has it, every file of its name below one -- a citation that
/// names its directory has said which file it means, and a basename sweep
/// would drag the other crates' same-named files back in. A bare name is
/// every file of that name in every crate searched: gpui-component has
/// `button/button.rs` and `speech/button.rs`, gpui-base `src/button.rs`, and
/// no first match can say which of them the author read. Rather than guess,
/// every candidate is returned; the gate keeps those that bear the citation
/// out, and where more than one does, it asks for the crate.
fn candidates(citation: &str, roots: &[(String, PathBuf)]) -> Vec<PathBuf> {
    // A leading crate name picks one root: `radio.rs` sits at `src/radio.rs`
    // in gpui-component *and* gpui-base, so no directory can tell them
    // apart and the citation has to name the crate.
    if let Some((head, tail)) = citation.split_once('/')
        && let Some((_, root)) = roots.iter().find(|(name, _)| name == head)
    {
        let path = root.join(tail);
        return if path.is_file() {
            vec![path]
        } else {
            Vec::new()
        };
    }

    let searched = roots
        .iter()
        .filter(|(name, _)| !NAMED_ONLY.contains(&name.as_str()))
        .map(|(_, root)| root);
    let mut out = Vec::new();
    if citation.contains('/') {
        for root in searched.clone() {
            let direct = root.join(citation);
            if direct.is_file() {
                out.push(direct);
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    let base = citation.rsplit('/').next().unwrap_or(citation);
    for root in searched {
        collect_named(root, base, &mut out);
    }
    out
}

/// A path with everything above the crate directory dropped, for a message
/// a reader can act on.
fn shorten(path: &Path) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.iter().rev().filter_map(|p| p.to_str()) {
        parts.push(part);
        if part.starts_with("gpui-")
            || part.starts_with("egui-")
            || part == "native-theme-gpui"
            || part == "native-theme"
        {
            break;
        }
    }
    parts.reverse();
    parts.join("/")
}

/// Every file under `dir` named `name`, appended to `out`.
fn collect_named(dir: &Path, name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_named(&path, name, out);
        } else if path.file_name().is_some_and(|f| f == name) && !out.contains(&path) {
            out.push(path);
        }
    }
}

/// The `src` directory of each crate a citation may name, and this crate's.
///
/// From `cargo metadata` only -- never a registry path or a version literal,
/// as `scripts/check_widget_coverage.py` also insists. A crate missing from
/// the metadata fails the test rather than being skipped.
fn cited_source_dirs() -> Result<Vec<(String, PathBuf)>, String> {
    let out = std::process::Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|e| format!("could not run `cargo metadata`: {e}"))?;
    if !out.status.success() {
        return Err(format!("`cargo metadata` failed: {:?}", out.status));
    }
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("metadata is not JSON: {e}"))?;
    let packages = meta
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "cargo metadata has no packages array".to_string())?;

    let mut roots = Vec::new();
    for want in CITED_CRATES {
        let manifest = packages
            .iter()
            .find(|p| p.get("name").and_then(serde_json::Value::as_str) == Some(want))
            .and_then(|p| p.get("manifest_path"))
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("`{want}` is not in the cargo metadata"))?;
        let src = Path::new(manifest)
            .parent()
            .ok_or_else(|| format!("`{want}` has no manifest directory"))?
            .join("src");
        if !src.is_dir() {
            return Err(format!("`{want}` has no src at {}", src.display()));
        }
        roots.push(((*want).to_string(), src));
    }
    roots.push((
        "native-theme-gpui".to_string(),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
    ));
    // The showcase itself: a colour the *application* chooses -- a chart
    // series, say -- has no upstream line to cite, and saying so is more
    // useful than leaving the claim bare.
    roots.push((
        "showcase".to_string(),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("examples"),
    ));
    Ok(roots)
}

/// What is wrong with `claim`, if anything: its value reads another field
/// than the one it names, or the line it cites does not read that field.
/// `roots` are the crates a citation may name, `code` the showcase's files
/// with comments and strings removed. A claim with no citation is counted
/// by the caller, not judged here.
fn claim_finding(
    claim: &Claim<'_>,
    roots: &[(String, PathBuf)],
    code: &[String],
) -> Option<String> {
    value_finding(claim).or_else(|| citation_finding(claim, roots, code))
}

/// What is wrong with `claim`'s value, if anything: the value is what the
/// swatch paints, and it has to be the field the claim names, or the line
/// cited vouches for a colour nobody shows.
fn value_finding(claim: &Claim<'_>) -> Option<String> {
    if is_home(claim.field) && look_fields_read(claim.before, claim.value).is_empty() {
        return home_value_finding(claim.value, claim.field).map(|why| {
            format!(
                "{} [{}] {}:{}: claims `{}`, but {why}",
                claim.widget, claim.role, claim.file, claim.line, claim.field
            )
        });
    }
    if value_reads_field(claim.value, claim.field)
        || value_reads_bound_field(claim.before, claim.value, claim.field)
        || !look_fields_read(claim.before, claim.value).is_empty()
    {
        return None;
    }
    Some(format!(
        "{} [{}] {}:{}: claims `{}`, but its value `{}` reads no `.{}`, \
         uses none of VALUE_HELPERS and reads no connector Look",
        claim.widget, claim.role, claim.file, claim.line, claim.field, claim.value, claim.field
    ))
}

/// What is wrong with the line `claim` cites, if anything: it does not read
/// the field the claim names, or it cannot be found.
fn citation_finding(
    claim: &Claim<'_>,
    roots: &[(String, PathBuf)],
    code: &[String],
) -> Option<String> {
    // `showcase` with no line: the *application* chooses this colour, so
    // there is no upstream read to point at. A line would be worse than
    // useless -- the showcase is what is being edited, so every edit
    // above a self-citation silently invalidates it, which is exactly
    // what happened when this was first tried. A home the showcase draws
    // (`input.field(HOVER).stroke.color`) is spelt by no line of `src/next`
    // either: its value check alone holds it, which reads the property's
    // helper on exactly that part, state and property -- held here too, as
    // a value read off a Look passes `value_finding` without it.
    if claim.cited_at == "showcase" {
        if is_home(claim.field) {
            return home_value_finding(claim.value, claim.field).map(|why| {
                format!(
                    "{} [{}] {}:{}: cited as the application's own home `{}`, but {why}",
                    claim.widget, claim.role, claim.file, claim.line, claim.field
                )
            });
        }
        if code.iter().any(|text| mentions(text, claim.field)) {
            return None;
        }
        return Some(format!(
            "{} [{}] {}:{}: cited as the application's own, but the \
             showcase never sets `{}`",
            claim.widget, claim.role, claim.file, claim.line, claim.field
        ));
    }
    let Some((path, first, last)) = parse_citation(claim.cited_at) else {
        return Some(format!(
            "{} [{}] {}:{}: `{}` is not <file>.rs:<line>",
            claim.widget, claim.role, claim.file, claim.line, claim.cited_at
        ));
    };
    let files = candidates(path, roots);
    if files.is_empty() {
        return Some(format!(
            "{} [{}] {}:{}: cites {path}, which does not exist",
            claim.widget, claim.role, claim.file, claim.line
        ));
    }
    // A line number against the wrong file means nothing, and a bare
    // name can match several crates -- `toggle.rs` is gpui-component's
    // `button/toggle.rs` and gpui-base's `toggle.rs`. The author knows
    // which one they read, so the citation has to say.
    if files.len() > 1 {
        return Some(format!(
            "{} [{}] {}:{}: `{path}` is ambiguous; name the directory too. \
             It matches: {}",
            claim.widget,
            claim.role,
            claim.file,
            claim.line,
            files
                .iter()
                .map(|f| shorten(f))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let file = files.first()?;
    let Ok(text) = std::fs::read_to_string(file) else {
        return Some(format!(
            "{} [{}] {}:{}: cites {path}, which could not be read",
            claim.widget, claim.role, claim.file, claim.line
        ));
    };
    let lines: Vec<&str> = text.lines().collect();
    let span = if first == 0 || first > last || last > lines.len() {
        None
    } else {
        lines.get(first - 1..last)
    };
    let Some(span) = span else {
        return Some(format!(
            "{} [{}] {}:{}: cites {}, but {} has {} lines",
            claim.widget,
            claim.role,
            claim.file,
            claim.line,
            claim.cited_at,
            shorten(file),
            lines.len()
        ));
    };
    let named = if is_home(claim.field) {
        names_home(&span.join("\n"), claim.field)
    } else {
        mentions(&span.join("\n"), claim.field)
    };
    if named {
        return None;
    }
    let shown = span.first().map(|l| l.trim()).unwrap_or("(blank)");
    Some(format!(
        "{} [{}] {}:{}: claims `{}` at {}\n      that line now reads: {}",
        claim.widget, claim.role, claim.file, claim.line, claim.field, claim.cited_at, shown
    ))
}

/// Spec section 4.2: every colour claim's cited line reads the field it names.
///
/// A claim with no citation is counted, not failed: the citation pass runs
/// page by page and each commit stays green while the count falls.
#[test]
fn every_colour_claim_is_read_at_the_line_it_cites() {
    // A gate that silently skips is not a gate: if the sources cannot be
    // located, the check has not run, and that is a failure.
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the vendored sources could not be located, so nothing was checked: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let (claims, _) = showcase_claims();
    assert!(
        claims.iter().any(|c| c.file != TEST_MODULE),
        "no colour claims found outside the test module, so this test would pass \
         vacuously for every claim the showcase shows"
    );
    // Against the *code*, strings removed: the panel text names the field
    // too, so searching the files as written would let a claim vouch for
    // itself.
    let code: Vec<String> = SHOWCASE_FILES
        .iter()
        .map(|(_, text)| without_comments_or_strings(text))
        .collect();

    let mut wrong = Vec::new();
    // A `claim(` call in any other shape is one this gate cannot read, and a
    // claim nothing reads is a claim nothing checks.
    for (file, raw) in SHOWCASE_FILES {
        for (line, call, args) in claim_calls(raw) {
            if claim_literals(call, &args).is_none() {
                wrong.push(format!(
                    "{file}:{line}: not {}, so nothing can check it",
                    call.shape()
                ));
            }
        }
    }
    let mut uncited = 0usize;
    for claim in &claims {
        // A swatch reads its field whether or not its line is cited yet.
        wrong.extend(value_finding(claim));
        if claim.cited_at.is_empty() {
            uncited += 1;
            continue;
        }
        wrong.extend(citation_finding(claim, &roots, &code));
    }

    assert!(
        wrong.is_empty(),
        "{} of {} colour claims are not read at the line they cite:\n  {}",
        wrong.len(),
        claims.len(),
        wrong.join("\n  ")
    );
    assert!(
        !REQUIRE_CITATIONS || uncited == 0,
        "{uncited} of {} colour claims carry no citation",
        claims.len()
    );
    if uncited > 0 {
        println!(
            "Widget Info citations: {} of {} cited, {uncited} to go",
            claims.len() - uncited,
            claims.len()
        );
    }
}

/// The claims of an edge's colour that are no edge, by the panel function
/// and the role, each with its reason: a colour the theme gives a line,
/// painted where no line is drawn, so no line width can hide it.
const EDGE_COLOURS_NOT_EDGES: &[(&str, &str, &str)] = &[
    (
        "native_number_input",
        "step button hovered, the edge colour at 40%",
        "a fill: the showcase tints a hovered step button with the field's edge colour, input.field(NONE).stroke.color, where upstream tints it with its input token (input/number_input.rs, NumberInput::render)",
    ),
    (
        "native_number_input",
        "step button pressed, the edge colour at 60%",
        "a fill: the showcase tints a pressed step button with the field's edge colour, input.field(NONE).stroke.color, where upstream tints it with its input token (input/number_input.rs, NumberInput::render)",
    ),
];

/// Whether a claim's `value` reads a colour the resolved theme gives a
/// line: a `<widget>.border.color`, or a `<widget>.<part>_border_color`,
/// through a path or a binding named after it. An upstream token --
/// `t.border`, `t.input`, `t.ring` -- is neither.
fn reads_edge_colour(value: &str) -> bool {
    let code = without_comments_or_strings(value);
    let border_colour = code.match_indices("border.color").any(|(at, m)| {
        let before = code.get(..at).and_then(|t| t.chars().next_back());
        let after = code.get(at + m.len()..).and_then(|t| t.chars().next());
        before.is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
            && after.is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
    });
    border_colour
        || code
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|ident| ident.ends_with("_border_color"))
}

/// Whether a claim's `value` reads a part's stroke colour of the 0.8.0
/// model, through the helper `HOME_PROPERTIES` names for `stroke.color` or
/// its `state_` form.
fn reads_stroke_colour(value: &str) -> bool {
    let code: String = without_comments_or_strings(value)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    HOME_PROPERTIES
        .iter()
        .filter(|(property, _)| *property == "stroke.color")
        .any(|(_, helper)| {
            !calls_of(&code, helper).is_empty()
                || !calls_of(&code, &format!("state_{helper}")).is_empty()
        })
}

/// Whether a claim's `value` reads the `color` of a binding the code
/// `before` it binds to a resolved border, `let <b> = &<path>.border;`, as
/// `info/` binds one: `stated(b.color)` is `<path>.border.color` by another
/// name. The last binding of the name in the function the claim is in is
/// the one read.
fn reads_bound_border_colour(before: &str, value: &str) -> bool {
    let code = without_comments_or_strings(before);
    let code = code
        .rfind("fn ")
        .and_then(|at| code.get(at..))
        .unwrap_or(&code);
    let value = without_comments_or_strings(value);
    value.match_indices(".color").any(|(at, m)| {
        let after = value.get(at + m.len()..).and_then(|t| t.chars().next());
        if after.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return false;
        }
        let name = trailing_ident(value.get(..at).unwrap_or(""));
        let starts_a_path = value
            .get(..at.saturating_sub(name.len()))
            .and_then(|t| t.chars().next_back())
            .is_none_or(|c| c != '.');
        if name.is_empty() || !starts_a_path {
            return false;
        }
        let binder = format!("let {name} =");
        let Some(bound) = code.rfind(&binder) else {
            return false;
        };
        let expr = code.get(bound + binder.len()..).unwrap_or("");
        let expr = expr
            .get(..expr.find(';').unwrap_or(expr.len()))
            .unwrap_or("");
        let expr = expr.trim();
        expr.ends_with(".border")
    })
}

/// Whether `claim` is of an edge colour: its value reads one by path
/// ([`reads_edge_colour`]), through a bound border
/// ([`reads_bound_border_colour`]), a part's stroke colour of the 0.8.0
/// model ([`reads_stroke_colour`]), or off a connector Look, whose edge
/// colours are its `border` and its `<part>_border` ([`look_fields_read`]).
fn is_edge_claim(claim: &Claim<'_>) -> bool {
    reads_edge_colour(claim.value)
        || reads_stroke_colour(claim.value)
        || reads_bound_border_colour(claim.before, claim.value)
        || look_fields_read(claim.before, claim.value)
            .iter()
            .any(|field| field == "border" || field.ends_with("_border"))
}

/// The edge class (the M9 rulings): a claim whose value reads a colour the
/// resolved theme gives a line goes through `edge_claim`, with the width the
/// drawing strokes that colour at, so it claims no edge where the line is
/// drawn at no width -- material-3's buttons and popups, a card where the
/// theme states no card edge. A `claim` or a `stated_claim` of such a
/// colour is the unconditional edge M8 T5 and M9 found by hand, one panel
/// at a time.
///
/// Keyed on the value, not the role: a role says what the reader is told,
/// and "line" or "ring" names a focus ring, a tab's indicator or a chart's
/// axis as well. A claim of such a colour that is not a line takes its
/// reason in `EDGE_COLOURS_NOT_EDGES`. Every claim it classes, every
/// exemption and every width an `edge_claim` pairs its colour with is
/// printed, for the reviewer who reads that the width is the drawing's.
///
/// Run it with `cargo test -p native-theme-gpui --lib
/// every_edge_colour_is_claimed_through_edge_claim -- --nocapture`.
#[test]
fn every_edge_colour_is_claimed_through_edge_claim() {
    let (claims, _) = showcase_claims();
    let mut wrong = Vec::new();
    let mut classed = Vec::new();
    let mut exempted = Vec::new();
    let mut edges = 0usize;
    for claim in claims.iter().filter(|c| is_edge_claim(c)) {
        let at = format!(
            "{}:{} {} [{}]",
            claim.file, claim.line, claim.widget, claim.role
        );
        if claim.call == ClaimCall::Edge {
            edges += 1;
            let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
            classed.push(format!(
                "{at}: {} at {}",
                flat(claim.value),
                flat(claim.width.unwrap_or("?"))
            ));
            continue;
        }
        match EDGE_COLOURS_NOT_EDGES
            .iter()
            .find(|(widget, role, _)| *widget == claim.widget && *role == claim.role)
        {
            Some((_, _, why)) => exempted.push(format!("{at}: {why}")),
            None => wrong.push(format!(
                "{at}: {} of an edge colour, `{}`; claim it through edge_claim with the \
                 width it is drawn at, or give EDGE_COLOURS_NOT_EDGES the reason it is no line",
                claim.call.name(),
                claim.value
            )),
        }
    }
    let unused: Vec<String> = EDGE_COLOURS_NOT_EDGES
        .iter()
        .filter(|(widget, role, _)| {
            !claims.iter().any(|c| {
                c.widget == *widget
                    && c.role == *role
                    && c.call != ClaimCall::Edge
                    && is_edge_claim(c)
            })
        })
        .map(|(widget, role, _)| format!("{widget} [{role}]"))
        .collect();
    println!(
        "\nEdge claims: {edges} through edge_claim, {} exempt\n  {}\n  Exempt:\n  {}",
        exempted.len(),
        classed.join("\n  "),
        exempted.join("\n  ")
    );
    assert!(
        wrong.is_empty(),
        "{} claims of an edge colour do not go through edge_claim:\n  {}",
        wrong.len(),
        wrong.join("\n  ")
    );
    assert!(
        unused.is_empty(),
        "EDGE_COLOURS_NOT_EDGES names claims of an edge colour that are gone: {}",
        unused.join(", ")
    );
    assert!(
        edges > 0,
        "no edge_claim was found, so this test would pass vacuously for every edge the showcase claims"
    );
}

/// Every `theme().<field>` and `theme().tokens.<field>` read in `text`.
///
/// A field, not a method: `theme().is_dark()` asks something *about* the
/// theme rather than naming a colour a widget paints, so an identifier
/// followed by `(` is skipped.
fn theme_reads(text: &str) -> BTreeSet<&str> {
    const OPEN: &str = "theme().";
    let mut out = BTreeSet::new();
    let mut from = 0usize;
    while let Some(ix) = text.get(from..).and_then(|t| t.find(OPEN)) {
        let at = from + ix + OPEN.len();
        from = at;
        let mut rest = text.get(at..).unwrap_or("");
        if let Some(after) = rest.strip_prefix("tokens.") {
            rest = after;
        }
        let ident = leading_ident(rest);
        if ident.is_empty() || rest.get(ident.len()..).is_some_and(|t| t.starts_with('(')) {
            continue;
        }
        out.insert(ident);
    }
    out
}

/// The Theme Map's infos: one swatch per ThemeColor field, which between
/// them name every field by construction. Counted as panels, they would
/// leave the omission report nothing to find, so it leaves them out;
/// `every_theme_color_field_has_one_theme_token` holds them to the field
/// list instead.
const THEME_MAP_INFO: &str = "info/theme_map.rs";

/// Whether a claim or a note in `file` is one a widget's panel shows: not the
/// test module's, and not a Theme Map swatch's.
fn is_widget_panel(file: &str) -> bool {
    file != TEST_MODULE && file != THEME_MAP_INFO
}

/// Spec section 5: the theme fields the cited files read that no widget's
/// panel names.
///
/// The plan ordered this after the citation pass for a reason -- once every
/// claim carries a citation, the widget-to-file mapping is exact rather than
/// guessed: **the files a panel cites are the files its widget is implemented
/// in**. So the scope of this report is the union of those files, and no new
/// guesser is needed.
///
/// The bar is *no panel anywhere names it*, not *this panel names it*.
/// `button.rs` holds ten Button variants; measuring each Button panel against
/// the whole file would report the other nine's tokens as omissions and bury
/// the report in noise it was already known to produce. A field some other
/// panel names is documented in the showcase, just not here.
///
/// The panels are the widgets' own: the test module's claims are checked but
/// are not what the showcase tells its reader, and the Theme Map's swatches
/// name every field by construction (`THEME_MAP_INFO`), so neither counts.
///
/// Printed, never failed (W6). A panel legitimately says nothing about states
/// and variants its demo does not show, and turning that into a gate would
/// need an exception per unshown state across a hundred widgets -- the sprawl
/// this design exists to avoid. The residual is a number someone chose: it is
/// recorded in the CHANGELOG.
///
/// Run it with `cargo test -p native-theme-gpui --lib the_omission_report --
/// --nocapture`.
#[test]
fn the_omission_report() {
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the vendored sources could not be located, so nothing was measured: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let (claims, _) = showcase_claims();
    let claims: Vec<&Claim<'_>> = claims.iter().filter(|c| is_widget_panel(c.file)).collect();
    assert!(
        !claims.is_empty(),
        "no widget panel's claims were found, so this report would be empty \
         for the wrong reason"
    );
    let panels: BTreeSet<&str> = claims.iter().map(|c| c.widget).collect();

    // Every file a claim cites, with the panels that cite it. An ambiguous or
    // unparseable citation is left out here; the citation gate already fails
    // on both, so this report never has to speak about them.
    let mut cited: BTreeMap<PathBuf, BTreeSet<&str>> = BTreeMap::new();
    for claim in &claims {
        let Some((path, _, _)) = parse_citation(claim.cited_at) else {
            continue;
        };
        let found = candidates(path, &roots);
        if found.len() != 1 {
            continue;
        }
        let Some(file) = found.first() else {
            continue;
        };
        cited.entry(file.clone()).or_default().insert(claim.widget);
    }
    assert!(
        !cited.is_empty(),
        "no cited file could be located, so this report would be empty for \
         the wrong reason"
    );

    // What the panels say: every argument of every `claim(` and note call,
    // since a field named in a config line or a not-themeable note is
    // described just as much as one that carries a swatch, and the geometry
    // lines' texts.
    let mut said: Vec<&str> = Vec::new();
    for (_, raw) in demo_files().filter(|(file, _)| is_widget_panel(file)) {
        said.extend(claim_calls(raw).into_iter().flat_map(|(_, _, args)| args));
        said.extend(
            note_calls(raw)
                .0
                .into_iter()
                .flat_map(|(_, what, text)| [what, text]),
        );
    }
    let (notes, _) = next_geometry_note_entries(geometry_notes_source());
    said.extend(notes.into_iter().map(|(_, _, text)| text));
    let said = said.join("\n");

    let mut unnamed: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut texts: Vec<(PathBuf, String)> = Vec::new();
    for file in cited.keys() {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        texts.push((file.clone(), text));
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (file, text) in &texts {
        for field in theme_reads(text) {
            seen.insert(field);
            if mentions(&said, field) {
                continue;
            }
            unnamed.entry(field).or_default().insert(shorten(file));
        }
    }

    println!(
        "\nWidget Info omission report\n  {} widget panels cite {} files, which \
         read {} distinct theme fields.\n  {} of those are named by no widget panel:",
        panels.len(),
        cited.len(),
        seen.len(),
        unnamed.len()
    );
    for (field, files) in &unnamed {
        println!(
            "    {field:<28} {}",
            files.iter().cloned().collect::<Vec<_>>().join(", ")
        );
    }
    if unnamed.is_empty() {
        println!("    (none)");
    }
}

/// Every `file.rs, Symbol` in a panel's prose.
fn prose_citations(text: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(ix) = text.get(from..).and_then(|t| t.find(".rs,")) {
        let dot = from + ix;
        from = dot + ".rs,".len();
        let Some(head) = text.get(..dot) else {
            continue;
        };
        let start = match head
            .rfind(|c: char| !(c.is_alphanumeric() || c == '_' || c == '/' || c == '.' || c == '-'))
        {
            Some(i) => i + 1,
            None => 0,
        };
        let Some(path) = text.get(start..dot + 3) else {
            continue;
        };
        let Some(after) = text.get(from..) else {
            continue;
        };
        let body = after.trim_start();
        let end = body
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
            .unwrap_or(body.len());
        let Some(symbol) = body.get(..end).map(|s| s.trim_end_matches(':')) else {
            continue;
        };
        if !symbol.is_empty() && symbol.starts_with(char::is_alphabetic) {
            out.push((path, symbol));
        }
        from += (after.len() - body.len()) + end;
    }
    out
}

/// One cited range of lines, `(first, last)`, and the symbol the citation
/// names for it, which the range has to hold.
type CitedRange<'a> = ((usize, usize), Option<&'a str>);

/// Every `file.rs:N` and `file.rs:N-M` in a panel's prose, as the path and
/// its line ranges. A `, A`, `, A-B` or `, :A-B` straight after one is
/// another range of the same file (`button.rs:102-141, 1185`); a `, Symbol`
/// after the ranges names what they hold, as a colour claim names its field
/// (`button.rs:1110-1115, shadow`); a `; :A-B` after that opens another group
/// of the same file's ranges, with a symbol of its own
/// (`styled.rs:179-184, focus_ring_style; :250-298, focus_style`). A
/// symbol's citation followed by the lines inside it, `file.rs, Symbol,
/// lines N-M` (or `: line N`, and `lines A and B`), cites those lines of the
/// file too; the symbol names what they are inside, not what they say, so
/// those ranges carry none.
fn line_citations(text: &str) -> Vec<(&str, Vec<CitedRange<'_>>)> {
    /// A line number at the start of `s` and what follows it, where the
    /// number ends a word: `3px` and `9.5` are no line, the `42` that ends a
    /// sentence at `42.` is.
    fn number(s: &str) -> Option<(usize, &str)> {
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let rest = s.get(end..)?;
        let decimal = rest
            .strip_prefix('.')
            .is_some_and(|after| after.starts_with(|c: char| c.is_alphanumeric() || c == '_'));
        if end == 0 || decimal || rest.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
            return None;
        }
        Some((s.get(..end)?.parse().ok()?, rest))
    }
    /// A range `N` or `N-M` at the start of `s`, and what follows it.
    fn range(s: &str) -> Option<((usize, usize), &str)> {
        let (first, rest) = number(s)?;
        match rest.strip_prefix('-').and_then(number) {
            Some((last, rest)) => Some(((first, last), rest)),
            None => Some(((first, first), rest)),
        }
    }
    /// A symbol at the start of `s` -- an identifier or a `::` path -- and
    /// what follows it.
    fn symbol(s: &str) -> Option<(&str, &str)> {
        if !s.starts_with(char::is_alphabetic) {
            return None;
        }
        let end = s
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
            .unwrap_or(s.len());
        let name = s.get(..end)?.trim_end_matches(':');
        Some((name, s.get(name.len()..)?))
    }
    /// The path that ends in the `.rs` at `dot`.
    fn path_at(text: &str, dot: usize) -> Option<&str> {
        let head = text.get(..dot)?;
        let start = match head
            .rfind(|c: char| !(c.is_alphanumeric() || c == '_' || c == '/' || c == '.' || c == '-'))
        {
            Some(i) => i + 1,
            None => 0,
        };
        text.get(start..dot + 3)
    }
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(ix) = text.get(from..).and_then(|t| t.find(".rs:")) {
        let dot = from + ix;
        from = dot + ".rs:".len();
        let (Some(path), Some(after)) = (path_at(text, dot), text.get(from..)) else {
            continue;
        };
        let Some((first, mut rest)) = range(after) else {
            continue;
        };
        let mut ranges: Vec<CitedRange<'_>> = vec![(first, None)];
        let mut group = 0usize;
        loop {
            if let Some((next, tail)) = rest
                .strip_prefix(", ")
                .map(|t| t.strip_prefix(':').unwrap_or(t))
                .and_then(range)
            {
                ranges.push((next, None));
                rest = tail;
            } else if let Some((name, tail)) = rest.strip_prefix(", ").and_then(symbol) {
                for cited in ranges.iter_mut().skip(group) {
                    cited.1 = Some(name);
                }
                rest = tail;
                let Some((next, tail)) = rest.strip_prefix("; :").and_then(range) else {
                    break;
                };
                group = ranges.len();
                ranges.push((next, None));
                rest = tail;
            } else {
                break;
            }
        }
        from = text.len() - rest.len();
        out.push((path, ranges));
    }
    let mut from = 0usize;
    while let Some(ix) = text.get(from..).and_then(|t| t.find(".rs, ")) {
        let dot = from + ix;
        from = dot + ".rs, ".len();
        let (Some(path), Some(after)) = (path_at(text, dot), text.get(from..)) else {
            continue;
        };
        let Some(rest) = symbol(after)
            .map(|(_, rest)| rest)
            .and_then(|rest| rest.strip_prefix(", ").or_else(|| rest.strip_prefix(": ")))
            .and_then(|rest| {
                rest.strip_prefix("lines ")
                    .or_else(|| rest.strip_prefix("line "))
            })
        else {
            continue;
        };
        let Some((first, mut rest)) = range(rest) else {
            continue;
        };
        let mut ranges: Vec<CitedRange<'_>> = vec![(first, None)];
        while let Some((next, tail)) = rest.strip_prefix(" and ").and_then(range) {
            ranges.push((next, None));
            rest = tail;
        }
        from = text.len() - rest.len();
        out.push((path, ranges));
    }
    out
}

/// What is wrong with the citation of `symbol` in `path`, if anything: no
/// file of that name has it, or more than one does and the citation does not
/// say which.
fn symbol_citation_finding(
    path: &str,
    symbol: &str,
    roots: &[(String, PathBuf)],
) -> Option<String> {
    let files = candidates(path, roots);
    if files.is_empty() {
        return Some(format!("cites {path}, which does not exist"));
    }
    let leaf = symbol.rsplit("::").next().unwrap_or(symbol);
    let holding: Vec<String> = files
        .iter()
        .filter(|f| std::fs::read_to_string(f).is_ok_and(|t| mentions(&t, leaf)))
        .map(|f| shorten(f))
        .collect();
    match holding.as_slice() {
        [] => Some(format!(
            "cites {path}, {symbol} — `{leaf}` is in none of them"
        )),
        [_] => None,
        many => Some(format!(
            "cites {path}, {symbol}, which is ambiguous; name the crate. It matches: {}",
            many.join(", ")
        )),
    }
}

/// What is wrong with the citation of `ranges` in `path`, if anything: no
/// file of that name holds every range with the symbol the citation names for
/// it, or more than one does and the citation does not say which. A range
/// that moved inside its file passes an existence check; the symbol it no
/// longer holds is what shows it moved.
fn line_citation_finding(
    path: &str,
    ranges: &[CitedRange<'_>],
    roots: &[(String, PathBuf)],
) -> Option<String> {
    let files = candidates(path, roots);
    if files.is_empty() {
        return Some(format!("cites {path}, which does not exist"));
    }
    let lines_of = |file: &PathBuf| -> Option<Vec<String>> {
        let text = std::fs::read_to_string(file).ok()?;
        Some(text.lines().map(str::to_string).collect())
    };
    let span = |lines: &[String], (first, last): (usize, usize)| -> Option<String> {
        (first > 0 && first <= last)
            .then(|| lines.get(first - 1..last))
            .flatten()
            .map(|span| span.join("\n"))
    };
    let named = |files: &[&PathBuf]| {
        files
            .iter()
            .map(|f| shorten(f))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let cited = ranges
        .iter()
        .map(|&((a, b), symbol)| {
            let lines = if a == b {
                a.to_string()
            } else {
                format!("{a}-{b}")
            };
            match symbol {
                Some(symbol) => format!("{lines} ({symbol})"),
                None => lines,
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let all: Vec<&PathBuf> = files.iter().collect();
    let in_range: Vec<(&PathBuf, Vec<String>)> = all
        .iter()
        .filter_map(|file| {
            let lines = lines_of(file)?;
            ranges
                .iter()
                .all(|&(range, _)| span(&lines, range).is_some())
                .then_some((*file, lines))
        })
        .collect();
    if in_range.is_empty() {
        return Some(format!(
            "cites {path}:{cited}, past the end of {}",
            named(&all)
        ));
    }
    let holds = |lines: &[String]| {
        ranges.iter().all(|&(range, symbol)| match symbol {
            Some(symbol) => span(lines, range)
                .is_some_and(|text| mentions(&text, symbol.rsplit("::").next().unwrap_or(symbol))),
            None => true,
        })
    };
    let holding: Vec<&PathBuf> = in_range
        .iter()
        .filter(|(_, lines)| holds(lines))
        .map(|(file, _)| *file)
        .collect();
    match holding.as_slice() {
        [] => {
            let now: Vec<String> = in_range
                .iter()
                .flat_map(|(file, lines)| {
                    ranges.iter().filter_map(move |&(range, symbol)| {
                        let symbol = symbol?;
                        let text = span(lines, range)?;
                        let leaf = symbol.rsplit("::").next().unwrap_or(symbol);
                        (!mentions(&text, leaf)).then(|| {
                            format!(
                                "{}:{} holds no `{leaf}`; it now reads: {}",
                                shorten(file),
                                range.0,
                                text.lines().next().unwrap_or("").trim()
                            )
                        })
                    })
                })
                .collect();
            Some(format!(
                "cites {path}:{cited}, but the range has moved: {}",
                now.join("; ")
            ))
        }
        [_] => None,
        many => Some(format!(
            "cites {path}:{cited}, which is ambiguous; name the crate. It matches: {}",
            named(many)
        )),
    }
}

/// The prose readers read both citation forms, and the resolver asks for the
/// crate where a bare name could be several files: a bare `button.rs` whose
/// lines gpui-base's `src/button.rs` and gpui-component's `button/button.rs`
/// both hold is ambiguous, where the first-match rule read gpui-base's alone
/// and said nothing; a range only one holds picks it; a range that has moved
/// off the symbol it names fails though its lines exist; a crate the
/// bare-name sweep leaves out is reached by naming it.
#[test]
fn the_prose_citation_readers_do_their_jobs() {
    assert_eq!(
        line_citations(
            "x (button.rs:102-141, 1185) y (status_bar.rs:88, :96) z (a/b.rs:7, 3px) \
             (c.rs:9.5) (d.rs:) (e.rs:1110-1115, shadow) \
             (styled.rs:179-184, focus_ring_style; :250-298, focus_style) \
             (f.rs:3, 5, a::B; g)"
        ),
        [
            ("button.rs", vec![((102, 141), None), ((1185, 1185), None)]),
            ("status_bar.rs", vec![((88, 88), None), ((96, 96), None)]),
            ("a/b.rs", vec![((7, 7), None)]),
            ("e.rs", vec![((1110, 1115), Some("shadow"))]),
            (
                "styled.rs",
                vec![
                    ((179, 184), Some("focus_ring_style")),
                    ((250, 298), Some("focus_style"))
                ]
            ),
            ("f.rs", vec![((3, 3), Some("a::B")), ((5, 5), Some("a::B"))]),
        ]
    );
    // A citation that ends a sentence, and the lines a symbol's citation
    // names inside it, in each form the notes write them.
    assert_eq!(
        line_citations(
            "ends at h.rs:42. Then (i.rs, Sym, lines 3-5) (j.rs, a::B: line 7) \
             (k.rs, c, lines 8 and 10) (l.rs, Sym) (m.rs, Sym, lineage 4)"
        ),
        [
            ("h.rs", vec![((42, 42), None)]),
            ("i.rs", vec![((3, 5), None)]),
            ("j.rs", vec![((7, 7), None)]),
            ("k.rs", vec![((8, 8), None), ((10, 10), None)]),
        ]
    );
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the vendored sources could not be located, so nothing was checked: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let finding =
        |path: &str, ranges: &[CitedRange<'_>]| line_citation_finding(path, ranges, &roots);
    let planted = finding("button.rs", &[((10, 20), None)]);
    assert!(
        planted.as_deref().is_some_and(|f| f.contains("ambiguous")
            && f.contains("gpui-base-")
            && f.contains("/src/button.rs")
            && f.contains("/src/button/button.rs")),
        "a bare button.rs both crates' files hold is not reported ambiguous: {planted:?}"
    );
    let custom = "gpui-component/button/button.rs";
    assert_eq!(finding(custom, &[((10, 20), None)]), None);
    // Where `ButtonCustomVariant`'s setters start, and the same range moved
    // past its `impl` line: the lines exist, the symbol is gone.
    let at = std::fs::read_to_string(
        roots
            .iter()
            .find(|(n, _)| n == "gpui-component")
            .map(|(_, r)| r.join("button/button.rs"))
            .unwrap_or_default(),
    )
    .unwrap_or_default()
    .lines()
    .position(|l| l.trim_start().starts_with("impl ButtonCustomVariant"))
    .map(|ix| ix + 1);
    assert!(
        at.is_some(),
        "gpui-component's button/button.rs has no `impl ButtonCustomVariant`"
    );
    let at = at.unwrap_or_default();
    assert_eq!(
        finding(custom, &[((at, at + 40), Some("ButtonCustomVariant"))]),
        None
    );
    let drifted = finding(custom, &[((at + 4, at + 44), Some("ButtonCustomVariant"))]);
    assert!(
        drifted
            .as_deref()
            .is_some_and(|f| f.contains("has moved") && f.contains("ButtonCustomVariant")),
        "a range moved off the symbol it names is not reported: {drifted:?}"
    );
    let base_lines = std::fs::read_to_string(
        roots
            .iter()
            .find(|(n, _)| n == "gpui-base")
            .map(|(_, r)| r.join("button.rs"))
            .unwrap_or_default(),
    )
    .map(|t| t.lines().count())
    .unwrap_or_default();
    assert!(base_lines > 0, "gpui-base has no src/button.rs");
    let past = base_lines + 1;
    // A line past gpui-base's file, which gpui-component's longer one holds:
    // the one file with the line is the citation's.
    assert_eq!(finding("button.rs", &[((past, past), None)]), None);
    assert!(
        finding("gpui-base/button.rs", &[((past, past), None)])
            .is_some_and(|f| f.contains("past the end"))
    );
    // Both forms reach the finding: a line past the file's end is caught at
    // a sentence's end and inside a symbol's citation.
    for text in [
        format!("ends at gpui-base/button.rs:{past}."),
        format!("(gpui-base/button.rs, Button, lines {past}-{})", past + 1),
    ] {
        let cited = line_citations(&text);
        assert!(
            cited.len() == 1
                && cited.iter().all(|(path, ranges)| finding(path, ranges)
                    .is_some_and(|f| f.contains("past the end"))),
            "a line past gpui-base's button.rs in {text:?} is not caught: {cited:?}"
        );
    }
    assert!(
        symbol_citation_finding("link.rs", "Link", &roots).is_some_and(|f| f.contains("ambiguous"))
    );
    assert_eq!(
        symbol_citation_finding("native-theme/sficons.rs", "load_sf_icon_by_name", &roots),
        None
    );
    assert!(
        symbol_citation_finding("sficons.rs", "load_sf_icon_by_name", &roots)
            .is_some_and(|f| f.contains("does not exist")),
        "native-theme's files joined the bare-name sweep"
    );
}

/// Spec section 4.6: a symbol a "Not themeable" note cites still exists, and
/// a line it cites is still in the file.
///
/// A note written as a call is read whichever section it fills -- a config
/// line or an instance note citing upstream is as exposed to a deletion -- and
/// so is every `NEXT_GEOMETRY_NOTES` text, which reaches the inspector as a config
/// line, and every `HOW` line, which Widget Info shows under a listed leaf.
/// Both forms are read: `file.rs, Symbol` holds where exactly one file of
/// that name has the symbol, `file.rs:N-M, Symbol` where exactly one has the
/// lines and the symbol inside them; where several do, the citation has to
/// name its crate. The lines a symbol's citation names inside it
/// (`file.rs, Symbol, lines N-M`) have to exist in its file, and a citation
/// that ends a sentence (`file.rs:N.`) is read as any other. A note's line
/// citation may leave the symbol out; a `HOW` line's may not, so a range that
/// drifts inside its file is caught there.
///
/// Existence, never semantics. What a note *says* about upstream is a human's
/// to keep true; a note pointing at something upstream has **deleted** is one
/// a machine should catch, and this project has been bitten by exactly that
/// when `ThemeColor::tiles` went away in a patch release.
///
/// A note with no citation is not required to gain one: many state an absence
/// -- "the model carries no circular-progress diameter" -- with no symbol to
/// point at, and demanding a citation there would invite an invented one.
#[test]
fn every_prose_citation_still_exists() {
    // A gate that silently skips is not a gate: if the sources cannot be
    // located, the check has not run, and that is a failure.
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the vendored sources could not be located, so nothing was checked: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let (_, mut prose) = showcase_claims();
    let note_citations: usize = prose
        .iter()
        .filter(|(file, _, _, _)| *file != TEST_MODULE)
        .map(|(_, _, _, text)| prose_citations(text).len())
        .sum();
    // The geometry lines' texts, which a widget's info carries without a note
    // call of its own (spec §3.3).
    let info = geometry_notes_source();
    let starts = line_offsets(info);
    let (notes, _) = next_geometry_note_entries(info);
    let geometry_citations: usize = notes
        .iter()
        .map(|(_, _, text)| prose_citations(text).len())
        .sum();
    for (_, name, text) in notes {
        let line = line_at(&starts, offset_in(info, text));
        prose.push((NEXT_GEOMETRY_NOTES_FILE, line, name, text));
    }
    // The route lines, which a listed element's info shows under each leaf.
    let how = how_lines(how_source());
    assert!(
        how.is_ok(),
        "{}",
        how.as_ref().err().cloned().unwrap_or_default()
    );
    let how = how.unwrap_or_default();
    let how_citations: usize = how
        .iter()
        .map(|h| line_citations(h.text).len() + prose_citations(h.text).len())
        .sum();
    for h in &how {
        prose.push((
            HOW_FILE,
            h.line,
            h.homes.first().copied().unwrap_or(h.prefix),
            h.text,
        ));
    }

    let unreadable: Vec<String> = SHOWCASE_FILES
        .iter()
        .flat_map(|(file, raw)| {
            note_calls(raw)
                .1
                .into_iter()
                .map(move |line| format!("{file}:{line}"))
        })
        .collect();
    assert!(
        unreadable.is_empty(),
        "{} note calls have a `what` that is not a string literal, so nothing \
         reads their text or checks what it cites (spec §3.2):\n  {}",
        unreadable.len(),
        unreadable.join("\n  ")
    );

    let mut missing = Vec::new();
    let mut checked = 0usize;
    for (file, line, widget, text) in &prose {
        for (path, symbol) in prose_citations(text) {
            checked += 1;
            if let Some(finding) = symbol_citation_finding(path, symbol, &roots) {
                missing.push(format!("{widget} {file}:{line}: {finding}"));
            }
        }
        for (path, ranges) in line_citations(text) {
            checked += 1;
            // A route line names what each range holds, so a range that
            // moves inside its file is caught too.
            if *file == HOW_FILE && ranges.iter().any(|(_, symbol)| symbol.is_none()) {
                missing.push(format!(
                    "{widget} {file}:{line}: cites {path}:… without the symbol its lines \
                     hold; write `{path}:N-M, Symbol`"
                ));
            }
            if let Some(finding) = line_citation_finding(path, &ranges, &roots) {
                missing.push(format!("{widget} {file}:{line}: {finding}"));
            }
        }
    }

    assert!(
        note_citations > 0,
        "no `file.rs, Symbol` citation found in a note outside the test module, \
         so this test would pass vacuously for every note the showcase shows"
    );
    assert!(
        geometry_citations > 0,
        "no `file.rs, Symbol` citation found in NEXT_GEOMETRY_NOTES, so its texts \
         went unchecked"
    );
    assert!(
        how_citations > 0,
        "no citation found in a HOW line, so its texts went unchecked"
    );
    assert!(
        missing.is_empty(),
        "{} of {checked} prose citations point at something that is gone:\n  {}",
        missing.len(),
        missing.join("\n  ")
    );
}

// ---------------------------------------------------------------------------
// The route lines: info::leaves::HOW
// ---------------------------------------------------------------------------
//
// Under each `<home> <value>` row of a listed element, Widget Info shows how
// gpui applies the home: the first `HOW` entry whose prefix the element's id
// starts with and whose homes hold it (`info::leaves::how`). The table is a
// `const` of string tuples, so no note call carries its texts and the prose
// gates would not read them; it is read here, from the file as written.

/// The file that holds `HOW`, as `SHOWCASE_FILES` names it.
const HOW_FILE: &str = "info/leaves.rs";

/// The line that opens `HOW`.
const HOW_OPEN: &str = "pub const HOW: &[(&str, &[&str], &str)] = &[";

/// One entry of `HOW`, and the line its first string is written on.
struct HowLine<'a> {
    line: usize,
    prefix: &'a str,
    homes: Vec<&'a str>,
    text: &'a str,
}

/// `HOW`'s source as written.
fn how_source() -> &'static str {
    SHOWCASE_FILES
        .iter()
        .find(|(path, _)| *path == HOW_FILE)
        .map_or("", |(_, text)| *text)
}

/// The strings of the `const` named `name` in `raw`, each with the offset
/// it is written at, and whether it is a list: a `&str` const's one string,
/// or a `&[&str]` const's list; `None` where `raw` declares no such const.
fn const_strings<'a>(raw: &'a str, name: &str) -> Option<(bool, Vec<(usize, &'a str)>)> {
    let single = format!("const {name}: &str = ");
    let list = format!("const {name}: &[&str] = &[");
    let (is_list, from, end) = if let Some(at) = raw.find(&single) {
        let from = at + single.len();
        (
            false,
            from,
            raw.get(from..)?.find(";\n").map(|ix| from + ix)?,
        )
    } else {
        let from = raw.find(&list)? + list.len();
        (true, from, raw.get(from..)?.find("];").map(|ix| from + ix)?)
    };
    let mut strings = Vec::new();
    let mut at = from;
    while let Some(rest) = raw.get(at..end).filter(|rest| !rest.is_empty()) {
        if let Some(body) = rest.strip_prefix('"') {
            let len = end_of_string(body, "\"");
            strings.push((at, body.get(..len.saturating_sub(1)).unwrap_or("")));
            at += 1 + len;
        } else {
            at += char_len(rest);
        }
    }
    (!strings.is_empty()).then_some((is_list, strings))
}

/// Every entry of the `HOW` table in `raw`, in order: each tuple's prefix,
/// the strings of its `&[...]` list as its homes and its line, comments
/// skipped; a tuple's member written as the name of a `const` of the same
/// file, a `&str` or a `&[&str]` list of homes, is read as that const's
/// strings, at the line they are written on. An error where the table is
/// missing or does not close, where a name is no such const, or where an
/// entry is not a prefix, a list of one home or more, and a line.
fn how_lines(raw: &str) -> Result<Vec<HowLine<'_>>, String> {
    let open = raw
        .find(HOW_OPEN)
        .map(|at| at + HOW_OPEN.len())
        .ok_or_else(|| format!("{HOW_FILE} holds no `{HOW_OPEN}`"))?;
    let close = blanked(raw)
        .get(open..)
        .and_then(|code| code.find("\n];"))
        .map(|ix| open + ix)
        .ok_or_else(|| format!("{HOW_FILE}'s HOW does not close"))?;
    let starts = line_offsets(raw);
    // Each entry's strings, each with its line and whether the list holds it.
    let mut entries: Vec<Vec<(usize, &str, bool)>> = Vec::new();
    let mut entry = Vec::new();
    let mut in_list = false;
    let mut at = open;
    while let Some(rest) = raw.get(at..close).filter(|rest| !rest.is_empty()) {
        if let Some(after) = rest.strip_prefix("//") {
            at += 2 + after.find('\n').unwrap_or(after.len());
        } else if let Some(body) = rest.strip_prefix('"') {
            let len = end_of_string(body, "\"");
            let text = body.get(..len.saturating_sub(1)).unwrap_or("");
            entry.push((line_at(&starts, at), text, in_list));
            at += 1 + len;
        } else if rest.starts_with(|c: char| c.is_ascii_uppercase()) {
            let len = rest
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(rest.len());
            let name = rest.get(..len).unwrap_or("");
            let (list, strings) = const_strings(raw, name)
                .ok_or_else(|| format!("{HOW_FILE}'s HOW names {name}, no const of the file"))?;
            let listed = in_list || list;
            for (offset, text) in strings {
                entry.push((line_at(&starts, offset), text, listed));
            }
            at += len;
        } else {
            if rest.starts_with("&[") {
                in_list = true;
            } else if rest.starts_with(']') {
                in_list = false;
            } else if rest.starts_with(')') && !in_list {
                entries.push(std::mem::take(&mut entry));
            }
            at += char_len(rest);
        }
    }
    if !entry.is_empty() {
        return Err(format!(
            "{HOW_FILE}'s HOW holds strings after its last entry: {entry:?}"
        ));
    }
    entries
        .iter()
        .map(|strings| {
            how_entry(strings).ok_or_else(|| {
                format!(
                    "{HOW_FILE}'s HOW holds an entry that is not (prefix, &[home, ...], line): \
                     {strings:?}"
                )
            })
        })
        .collect()
}

/// The `HOW` entry of `strings`, one tuple's strings as [`how_lines`] reads
/// them: a prefix outside the list, one home or more in it, and a line
/// outside it; `None` for any other shape.
fn how_entry<'a>(strings: &[(usize, &'a str, bool)]) -> Option<HowLine<'a>> {
    let (&(line, prefix, prefix_listed), rest) = strings.split_first()?;
    let (&(_, text, text_listed), homes) = rest.split_last()?;
    let shaped = !prefix_listed
        && !text_listed
        && !homes.is_empty()
        && homes.iter().all(|&(_, _, listed)| listed);
    shaped.then(|| HowLine {
        line,
        prefix,
        homes: homes.iter().map(|&(_, home, _)| home).collect(),
        text,
    })
}

/// The index in `lines` of the entry `info::leaves::how` picks for `home`
/// of the element `element`: the first whose homes hold it and whose prefix
/// the id starts with.
fn chosen_how(lines: &[HowLine<'_>], element: &str, home: &str) -> Option<usize> {
    lines
        .iter()
        .position(|h| h.homes.contains(&home) && element.starts_with(h.prefix))
}

/// Every `HOW` entry is the line Widget Info shows for at least one home of
/// one element of docs/showcase-elements.toml. An entry every lister of its
/// homes reaches a more specific entry before is a line no reader ever sees,
/// and one nobody reads either, so it drifts unnoticed.
#[test]
fn every_how_entry_is_shown() {
    let lines = how_lines(how_source());
    assert!(
        lines.is_ok(),
        "{}",
        lines.as_ref().err().cloned().unwrap_or_default()
    );
    let lines = lines.unwrap_or_default();
    let elements = native_theme_showcase_support::elements::showcase_elements();
    assert!(
        elements.is_ok(),
        "docs/showcase-elements.toml does not parse: {}",
        elements.as_ref().err().cloned().unwrap_or_default()
    );
    let elements = elements.unwrap_or_default();
    assert!(
        lines.len() > 1 && !elements.is_empty(),
        "{} HOW entries and {} elements read, so this would pass vacuously",
        lines.len(),
        elements.len()
    );
    let shown: BTreeSet<usize> = elements
        .iter()
        .flat_map(|e| e.homes.iter().map(move |home| (e.id.as_str(), home)))
        .filter_map(|(id, home)| chosen_how(&lines, id, home))
        .collect();
    let unseen: Vec<String> = lines
        .iter()
        .enumerate()
        .filter(|(ix, _)| !shown.contains(ix))
        .map(|(_, h)| format!("{HOW_FILE}:{}: (\"{}\", {:?})", h.line, h.prefix, h.homes))
        .collect();
    assert!(
        unseen.is_empty(),
        "{} of {} HOW entries are the shown line for no listed element's home -- every \
         element that lists its homes takes an earlier entry:\n  {}",
        unseen.len(),
        lines.len(),
        unseen.join("\n  ")
    );
}

/// The `HOW` reader reads each entry, written on several lines or one, its
/// list of one home or more, the parentheses and brackets inside a string
/// left to the string, and skips a comment between them; an entry of
/// another shape is an error.
#[test]
fn the_how_reader_does_its_job() {
    let source = "x\npub const HOW: &[(&str, &[&str], &str)] = &[\n    // --- a \"b\" ---\n    (\n        \"basic.a\",\n        &[\"a.b(NONE).fill\", \"c.d(NONE).min_size[1]\"],\n        \"gpui: c (demo::d)\",\n    ),\n    (\"\", &[\"a.b(NONE).fill\"], \"gpui: e\"),\n];\n";
    let lines = how_lines(source).unwrap_or_default();
    let read: Vec<(usize, &str, Vec<&str>, &str)> = lines
        .iter()
        .map(|h| (h.line, h.prefix, h.homes.clone(), h.text))
        .collect();
    assert_eq!(
        read,
        [
            (
                5,
                "basic.a",
                vec!["a.b(NONE).fill", "c.d(NONE).min_size[1]"],
                "gpui: c (demo::d)"
            ),
            (9, "", vec!["a.b(NONE).fill"], "gpui: e")
        ]
    );
    assert_eq!(chosen_how(&lines, "basic.a.x", "a.b(NONE).fill"), Some(0));
    assert_eq!(
        chosen_how(&lines, "basic.a.x", "c.d(NONE).min_size[1]"),
        Some(0)
    );
    assert_eq!(chosen_how(&lines, "chrome.y", "a.b(NONE).fill"), Some(1));
    assert_eq!(
        chosen_how(&lines, "chrome.y", "c.d(NONE).min_size[1]"),
        None
    );
    let open = "pub const HOW: &[(&str, &[&str], &str)] = &[\n";
    for entry in [
        "    (\"a\", \"b\"),\n",
        "    (\"a\", \"b\", \"c\"),\n",
        "    (\"a\", &[], \"c\"),\n",
        "    (&[\"a\"], \"b\", \"c\"),\n",
    ] {
        assert!(
            how_lines(&format!("{open}{entry}];\n")).is_err(),
            "{entry:?} is read as an entry"
        );
    }
    assert!(how_lines("const NOT: u8 = 1;").is_err());
    // A member written as a const of the file is read as its strings.
    let consts = format!(
        "{open}    (\"p.\", HOMES, LINE),\n    (\"q.\", &[\"z.w(NONE).fill\"], LINE),\n];\n\nconst LINE: &str = \"gpui: shared\";\n\nconst HOMES: &[&str] = &[\n    \"x.y(NONE).fill\",\n    \"x.y(HOVER).fill\",\n];\n"
    );
    let read: Vec<(usize, &str, Vec<&str>, &str)> = how_lines(&consts)
        .unwrap_or_default()
        .iter()
        .map(|h| (h.line, h.prefix, h.homes.clone(), h.text))
        .collect();
    assert_eq!(
        read,
        [
            (
                2,
                "p.",
                vec!["x.y(NONE).fill", "x.y(HOVER).fill"],
                "gpui: shared"
            ),
            (3, "q.", vec!["z.w(NONE).fill"], "gpui: shared")
        ]
    );
    assert!(
        how_lines(&format!("{open}    (\"p.\", &[\"a\"], MISSING),\n];\n")).is_err(),
        "a name that is no const of the file is read"
    );
}

/// The field a home names, as code reads it: its last segment without an
/// index (`min_size[1]` is read as `min_size`), `padding` for a padding side
/// (`padding.top`), and a whole text style's part (`button.label(NONE)`) by
/// the part's name.
fn home_field(home: &str) -> &str {
    let mut segments = home.rsplit('.');
    let last = segments.next().unwrap_or(home);
    if segments.next() == Some("padding") {
        return "padding";
    }
    let bare = last.split('[').next().unwrap_or(last);
    bare.split('(').next().unwrap_or(bare)
}

/// The identifiers that follow `module::` in `text`, in order.
fn paths_after<'a>(text: &'a str, module: &str) -> Vec<&'a str> {
    let open = format!("{module}::");
    text.match_indices(&open)
        .filter(|(ix, _)| {
            text.get(..*ix)
                .and_then(|t| t.chars().next_back())
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == ':'))
        })
        .map(|(ix, _)| leading_ident(text.get(ix + open.len()..).unwrap_or("")))
        .filter(|name| !name.is_empty())
        .collect()
}

/// The bodies, in `code` (a [`blanked`] text), of the `impl` blocks for the
/// type `name`.
fn impl_bodies(code: &str, name: &str) -> Vec<std::ops::Range<usize>> {
    code.match_indices("impl")
        .filter(|(ix, _)| {
            code.get(..*ix)
                .and_then(|t| t.chars().next_back())
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
        })
        .filter_map(|(ix, _)| {
            let open = ix + code.get(ix..)?.find('{')?;
            let header = code.get(ix..open)?;
            let ty = header.split_whitespace().last()?;
            let ty = ty.split('<').next().unwrap_or(ty);
            (ty == name).then(|| open..block_end(code, open).unwrap_or(open))
        })
        .collect()
}

/// The connector's 0.8.0 module: its read helpers (`fill_of`, `padding_of`,
/// `radius_of`), through which a builder reads a part's field.
const NEXT_MOD: &str = include_str!("next/mod.rs");

/// Every function with a body in `sources`, as (its name, its [`blanked`]
/// body), in source order.
fn fn_bodies(sources: &[&str]) -> Vec<(String, String)> {
    sources
        .iter()
        .flat_map(|source| {
            let code = blanked(source);
            fn_items(source, &code)
                .iter()
                .filter_map(|f| Some((f.name.to_string(), code.get(f.body.clone())?.to_string())))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The names `code` calls: each identifier an opening parenthesis follows,
/// a free function's, a path's last segment or a method's.
fn called_names(code: &str) -> Vec<&str> {
    code.match_indices('(')
        .filter_map(|(ix, _)| {
            let before = code.get(..ix)?;
            let start = before
                .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
                .len();
            let name = before.get(start..)?;
            name.starts_with(|c: char| c.is_alphabetic() || c == '_')
                .then_some(name)
        })
        .collect()
}

/// `start` with the body of every function of `table` it calls, directly or
/// through another, as one text: what a route runs, where it reads a field
/// through a read helper (`next::fill_of`) or another builder rather than in
/// its own body.
fn reach(start: String, table: &[(String, String)]) -> String {
    let mut seen: Vec<&str> = Vec::new();
    let mut queue = vec![start];
    let mut out = String::new();
    while let Some(body) = queue.pop() {
        for name in called_names(&body) {
            for (callee, callee_body) in table.iter().filter(|(n, _)| n == name) {
                if !seen.contains(&callee.as_str()) {
                    queue.push(callee_body.clone());
                }
            }
            if let Some((callee, _)) = table.iter().find(|(n, _)| n == name)
                && !seen.contains(&callee.as_str())
            {
                seen.push(callee.as_str());
            }
        }
        out.push_str(&body);
        out.push('\n');
    }
    out
}

/// What a `HOW` line says applies its leaf: each showcase function it names
/// (`demo::name`, or a `demo::Type`'s methods), each showcase file it names
/// whole (`(inspector.rs)`), each 0.8.0 builder or variant of the connector
/// (`next::geometry::name`, `next::variants::name`, read in `next/builders.rs`
/// where its body is, else in its own module) and
/// each connector control (`widgets::Name`, its file), as (the route, its
/// code). A function's code is what it [`reach`]es in `table`. A route this
/// cannot find is listed with no code.
fn how_routes(
    text: &str,
    widgets: &[(String, String)],
    table: &[(String, String)],
) -> Vec<(String, Option<String>)> {
    let file = |path: &str| {
        SHOWCASE_FILES
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, raw)| *raw)
    };
    let mut out = Vec::new();
    if let Some(demo) = file("demo.rs") {
        let code = blanked(demo);
        let items = fn_items(demo, &code);
        for name in paths_after(text, "demo") {
            let bodies: Vec<std::ops::Range<usize>> = if name.starts_with(char::is_uppercase) {
                impl_bodies(&code, name)
            } else {
                items
                    .iter()
                    .filter(|f| f.name == name)
                    .map(|f| f.body.clone())
                    .collect()
            };
            let body: String = bodies
                .iter()
                .filter_map(|range| code.get(range.clone()))
                .collect();
            out.push((
                format!("demo::{name}"),
                (!body.is_empty()).then(|| reach(body, table)),
            ));
        }
    }
    for (path, raw) in SHOWCASE_FILES {
        if !path.contains('/') && text.contains(&format!("({path})")) {
            out.push(((*path).to_string(), Some(blanked(raw))));
        }
    }
    for (module, sources) in [
        ("next::geometry", [NEXT_BUILDERS, NEXT_GEOMETRY]),
        ("next::variants", [NEXT_VARIANTS, NEXT_BUILDERS]),
    ] {
        for name in paths_after(text, module) {
            let body = sources.iter().find_map(|source| {
                let code = blanked(source);
                fn_items(source, &code)
                    .iter()
                    .find(|f| f.name == name)
                    .and_then(|f| code.get(f.body.clone()))
                    .map(str::to_string)
            });
            out.push((
                format!("{module}::{name}"),
                body.map(|body| reach(body, table)),
            ));
        }
    }
    for name in paths_after(text, "widgets") {
        let declared = format!("pub struct {name}");
        let body = widgets
            .iter()
            .find(|(_, code)| {
                code.match_indices(&declared).any(|(ix, _)| {
                    code.get(ix + declared.len()..)
                        .and_then(|t| t.chars().next())
                        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
                })
            })
            .map(|(_, code)| code.clone());
        out.push((format!("widgets::{name}"), body));
    }
    out
}

/// For every `HOW` line that names what applies its leaf -- a showcase
/// function, file, builder or control -- whether that code, with what its
/// functions call in demo.rs and the connector's `next` module ([`reach`]),
/// reads the leaf's field. Every route is found, and every 0.8.0 builder or
/// variant a line names (`next::geometry::`, `next::variants::`) reads the
/// field of each of its homes: those fail the test. For the other routes it
/// is evidence for the reviewer: a route's text is prose and a read is a
/// substring, so a line that reads it by coincidence passes and one that
/// reaches it through a helper of another file, or a function passed as a
/// value, does not; the list says which is which for a human to judge. A
/// line saying "not applied" or "not reachable" names no route that applies
/// the leaf, and is listed apart.
#[test]
fn every_how_route_reads_its_leaf() {
    let lines = how_lines(how_source());
    assert!(
        lines.is_ok(),
        "{}",
        lines.as_ref().err().cloned().unwrap_or_default()
    );
    let lines = lines.unwrap_or_default();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/widgets");
    let mut widgets: Vec<(String, String)> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .filter_map(|path| {
            let raw = std::fs::read_to_string(&path).ok()?;
            Some((shorten(&path), blanked(&raw)))
        })
        .collect();
    widgets.sort();
    let demo = SHOWCASE_FILES
        .iter()
        .find(|(path, _)| *path == "demo.rs")
        .map_or("", |(_, raw)| *raw);
    let table = fn_bodies(&[demo, NEXT_BUILDERS, NEXT_GEOMETRY, NEXT_VARIANTS, NEXT_MOD]);
    let mut read = Vec::new();
    let mut unread = Vec::new();
    let mut failed = Vec::new();
    let mut exempt = Vec::new();
    for h in &lines {
        let at = format!("{HOW_FILE}:{} (\"{}\", {:?})", h.line, h.prefix, h.homes);
        if h.text.contains("not applied") || h.text.contains("not reachable") {
            exempt.push(format!("{at}: {}", h.text));
            continue;
        }
        let routes = how_routes(h.text, &widgets, &table);
        for field in h.homes.iter().map(|home| home_field(home)) {
            for (route, code) in &routes {
                match code {
                    Some(code) if mentions(code, field) => {
                        read.push(format!("{at}: {route} reads `{field}`"));
                    }
                    Some(_) if route.starts_with("next::") => {
                        failed.push(format!("{at}: {route} does not read `{field}`"));
                    }
                    Some(_) => unread.push(format!("{at}: {route} does not read `{field}`")),
                    None => failed.push(format!("{at}: {route} not found")),
                }
            }
        }
    }
    assert!(
        !read.is_empty() && !widgets.is_empty(),
        "no HOW route was found reading its leaf, so the list below says nothing"
    );
    assert!(
        failed.is_empty(),
        "HOW routes not found, or 0.8.0 builders and variants that do not read their \
         leaf's field:\n{}",
        failed.join("\n")
    );
    println!(
        "HOW routes: {} read their leaf's field, {} do not or were not found, {} lines \
         exempt",
        read.len(),
        unread.len(),
        exempt.len()
    );
    println!("  Not read or not found (a reviewer reads each against the code):");
    for line in &unread {
        println!("    {line}");
    }
    println!("  Exempt (\"not applied\" or \"not reachable\"):");
    for line in &exempt {
        println!("    {line}");
    }
}

/// [`reach`] takes in what a body calls, and what that calls, from the
/// table, and nothing it does not call.
#[test]
fn reach_follows_the_calls_of_a_route() {
    assert_eq!(called_names("x.y(z(1), w)"), ["y", "z"]);
    let table = fn_bodies(&["fn a() { b(); }\nfn b() { c.fill }\nfn d() { e.corners }\n"]);
    let reached = reach("{ a(); }".to_string(), &table);
    assert!(mentions(&reached, "fill"), "{reached}");
    assert!(!mentions(&reached, "corners"), "{reached}");
}

/// The `pub(crate)` constants of gpui-base the showcase names again, as
/// (upstream file, constant): demo.rs repeats them, since it cannot import
/// them, to lay a handle's info target over the handle's hit area.
const MIRRORED_CONSTANTS: &[(&str, &str)] = &[
    ("gpui-base/resizable/resize_handle.rs", "HANDLE_PADDING"),
    ("gpui-base/resizable/resize_handle.rs", "HANDLE_SIZE"),
];

/// The 1-based line of `const <name>: Pixels = px(<n>)` in `source`, and
/// `<n>`; `None` where no such line is, or its value is not a number.
fn const_px(source: &str, name: &str) -> Option<(usize, f32)> {
    let decl = format!("const {name}: Pixels = px(");
    source.lines().enumerate().find_map(|(ix, line)| {
        let at = line.find(&decl)?;
        let rest = line.get(at + decl.len()..)?;
        let value = rest.get(..rest.find(')')?)?.trim();
        Some((ix + 1, value.parse().ok()?))
    })
}

/// demo.rs's copies of gpui-base's `pub(crate)` handle constants hold the
/// values the pinned gpui-base declares, and cite the lines it declares them
/// on (spec §1.3): an upstream release that moves a handle's padding would
/// otherwise leave the info target off the hit area with every gate green.
#[test]
fn the_mirrored_handle_constants_match_gpui_base() {
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the upstream sources could not be located, so nothing was checked: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let demo = SHOWCASE_FILES
        .iter()
        .find(|(path, _)| *path == "demo.rs")
        .map_or("", |(_, text)| *text);
    let mut wrong = Vec::new();
    for (citation, name) in MIRRORED_CONSTANTS {
        let files = candidates(citation, &roots);
        let upstream = files
            .first()
            .and_then(|file| std::fs::read_to_string(file).ok())
            .and_then(|text| const_px(&text, name));
        let Some((line, value)) = upstream else {
            wrong.push(format!("{citation} declares no `{name}: Pixels = px(..)`"));
            continue;
        };
        let Some((ours_line, ours)) = const_px(demo, name) else {
            wrong.push(format!("demo.rs declares no `{name}: Pixels = px(..)`"));
            continue;
        };
        if ours != value {
            wrong.push(format!(
                "demo.rs:{ours_line}: `{name}` is {ours}px, but {citation}:{line} \
                 declares {value}px"
            ));
        }
        let path = citation.split_once('/').map_or(*citation, |(_, p)| p);
        let cited = format!("({path}:{line})");
        if !demo.contains(&format!("`{name}` {cited}")) {
            wrong.push(format!(
                "demo.rs:{ours_line}: `{name}`'s comment does not cite {cited}, where \
                 the pinned gpui-base declares it"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "the showcase's copies of gpui-base constants have drifted:\n  {}",
        wrong.join("\n  ")
    );
    assert_eq!(
        const_px("x\nconst HANDLE_SIZE: Pixels = px(1.);\n", "HANDLE_SIZE"),
        Some((2, 1.)),
        "the constant reader reads nothing, so the check above proves nothing"
    );
    assert_eq!(
        const_px("const HANDLE_SIZE: Pixels = px(one);", "HANDLE_SIZE"),
        None
    );
}

/// The claim and note parsers see what they are meant to: a `claim(` call in
/// either of rustfmt's layouts and a note method with a literal `what`, but
/// not a mention in a comment or a string, a longer name, a declaration, a
/// free function named like a note method, or a call of another arity -- and
/// a claim or a note whose literals are not literals is reported, not read.
#[test]
fn the_claim_and_note_parsers_do_their_jobs() {
    let source = r#"pub fn claim(role: &'static str) -> ColorClaim {}
pub fn tag(t: &Theme) -> WidgetInfo {
    // claim("bg", "primary", t.primary, "tag.rs:1")
    let s = "claim(\"bg\", \"x\", v, \"y.rs:1\")";
    my_claim("bg", "x", v, "y.rs:1");
    WidgetInfo::new("Tag")
        .color(claim("bg", "danger", t.danger, "gpui-component/tag.rs:31"))
        .color(claim(
            "text",
            "danger_foreground",
            t.danger_foreground,
            "gpui-component/tag.rs:50",
        ))
        .color(claim(role, "x", v, "y.rs:1"))
        .config("geometry", format!("see tag.rs, Tag"))
        .not_themeable(
            "padding",
            "a rem literal (tag.rs, Tag::render)",
        )
        .instance(label, "reported, not read")
        .config("one argument")
}
fn config(self, what: &'static str, text: String) {}
config("free", "fn, not a method");
"#;
    let calls: Vec<usize> = claim_calls(source)
        .iter()
        .map(|(line, _, _)| *line)
        .collect();
    assert_eq!(calls, vec![7, 8, 14]);
    let readable: Vec<bool> = claim_calls(source)
        .iter()
        .map(|(_, call, args)| claim_literals(*call, args).is_some())
        .collect();
    assert_eq!(readable, vec![true, true, false]);

    let (claims, prose) = claims_in("t.rs", source);
    let claims: Vec<_> = claims
        .iter()
        .map(|c| (c.file, c.line, c.widget, c.role, c.field, c.cited_at))
        .collect();
    assert_eq!(
        claims,
        vec![
            ("t.rs", 7, "tag", "bg", "danger", "gpui-component/tag.rs:31"),
            (
                "t.rs",
                8,
                "tag",
                "text",
                "danger_foreground",
                "gpui-component/tag.rs:50"
            ),
        ]
    );
    assert_eq!(
        prose,
        vec![
            ("t.rs", 15, "tag", r#"format!("see tag.rs, Tag")"#),
            (
                "t.rs",
                18,
                "tag",
                r#""a rem literal (tag.rs, Tag::render)""#
            ),
        ]
    );
    assert_eq!(note_calls(source).1, vec![20]);
    let cited: Vec<(&str, &str)> = prose
        .iter()
        .flat_map(|(_, _, _, text)| prose_citations(text))
        .collect();
    assert_eq!(cited, vec![("tag.rs", "Tag"), ("tag.rs", "Tag::render")]);

    let table = "pub const NEXT_GEOMETRY_NOTES: &[(&str, &str)] = &[\n\
                 \x20   (\"button\", \"a (button.rs, Button)\"),\n\
                 \x20   (\n\
                 \x20       \"input\",\n\
                 \x20       \"d\",\n\
                 \x20   ),\n\
                 \x20   (\"bare\"),\n\
                 ];\n";
    let (entries, unreadable) = next_geometry_note_entries(table);
    assert_eq!(
        entries,
        vec![
            (2, "button", "\"a (button.rs, Button)\""),
            (3, "input", "\"d\""),
            (7, "bare", "")
        ]
    );
    assert!(unreadable.is_empty(), "{unreadable:?}");

    // The helpers' calls are claims too, each in its own shape, and the call
    // in each helper's body is the helper's own, not a panel's.
    let helpers = r#"pub fn edge_claim(role: &'static str, colour: Option<Rgba>) -> Option<ColorClaim> {
    stated_claim(role, field, colour.filter(|_| drawn), cited_at)
}
pub fn stated_claim(role: &'static str, colour: Option<Rgba>) -> Option<ColorClaim> {
    colour.map(|c| claim(role, field, stated(c), cited_at))
}
pub fn frame(r: &ResolvedTheme, t: &Theme) -> WidgetInfo {
    WidgetInfo::new("Frame")
        .colors(edge_claim("edge", "border", Some(r.frame.border.color), Some(r.frame.border.line_width), "showcase"))
        .colors(stated_claim("hover", "hover_background", r.frame.hover_background, "showcase"))
        .color(claim("edge", "border", stated(r.frame.border.color), "showcase"))
        .colors(edge_claim("edge", "border", Some(r.frame.border.color), "showcase"))
        .colors(stated_claim("bg", "danger", Some(t.danger), "gpui-component/tag.rs:1"))
        .colors(edge_claim("hovered edge", "hover_border_color", Some(r.frame.border.color), Some(1.), "showcase"))
}
"#;
    let calls: Vec<(usize, ClaimCall, bool)> = claim_calls(helpers)
        .iter()
        .map(|(line, call, args)| (*line, *call, claim_literals(*call, args).is_some()))
        .collect();
    assert_eq!(
        calls,
        vec![
            (9, ClaimCall::Edge, true),
            (10, ClaimCall::Stated, true),
            (11, ClaimCall::Claim, true),
            (12, ClaimCall::Edge, false),
            (13, ClaimCall::Stated, true),
            (14, ClaimCall::Edge, true),
        ]
    );
    let (claims, _) = claims_in("h.rs", helpers);
    let read: Vec<_> = claims
        .iter()
        .map(|c| {
            (
                c.line,
                c.call,
                c.role,
                c.field,
                c.width,
                reads_edge_colour(c.value),
            )
        })
        .collect();
    assert_eq!(
        read,
        vec![
            (
                9,
                ClaimCall::Edge,
                "edge",
                "border",
                Some("Some(r.frame.border.line_width)"),
                true
            ),
            (
                10,
                ClaimCall::Stated,
                "hover",
                "hover_background",
                None,
                false
            ),
            (11, ClaimCall::Claim, "edge", "border", None, true),
            (13, ClaimCall::Stated, "bg", "danger", None, false),
            (
                14,
                ClaimCall::Edge,
                "hovered edge",
                "hover_border_color",
                Some("Some(1.)"),
                true
            ),
        ]
    );
    // A helper's claim is held to its field and its citation as any claim
    // is: the swatch of line 14 reads another field than the one it names,
    // and the line line 13 cites reads no `danger`.
    let located = cited_source_dirs();
    assert!(
        located.is_ok(),
        "the vendored sources could not be located, so nothing was checked: {}",
        located.as_ref().err().cloned().unwrap_or_default()
    );
    let Ok(roots) = located else { return };
    let code = vec![without_comments_or_strings(helpers)];
    let found: Vec<(usize, bool)> = claims
        .iter()
        .map(|c| (c.line, claim_finding(c, &roots, &code).is_some()))
        .collect();
    assert_eq!(
        found,
        vec![(9, false), (10, false), (11, false), (13, true), (14, true)]
    );
    // An edge colour is a `border.color` or a `_border_color`, through a path
    // or a binding; an upstream token, or a longer name, is not.
    assert!(reads_edge_colour(
        "Some(k.unchecked_border_color.unwrap_or(k.border.color))"
    ));
    assert!(reads_edge_colour("stated(hover_border_color)"));
    assert!(reads_edge_colour("stated(border.color)"));
    assert!(!reads_edge_colour("t.border"));
    assert!(!reads_edge_colour("stated(r.card.background_color)"));
    assert!(!reads_edge_colour("stated(r.frame.border.colorful)"));
    assert!(!reads_edge_colour("stated(r.frame.sideborder.color)"));
    // A border bound to a name is read through it: the claim of
    // `stated(b.color)` with `let b = &r.popover.border;` before it is an
    // edge, as `stated(r.popover.border.color)` is; a font's, a binding of
    // another name or a path through another struct is not.
    let planted = "pub fn menus(r: &ResolvedTheme) -> WidgetInfo {\n    let b = &r.popover.border;\n    let f = &r.menu.font;\n    WidgetInfo::new(\"Menus\")\n        .color(claim(\"menu edge\", \"color\", stated(b.color), \"showcase\"))\n        .color(claim(\"text\", \"color\", stated(f.color), \"showcase\"))\n}\n";
    let (planted, _) = claims_in("p.rs", planted);
    let classed: Vec<(&str, bool)> = planted.iter().map(|c| (c.role, is_edge_claim(c))).collect();
    assert_eq!(classed, vec![("menu edge", true), ("text", false)]);
    let bound = "let b = &r.popover.border;\n    info.color(claim(";
    assert!(!reads_edge_colour("stated(b.color)"));
    assert!(reads_bound_border_colour(bound, "stated(b.color)"));
    assert!(reads_bound_border_colour(bound, "Some(b.color)"));
    assert!(!reads_bound_border_colour(bound, "stated(m.b.color)"));
    assert!(!reads_bound_border_colour(bound, "stated(c.color)"));
    assert!(!reads_bound_border_colour(
        "let b = &r.popover.border;\nlet b = &r.menu.font;\n",
        "stated(b.color)"
    ));
    assert!(!reads_bound_border_colour(
        "let b = &r.slider.thumb_border;\n",
        "stated(b.color)"
    ));
    assert!(!reads_bound_border_colour(
        "fn one() {\n    let b = &r.popover.border;\n}\nfn two() {\n    info.color(claim(",
        "stated(b.color)"
    ));

    // A value reads the field its claim names, as a whole identifier, by any
    // path; another field, or a longer one that starts with it, does not.
    assert!(value_reads_field("t.popover", "popover"));
    assert!(value_reads_field("t.accent.opacity(0.5)", "accent"));
    assert!(value_reads_field("base.tokens.colors.border", "border"));
    assert!(value_reads_field("opaque(fg)", "foreground"));
    assert!(!value_reads_field("t.background", "popover"));
    assert!(!value_reads_field("t.popover_foreground", "popover"));
    assert!(!value_reads_field("red", "danger"));
    // A binding named after the field is not the field, wherever it came
    // from; it is where it is bound from that field, as the switch's
    // outline claims bind a stated soft option.
    assert!(!value_reads_field(
        "stated(thumb_border_color)",
        "thumb_border_color"
    ));
    let value = "stated(thumb_border_color)";
    let field = "thumb_border_color";
    assert!(!value_reads_bound_field(
        "let thumb_border_color = s.thumb_background;\n    info.color(claim(",
        value,
        field
    ));
    assert!(value_reads_bound_field(
        "(true, false) => s\n    .thumb_border_color\n    .map(|thumb_border_color| {\n    claim(",
        value,
        field
    ));
    assert!(value_reads_bound_field(
        "let info = if let (Some(thumb_border_color), Some(_)) =\n    (s.thumb_border_color, s.thumb_border_line_width)\n{\n    info.color(claim(",
        value,
        field
    ));
    // Bound from another field, by either form.
    assert!(!value_reads_bound_field(
        "x => s.thumb_background.map(|thumb_border_color| {\n    claim(",
        value,
        field
    ));
    assert!(!value_reads_bound_field(
        "if let Some(thumb_border_color) = s.thumb_background {\n    claim(",
        value,
        field
    ));
    // The last binding of the name is the one read.
    assert!(!value_reads_bound_field(
        "if let Some(thumb_border_color) = s.thumb_border_color {}\nlet x = s.thumb_background.map(|thumb_border_color| claim(",
        value,
        field
    ));

    // A value read off a connector Look stands for the leaf its claim names
    // (the drawn-value class): a parameter typed as a Look, a binding that
    // builds one or fades one. A binding of anything else does not, and a
    // Look's `border` or `<part>_border` is an edge colour.
    let looks = connector_looks();
    assert!(
        ["CheckboxLook", "SwitchLook", "TabLook"]
            .iter()
            .all(|look| looks.contains(look)),
        "widgets/mod.rs's `pub use` lines no longer name the Looks: {looks:?}"
    );
    let planted = "pub fn check(r: &ResolvedTheme, look: &CheckboxLook) -> WidgetInfo {\n    let rest = SwitchLook::of(r, true, false);\n    let faded = other.faded_over(ground);\n    let k = &r.checkbox;\n    WidgetInfo::new(\"Check\")\n        .color(claim(\"fill\", \"checked_background\", look.fill, \"showcase\"))\n        .color(claim(\"track\", \"checked_background\", faded.track, \"showcase\"))\n        .color(claim(\"mark\", \"indicator_color\", k.fill, \"showcase\"))\n        .colors(stated_claim(\"edge\", \"border\", rest.track_border, \"showcase\"))\n}\nfn other(k: &ResolvedCheckboxTheme) -> WidgetInfo {\n    WidgetInfo::new(\"Other\").color(claim(\"fill\", \"checked_background\", look.fill, \"showcase\"))\n}\n";
    let (planted, _) = claims_in("l.rs", planted);
    let read: Vec<(&str, &str, Vec<String>, bool, bool)> = planted
        .iter()
        .map(|c| {
            (
                c.widget,
                c.role,
                look_fields_read(c.before, c.value),
                value_finding(c).is_some(),
                is_edge_claim(c),
            )
        })
        .collect();
    assert_eq!(
        read,
        vec![
            ("check", "fill", vec!["fill".to_string()], false, false),
            ("check", "track", vec!["track".to_string()], false, false),
            ("check", "mark", Vec::new(), true, false),
            (
                "check",
                "edge",
                vec!["track_border".to_string()],
                false,
                true
            ),
            ("other", "fill", Vec::new(), true, false),
        ]
    );
}

/// A home claim cited `"showcase"` -- the showcase itself draws the value,
/// and no line of `src/next` spells that home -- passes on its value check
/// alone: its value reads the property's helper on exactly that part and
/// state, and one that queries another state or part fails.
#[test]
fn a_showcase_cited_home_claim_is_held_by_its_value() {
    let claim = |value| Claim {
        file: "info/inputs.rs",
        line: 1,
        widget: "input",
        call: ClaimCall::Claim,
        role: "hover border",
        field: "input.field(HOVER).stroke.color",
        value,
        width: None,
        before: "",
        cited_at: "showcase",
    };
    assert_eq!(
        claim_finding(
            &claim("stroke_color_of(&r.input.field(WidgetState::HOVER))"),
            &[],
            &[]
        ),
        None
    );
    for value in [
        "stroke_color_of(&r.input.field(WidgetState::NONE))",
        "stroke_color_of(&r.combo_box.field(WidgetState::HOVER))",
        "fill_of(&r.input.field(WidgetState::HOVER))",
    ] {
        assert!(
            claim_finding(&claim(value), &[], &[]).is_some(),
            "a showcase-cited home claim passed on a value that queries another state, part or property: {value}"
        );
    }
    let off_a_look = Claim {
        before: "pub fn check(look: &CheckboxLook) -> WidgetInfo {\n    WidgetInfo::new(\"Check\")\n",
        ..claim("look.fill")
    };
    assert!(
        !look_fields_read(off_a_look.before, off_a_look.value).is_empty(),
        "the planted value is no longer read off a Look, so this case tests nothing"
    );
    assert!(
        claim_finding(&off_a_look, &[], &[]).is_some(),
        "a showcase-cited home claim passed on a value read off a Look"
    );
}

/// The claim gate's 0.8.0 form (docs/v0.8.0-plan.md, section 2, `M4` step
/// 2), beside the 0.7.2 one the test above holds: a field that is a home
/// is read through its property's helper on the part queried at exactly
/// that state, a global by its path, and the cited line names the home
/// whole; a field of one identifier is still judged as before.
#[test]
fn a_claim_in_the_0_8_0_form_names_a_home() {
    assert!(!is_home("input"));
    assert!(!is_home("default_button_border_color"));
    assert!(is_home("button.body(DEFAULT).stroke.color"));
    assert!(is_home("colors.window.background"));
    assert_eq!(
        query_home("toolbar.button(HOVER|CHECKED).stroke.color"),
        Some((
            "toolbar",
            "button",
            vec!["HOVER", "CHECKED"],
            "stroke.color"
        ))
    );
    assert_eq!(query_home("button.body(NONE; variant=Primary).fill"), None);
    assert_eq!(query_home("colors.window.background"), None);

    let passes = [
        (
            "fill_of(&r.button.body(WidgetState::DEFAULT))",
            "button.body(DEFAULT).fill",
        ),
        (
            "state_stroke_color_of(&r.toolbar.button(WidgetState::CHECKED | WidgetState::HOVER))",
            "toolbar.button(HOVER|CHECKED).stroke.color",
        ),
        (
            "stroke_color_of(\n    &r.toolbar.button(\n        WidgetState::HOVER,\n    ),\n)",
            "toolbar.button(HOVER).stroke.color",
        ),
        (
            "text_color_of(&n.resolved.button.label(WidgetState::NONE))",
            "button.label(NONE).color",
        ),
        (
            "stroke_color_of(&r.input.field(WidgetState::NONE)).map(|c| c.opacity(0.5))",
            "input.field(NONE).stroke.color",
        ),
        (
            "stated(r.colors.window.background)",
            "colors.window.background",
        ),
        // A part held as a field, not queried by state.
        (
            "stroke_color_of(&r.popover.panel)",
            "popover.panel.stroke.color",
        ),
        ("fill_of(&r.dialog.panel)", "dialog.panel.fill"),
    ];
    for (value, field) in passes {
        assert_eq!(home_value_finding(value, field), None, "{field}: {value}");
    }
    let fails = [
        // Another state, a bit more or less, another part, widget or
        // property.
        (
            "fill_of(&r.button.body(WidgetState::HOVER))",
            "button.body(DEFAULT).fill",
        ),
        (
            "fill_of(&r.button.body(WidgetState::HOVER | WidgetState::CHECKED))",
            "button.body(HOVER).fill",
        ),
        (
            "fill_of(&r.button.body(WidgetState::HOVER))",
            "button.body(HOVER|CHECKED).fill",
        ),
        (
            "fill_of(&r.button.label(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        (
            "fill_of(&r.combo_box.field(WidgetState::NONE))",
            "input.field(NONE).fill",
        ),
        (
            "stroke_color_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        // A state's soft option at rest, where no rule is for a state.
        (
            "state_fill_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        // A method, a longer name, a receiver that is no path, a read in a
        // string or a comment.
        (
            "x.fill_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        (
            "my_fill_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        (
            "fill_of(&pick(r).button.body(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        (
            "t.button // fill_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE).fill",
        ),
        // A home the gate does not read, a property no helper reads.
        (
            "fill_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE; variant=Primary).fill",
        ),
        (
            "fill_of(&r.button.body(WidgetState::NONE))",
            "button.body(NONE).corners",
        ),
        // A global by another path, longer or shorter.
        (
            "stated(r.colors.window.background_alt)",
            "colors.window.background",
        ),
        ("stated(r.colors.window)", "colors.window.background"),
        // A part held as a field, read by another property's helper, on
        // another part or widget, on a longer path, through a receiver that
        // is no path, or as a part's sub-field.
        ("fill_of(&r.popover.panel)", "popover.panel.stroke.color"),
        (
            "stroke_color_of(&r.dialog.panel)",
            "popover.panel.stroke.color",
        ),
        (
            "stroke_color_of(&r.popover.panel.inner)",
            "popover.panel.stroke.color",
        ),
        (
            "stroke_color_of(&pick(r).popover.panel)",
            "popover.panel.stroke.color",
        ),
        (
            "text_color_of(&r.popover.panel.stroke)",
            "popover.panel.stroke.color",
        ),
    ];
    for (value, field) in fails {
        assert!(
            home_value_finding(value, field).is_some(),
            "{field}: {value} passed"
        );
    }

    let cited = r#"        state_fill(&default, "button.body(DEFAULT).fill")?,"#;
    assert!(mentions_home(cited, "button.body(DEFAULT).fill"));
    assert!(!mentions_home(cited, "button.body(DEFAULT).stroke.color"));
    assert!(!mentions_home(
        r#""toolbar.button.body(DEFAULT).fill""#,
        "button.body(DEFAULT).fill"
    ));
    assert!(!mentions_home(
        r#""button.body(DEFAULT).fill_x""#,
        "button.body(DEFAULT).fill"
    ));
    // A global is named by a line that reads it at its path off a theme
    // binding; a query home only by its spelling.
    let ring = "            color: crate::next::hsla(r.colors.focus_ring),";
    assert!(names_home(ring, "colors.focus_ring"));
    assert!(names_home(cited, "button.body(DEFAULT).fill"));
    assert!(names_home("hsla(resolved.colors.caret)", "colors.caret"));
    for (line, home) in [
        ("hsla(theme.colors.caret)", "colors.caret"),
        ("hsla(r.colors.focus_ring_width)", "colors.focus_ring"),
        ("hsla(r.other.colors.focus_ring)", "colors.focus_ring"),
        ("hsla(.colors.focus_ring)", "colors.focus_ring"),
        ("// r.colors.focus_ring", "colors.focus_ring"),
        ("    /// `separator.color` and", "separator.color"),
        (
            "let x = 1; // state_fill(&d, \"button.body(DEFAULT).fill\")",
            "button.body(DEFAULT).fill",
        ),
        (
            "fill(&r.button.body(WidgetState::DEFAULT))",
            "button.body(DEFAULT).fill",
        ),
    ] {
        assert!(!names_home(line, home), "{line} names {home}");
    }

    assert!(reads_stroke_colour(
        "state_stroke_color_of(&r.button.body(WidgetState::HOVER))"
    ));
    assert!(reads_stroke_colour(
        "stroke_color_of(&r.button.body(WidgetState::NONE))"
    ));
    assert!(!reads_stroke_colour(
        "fill_of(&r.button.body(WidgetState::NONE))"
    ));

    // Through the parser: a claim of each form judged by its own rule, a
    // stroke colour of the new form an edge colour.
    let planted = "pub fn both(t: &Theme, r: &ResolvedTheme) -> WidgetInfo {\n    WidgetInfo::new(\"Both\")\n        .color(claim(\"bg\", \"button\", t.button, \"showcase\"))\n        .colors(stated_claim(\"fill\", \"button.body(DEFAULT).fill\", fill_of(&r.button.body(WidgetState::DEFAULT)), \"showcase\"))\n        .colors(stated_claim(\"wrong\", \"button.body(DEFAULT).fill\", fill_of(&r.button.body(WidgetState::NONE)), \"showcase\"))\n        .colors(edge_claim(\"edge\", \"input.field(NONE).stroke.color\", stroke_color_of(&r.input.field(WidgetState::NONE)), width, \"showcase\"))\n        .colors(stated_claim(\"old\", \"input\", fill_of(&r.button.body(WidgetState::NONE)), \"showcase\"))\n}\n";
    let (planted, _) = claims_in("h.rs", planted);
    let judged: Vec<(&str, bool, bool)> = planted
        .iter()
        .map(|c| (c.role, value_finding(c).is_some(), is_edge_claim(c)))
        .collect();
    assert_eq!(
        judged,
        vec![
            ("bg", false, false),
            ("fill", false, false),
            ("wrong", true, false),
            ("edge", false, true),
            ("old", true, false),
        ]
    );
}

// ---------------------------------------------------------------------------
// No hardcoded style values in the showcase
// ---------------------------------------------------------------------------
//
// Spec §6a: a showcase demonstrates the theme, so every radius, every colour
// and every text size it paints has to come from the theme. The call shapes
// below are the ways a literal reaches a pixel: a tailwind radius helper, a
// radius setter given a number, a colour setter given a colour constructor,
// and a text size given in pixels (showcase spec §10.4) -- a rem such as
// `text_sm()` or `rems(0.875)` follows the platform's font, which
// gpui-component makes the window's rem, and a pixel size does not. Line widths
// (`border_1()` and friends) are not listed -- gpui offers no other way to ask
// for a border, and the width the platform states arrives through
// `demo_frame`, which every frame in the showcase goes through.

/// Radius helpers that carry a number of their own.
const RADIUS_HELPERS: &[&str] = &[
    "rounded_sm",
    "rounded_md",
    "rounded_lg",
    "rounded_xl",
    "rounded_2xl",
    "rounded_3xl",
    "rounded_full",
];

/// Radius setters, which take a length: a literal one is the finding.
const RADIUS_SETTERS: &[&str] = &[
    "rounded",
    "rounded_t",
    "rounded_b",
    "rounded_l",
    "rounded_r",
    "rounded_tl",
    "rounded_tr",
    "rounded_bl",
    "rounded_br",
];

/// Text-size setters, which take a length: a literal pixel size is the
/// finding.
const TEXT_SIZE_SETTERS: &[&str] = &["text_size"];

/// Colour setters, which take an `Hsla`: a literal one is the finding.
const COLOUR_SETTERS: &[&str] = &["bg", "border_color", "text_color"];

/// The ways gpui spells a colour out in source.
const COLOUR_LITERALS: &[&str] = &[
    "hsla(",
    "rgb(",
    "rgba(",
    "rgbf(",
    "black()",
    "white()",
    "red()",
    "green()",
    "blue()",
    "yellow()",
    "transparent_black()",
    "transparent_white()",
    "opaque_grey(",
];

/// The sites the rule does not reach, by the name of the `fn` they are in,
/// with the reason.
///
/// Keyed on the enclosing function, not on a marker comment: the source is
/// read with its comments removed, so a `// swatch:` note beside the call
/// would be invisible here. A colour that IS the datum on display -- a swatch
/// of a named colour, a chart series -- belongs on this list; a colour that
/// merely paints a box does not.
const ALLOWED_STYLE_LITERALS: &[(&str, &str)] = &[(
    "the_detector_reads_the_call_and_not_the_line",
    "the detector's own sample source",
)];

/// What the showcase hardcodes, as `line: what, in fn`.
///
/// `source` is read as written, so the line numbers are the file's; the
/// scan is over the same text with comments and strings removed, which is
/// where a mention of a call is told from the call itself.
fn hardcoded_style_values(source: &str, allowed: &[(&str, &str)]) -> Vec<String> {
    let stripped = without_comments_or_strings(source);
    let mut found = Vec::new();
    let mut in_fn = "";
    for (ix, line) in stripped.lines().enumerate() {
        if let Some(name) = fn_name_on(line) {
            in_fn = name;
        }
        if allowed.iter().any(|(f, _)| *f == in_fn) {
            continue;
        }
        let mut report =
            |what: String| found.push(format!("{}: {what} in {in_fn} — {}", ix + 1, line.trim()));
        for helper in RADIUS_HELPERS {
            if line.contains(&format!(".{helper}()")) {
                report(format!(".{helper}()"));
            }
        }
        for setter in RADIUS_SETTERS {
            let call = format!(".{setter}(");
            for (at, _) in line.match_indices(&call) {
                let arg = argument_at(line, at + call.len());
                if starts_with_number_literal(arg) {
                    report(format!(".{setter}(px(…))"));
                }
            }
        }
        for setter in COLOUR_SETTERS {
            let call = format!(".{setter}(");
            for (at, _) in line.match_indices(&call) {
                let arg = argument_at(line, at + call.len());
                if let Some(lit) = COLOUR_LITERALS.iter().find(|lit| arg.starts_with(**lit)) {
                    report(format!(".{setter}({lit}…)"));
                }
            }
        }
        for setter in TEXT_SIZE_SETTERS {
            let call = format!(".{setter}(");
            for (at, _) in line.match_indices(&call) {
                let arg = line.get(at + call.len()..).unwrap_or("").trim_start();
                let arg = arg.strip_prefix("gpui::").unwrap_or(arg);
                if arg
                    .strip_prefix("px(")
                    .is_some_and(|n| starts_with_number_literal(n.trim_start()))
                {
                    report(format!(".{setter}(px(…))"));
                }
            }
        }
    }
    found
}

/// The name of the function `line` declares, if it declares one.
fn fn_name_on(line: &str) -> Option<&str> {
    let after = line.split_once("fn ")?.1;
    let end = after.find(|c: char| !c.is_alphanumeric() && c != '_')?;
    let name = after.get(..end)?;
    (!name.is_empty()).then_some(name)
}

/// The argument written at `at`, with a `gpui::`, `px(` or `gpui::px(`
/// wrapper stepped over, so `.rounded(gpui::px(4.0))` reads as `4.0))`.
fn argument_at(line: &str, at: usize) -> &str {
    let mut arg = line.get(at..).unwrap_or("").trim_start();
    for prefix in ["gpui::", "px(", "gpui::px("] {
        if let Some(rest) = arg.strip_prefix(prefix) {
            arg = rest.trim_start();
        }
    }
    arg
}

/// Whether `arg` opens with a number written out.
fn starts_with_number_literal(arg: &str) -> bool {
    arg.starts_with(|c: char| c.is_ascii_digit())
}

/// Spec §6a: no showcase paints a radius, a colour or a text size of its own
/// invention.
#[test]
fn the_showcase_hardcodes_no_style_values() {
    // The detector reads the calls it checks; a showcase in which it found
    // none would be one it could not read.
    let setters: Vec<String> = RADIUS_SETTERS
        .iter()
        .chain(COLOUR_SETTERS)
        .chain(TEXT_SIZE_SETTERS)
        .map(|setter| format!(".{setter}("))
        .collect();
    let calls: usize = SHOWCASE_FILES
        .iter()
        .map(|(_, source)| {
            let code = without_comments_or_strings(source);
            setters
                .iter()
                .map(|call| code.matches(call.as_str()).count())
                .sum::<usize>()
        })
        .sum();
    assert!(
        calls > 0,
        "no radius, colour or text-size setter call found in the showcase, so \
         this test would pass vacuously"
    );
    let found: Vec<String> = SHOWCASE_FILES
        .iter()
        .flat_map(|(file, source)| {
            hardcoded_style_values(source, ALLOWED_STYLE_LITERALS)
                .into_iter()
                .map(move |finding| format!("{file}:{finding}"))
        })
        .collect();
    assert!(
        found.is_empty(),
        "examples/showcase-gpui/ paints {} value(s) the theme did not give it; \
         a frame goes through `demo_frame`, a widget radius through its \
         `geometry` builder, a text size through a rem (`text_sm()`, \
         `rems(…)`), and a colour that IS the datum goes on \
         ALLOWED_STYLE_LITERALS with its reason:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// The detector has to read the call, not the line, and the allow-list has to
/// be the only way past it.
#[test]
fn the_detector_reads_the_call_and_not_the_line() {
    let source = "fn painted() {\n\
                  div().rounded_md();\n\
                  div().rounded(px(4.0));\n\
                  div().rounded_tl(gpui::px(8.));\n\
                  div().bg(gpui::hsla(0.0, 0.0, 0.5, 0.2));\n\
                  div().border_color(rgb(0x112233));\n\
                  div().text_color(gpui::white());\n\
                  Label::new(t).text_size(px(13.0));\n\
                  div().text_size(gpui::px(12.));\n\
                  }\n";
    let found = hardcoded_style_values(source, &[]);
    assert_eq!(
        found.len(),
        8,
        "one finding per painted literal was expected: {found:?}"
    );
    assert!(
        found.iter().all(|f| f.contains("in painted")),
        "the enclosing fn was not carried into the finding: {found:?}"
    );
    assert!(
        found.iter().any(|f| f.starts_with("2: .rounded_md()")),
        "the line number is not the file's: {found:?}"
    );

    // The theme's own values, a comment and a string are not findings.
    let clean = "fn themed() {\n\
                 // div().rounded_md();\n\
                 let note = \"div().bg(hsla(0.0, 0.0, 0.5, 0.2))\";\n\
                 div().rounded(t.radius).bg(t.muted).border_color(theme.border);\n\
                 div().rounded(theme.radius_lg).text_color(t.muted_foreground);\n\
                 div().text_size(rems(0.875)).text_size(t.font_size);\n\
                 }\n";
    assert_eq!(hardcoded_style_values(clean, &[]), Vec::<String>::new());

    // A line number still points at the file after a multi-line raw string.
    let after_raw = "fn spanning() {\n\
                     let code = r#\"one\ntwo\nthree\"#;\n\
                     div().rounded_full();\n\
                     }\n";
    assert_eq!(
        hardcoded_style_values(after_raw, &[]),
        vec!["5: .rounded_full() in spanning — div().rounded_full();".to_string()]
    );

    // The allow-list is keyed on the enclosing fn.
    assert_eq!(
        hardcoded_style_values(source, &[("painted", "a sample")]),
        Vec::<String>::new()
    );
}

/// The two halves of the test above have to be real: a parser that found no
/// names, or a remover that left commented-out and quoted mentions standing,
/// would let a forgotten builder through without a word.
#[test]
fn the_parser_and_the_remover_do_their_jobs() {
    let module = "pub fn button(n: Native<'_>) -> StyleRefinement {\n\
                  }\n\
                  fn private(n: Native<'_>) {}\n\
                  pub fn icon_size_small(n: Native<'_>) -> Size {\n\
                  }\n";
    assert_eq!(public_fns(module), vec!["button", "icon_size_small"]);

    let source = "// geometry::button\n\
                  let note = \"geometry::input\"; // geometry::radio\n\
                  let raw = r#\"/// geometry::select\"#;\n\
                  geometry::tooltip(n);\n";
    let stripped = without_comments_or_strings(source);
    for named_but_not_called in ["button", "input", "radio", "select"] {
        assert!(
            !references(&stripped, "geometry", named_but_not_called),
            "geometry::{named_but_not_called} is named, not called: {stripped}"
        );
    }
    assert!(references(&stripped, "geometry", "tooltip"));

    // A `//` inside a string literal starts no comment, so the call that
    // follows it on the same line still counts.
    let url = "let url = \"https://example.com/#a\"; geometry::popover(n);\n";
    assert!(references(
        &without_comments_or_strings(url),
        "geometry",
        "popover"
    ));

    // A char literal is code and closes itself, so neither the `"` nor the
    // `/` inside one may open a string or a comment.
    let quotes = "let q = '\"'; geometry::table(n);\n\
                  let slash = '/'; geometry::progress(n);\n\
                  let esc = '\\''; geometry::popover(n);\n";
    let stripped = without_comments_or_strings(quotes);
    for called in ["table", "progress", "popover"] {
        assert!(
            references(&stripped, "geometry", called),
            "a char literal swallowed the call that follows it: {stripped}"
        );
    }

    // A lifetime is not a char literal: the string after it must still be
    // removed, or a quoted mention would count as a use.
    let lifetime = "fn f(n: Native<'_>) { let s = \"geometry::button\"; }\n";
    assert!(!references(
        &without_comments_or_strings(lifetime),
        "geometry",
        "button"
    ));

    assert!(references("geometry::input(n)", "geometry", "input"));
    assert!(!references(
        "geometry::input_height(n)",
        "geometry",
        "input"
    ));
    // Both ends of the path, not just the far one.
    assert!(!references("my_geometry::input(n)", "geometry", "input"));
    assert!(references(
        "native_theme_gpui::geometry::input(n)",
        "geometry",
        "input"
    ));
}
