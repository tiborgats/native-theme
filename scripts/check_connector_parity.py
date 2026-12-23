#!/usr/bin/env python3
"""Check that the connectors offer the same functions, under one signature.

The iced, gpui and egui connectors each offer free functions, many of which
read a value of the 0.8.0 model's `ResolvedTheme` (native-theme/src/).
A function one connector offers should be in its siblings too, under one
signature. So this script lists each connector's `pub fn`s, their
parameters and the model paths each reads, and fails on a function present
in one connector and absent from a sibling or present there under another
signature, unless scripts/connector_parity_exceptions.toml lists it with its
reason.

Run from the repository root:

    python3 scripts/check_connector_parity.py
    python3 scripts/check_connector_parity.py --self-test

Exit 0 when every function passes or is excepted and no exception is stale,
1 on a violation or a stale exception, 2 on an input it cannot read (a read
of a field or method the 0.8.0 model lacks, model sources that declare no
`ResolvedTheme`, a connector in which it finds no one-field function, a
malformed exception file). It prints how many functions each class holds per
connector, the names each class holds, and the public modules it does not
compare.

The sibling rule
----------------
Every function compared, of every class, is held to it, and stands for its
name: each sibling has a function of that name with the same signature, or
the exception list names the sibling and the function with the reason it
has none or another, `kind = "absent"` where the sibling has no function of
that name and `kind = "unlike"` where it has one that takes other
parameters.

The signature is the parameter types, lifetimes dropped (a lifetime-only
generic, `Native<'_>`, is the bare type), each type the core crate's or std's
kept by its name and every other one read as `_`: a toolkit's own type
(`Hsla`, `iced_core::Color`, `egui::Ui`) is what a sibling takes in its place
by construction, and the return type is the toolkit's for the same reason. A
type is the core crate's when the crate declares it `pub` and the function
names it with no path, or with one that starts at `native_theme`, and does
not take it as a generic parameter, declare it in its file, or import it, or
a glob of it, from another crate: iced's
`iced_core::Theme` is a toolkit's, though the core crate has a `Theme`. Where
the connectors that have the function disagree, the signature most of them
share is the reference, on a tie the first connector's in `CONNECTORS` order,
and each other one needs `unlike`.

What is scanned
---------------
The functions at the crate root: every `pub fn` at column 0 of each
connector's `src/lib.rs`, and every one a column-0 `pub use <module>::{..};`
(or `pub use <module>::<name>;`, `as` renames and `*` too) of `lib.rs`
re-exports from a module the same `lib.rs` declares (`src/<module>.rs` or
`src/<module>/mod.rs`), so egui's `accessors.rs` and `ext.rs` and a module a
later re-export names are read without a list here. A `pub use` of a local
module the script cannot follow (a nested path or group) is an input error.

And the column-0 `pub fn`s of each `pub mod` (not `pub(crate)`) of `lib.rs`
that a sibling also declares (`icons` and `next`, in all three), and those it
re-exports from its own modules as `lib.rs` does (they lie beside a `mod.rs`,
in the folder of the module's name beside a `<module>.rs`), compared as
`module::name`: a module of one name has one job in every connector. A public
module no sibling declares (iced's `styles`, gpui's `geometry`, egui's
`convert`, ...) holds the toolkit's own style builders and conversions, which
no sibling can share; it is listed with its function count, not compared.
Methods and private functions are not compared. Comments and string literals
are blanked before any match, so a doc comment naming a field reads nothing.
The type names a signature keeps are every `pub struct`, `enum`, `trait` and
`type` of native-theme/src.

The model and its reads
-----------------------
The 0.8.0 model is read from native-theme/src/: each `pub struct`'s
`pub` fields, and the methods a connector can call on it (an inherent
`impl`'s `pub fn`s, a trait impl's `fn`s), each with its type where that is
one plain type. A chain on a value of a model struct
(`r.scrollbar.track(q).min_size`) walks fields and getter calls until the
value is no longer a model struct: a path that ends on a model struct is a
group, any other a leaf, and a segment the struct it stands on lacks (a
removed or renamed field, a renamed getter, a crate-private rule set) is an
input error, so a renamed model field cannot leave the script matching
nothing.

Every function of a connector's mapping module tree (`src/mapping.rs`
and `src/mapping/`), outside test code
and of any visibility, has its reads checked so: each parameter whose type
is a struct of the model (`r: &ResolvedTheme`, `part: &PartStyle`) is a
root, and so is each local bound to a struct a root reaches
(`let s = &r.scrollbar;`, `let b = r.button.body(q);`).

A compared function is classified by its parameters and its body, its
`ResolvedTheme` parameter the root:

  outside    takes no `ResolvedTheme` (a conversion, a constructor, a
             function of one part's style, `fill_of(&PartStyle)`);
  inputs     takes an input besides the theme and the accessibility
             preferences, so its result is not one leaf's;
  group      reads a whole group (a model struct: a part's style, a font);
  multi      reads two leaves or more;
  one-field  reads exactly one leaf and passes the theme to nothing else;
  undecided  passes the theme on whole and reads at most one leaf, or reads
             nothing: the script cannot see what the callee reads.

A body's leaves and groups are the chains its roots walk, as above. An
undecided function at the crate root needs an exception entry
(`kind = "undecided"`); nothing is silently skipped.

Exceptions
----------
scripts/connector_parity_exceptions.toml, `[[exception]]` entries with
`connector`, `name` (each a string or a list of them), `kind` and a non-empty
`reason`; an entry stands for every (connector, name) pair it lists, and a
pair has one entry. An exception is stale, and fails the check, when its
function no longer exists, or when it no longer needs one: an `undecided`
exception whose function is now decided, an `absent` or `unlike` one whose
function the connector now has as its siblings do, or no sibling has any
more, or where the other kind fits, `unlike` for `absent` and the reverse.
"""

import argparse
import os
import re
import sys
import tomllib

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
PROJECT_ROOT = os.path.dirname(SCRIPT_DIR)

EXCEPTIONS = os.path.join(SCRIPT_DIR, "connector_parity_exceptions.toml")

CONNECTORS = {
    "iced": "connectors/native-theme-iced/src/lib.rs",
    "gpui": "connectors/native-theme-gpui/src/lib.rs",
    "egui": "connectors/native-theme-egui/src/lib.rs",
}

CORE_SOURCES = "native-theme/src"

ROOT_TYPE = "ResolvedTheme"
KINDS = ("absent", "unlike", "undecided")
CLASSES = ("one-field", "group", "multi", "inputs", "outside", "undecided")


class Failure(Exception):
    """An input the script cannot read."""


# ---------------------------------------------------------------------------
# Rust source handling
# ---------------------------------------------------------------------------


def blank(source):
    """`source` with comments, string and char literals replaced by spaces.

    Newlines are kept, so offsets and columns still match the file.
    """
    out = []
    i, n = 0, len(source)

    def spaces(text):
        return "".join("\n" if c == "\n" else " " for c in text)

    while i < n:
        c = source[i]
        if source.startswith("//", i):
            j = source.find("\n", i)
            j = n if j < 0 else j
            out.append(spaces(source[i:j]))
            i = j
        elif source.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if source.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif source.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append(spaces(source[i:j]))
            i = j
        elif c == "r" and re.match(r'r#*"', source[i:]) and (
            i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")
        ):
            hashes = re.match(r"r(#*)\"", source[i:]).group(1)
            close = '"' + hashes
            j = source.find(close, i + 2 + len(hashes))
            j = n if j < 0 else j + len(close)
            out.append(spaces(source[i:j]))
            i = j
        elif c == '"':
            j = i + 1
            while j < n and source[j] != '"':
                j += 2 if source[j] == "\\" else 1
            j = min(j + 1, n)
            out.append(spaces(source[i:j]))
            i = j
        elif c == "'":
            m = re.match(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^\\'\n])'", source[i:])
            if m:
                out.append(spaces(m.group(0)))
                i += len(m.group(0))
            else:
                out.append(c)
                i += 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def balanced(text, start, open_, close):
    """Index one past the bracket closing the one at `start`, or -1."""
    depth = 0
    for j in range(start, len(text)):
        if text[j] == open_:
            depth += 1
        elif text[j] == close:
            depth -= 1
            if depth == 0:
                return j + 1
    return -1


def split_top(text, sep=","):
    """`text` split on `sep` outside (), [], {} and <>."""
    parts, depth, cur = [], 0, []
    prev = ""
    for c in text:
        if c in "([{<":
            depth += 1
        elif c in ")]}" or (c == ">" and prev != "-"):
            depth -= 1
        if c == sep and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(c)
        prev = c
    parts.append("".join(cur))
    return [p.strip() for p in parts if p.strip()]


# ---------------------------------------------------------------------------
# Connector functions
# ---------------------------------------------------------------------------

FN_RE = re.compile(r"^pub (?:const )?fn (\w+)", re.M)


class Fn:
    def __init__(self, name, line, cls, leaves, groups, detail="", ptypes=(), module=None,
                 foreign=frozenset(), core=frozenset()):
        self.name = name
        self.line = line
        self.cls = cls
        self.leaves = leaves
        self.groups = groups
        self.detail = detail
        self.ptypes = tuple(ptypes)
        self.module = module
        # names that are not the core crate's where the function is written:
        # its generic parameters, what its file imports from elsewhere or
        # declares itself (`GLOB` for a glob import of another crate); and
        # the names the file imports from a core path
        self.foreign = frozenset(foreign)
        self.core = frozenset(core)

    @property
    def key(self):
        """The path the function is reached by: `name` at the crate root,
        `module::name` in a public module."""
        return f"{self.module}::{self.name}" if self.module else self.name


# Types a parameter keeps in a signature beside the core crate's own: the
# primitives and the std types the connectors' signatures name. Any other
# type is a toolkit's (`Hsla`, `iced_core::Color`, `egui::Ui`) and reads as
# `_`, since a sibling takes its own toolkit's type there by construction.
STD_TYPES = frozenset("""
    bool char str String f32 f64 i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128
    usize Option Result Vec Box Arc Rc Cow Duration Instant NonZeroU32 Path
    PathBuf Fn FnMut FnOnce Into AsRef Sized
""".split())

CORE_TYPE_RE = re.compile(r"^\s*pub (?:struct|enum|trait|type) (\w+)", re.M)


def core_types(sources):
    """The type names the core crate's sources declare `pub`."""
    return {m.group(1) for source in sources for m in CORE_TYPE_RE.finditer(blank(source))}


TYPE_RE = re.compile(r"\b((?:[A-Za-z_]\w*\s*::\s*)*)([A-Za-z_]\w*)\b")
STD_ROOTS = ("std", "core", "alloc")


def signature(f, shared):
    """`f`'s parameter types, each with its lifetimes dropped and every type
    that is neither the core crate's (`shared`) nor std's (`STD_TYPES`) read
    as `_`: a path that does not start at `native_theme` (or std) is a
    toolkit's (`iced_core::Theme`), and so is a bare name the function takes
    as a generic parameter, or its file declares, imports from another crate
    or may take from another crate's glob, though the core crate declares
    one of that name. The evidence is lexical, one file's: a core type
    written through a module-relative or aliased path (`theme::Theme` after
    `use native_theme::theme;`, `nt::Theme` after `use native_theme as nt;`)
    reads as `_` too. That errs loud, never silent: it can only make two
    signatures that agree look different, a false `unlike` the run reports,
    and no connector writes a core type that way today."""

    def one(m):
        prefix, name = m.group(1), m.group(2)
        if name in ("mut", "dyn", "impl"):
            return m.group(0)
        if prefix:
            root = prefix.split("::")[0].strip()
            if root == "native_theme" and name in shared:
                return name
            return name if root in STD_ROOTS and name in STD_TYPES else "_"
        if name in f.foreign or (GLOB in f.foreign and name not in f.core):
            return "_"
        return name if name in shared or name in STD_TYPES else "_"

    parts = []
    for text in f.ptypes:
        text = re.sub(r"\s*\+\s*'\w+|'\w+\s*,\s*|'\w+\s*", "", text)
        text = re.sub(r"<\s*>", "", text)
        text = TYPE_RE.sub(one, text)
        text = re.sub(r"\s+", " ", text).strip()
        text = re.sub(r"\s*([&<>,()\[\]])\s*", r"\1", text).replace(",", ", ")
        parts.append(text)
    return "(" + ", ".join(parts) + ")"


IMPORT_RE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+([^;]+);", re.M)


GLOB = "*"
LOCAL_TYPE_RE = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|union|trait|type)\s+(\w+)", re.M
)


def scope_names(text):
    """(foreign, core) of a (blanked) source file: the names it brings into
    scope from another crate's path -- every `use` whose root is not
    `native_theme`, `crate`, `self` or `super`, with `GLOB` for a glob of one,
    whose names the script cannot list -- and the types it declares itself,
    which shadow a core one of the same name; and the names it imports
    explicitly from a core path, which a glob does not shadow."""
    foreign, core = set(), set()
    for m in IMPORT_RE.finditer(text):
        tree = m.group(1)
        root = tree.split("::")[0].strip()
        names = {item.group(2) or item.group(1) for item in re.finditer(
            r"(\w+)(?:\s+as\s+(\w+))?\s*(?=[,}]|$)", tree)}
        if root in ("native_theme", "crate", "self", "super"):
            core |= names
            continue
        foreign |= names
        if re.search(r"(?:::|[{,])\s*\*", tree):
            foreign.add(GLOB)
    foreign |= set(LOCAL_TYPE_RE.findall(text))
    return foreign, core


def generic_names(text):
    """The type parameters of a `<...>` generic list (lifetimes left out)."""
    return {p.split(":")[0].strip() for p in split_top(text) if not p.startswith("'")}


def is_theme_type(text):
    return bool(re.fullmatch(r"&\s*(?:'\w+\s+)?(?:[\w:]+::)?" + ROOT_TYPE, text.strip()))


def is_prefs_type(text):
    return bool(re.fullmatch(r"&\s*(?:'\w+\s+)?(?:[\w:]+::)?AccessibilityPreferences", text.strip()))


# ---------------------------------------------------------------------------
# The 0.8.0 model, which every scanned function is read against
# ---------------------------------------------------------------------------

NEXT_SOURCES = "native-theme/src"
NEXT_MODULE = "mapping"
FIELD_RE = re.compile(r"^\s*pub (\w+)\s*:\s*([^,]+),", re.M)
NEXT_STRUCT_RE = re.compile(r"\bpub struct (\w+)\s*(?:<[^{;()]*>)?\s*\{")
IMPL_RE = re.compile(r"^\s*impl\b", re.M)
METHOD_RE = re.compile(r"\b(pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)")
# what every type of the model has through a derive or a std blanket impl
UNIVERSAL_METHODS = frozenset("""
    clone to_owned into eq ne fmt to_string as_ref borrow hash cmp partial_cmp
""".split())


def bare_type(text, self_type=None):
    """The type name `text` names when it is a plain path behind references
    (`&'a PartStyle`, `native_theme::next::Color`), else None: a wrapper
    (`Option<...>`, `Arc<str>`, `[f32; 2]`) is not one model type."""
    text = re.sub(r"&\s*(?:'\w+\s+)?(?:mut\s+)?", "", text.strip()).strip()
    m = re.fullmatch(r"(?:\w+\s*::\s*)*(\w+)", text)
    if m is None:
        return None
    return self_type if m.group(1) == "Self" and self_type else m.group(1)


def parse_next_model(sources):
    """{struct: {"fields": {field: type}, "methods": {method: type}}} from the
    0.8.0 model's sources: each `pub struct`'s `pub` fields, and the methods a
    connector can call on it, every `pub fn` of an inherent `impl` and every
    `fn` of a trait's. A type is a name (`bare_type`) or None."""
    model = {}
    texts = [blank(s) for s in sources]
    for text in texts:
        for m in NEXT_STRUCT_RE.finditer(text):
            end = balanced(text, m.end() - 1, "{", "}")
            if end < 0:
                raise Failure(f"struct {m.group(1)}: no closing brace")
            body = text[m.end() : end - 1]
            entry = model.setdefault(m.group(1), {"fields": {}, "methods": {}})
            for f in FIELD_RE.finditer(body):
                entry["fields"][f.group(1)] = bare_type(f.group(2))
    for text in texts:
        for m in IMPL_RE.finditer(text):
            open_ = text.find("{", m.end())
            if open_ < 0:
                continue
            head = text[m.end() : open_].strip()
            if head.startswith("<"):
                close = balanced(head, 0, "<", ">")
                head = head[close:] if close > 0 else head
            head = re.split(r"\bwhere\b", head)[0]
            trait, _, target = head.rpartition(" for ")
            target_name = re.match(r"\s*(?:\w+\s*::\s*)*(\w+)", target)
            if target_name is None or target_name.group(1) not in model:
                continue
            name = target_name.group(1)
            end = balanced(text, open_, "{", "}")
            body = text[open_ + 1 : end - 1] if end > 0 else ""
            for f in METHOD_RE.finditer(body):
                vis = (f.group(1) or "").strip()
                if not trait.strip() and vis != "pub":
                    continue
                paren = body.find("(", f.end())
                close = balanced(body, paren, "(", ")") if paren >= 0 else -1
                ret = None
                if close > 0:
                    r = re.match(r"\s*->\s*([^{;]+?)\s*(?:\bwhere\b|\{|;)", body[close:])
                    ret = bare_type(r.group(1), name) if r else None
                model[name]["methods"][f.group(2)] = ret
    if ROOT_TYPE not in model:
        raise Failure(f"the 0.8.0 model sources declare no {ROOT_TYPE}")
    return model


def walk_next(model, text, pos, type_, label, name):
    """(path, type, end) of the chain of fields and getter calls starting at
    `pos` on a value of the model's struct `type_`: each segment is a `pub`
    field of the struct it stands on, or a method a connector can call on
    it, and the chain ends where the value is no longer a model struct (a
    leaf, a wrapper) or no segment follows. A segment the struct lacks is an
    input error."""
    seg_re = re.compile(r"\s*\.\s*([A-Za-z_]\w*)")
    path = []
    while type_ in model:
        s = seg_re.match(text, pos)
        if not s:
            break
        seg, after = s.group(1), s.end()
        turbofish = re.match(r"\s*::\s*<", text[after:])
        if turbofish:
            after = balanced(text, after + turbofish.end() - 1, "<", ">")
        call = re.match(r"\s*\(", text[after:]) if after > 0 else None
        entry = model[type_]
        if call:
            if seg in entry["methods"]:
                type_ = entry["methods"][seg]
            elif seg in UNIVERSAL_METHODS:
                type_ = None
            else:
                raise Failure(f"{label}: `{name}.{'.'.join(path + [seg + '()'])}`: "
                              f"no field or method `{seg}` on `{type_}` in the 0.8.0 model")
            close = balanced(text, after + call.end() - 1, "(", ")")
            pos = close if close > 0 else after
            path.append(seg + "()")
        else:
            if seg not in entry["fields"]:
                raise Failure(f"{label}: `{name}.{'.'.join(path + [seg])}`: "
                              f"no field `{seg}` on `{type_}` in the 0.8.0 model")
            type_ = entry["fields"][seg]
            pos = after
            path.append(seg)
    return path, type_, pos


def classify_body_next(model, body, roots, label):
    """(leaves, groups, escapes) a body reads through `roots` ({name: model
    struct}), each path the fields and getters it walks (`scrollbar.track()
    .fill`), on the 0.8.0 model. A local bound to a model struct the roots
    reach (`let s = &r.scrollbar;`, `let b = r.button.body(q);`) reads through
    its own type; its binding is not a read. Escapes: the first root passed
    on whole."""
    prefixes = {name: [] for name in roots}
    roots = dict(roots)
    first = next(iter(roots), None)
    bindings = set()
    for m in re.finditer(r"\blet\s+(\w+)\s*=\s*&?\s*(\w+)\b", body):
        alias, src = m.group(1), m.group(2)
        if src not in roots:
            continue
        path, type_, end = walk_next(model, body, m.end(), roots[src], label, src)
        if path and type_ in model and re.match(r"\s*;", body[end:]):
            roots[alias] = type_
            prefixes[alias] = prefixes[src] + path
            bindings.add(m.start(2))
    leaves, groups, escapes = set(), set(), False
    for name, type_ in roots.items():
        for m in re.finditer(r"(?<![\w.])" + re.escape(name) + r"\b", body):
            if m.start() in bindings or re.search(r"\blet\s+(?:mut\s+)?$", body[: m.start()]):
                continue
            if re.match(r"\s*(?::(?!:)|=(?!=))", body[m.end():]):
                continue  # a binding of its own, or a field name in a literal
            path, end_type, _ = walk_next(model, body, m.end(), type_, label, name)
            if not path:
                if name == first:
                    escapes = True
                else:
                    groups.add(".".join(prefixes[name]) or name)
                continue
            path = prefixes[name] + path
            (groups if end_type in model else leaves).add(".".join(path))
    return leaves, groups, escapes


CFG_TEST_MOD_RE = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*([;{])")
FN_ANY_RE = re.compile(r"\bfn\s+(\w+)")


def strip_test_mods(text):
    """(text, names): a blanked source with its inline `#[cfg(test)]`
    modules blanked too, and the names of the `#[cfg(test)] mod x;` it
    declares, whose files are test code."""
    names, out = set(), text
    for m in CFG_TEST_MOD_RE.finditer(text):
        if m.group(2) == ";":
            names.add(m.group(1))
            continue
        end = balanced(text, m.end() - 1, "{", "}")
        if end > 0:
            out = out[: m.start()] + "".join(
                "\n" if c == "\n" else " " for c in out[m.start() : end]) + out[end:]
    return out, names


def next_reads(model, source, label):
    """Check every read of the 0.8.0 model in one source file under a
    connector's mapping module tree: in each function outside test code, of any
    visibility, each parameter whose type is a struct of the model
    (`r: &ResolvedTheme`, `part: &PartStyle`) is a root its chains walk.
    Returns the number of functions it read through."""
    text, _ = strip_test_mods(blank(source))
    count = 0
    for m in FN_ANY_RE.finditer(text):
        pos = m.end()
        if text[pos : pos + 1] == "<":
            pos = balanced(text, pos, "<", ">")
            if pos < 0:
                continue
        open_ = text.find("(", pos)
        close = balanced(text, open_, "(", ")") if open_ >= 0 else -1
        if close < 0:
            continue
        body_open = text.find("{", close)
        semi = text.find(";", close)
        if body_open < 0 or (0 <= semi < body_open):
            continue  # a declaration without a body
        body_close = balanced(text, body_open, "{", "}")
        if body_close < 0:
            continue
        roots = {}
        for p in split_top(text[open_ + 1 : close - 1]):
            pname, _, ptype = p.partition(":")
            type_ = bare_type(ptype) if ptype else None
            if type_ in model:
                roots[pname.strip().removeprefix("mut ").strip()] = type_
        if not roots:
            continue
        line = text.count("\n", 0, m.start()) + 1
        classify_body_next(model, text[body_open + 1 : body_close - 1], roots,
                           f"{label}:{line} `{m.group(1)}`")
        count += 1
    return count


def next_files(src, read_rel):
    """[(path, source)] of a connector's mapping module tree (`src/mapping.rs`
    and every module it declares under `src/mapping/`, recursively), test
    modules left out."""
    out = []
    pending = [(src, NEXT_MODULE + ".rs")]
    while pending:
        folder, file = pending.pop()
        rel = os.path.join(folder, file)
        source = read_rel(rel)
        out.append((rel, source))
        text, tests = strip_test_mods(blank(source))
        child_dir = folder if file == "mod.rs" else os.path.join(folder, file[:-3])
        for name in MOD_RE.findall(text):
            if name in tests:
                continue
            for candidate in (name + ".rs", os.path.join(name, "mod.rs")):
                try:
                    read_rel(os.path.join(child_dir, candidate))
                except Failure:
                    continue
                if candidate.endswith("mod.rs"):
                    pending.append((os.path.join(child_dir, name), "mod.rs"))
                else:
                    pending.append((child_dir, candidate))
                break
            else:
                raise Failure(f"{rel}: no source for module `{name}`")
    return out


def scan(model, source, label, module=None):
    """The column-0 `pub fn`s of one source file, classified on the 0.8.0
    model `model`; `module` names the public module they are reached
    through, None at the crate root."""
    text = blank(source)
    imported, core = scope_names(text)
    fns = []
    for m in FN_RE.finditer(text):
        name = m.group(1)
        line = text.count("\n", 0, m.start()) + 1
        pos = m.end()
        generics = set()
        if text[pos : pos + 1] == "<":
            end = balanced(text, pos, "<", ">")
            generics = generic_names(text[pos + 1 : end - 1]) if end > 0 else set()
            pos = end
        open_ = text.find("(", pos)
        close = balanced(text, open_, "(", ")")
        if open_ < 0 or close < 0:
            raise Failure(f"{label}:{line}: `{name}` has no parameter list")
        body_open = text.find("{", close)
        body_close = balanced(text, body_open, "{", "}")
        if body_open < 0 or body_close < 0:
            raise Failure(f"{label}:{line}: `{name}` has no body")
        params = []
        for p in split_top(text[open_ + 1 : close - 1]):
            pname, _, ptype = p.partition(":")
            params.append((pname.strip().removeprefix("mut ").strip(), ptype.strip()))
        theme = [p for p, t in params if is_theme_type(t)]
        others = [p for p, t in params if not is_theme_type(t) and not is_prefs_type(t)]
        ptypes = [t for _, t in params]
        where = f"{label}:{line} `{name}`"
        if not theme:
            fns.append(Fn(name, line, "outside", set(), set(), ptypes=ptypes, module=module,
                          foreign=imported | generics, core=core))
            continue
        if len(theme) > 1 or others:
            fns.append(Fn(name, line, "inputs", set(), set(), ", ".join(others),
                          ptypes=ptypes, module=module, foreign=imported | generics, core=core))
            continue
        body = text[body_open + 1 : body_close - 1]
        leaves, groups, escapes = classify_body_next(model, body, {theme[0]: ROOT_TYPE}, where)
        if groups:
            cls = "group"
        elif len(leaves) > 1:
            cls = "multi"
        elif escapes or not leaves:
            cls = "undecided"
        else:
            cls = "one-field"
        fns.append(Fn(name, line, cls, leaves, groups, ptypes=ptypes, module=module,
                      foreign=imported | generics, core=core))
    return fns


def merge(fns):
    """{key: Fn}; a name defined twice (cfg variants) must classify alike."""
    out = {}
    for f in fns:
        seen = out.get(f.key)
        if seen is None:
            out[f.key] = f
        elif (seen.cls, seen.leaves, seen.ptypes) != (f.cls, f.leaves, f.ptypes):
            out[f.key] = Fn(f.name, seen.line, "undecided", set(), set(),
                            "defined twice, read differently", f.ptypes, f.module)
    return out


MOD_RE = re.compile(r"^(?:pub(?:\([^)]*\))?\s+)?mod (\w+)\s*;", re.M)
USE_RE = re.compile(r"^pub use (\w+)::(.*?);", re.M | re.S)
ITEM_RE = re.compile(r"\s*(\w+|\*)(?:\s+as\s+(\w+))?\s*")


def crate_root_fns(model, lib_rel, read_rel):
    """The `pub fn`s at the root of the crate whose `lib.rs` is `lib_rel`:
    its own and those it re-exports from its modules (`read_rel` reads a
    path relative to the repository root)."""
    return file_fns(model, lib_rel, read_rel(lib_rel), read_rel)


def file_fns(model, rel, source, read_rel, module=None):
    """The column-0 `pub fn`s of the file `rel` holding `source`, and those
    its column-0 `pub use`s re-export from the modules it declares, which
    lie beside it for a `lib.rs` or `mod.rs` and in the folder of its name
    for any other file; `module` as for `scan`."""
    fns = scan(model, source, rel, module)
    text = blank(source)
    mods = set(MOD_RE.findall(text))
    src = os.path.dirname(rel)
    if os.path.basename(rel) not in ("lib.rs", "mod.rs"):
        src = rel.removesuffix(".rs")
    for m in USE_RE.finditer(text):
        sub, items = m.group(1), m.group(2).strip()
        if sub not in mods:
            continue  # another crate's item (`native_theme::...`)
        where = f"{rel}:{text.count(chr(10), 0, m.start()) + 1}"
        if items.startswith("{") and items.endswith("}"):
            items = items[1:-1]
        wanted = {}
        for item in filter(str.strip, items.split(",")):
            parsed = ITEM_RE.fullmatch(item)
            if parsed is None:
                raise Failure(f"{where}: cannot follow `pub use {sub}::{item.strip()}`")
            wanted[parsed.group(1)] = parsed.group(2) or parsed.group(1)
        sub_rel, sub_source = module_file(src, sub, read_rel, where)
        for f in scan(model, sub_source, sub_rel, module):
            if "*" in wanted or f.name in wanted:
                f.name = wanted.get(f.name, f.name)
                fns.append(f)
    return fns


def module_file(src, module, read_rel, where):
    """(path, source) of the module `module` a `lib.rs` in `src` declares."""
    rels = [os.path.join(src, module + ".rs"), os.path.join(src, module, "mod.rs")]
    for rel in rels:
        try:
            return rel, read_rel(rel)
        except Failure:
            continue
    raise Failure(f"{where}: no source for module `{module}` ({' or '.join(rels)})")


PUB_MOD_RE = re.compile(r"^pub mod (\w+)\s*;", re.M)


def public_modules(model, lib_rel, read_rel):
    """{module: [Fn]}: the column-0 `pub fn`s of each module the crate whose
    `lib.rs` is `lib_rel` declares `pub mod` (not `pub(crate)`), and those
    the module re-exports from its own modules."""
    text = blank(read_rel(lib_rel))
    src = os.path.dirname(lib_rel)
    out = {}
    for m in PUB_MOD_RE.finditer(text):
        module = m.group(1)
        where = f"{lib_rel}:{text.count(chr(10), 0, m.start()) + 1}"
        rel, source = module_file(src, module, read_rel, where)
        out[module] = file_fns(model, rel, source, read_rel, module)
    return out


# ---------------------------------------------------------------------------
# The check
# ---------------------------------------------------------------------------


def load_exceptions(text, label):
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        raise Failure(f"{label}: {error}")
    def strings(value):
        """`value` as a list of non-empty strings: one string, or a list."""
        items = [value] if isinstance(value, str) else value
        if not isinstance(items, list) or not items or not all(
            isinstance(s, str) and s.strip() for s in items
        ):
            return None
        return items

    entries = {}
    for i, e in enumerate(data.get("exception", [])):
        where = f"{label}: exception {i + 1}"
        for key in ("kind", "reason"):
            if not isinstance(e.get(key), str) or not e[key].strip():
                raise Failure(f"{where}: `{key}` must be a non-empty string")
        connectors, names = strings(e.get("connector")), strings(e.get("name"))
        for key, value in (("connector", connectors), ("name", names)):
            if value is None:
                raise Failure(f"{where}: `{key}` must be a non-empty string, "
                              "or a non-empty list of them")
        extra = set(e) - {"connector", "name", "kind", "reason"}
        if extra:
            raise Failure(f"{where}: unknown key(s) {', '.join(sorted(extra))}")
        for connector in connectors:
            if connector not in CONNECTORS:
                raise Failure(f"{where}: unknown connector `{connector}`")
        if e["kind"] not in KINDS:
            raise Failure(f"{where}: kind must be one of {', '.join(KINDS)}")
        for connector in connectors:
            for name in names:
                key = (connector, name)
                if key in entries:
                    raise Failure(f"{where}: a second entry for {key[0]} `{key[1]}`")
                entries[key] = {"connector": connector, "name": name,
                                "kind": e["kind"], "reason": e["reason"]}
    return entries


def reference_signature(have, shared):
    """The signature the connectors in `have` ({connector: Fn}) are held to:
    the one most of them share, on a tie the first connector's in
    `CONNECTORS` order."""
    sigs = {c: signature(f, shared) for c, f in have.items()}
    order = [c for c in CONNECTORS if c in sigs] + [c for c in sigs if c not in CONNECTORS]
    counts = {}
    for c in order:
        counts[sigs[c]] = counts.get(sigs[c], 0) + 1
    best = max(counts.values())
    return next(sigs[c] for c in order if counts[sigs[c]] == best), sigs


def check(connectors, exceptions, shared=frozenset()):
    """(report lines, violations, stale) for {connector: {key: Fn}}.

    `shared` names the core crate's types, which a signature keeps.
    """
    report, violations, stale = [], [], []
    used = set()

    def excepted(connector, name, kind):
        e = exceptions.get((connector, name))
        if e is not None and e["kind"] == kind:
            used.add((connector, name))
            return True
        return False

    for connector, fns in connectors.items():
        counts = {c: 0 for c in CLASSES}
        for f in fns.values():
            counts[f.cls] += 1
            if f.module is None and f.cls == "undecided" \
                    and not excepted(connector, f.name, "undecided"):
                violations.append(
                    f"{connector}: `{f.name}` (line {f.line}) is undecided "
                    f"({f.detail or 'passes the theme on, or reads no leaf'}); "
                    "except it with its reason"
                )
        if counts["one-field"] == 0:
            raise Failure(f"{connector}: no one-field function found; the scan reads nothing")
        report.append(
            f"{connector:5s} pub fn {len(fns):3d}   "
            + "   ".join(f"{c} {counts[c]:2d}" for c in CLASSES)
        )

    # The sibling rule: (connector, key) -> (kind, what) for each connector
    # that lacks a sibling's function, or has it under another signature.
    needs = {}
    keys = sorted({k for fns in connectors.values() for k in fns})
    for key in keys:
        have = {c: fns[key] for c, fns in connectors.items() if key in fns}
        ref, sigs = reference_signature(have, shared)
        holders = ", ".join(c for c in have if sigs[c] == ref)
        cls = next(f.cls for c, f in have.items() if sigs[c] == ref)
        for connector in connectors:
            if connector not in have:
                needs[(connector, key)] = (
                    "absent", f"no `{key}`, the {cls} function `{key}{ref}` {holders} offer(s)")
            elif sigs[connector] != ref:
                needs[(connector, key)] = (
                    "unlike", f"`{key}{sigs[connector]}` (line {have[connector].line}) is "
                    f"not the `{key}{ref}` {holders} offer(s)")
    for (connector, key), (kind, what) in sorted(needs.items()):
        if not excepted(connector, key, kind):
            violations.append(f"{connector}: {what}; add it or except it with its reason")

    for (connector, name), e in sorted(exceptions.items()):
        if (connector, name) in used:
            continue
        fns = connectors.get(connector, {})
        if e["kind"] in ("absent", "unlike"):
            need = needs.get((connector, name))
            if need is not None:
                why = f"the connector has {'no' if need[0] == 'absent' else 'a'} " \
                      f"function of that name: kind `{need[0]}`"
            elif not any(name in other for c, other in connectors.items() if c != connector):
                why = "no sibling offers it"
            else:
                why = "the connector offers it as its siblings do"
            stale.append(f"{connector}: `{name}` excepted as {e['kind']}, but {why}")
        elif name not in fns:
            stale.append(f"{connector}: `{name}` excepted ({e['kind']}), "
                         "but no such function exists")
        else:
            stale.append(f"{connector}: `{name}` excepted ({e['kind']}), "
                         f"but it is `{fns[name].cls}` and needs no exception")
    report.append(
        f"functions compared by name and signature: {len(keys)}; "
        f"sibling differences {len(needs)}; "
        f"exceptions {len(exceptions)} ({len(used)} in use)"
    )
    return report, violations, stale


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except OSError as error:
        raise Failure(f"cannot read {path}: {error}")


def gather(model, read_rel, libs=CONNECTORS):
    """({connector: {key: Fn}}, {connector: {module: [Fn]}}, {connector:
    (files, functions)}): the functions compared, the crate root's and those
    of each public module a sibling publishes too; the public modules no
    sibling publishes; and, for each connector with a `next` module, how
    many files of its mapping module tree and functions in them `next_reads` read
    against the 0.8.0 model `model`."""
    roots, modules, reads = {}, {}, {}
    for connector, lib in libs.items():
        roots[connector] = crate_root_fns(model, lib, read_rel)
        modules[connector] = public_modules(model, lib, read_rel)
        if NEXT_MODULE in MOD_RE.findall(blank(read_rel(lib))):
            files = next_files(os.path.dirname(lib), read_rel)
            reads[connector] = (len(files), sum(
                next_reads(model, source, rel) for rel, source in files))
    publishers = {}
    for connector, mods in modules.items():
        for module in mods:
            publishers.setdefault(module, set()).add(connector)
    connectors, unshared = {}, {}
    for connector in libs:
        fns = list(roots[connector])
        for module, module_fns in modules[connector].items():
            if len(publishers[module]) > 1:
                fns += module_fns
            else:
                unshared.setdefault(connector, {})[module] = module_fns
        connectors[connector] = merge(fns)
    return connectors, unshared, reads


def class_lines(connectors):
    """What each class holds, per connector: one line per non-empty class."""
    lines = []
    for connector, fns in connectors.items():
        for cls in CLASSES:
            names = sorted(k for k, f in fns.items() if f.cls == cls)
            if names:
                lines.append(f"  {connector:5s} {cls:9s} {', '.join(names)}")
    return lines


def core_sources(root, folder=CORE_SOURCES):
    src = os.path.join(root, folder)
    for base, _, files in sorted(os.walk(src)):
        for name in sorted(files):
            if name.endswith(".rs"):
                yield read(os.path.join(base, name))


def run(root, exceptions_path, verbose):
    model = parse_next_model(list(core_sources(root, NEXT_SOURCES)))
    shared = core_types(core_sources(root))
    connectors, unshared, reads = gather(model, lambda rel: read(os.path.join(root, rel)))
    exceptions = load_exceptions(read(exceptions_path), os.path.relpath(exceptions_path, root))
    report, violations, stale = check(connectors, exceptions, shared)
    if verbose:
        for connector, fns in connectors.items():
            for f in sorted(fns.values(), key=lambda f: (f.module or "", f.line)):
                what = ", ".join(sorted(f.leaves | f.groups)) or f.detail
                print(f"  {connector} {f.cls:9s} {f.key}{signature(f, shared)}  {what}")
    print("\n".join(report))
    for connector, (files, fns) in reads.items():
        print(f"{connector:5s} src/mapping: {fns} functions in {files} files read the 0.8.0 model, "
              "every read a field or method it has")
    print("\nWhat each class holds (a public module's functions as `module::name`):")
    print("\n".join(class_lines(connectors)))
    print("\nPublic modules no sibling publishes, not compared (each toolkit's own "
          "style builders and conversions):")
    for connector, mods in unshared.items():
        print(f"  {connector:5s} " + ", ".join(
            f"{module} ({len(fns)} pub fn)" for module, fns in sorted(mods.items())))
        if verbose:
            for module, fns in sorted(mods.items()):
                for f in fns:
                    print(f"        {f.key}{signature(f, shared)}")
    if stale:
        print("\nStale exceptions:")
        print("\n".join("  " + line for line in stale))
    if violations:
        print("\nViolations:")
        print("\n".join("  " + line for line in violations))
    if violations or stale:
        return 1
    print("\nEvery function is in every connector under one signature, or excepted.")
    return 0


# ---------------------------------------------------------------------------
# Self-test
# ---------------------------------------------------------------------------

# The 0.8.0 model: fields, crate-private rule sets behind getters.
SELF_MODEL = '''
pub struct PartStyle {
    pub fill: Paint,
    pub min_size: [Option<f32>; 2],
}
pub struct ScrollbarWidget {
    pub min_thumb_length: f32,
    pub(crate) track: PartRules,
}
impl ScrollbarWidget {
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle { todo() }
    pub(crate) fn rules(&self) -> &PartRules { &self.track }
}
pub struct LayoutMetrics {
    pub corner_radius: f32,
    pub line_height: f32,
}
pub struct Font {
    pub family: Arc<str>,
    pub size: f32,
}
pub struct Typography {
    pub body: Font,
}
pub struct ResolvedTheme {
    pub name: Arc<str>,
    pub layout: LayoutMetrics,
    pub typography: Typography,
    pub scrollbar: ScrollbarWidget,
}
impl ResolvedTheme {
    pub fn is_dark(&self) -> bool { true }
}
'''

# A connector's functions on it, one of each class but undecided.
SELF_ICED = '''
pub fn line_height(resolved: &native_theme::next::ResolvedTheme) -> f32 {
    resolved.layout.line_height // not "resolved.layout.corner_radius": blanked
}
pub fn font_family(resolved: &ResolvedTheme) -> &str {
    &resolved.typography.body.family
}
pub fn font_size(resolved: &ResolvedTheme, prefs: &AccessibilityPreferences) -> f32 {
    scaled(resolved.typography.body.size, prefs)
}
pub fn thumb_length(r: &ResolvedTheme) -> f32 {
    r.scrollbar.min_thumb_length
}
pub fn groove(r: &ResolvedTheme) -> Option<f32> {
    let s = &r.scrollbar;
    s.track(StyleQuery::new(WidgetState::NONE)).min_size[0]
}
pub fn swatch(resolved: &ResolvedTheme) -> Swatch {
    let l = &resolved.layout;
    Swatch::new(l.corner_radius, l.line_height)
}
pub fn padded(resolved: &ResolvedTheme, extra: f32) -> f32 {
    resolved.layout.corner_radius + extra
}
pub fn font(resolved: &ResolvedTheme) -> &Font {
    &resolved.typography.body
}
pub fn to_weight(css: u16) -> Weight {
    Weight::from(css)
}
'''

# A connector's `src/next/` on it: every read a field or a getter.
SELF_NEXT = '''
pub fn name(r: &ResolvedTheme) -> String {
    r.name.to_string()
}
pub fn groove(r: &ResolvedTheme) -> Option<f32> {
    let s = &r.scrollbar;
    s.track(StyleQuery::new(WidgetState::NONE)).min_size[0]
}
pub fn track(r: &ResolvedTheme) -> PartStyle {
    r.scrollbar.track(WidgetState::NONE)
}
pub fn corners(r: &ResolvedTheme) -> (bool, f32) {
    (r.is_dark(), r.layout.corner_radius)
}
pub fn to_theme(r: &ResolvedTheme) -> Theme {
    build(r)
}
fn fill_of(part: &PartStyle) -> Paint {
    part.fill
}
#[cfg(test)]
mod tests {
    fn old(r: &ResolvedTheme) -> f32 { r.defaults.line_height }
}
'''

# A function that passes the theme on whole and reads one leaf: undecided.
ESCAPING = '''
pub fn is_dark(resolved: &ResolvedTheme) -> bool {
    is_dark_resolved(resolved) && resolved.layout.corner_radius > 0.0
}
'''


def self_test():
    model = parse_next_model([SELF_MODEL])
    failures = []

    def expect(label, got, want):
        if got != want:
            failures.append(f"{label}: got {got!r}, want {want!r}")

    def connectors(iced):
        fns = merge(scan(model, iced, "iced"))
        return {"iced": fns, "gpui": dict(fns), "egui": dict(fns)}

    # every function is classified on the 0.8.0 model, a comment or a string
    # read as nothing, a local bound to a struct read through it
    clean = connectors(SELF_ICED)
    expect("classes and paths",
           {n: (f.cls, sorted(f.leaves | f.groups)) for n, f in clean["iced"].items()}, {
               "line_height": ("one-field", ["layout.line_height"]),
               "font_family": ("one-field", ["typography.body.family"]),
               "font_size": ("one-field", ["typography.body.size"]),
               "thumb_length": ("one-field", ["scrollbar.min_thumb_length"]),
               "groove": ("one-field", ["scrollbar.track().min_size"]),
               "swatch": ("multi", ["layout.corner_radius", "layout.line_height"]),
               "padded": ("inputs", []),
               "font": ("group", ["typography.body"]),
               "to_weight": ("outside", []),
           })
    _, violations, stale = check(clean, {})
    expect("the clean tree passes", (violations, stale), ([], []))

    # a name defined twice (cfg variants) is one function where both read
    # alike, and undecided where they do not
    one = "pub fn f(r: &ResolvedTheme) -> f32 { r.layout.line_height }\n"
    other = "pub fn f(r: &ResolvedTheme) -> f32 { r.layout.corner_radius }\n"
    expect("a name defined twice alike",
           merge(scan(model, one + one, "t"))["f"].cls, "one-field")
    twice = merge(scan(model, one + other, "t"))["f"]
    expect("a name defined twice, read differently", (twice.cls, twice.detail),
           ("undecided", "defined twice, read differently"))

    # a sibling without a function
    lacking = dict(clean)
    lacking["egui"] = {n: f for n, f in clean["egui"].items() if n != "line_height"}
    _, violations, _ = check(lacking, {})
    expect("an absent sibling fails", violations, [
        "egui: no `line_height`, the one-field function `line_height(&_)` iced, gpui offer(s); "
        "add it or except it with its reason"])
    absent = {("egui", "line_height"): {"kind": "absent", "reason": "x"}}
    _, violations, stale = check(lacking, absent)
    expect("an excepted absent sibling passes", (violations, stale), ([], []))
    _, _, stale = check(clean, absent)
    expect("an absent exception the sibling now meets is stale", stale,
           ["egui: `line_height` excepted as absent, but the connector offers it as its siblings do"])

    # a sibling with a function of that name under other parameters
    unlike = dict(clean)
    unlike["gpui"] = dict(clean["gpui"])
    unlike["gpui"]["line_height"] = Fn("line_height", 1, "outside", set(), set())
    _, violations, _ = check(unlike, {})
    expect("a same-name function of other parameters fails", violations, [
        "gpui: `line_height()` (line 1) is not the `line_height(&_)` iced, egui offer(s); "
        "add it or except it with its reason"])
    _, violations, stale = check(unlike, {("gpui", "line_height"): {"kind": "unlike", "reason": "x"}})
    expect("an excepted same-name function passes", (violations, stale), ([], []))
    _, _, stale = check(unlike, {("gpui", "line_height"): {"kind": "absent", "reason": "x"}})
    expect("an absent exception where the sibling has the name is stale",
           any("gpui: `line_height` excepted as absent" in line and "kind `unlike`" in line
               for line in stale), True)
    _, _, stale = check(lacking, {("egui", "line_height"): {"kind": "unlike", "reason": "x"}})
    expect("an unlike exception where the sibling lacks the name is stale",
           any("kind `absent`" in line for line in stale), True)
    _, _, stale = check(clean, {("egui", "retired"): {"kind": "absent", "reason": "x"}})
    expect("an absent exception for a function no sibling offers any more is stale", stale,
           ["egui: `retired` excepted as absent, but no sibling offers it"])

    # the sibling rule holds every class: a function of each class that one
    # connector lacks fails, passes excepted, and its exception goes stale
    # once the connector has it again
    every_class = connectors(SELF_ICED + ESCAPING)
    undecided = {(c, "is_dark"): {"kind": "undecided", "reason": "x"} for c in every_class}
    expect("every class is in the fixture",
           sorted({f.cls for f in every_class["iced"].values()}), sorted(CLASSES))
    for name, cls in (("line_height", "one-field"), ("swatch", "multi"), ("padded", "inputs"),
                      ("font", "group"), ("to_weight", "outside"), ("is_dark", "undecided")):
        expect(f"the fixture's `{name}` is {cls}", every_class["iced"][name].cls, cls)
        lacking = dict(every_class)
        lacking["egui"] = {n: f for n, f in every_class["egui"].items() if n != name}
        _, violations, _ = check(lacking, undecided)
        expect(f"a {cls} function absent from a sibling fails",
               [v for v in violations if v.startswith(f"egui: no `{name}`")] != [], True)
        absent = undecided | {("egui", name): {"kind": "absent", "reason": "x"}}
        _, violations, stale = check(lacking, absent)
        expect(f"an excepted absent {cls} function passes", (violations, stale), ([], []))
        _, _, stale = check(every_class, absent)
        expect(f"an absent exception for a {cls} function the sibling has is stale",
               any(line.startswith(f"egui: `{name}` excepted as absent") for line in stale), True)

    # a sibling with the function under another signature: the odd one out,
    # and on a tie the later connector in CONNECTORS order, is `unlike`
    changed = SELF_ICED.replace("extra: f32)", "extra: f32, more: bool)")
    unlike_sig = dict(clean)
    unlike_sig["gpui"] = merge(scan(model, changed, "gpui"))
    _, violations, _ = check(unlike_sig, {})
    expect("a sibling with another signature fails", [v for v in violations if "padded" in v], [
        "gpui: `padded(&_, f32, bool)` (line 22) is not the `padded(&_, f32)` iced, egui "
        "offer(s); add it or except it with its reason"])
    _, violations, stale = check(unlike_sig, {("gpui", "padded"): {"kind": "unlike", "reason": "x"}})
    expect("an excepted signature passes", (violations, stale), ([], []))
    _, _, stale = check(unlike_sig, {("gpui", "padded"): {"kind": "absent", "reason": "x"}})
    expect("an absent exception where the sibling has another signature is stale",
           any("kind `unlike`" in line for line in stale), True)
    tie = dict(unlike_sig)
    tie["egui"] = {n: f for n, f in clean["egui"].items() if n != "padded"}
    _, violations, _ = check(tie, {})
    expect("on a tie the later connector is the unlike one",
           sorted(v.split(":")[0] for v in violations if "padded" in v), ["egui", "gpui"])
    expect("on a tie the earlier connector's signature is the reference",
           any(v.startswith("gpui: `padded(&_, f32, bool)`") for v in violations), True)
    _, _, stale = check(clean, {("gpui", "padded"): {"kind": "unlike", "reason": "x"}})
    expect("an unlike exception whose signature matches again is stale", stale,
           ["gpui: `padded` excepted as unlike, but the connector offers it as its siblings do"])

    # a signature keeps the core crate's types: a one-field function that
    # also takes the preferences is another function
    shared = {"ResolvedTheme", "AccessibilityPreferences"}
    scaled = SELF_ICED.replace(
        "pub fn line_height(resolved: &native_theme::next::ResolvedTheme) -> f32 {",
        "pub fn line_height(resolved: &ResolvedTheme, prefs: &AccessibilityPreferences) -> f32 {")
    one_field_sig = dict(clean)
    one_field_sig["gpui"] = merge(scan(model, scaled, "gpui"))
    expect("the `line_height` that takes the preferences is still one-field",
           one_field_sig["gpui"]["line_height"].cls, "one-field")
    _, violations, _ = check(one_field_sig, {}, shared)
    expect("a one-field function under another signature fails", violations, [
        "gpui: `line_height(&ResolvedTheme, &AccessibilityPreferences)` (line 2) is not the "
        "`line_height(&ResolvedTheme)` iced, egui offer(s); add it or except it with its reason"])
    unlike_lh = {("gpui", "line_height"): {"kind": "unlike", "reason": "x"}}
    _, violations, stale = check(one_field_sig, unlike_lh, shared)
    expect("an excepted one-field signature passes", (violations, stale), ([], []))
    _, _, stale = check(clean, unlike_lh, shared)
    expect("a one-field unlike exception whose signature matches again is stale", stale,
           ["gpui: `line_height` excepted as unlike, but the connector offers it as its siblings do"])

    # a signature keeps the core crate's types and std's, and reads a
    # toolkit's type, a path and a lifetime away
    f = Fn("f", 1, "outside", set(), set(),
           ptypes=["&'a iced_core::Color", "Option<&str>", "&mut egui::Ui",
                   "native_theme::theme::IconSet", "impl Into<ElementId> + 'static"])
    expect("signature", signature(f, {"IconSet"}),
           "(&_, Option<&str>, &mut _, IconSet, impl Into<_>)")
    # a lifetime-only generic is the bare type, as the same type without one
    expect("a lifetime-only generic", signature(Fn("g", 1, "outside", set(), set(),
           ptypes=["Native<'_>", "Native<'a>", "Native"]), set()), "(_, _, _)")
    # a toolkit's type named like a core one is the toolkit's: written with
    # its path, taken as a generic parameter, or imported from its crate
    themed = merge(scan(model, '''
use iced_core::Theme as IcedTheme;
use iced_core::{Color, Theme};
pub fn by_path(a: &native_theme::theme::Theme, b: &iced_core::Theme) -> u8 { 0 }
pub fn by_generic<'a, Theme: Clone>(a: Theme, b: Option<&'a str>) -> u8 { 0 }
pub fn by_import(a: Theme, b: IcedTheme, c: Color) -> u8 { 0 }
''', "t"))
    expect("a toolkit's `Theme` beside the core's",
           [signature(themed[n], {"Theme"}) for n in ("by_path", "by_generic", "by_import")],
           ["(&Theme, &_)", "(_, Option<&str>)", "(_, _, _)"])
    # a glob import from another crate may bring a `Theme` in, and a type the
    # file declares shadows the core's: both are the toolkit's
    for source, want, label in (
        ("use iced_core::*;\npub fn f(a: &Theme) -> u8 { 0 }",
         "(&_)", "a glob import from another crate"),
        ("use iced_core::{Color, *};\npub fn f(a: &Theme) -> u8 { 0 }",
         "(&_)", "a glob inside a group"),
        ("use iced_core::*;\nuse native_theme::theme::Theme;\npub fn f(a: &Theme) -> u8 { 0 }",
         "(&Theme)", "a glob beside an explicit core import"),
        ("type Theme = iced_core::Theme;\npub fn f(a: &Theme) -> u8 { 0 }",
         "(&_)", "a local type alias"),
        ("pub struct Theme;\npub fn f(a: &Theme) -> u8 { 0 }",
         "(&_)", "a local struct"),
        ("pub(crate) enum Theme { A }\npub fn f(a: &Theme) -> u8 { 0 }",
         "(&_)", "a local enum"),
    ):
        expect(label, signature(merge(scan(model, source, "t"))["f"], {"Theme"}), want)
    expect("a core `Theme` imported from native_theme stays the core's",
           signature(merge(scan(model, "use native_theme::theme::Theme;\n"
                                "pub fn f(a: &Theme) -> u8 { 0 }", "t"))["f"], {"Theme"}),
           "(&Theme)")
    expect("core_types", sorted(core_types(["pub struct A;\npub(crate) struct B;\n"
                                            "pub enum C {}\n// pub struct D;\npub trait E {}"])),
           ["A", "C", "E"])

    # an exception entry takes a list of connectors and of names; a kind the
    # script does not know, the retired `name` among them, is refused
    listed = load_exceptions('[[exception]]\nconnector = ["iced", "egui"]\n'
                             'name = ["a", "b"]\nkind = "absent"\nreason = "x"\n', "t")
    expect("a listed entry stands for every pair", sorted(listed),
           [("egui", "a"), ("egui", "b"), ("iced", "a"), ("iced", "b")])
    for planted, label in (
        ('connector = ["iced", "iced"]\nname = "a"\nkind = "absent"', "a pair listed twice"),
        ('connector = []\nname = "a"\nkind = "absent"', "an empty list"),
        ('connector = "iced"\nname = ["a", 1]\nkind = "absent"', "a list holding a non-string"),
        ('connector = "iced"\nname = "a"\nkind = "name"', "the retired kind `name`"),
    ):
        try:
            load_exceptions(f'[[exception]]\n{planted}\nreason = "x"\n', "t")
            failures.append(f"{label}: no error")
        except Failure:
            pass

    # public modules: one a sibling publishes too is compared by its path,
    # one no sibling publishes is listed, a `pub(crate)` one is not read
    modules = {
        "iced/src/lib.rs": "pub mod icons;\npub mod styles;\npub(crate) mod inner;\n" + SELF_ICED,
        "iced/src/icons.rs": "pub fn to_handle(data: &IconData) -> Handle { todo() }",
        "iced/src/styles.rs": "pub fn button(r: &ResolvedTheme) -> Style { r.layout.corner_radius }",
        "gpui/src/lib.rs": "pub mod icons;\n" + SELF_ICED,
        "gpui/src/icons/mod.rs": "pub fn to_handle(data: &IconData) -> Source { todo() }",
        "egui/src/lib.rs": SELF_ICED,
    }

    def read_modules(rel):
        if rel not in modules:
            raise Failure(f"cannot read {rel}")
        return modules[rel]

    libs = {c: f"{c}/src/lib.rs" for c in ("iced", "gpui", "egui")}
    gathered, unshared, _ = gather(model, read_modules, libs)
    expect("a shared module's function is compared by its path",
           [c for c in libs if "icons::to_handle" in gathered[c]], ["iced", "gpui"])
    expect("a module no sibling publishes is listed, not compared",
           ({c: sorted(m) for c, m in unshared.items()}, "styles::button" in gathered["iced"]),
           ({"iced": ["styles"]}, False))
    _, violations, _ = check(gathered, {})
    expect("a shared module's function absent from a sibling fails",
           any(v.startswith("egui: no `icons::to_handle`") for v in violations), True)

    # a public module's re-exports from its own modules, which lie in the
    # folder of its name beside a `name.rs` and beside a `mod.rs`
    modules["iced/src/icons.rs"] += "\nmod spin;\npub use spin::{spin_of as spin};\n"
    modules["iced/src/icons/spin.rs"] = "pub fn spin_of(r: &ResolvedTheme) -> f32 { r.layout.corner_radius }"
    modules["gpui/src/icons/mod.rs"] += "\nmod spin;\npub use spin::spin;\n"
    modules["gpui/src/icons/spin.rs"] = "pub fn spin(r: &ResolvedTheme) -> f32 { r.layout.corner_radius }"
    gathered, _, _ = gather(model, read_modules, libs)
    expect("a shared module's re-export is compared by the module's path",
           [c for c in libs if "icons::spin" in gathered[c]], ["iced", "gpui"])
    _, violations, _ = check(gathered, {})
    expect("a shared module's re-export absent from a sibling fails",
           any(v.startswith("egui: no `icons::spin`") for v in violations), True)

    # the crate root: lib.rs's own functions and those it re-exports
    tree = {
        "src/lib.rs": """
mod acc;
#[cfg(feature = "x")]
pub(crate) mod hidden;
pub use acc::{
    line_height, font_family as family_of,
};
pub use native_theme::Rgba;
pub use hidden::*;
pub fn to_weight(css: u16) -> Weight { Weight::from(css) }
""",
        "src/acc.rs": SELF_ICED,
        "src/hidden/mod.rs": "pub fn swatch_of(r: &ResolvedTheme) -> f32 { r.layout.corner_radius }",
    }

    def read_tree(rel):
        if rel not in tree:
            raise Failure(f"cannot read {rel}")
        return tree[rel]

    root = sorted(f.name for f in crate_root_fns(model, "src/lib.rs", read_tree))
    expect("the crate root follows its re-exports", root,
           ["family_of", "line_height", "swatch_of", "to_weight"])
    for planted, label in (
        ("pub use acc::{line_height, sub::{font}};", "a nested re-export"),
        ("mod gone;\npub use gone::font;", "a re-exported module without a source"),
    ):
        tree["src/lib.rs"] += planted
        try:
            crate_root_fns(model, "src/lib.rs", read_tree)
            failures.append(f"{label}: no error")
        except Failure:
            pass
        tree["src/lib.rs"] = tree["src/lib.rs"].removesuffix(planted)

    # undecided: the theme passed on whole; at the crate root it needs an
    # exception, in a public module it is compared like any other
    escaping = connectors(SELF_ICED + ESCAPING)
    expect("an escaping function is undecided", escaping["iced"]["is_dark"].cls, "undecided")
    _, violations, _ = check(escaping, {})
    expect("an undecided crate-root function without an exception fails",
           sum("`is_dark`" in v for v in violations), 3)
    in_module = merge(scan(model, SELF_ICED + ESCAPING, "styles", "styles"))
    _, violations, stale = check({c: in_module for c in ("iced", "gpui", "egui")}, {})
    expect("an undecided function of a public module needs no exception", (violations, stale),
           ([], []))

    # stale exceptions: the function is gone, or it is decided now
    _, _, stale = check(clean, {("iced", "gone"): {"kind": "undecided", "reason": "x"}})
    expect("an exception naming no function is stale", stale,
           ["iced: `gone` excepted (undecided), but no such function exists"])
    _, _, stale = check(clean, {("iced", "line_height"): {"kind": "undecided", "reason": "x"}})
    expect("an undecided exception of a decided function is stale", stale,
           ["iced: `line_height` excepted (undecided), but it is `one-field` and needs no "
            "exception"])

    # a read the model lacks is an input error, not a silent miss: at the
    # crate root as in a module
    try:
        scan(model, "pub fn x(r: &ResolvedTheme) -> f32 { r.layout.no_such_leaf }", "t")
        failures.append("an unknown field at the crate root: no error")
    except Failure:
        pass

    # fail closed: model sources without the root type, a connector the scan
    # finds nothing in
    try:
        parse_next_model([SELF_MODEL.replace("pub struct ResolvedTheme", "pub struct Elsewhere")])
        failures.append("model sources without a ResolvedTheme: no error")
    except Failure:
        pass
    try:
        empty = dict(clean)
        empty["egui"] = {n: f for n, f in clean["egui"].items() if f.cls != "one-field"}
        check(empty, {})
        failures.append("a connector with no one-field function: no error")
    except Failure:
        pass

    # the 0.8.0 model: a mapping file's reads are its fields and getters
    expect("next model: a crate-private field is not read, its getter is",
           (sorted(model["ScrollbarWidget"]["fields"]), model["ScrollbarWidget"]["methods"]),
           (["min_thumb_length"], {"track": "PartStyle"}))
    next_fns = merge(scan(model, SELF_NEXT, "mapping", "styles"))
    expect("mapping: classes and paths",
           {n: (f.cls, sorted(f.leaves | f.groups)) for n, f in next_fns.items()}, {
               "styles::name": ("one-field", ["name"]),
               "styles::groove": ("one-field", ["scrollbar.track().min_size"]),
               "styles::track": ("group", ["scrollbar.track()"]),
               "styles::corners": ("multi", ["is_dark()", "layout.corner_radius"]),
               "styles::to_theme": ("undecided", []),
           })
    expect("next: every function outside test code is read",
           next_reads(model, SELF_NEXT, "next"), 6)
    for planted, replacement, label in (
        ("r.name.to_string()", "r.defaults.line_height", "a field the model lacks"),
        ("s.track(", "s.groove(", "a getter the model lacks"),
        ("r.scrollbar.track(WidgetState::NONE)", "r.scrollbar.track.base",
         "a crate-private field"),
        ("r.is_dark()", "r.scrollbar.rules()", "a crate-private method"),
        ("part.fill", "part.stroke", "a field of a part a parameter names"),
    ):
        source = SELF_NEXT.replace(planted, replacement, 1)
        if source == SELF_NEXT:
            failures.append(f"next: {label}: the fixture has no `{planted}`")
            continue
        try:
            next_reads(model, source, "next")
            failures.append(f"next: {label}: no error")
        except Failure:
            pass

    # the mapping module tree is read, its test modules left out, whether or
    # not the crate re-exports it; a function its glob re-export puts at the
    # crate root is held in every connector, one without a mapping too
    next_tree = {
        "iced/src/lib.rs": SELF_ICED,
        "gpui/src/lib.rs": "mod mapping;\n" + SELF_ICED,
        "gpui/src/mapping.rs": "mod inner;\n#[cfg(test)]\nmod parity;\n" + SELF_NEXT,
        "gpui/src/mapping/inner.rs": "fn f(r: &ResolvedTheme) -> f32 { r.layout.corner_radius }",
        "gpui/src/mapping/parity.rs": "fn f(r: &ResolvedTheme) -> f32 { r.defaults.line_height }",
        "egui/src/lib.rs": SELF_ICED,
    }

    def read_next_tree(rel):
        if rel not in next_tree:
            raise Failure(f"cannot read {rel}")
        return next_tree[rel]

    gathered, unshared, reads = gather(model, read_next_tree, libs)
    _, violations, _ = check(gathered, {})
    expect("a mapping not re-exported is not compared, its files are read",
           (unshared, reads, violations), ({}, {"gpui": (2, 7)}, []))
    next_tree["gpui/src/lib.rs"] = "mod mapping;\npub use mapping::*;\n" + SELF_ICED
    next_tree["egui/src/lib.rs"] = "mod mapping;\npub use mapping::*;\n" + SELF_ICED
    next_tree["egui/src/mapping.rs"] = SELF_NEXT.replace("pub fn corners", "fn corners")
    next_tree["iced/src/lib.rs"] = "mod mapping;\npub use mapping::*;\n" + SELF_ICED
    next_tree["iced/src/mapping.rs"] = ""
    gathered, unshared, _ = gather(model, read_next_tree, libs)
    _, violations, _ = check(gathered, {})
    named = {c: sorted(v.split("`")[1] for v in violations if v.startswith(c))
             for c in ("iced", "gpui", "egui")}
    expect("a re-exported mapping function a sibling lacks fails, in a connector whose "
           "mapping is empty too; an undecided one at the root needs an exception",
           named, {"iced": ["corners", "name", "to_theme", "track"], "gpui": ["to_theme"],
                   "egui": ["corners", "to_theme"]})
    next_tree["gpui/src/mapping/inner.rs"] = "fn f(r: &ResolvedTheme) -> f32 { r.layout.radius }"
    try:
        gather(model, read_next_tree, libs)
        failures.append("a bad read in a private module under mapping/: no error")
    except Failure:
        pass

    for line in failures:
        print("  FAIL " + line)
    if failures:
        print(f"self-test: {len(failures)} failure(s)")
        return 1
    print("self-test: every scenario passes")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=PROJECT_ROOT,
                        help="repository root to read instead of this one "
                        "(a scratch copy, to try a change)")
    parser.add_argument("--exceptions", default=None,
                        help="exception file to read instead of "
                        "<root>/scripts/connector_parity_exceptions.toml")
    parser.add_argument("--self-test", action="store_true",
                        help="run the built-in scenarios instead of the check")
    parser.add_argument("-v", "--verbose", action="store_true",
                        help="list every function with its class and leaves")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    exceptions = args.exceptions or os.path.join(
        args.root, os.path.relpath(EXCEPTIONS, PROJECT_ROOT)
    )
    return run(args.root, exceptions, args.verbose)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Failure as error:
        print(f"check_connector_parity: {error}", file=sys.stderr)
        sys.exit(2)
