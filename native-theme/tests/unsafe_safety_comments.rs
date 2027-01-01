//! Every `unsafe` block, fn and impl in the crate, its tests and benches included, carries a `// SAFETY:` comment
//! within the three lines above it or heading the comment block directly above it, stating the invariant it relies on.
//!
//! Every call an `unsafe` block of a test makes is one of the calls listed here: a test gets no `unsafe` of its own
//! without the maintainer's grant.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

/// A call in an `unsafe` block of test code: its file under the crate, the function around it, and its name.
type Call = (&'static str, &'static str, &'static str);

/// The calls in tests that a grant of the maintainer names, each with that grant. None today.
const GRANTED: &[(Call, &str)] = &[];

/// In tests, older than 0.8.4, no grant names them; the maintainer is asked, 2027-01-01.
const WITHOUT_A_GRANT: &[Call] = &[
    ("src/watch/macos.rs", "post", "postNotificationName_object"),
    (
        "src/windows.rs",
        "system_metrics_are_logical_at_any_system_dpi",
        "GetSystemMetricsForDpi",
    ),
    (
        "src/windows.rs",
        "system_metrics_are_logical_at_any_system_dpi",
        "SetProcessDpiAwarenessContext",
    ),
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The line with its `//` comment and string literal contents removed.
fn code_of(line: &str) -> String {
    let mut code = String::new();
    let mut in_string = false;
    let mut prev = ' ';
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_string {
            if c == '"' && prev != '\\' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
        } else if c == '/' && chars.peek() == Some(&'/') {
            break;
        } else {
            code.push(c);
        }
        prev = c;
    }
    code
}

fn has_unsafe_keyword(code: &str) -> bool {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices("unsafe").any(|(i, _)| {
        let before = code[..i].chars().next_back();
        let after = code[i + "unsafe".len()..].chars().next();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

/// The `unsafe` lines of a file with no `SAFETY:` on the same line, the next, or the three above.
fn uncommented(source: &str) -> Vec<usize> {
    let lines: Vec<&str> = source.lines().collect();
    let mut missing = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !has_unsafe_keyword(&code_of(line)) {
            continue;
        }
        let from = i.saturating_sub(3);
        let to = (i + 1).min(lines.len().saturating_sub(1));
        let near = lines
            .get(from..=to)
            .is_some_and(|window| window.iter().any(|l| l.contains("SAFETY:")));
        let block = lines[..i]
            .iter()
            .rev()
            .take_while(|l| l.trim_start().starts_with("//") || l.trim_start().starts_with("#["))
            .any(|l| l.contains("SAFETY:"));
        let documented = near || block;
        if !documented {
            missing.push(i + 1);
        }
    }
    missing
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The items and statements of `lines` that only a test build has, each from its attribute (`#[test]`,
/// `#[cfg(test)]` or `#[cfg(all(test, …))]`) to its last line, as `cargo fmt` lays them out.
fn test_items(lines: &[&str]) -> Vec<RangeInclusive<usize>> {
    let mut items = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let attribute = line.trim_start();
        if !["#[test]", "#[cfg(test)", "#[cfg(all(test"]
            .iter()
            .any(|a| attribute.starts_with(a))
        {
            continue;
        }
        let level = indentation(line);
        let at_level = |l: &str| !l.trim().is_empty() && indentation(l) == level;
        let last = lines.len().saturating_sub(1);
        let item = (i + 1..lines.len())
            .find(|&j| {
                at_level(lines[j])
                    && !["#[", "//", ")"]
                        .iter()
                        .any(|a| lines[j].trim_start().starts_with(a))
            })
            .unwrap_or(last);
        let code = code_of(lines[item]);
        let end = if [";", "}", ","].iter().any(|e| code.trim_end().ends_with(e)) {
            item
        } else {
            (item + 1..lines.len())
                .find(|&j| {
                    at_level(lines[j])
                        && (lines[j].trim_start().starts_with('}')
                            || code_of(lines[j]).trim_end().ends_with(';'))
                })
                .unwrap_or(last)
        };
        items.push(i..=end);
    }
    items
}

/// The modules of `file` that only a test build has and that are files of their own, each as its path without
/// `.rs`, which is also the directory of its modules.
fn test_module_files(file: &Path, source: &str) -> Vec<PathBuf> {
    let directory = match file.file_stem().and_then(|stem| stem.to_str()) {
        Some("mod" | "lib") => file.parent().unwrap().to_owned(),
        _ => file.with_extension(""),
    };
    let lines: Vec<&str> = source.lines().collect();
    test_items(&lines)
        .into_iter()
        .filter_map(|item| {
            let declaration = lines[*item.end()].trim().strip_suffix(';')?;
            let (_, name) = declaration.rsplit_once("mod ")?;
            Some(directory.join(name))
        })
        .collect()
}

/// The names called in `code`, macros among them: an identifier before `(`, `!` or `::<`.
fn called_names(code: &str) -> Vec<String> {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut names = Vec::new();
    for (i, _) in code.match_indices(['(', '!', ':']) {
        let rest = &code[i..];
        if !(rest.starts_with('(') || rest.starts_with('!') || rest.starts_with("::<")) {
            continue;
        }
        let before = &code[..i];
        let name = &before[before.trim_end_matches(is_ident).len()..];
        if !name.is_empty() {
            names.push(name.to_owned());
        }
    }
    names
}

/// The name of the function around line `i` of `code`: the nearest line above that names one, of those that open what
/// the line stands in, each indented less than the one it opens.
fn function_around(code: &[String], i: usize) -> Option<&str> {
    let mut level = indentation(&code[i]) + 1;
    for line in code[..=i].iter().rev() {
        let text = line.trim_start();
        if text.is_empty() || indentation(line) >= level {
            continue;
        }
        if let Some((_, rest)) = text.split_once("fn ") {
            return rest.split(['(', '<']).next();
        }
        // The end of a signature over several lines: its `fn` stands at the same level.
        if ![")", "{", "where"].iter().any(|end| text.starts_with(end)) {
            level = indentation(line);
        }
    }
    None
}

/// Every call of an `unsafe` block in the lines `is_test` names, as the function around it and the call's name.
/// An `unsafe` with no block, or whose block calls nothing by name, stands as its own line.
fn unsafe_calls(source: &str, is_test: impl Fn(usize) -> bool) -> Vec<(String, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let code: Vec<String> = lines.iter().map(|line| code_of(line)).collect();
    let mut calls = Vec::new();
    for i in (0..lines.len()).filter(|&i| is_test(i) && has_unsafe_keyword(&code[i])) {
        let function = function_around(&code, i).unwrap_or("no function");
        let mut block = String::new();
        let mut depth = 0_usize;
        let from = code[i].find("unsafe").unwrap() + "unsafe".len();
        let rest = code[i][from..].trim_start();
        if rest.starts_with('{') {
            'block: for text in std::iter::once(rest).chain(code[i + 1..].iter().map(|l| l.trim()))
            {
                for c in text.chars() {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    block.push(c);
                    if depth == 0 {
                        break 'block;
                    }
                }
            }
        }
        let mut names = called_names(&block);
        if names.is_empty() {
            names.push(lines[i].trim().to_owned());
        }
        calls.extend(names.into_iter().map(|name| (function.to_owned(), name)));
    }
    calls
}

/// The crate's own source files, with their paths under the crate, in order.
fn crate_files() -> Vec<(String, PathBuf)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for directory in ["src", "tests", "benches"] {
        rust_files(&root.join(directory), &mut files);
    }
    files.sort();
    files
        .into_iter()
        .map(|file| {
            let parts: Vec<_> = file
                .strip_prefix(root)
                .unwrap()
                .iter()
                .map(|part| part.to_str().unwrap())
                .collect();
            (parts.join("/"), file)
        })
        .collect()
}

#[test]
fn every_unsafe_has_a_safety_comment() {
    let mut report = Vec::new();
    for (name, file) in crate_files() {
        let source = fs::read_to_string(file).unwrap();
        for line in uncommented(&source) {
            report.push(format!("{name}:{line}"));
        }
    }
    assert!(
        report.is_empty(),
        "{} `unsafe` without a `// SAFETY:` comment within three lines above: {report:?}",
        report.len()
    );
}

/// The calls in `unsafe` blocks of tests are the listed ones, each in its file and function; a listed call that is
/// gone is taken off its list.
#[test]
fn every_unsafe_call_in_a_test_is_listed() {
    let files: Vec<(String, PathBuf, String)> = crate_files()
        .into_iter()
        .map(|(name, file)| {
            let source = fs::read_to_string(&file).unwrap();
            (name, file, source)
        })
        .collect();
    let test_modules: Vec<PathBuf> = files
        .iter()
        .flat_map(|(_, file, source)| test_module_files(file, source))
        .collect();
    let mut unlisted = Vec::new();
    for (name, file, source) in &files {
        let path = file.with_extension("");
        let all = !name.starts_with("src/") || test_modules.iter().any(|m| path.starts_with(m));
        let lines: Vec<&str> = source.lines().collect();
        let items = test_items(&lines);
        for (function, call) in unsafe_calls(source, |i| {
            all || items.iter().any(|item| item.contains(&i))
        }) {
            unlisted.push((name.as_str(), function, call));
        }
    }
    // One entry stands for one call: a second one beside it is not listed.
    let mut gone = Vec::new();
    for listed in GRANTED.iter().map(|(call, _)| call).chain(WITHOUT_A_GRANT) {
        let found = unlisted.iter().position(|(file, function, call)| {
            (*file, function.as_str(), call.as_str()) == *listed
        });
        match found {
            Some(i) => drop(unlisted.remove(i)),
            None => gone.push(listed),
        }
    }
    assert!(
        unlisted.is_empty(),
        "`unsafe` calls in tests that no list names; each needs the maintainer's grant: {unlisted:?}"
    );
    assert!(gone.is_empty(), "listed calls that are gone: {gone:?}");
}

/// The `unsafe` calls of a source's test code, each with its function.
fn test_calls(source: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let items = test_items(&lines);
    unsafe_calls(source, |i| items.iter().any(|item| item.contains(&i)))
}

#[test]
fn the_checker_finds_the_unsafe_calls_of_test_code_alone() {
    let call = |function: &str, call: &str| (function.to_owned(), call.to_owned());
    let source = [
        "fn f() {",
        "    unsafe { outside() };",
        "}",
        "",
        "#[cfg(test)]",
        "const LIST: [&str; 1] = [",
        "    NAME,",
        "];",
        "",
        "fn g() {",
        "    unsafe { outside_too() };",
        "}",
        "",
        "#[cfg(test)]",
        "#[allow(",
        "    lint,",
        ")]",
        "mod tests {",
        "    #[test]",
        "    fn t() {",
        "        let a = |i| unsafe { one(i) } as f32;",
        "",
        "        let _ = unsafe {",
        "            two::<u8>(",
        "                three::FOUR,",
        "            )",
        "        };",
        "    }",
        "",
        "    fn helper(",
        "        pointer: *const u8,",
        "    ) -> u8 {",
        "        if true {",
        "            unsafe { *pointer }",
        "        }",
        "    }",
        "",
        "    unsafe impl Send for T {}",
        "}",
    ]
    .join("\n");
    assert_eq!(
        test_calls(&source),
        [
            call("t", "one"),
            call("t", "two"),
            call("helper", "unsafe { *pointer }"),
            call("no function", "unsafe impl Send for T {}"),
        ]
    );
    let modules = "mod a;\n#[cfg(test)]\nmod tests;\n#[cfg(test)]\npub(crate) mod cases;\n";
    assert_eq!(
        test_module_files(Path::new("src/reader/mod.rs"), modules),
        [Path::new("src/reader/tests"), Path::new("src/reader/cases")]
    );
    assert_eq!(
        test_module_files(Path::new("src/patch.rs"), modules)[0],
        Path::new("src/patch/tests")
    );
}

#[test]
fn the_checker_flags_a_bare_unsafe_and_accepts_a_commented_one() {
    let bare = "fn f() {\n    let x = 1;\n    unsafe { g() };\n}\n";
    assert_eq!(uncommented(bare), vec![3]);
    let commented = "fn f() {\n    // SAFETY: g has no preconditions.\n    unsafe { g() };\n}\n";
    assert!(uncommented(commented).is_empty());
    let prose = "// the unsafe part\nlet s = \"unsafe\"; let unsafe_code = 1;\n";
    assert!(uncommented(prose).is_empty());
}
