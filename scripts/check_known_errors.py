#!/usr/bin/env python3
"""The release check for known errors (docs/archive/todo_v0.8.3_kde-spec.md §5, items 3 to 5).

No release while an error it knows of is open. Run from the repository root:

    python3 -I scripts/check_known_errors.py                  # Cargo.toml's version
    python3 -I scripts/check_known_errors.py --version 0.8.3  # while the work goes on
    python3 -I scripts/check_known_errors.py --form           # the form, and the numbers
    python3 -I scripts/check_known_errors.py --self-test      # its own cases, no network

Exit 0 when nothing fails, 1 when something does (each is printed), 2 on an
input it cannot read (a file that is missing or not UTF-8, a fact table it
cannot read, a release tag it cannot find).

Inputs
------
- `docs/todo.md`, its open entries (`- [ ]` at the start of a line);
- `docs/archive/todo_closed.md`, the closed ones (`- [x]`);
- `docs/value-findings.toml`, the final values; a missing file holds no entry
  (the output says so);
- `docs/showcase-exceptions.toml`;
- the fact files, in `docs/todo_vX.Y.Z_correct-values-facts/` or, after a
  release, in `docs/archive/` (one such folder): kde.md, kde-more.md,
  gnome.md, gnome-black-box.md, windows.md, macos.md, ios.md, material.md
  (the value rows), and backlog.md, limits.md, exceptions.md (the sorted
  rows);
- the builders of the presets a release corrects
  (`native-theme/src/presets/*.rs`) and `CHANGELOG.md`;
- `git`: the last release's `docs/todo.md` and `docs/archive/todo_closed.md`,
  read at its tag, the newest `vX.Y.Z` tag below the version checked (a
  shallow clone fetches it first: `git fetch --depth=1 origin tag vX.Y.Z`).

The classes
-----------
Every open entry of `docs/todo.md` starts with its class: `[error X.Y.Z]` and
`[measure X.Y.Z]` (an error, or what a measurement or a source must settle
first, of release X.Y.Z), `[toolkit]` (the toolkit's doing, after a trial
that is written down), `[unknown]` (what no run could give) or `[wish]`. An
entry made from a row of the sorted fact files names it after its class:
`(backlog 604)`, `(limits L59)`, `(exceptions 182)` (the row's first column:
for limits.md its id, the row's line in the file at `04b7a6339`, the commit
that added the specification), and a row of limits.md without an id by its
name (see "Rows"), `(limits, design run 4: Lines of a paragraph)`, `(limits,
2026-12-22: An outer shadow)`: the name ends at the `)` that closes the `(`,
so it may hold parentheses that pair, and a line break in it reads as one
space. A closed entry keeps the tags it had, so in
`docs/archive/todo_closed.md` the row is read after any leading tags
(`[1.0] (backlog 255)`).

Rows
----
A value row is named by its file's word and its key: `KDE D17` (kde.md, and
kde-more.md's K and S rows), `GNOME 1.1` (gnome.md, and gnome-black-box.md's
GN rows: `GNOME GN-49`), `Windows D11`, `macOS 18`, `iOS 26`, `Material 10`.
A value row needs an entry in `docs/value-findings.toml` or a `[[not_taken]]`
when its verdict says WRONG, UNSTATED, CHOICE or NO SOURCE.
A file's rows are of the presets and the release FILES (below) names, from
the rationale's §1.3: "the values' rows follow their file (kde.md 0.8.3;
gnome.md, windows.md and macos.md 0.8.4; ios.md and material.md 0.8.5)";
kde-more.md is KDE's (the specification's §1); gnome-black-box.md's rows are
the measured GNOME rows the adwaita preset cites, whose values shipped in
0.8.3, so 0.8.3's. A section whose `##` heading ends in `(release X.Y.Z)`
gives its rows that release in place of the file's (rows added for a later
one: `## J. Rows of a later run (release 0.8.4)`).

`docs/value-findings.toml` holds `[[entry]]` tables, one per final value:
`row`, `release`, `preset`, `scheme` (`light` or `dark`), `at`, `value` and
`source`, each in every entry, as the comparing test
(`native-theme/src/value_findings.rs`) reads none of the list where one lacks
one; `context` where it is not the usual one, and `test` where another test
holds the entry, `<file under native-theme/>::<fn>` (that the file holds the
function is the comparing test's to check). `[[not_taken]]` tables hold `row`
and `reason`. A `row`
names a row of the fact files (a value row, or `backlog N`, `limits LN`,
`exceptions N`, or a row of limits.md without an id, below). Every key is
text that is not empty, except:

- `value`, as the list's header defines it and the comparing test reads it: text that is not empty, a
  number, `true` or `false`, or a table or an array that is not empty (a
  shadow list as tables of ShadowLayer's fields, a transition as `{
  duration_ms, delay_ms, timing }`). Inside a table or an array the same
  kinds, empty ones too; a TOML date or time nowhere.
- `context`, a table that is not empty, of the `ThemeContext` fields that
  differ from the scheme's default and `reader_fixture` (the test's
  `resolve`): `contrast` (`normal`, `increased`, `high`), `motion` (`full`,
  `reduced`, `none`), `direction` and `decoration_direction` (`ltr`, `rtl`),
  `text_scale` and `display_scale` (numbers), `reduced_transparency`,
  `backdrop_blur`, `bold_text`, `button_shapes`, `differentiate_without_color` and
  `window_active` (`true`, `false`), as the serde form of
  native-theme/src/query.rs's `ThemeContext` reads them, which denies other
  names; `reader_fixture` the name, without `.ini`, of one of the KDE reader's
  fixtures (native-theme/src/reader/cases.rs, `KDE_FIXTURES`), in an entry of
  `kde-breeze`, the preset that reader reads. Not `scheme`: the entry's own
  `scheme` states it.

A row of limits.md without an id stands in a table with no id column under a
`##` heading that ends in a parenthesis with its date, `(…, YYYY-MM-DD)` or
`(YYYY-MM-DD)`. Under a heading that names its design run, `(design run N,
<date>)`, it is named `limits, design run N: <text>`, N that heading's
number; under any other such heading `limits, YYYY-MM-DD: <text>`, the
heading's date, which groups the rows of every heading of that date that
names no design run. <text> is the start of the row's `limit` cell as
written (backticks included), the whole cell or ending before a character
that is no letter or digit, and is the start of no other `limit` cell of its
group (the design run's, or the date's). Every such row has one name: a
table with no id column under a heading of neither form, or two rows of one
name, is an input the check cannot read.

A release cell `closed when …` (the condition of a row whose entry is
`[toolkit]`) holds no release, as `-` does.

What fails
----------
`--form` (and every run): an open entry without a class; a class or a row a
form above does not hold; a `docs/value-findings.toml` that is not TOML, a
table or a key not named above, a key missing, a row no fact file has.

The release check, for the version V (Cargo.toml's `[workspace.package]
version`, or `--version`), also fails where:

- an `[error]` or a `[measure]` of V or an earlier release is open;
- a value row of a preset of V or an earlier release needs an entry and has
  neither an `[[entry]]` nor a `[[not_taken]]`;
- an entry of `docs/todo.md` at the last release is gone from it and has no
  line in `docs/archive/todo_closed.md` (an entry is known by its first
  twelve words after its class and its row; one whose words changed counts
  as the same where its text is three quarters the same);
- a row of the sorted fact files of class E, M, U or V (the classes the
  sorting gave an entry) has no open entry and no closed line that names it,
  whatever its release, so an entry added since the last release cannot go
  either; a row of limits.md without an id counts as well, named as "Rows"
  says. Not counted: a row of limits.md whose `already in` names another
  row (its entry is that row's), and a V row of exceptions.md (it names the
  value row of a fact file that ends it, which the list above holds);
- the CHANGELOG entry `## [V]` of a release that corrects presets does not
  state, as "N values … no platform source", the number of values its
  presets' builders cite as `no platform source` (each key of such a
  citation, scripts/check_preset_citations.py's reading).

It prints, to be shown with the request to release: every entry that since
the last release became `[toolkit]`, `[unknown]` or `[wish]` (also one
whose words changed, known as above); every entry
closed since then as *no longer true* (its closing text says so); every
entry whose release is later than it was at the last release or than the
first sorting gave its row (the earliest release of its row); and how many
open entries' exceptions still stand in `docs/showcase-exceptions.toml`,
with each closed one whose exception stands.
"""

from __future__ import annotations

import contextlib
import difflib
import importlib.util
import io
import re
import subprocess
import sys
import tomllib
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path

TODO = "docs/todo.md"
CLOSED = "docs/archive/todo_closed.md"
FINDINGS = "docs/value-findings.toml"
EXCEPTIONS = "docs/showcase-exceptions.toml"
CHANGELOG = "CHANGELOG.md"
CARGO = "Cargo.toml"
BUILDERS = "native-theme/src/presets"
FACT_DIR = re.compile(r"^docs/(?:archive/)?todo_v\d+\.\d+\.\d+_correct-values-facts$")

# The value files: the word that names their rows, the release that corrects
# their presets, and those presets (rationale §1.3; kde-more.md: spec §1;
# gnome-black-box.md: the adwaita values its rows give shipped in 0.8.3). A
# section's own release beats the file's (section_release).
FILES: dict[str, tuple[str, str, tuple[str, ...]]] = {
    "kde.md": ("KDE", "0.8.3", ("kde-breeze",)),
    "kde-more.md": ("KDE", "0.8.3", ("kde-breeze",)),
    "gnome.md": ("GNOME", "0.8.4", ("adwaita",)),
    "gnome-black-box.md": ("GNOME", "0.8.3", ("adwaita",)),
    "windows.md": ("Windows", "0.8.4", ("windows-11",)),
    "macos.md": ("macOS", "0.8.4", ("macos-monterey", "macos-tahoe", "macos-golden-gate")),
    "ios.md": ("iOS", "0.8.5", ("ios-13",)),
    "material.md": ("Material", "0.8.5", ("material-3",)),
}
SORTED = ("backlog.md", "limits.md", "exceptions.md")
# The builder file of each preset (native-theme/src/presets/).
BUILDER_OF = {
    "kde-breeze": "kde.rs",
    "adwaita": "adwaita.rs",
    "windows-11": "windows.rs",
    "macos-monterey": "macos.rs",
    "macos-tahoe": "macos.rs",
    "macos-golden-gate": "macos.rs",
    "ios-13": "ios.rs",
    "material-3": "material.rs",
}

VERSION = re.compile(r"^\d+\.\d+\.\d+$")
NEEDS = re.compile(r"\b(?:WRONG|UNSTATED|CHOICE|NO SOURCE)\b")
OPEN = re.compile(r"^- \[ \] ?(.*)$")
DONE = re.compile(r"^- \[x\] ?(.*)$")
CLASS = re.compile(r"^\[(?:(?P<kind>error|measure) (?P<release>\d+\.\d+\.\d+)|(?P<plain>toolkit|unknown|wish))\]")
MARKER = re.compile(r"^\((?P<row>backlog \d+|limits L\d+|exceptions \d+)\)")
LEADING_TAGS = re.compile(r"^(?:\[[^\]\n]*\]\s*)*")
ENTRY_END = re.compile(r"^(?:- |#|---)")
HEADING = re.compile(r"^(#{2,6})\s+(.*)$")
CELL_SPLIT = re.compile(r"(?<!\\)\|")
KEY_WORDS = 12
SAME_TEXT = 0.75
# "N values … no platform source" in one sentence: the number nearest the
# words (no other "N values" between them); a dot ends the sentence only
# before a space, so a version's dots do not.
STATED_COUNT = re.compile(r"\b(\d+) values?\b(?:(?!\b\d+ values?\b|\.\s)[^\n])*?no platform source")
LIMIT_ID = re.compile(r"^L\d+$")
# The heading over limits.md's rows without an id, and their names (see "Rows").
DESIGN_RUN = re.compile(r"\(design run (\d+),")
HEADING_DATE = re.compile(r"\((?:[^()]*, )?(\d{4}-\d{2}-\d{2})\)\s*$")
BY_TEXT = re.compile(r"^limits, (?:design run \d+|\d{4}-\d{2}-\d{2}): \S")
SECTION_RELEASE = re.compile(r"\(release ([^()]*)\)\s*$")
CLOSED_WHEN = re.compile(r"^closed when\b")
# The classes of the sorted rows that the sorting gave an entry.
SORTED_CLASSES = ("E", "M", "U", "V")


class InputError(Exception):
    """An input the check cannot read."""


def version_tuple(text: str) -> tuple[int, int, int]:
    a, b, c = (int(x) for x in text.split("."))
    return (a, b, c)


def clean(cell: str) -> str:
    return cell.replace("`", "").replace("*", "").strip()


# ── The fact files ─────────────────────────────────────────────────────────


@dataclass
class Row:
    name: str
    file: str
    cls: str | None = None
    releases: tuple[str, ...] = ()
    needs: bool = False
    release: str | None = None  # a value row's: the release of its section or file
    preset: tuple[str, ...] = ()
    section: str = ""
    first_key: str = ""
    # A sorted row whose entry is another row's (see "What fails").
    elsewhere: bool = False
    # A row of limits.md without an id, named by its text (see "Rows").
    by_text: bool = False

    def earliest(self) -> str | None:
        return min(self.releases, key=version_tuple) if self.releases else None


def tables(text: str):
    """Each table row of a Markdown text: its header's cells, its own, its
    line (from 1) and the `##` heading above it."""
    header: list[str] | None = None
    section = ""
    for number, line in enumerate(text.splitlines(), start=1):
        m = HEADING.match(line)
        if m and len(m.group(1)) == 2:
            section = m.group(2).strip()
        if not line.startswith("|"):
            header = None
            continue
        cells = [c.strip() for c in CELL_SPLIT.split(line.strip())[1:-1]]
        if header is None:
            header = cells
            continue
        if all(set(c) <= set("-: ") for c in cells):
            continue
        yield header, cells, number, section


def parse_releases(cell: str, where: str) -> tuple[str, ...]:
    cell = clean(cell)
    if cell in ("-", "") or CLOSED_WHEN.match(cell):
        return ()
    out = []
    for part in cell.split("+"):
        part = part.strip().rstrip("?")
        if not VERSION.match(part):
            raise InputError(f"{where}: release `{cell}` is not X.Y.Z joined by +")
        out.append(part)
    return tuple(out)


def section_release(section: str, default: str, where: str) -> str:
    """The release of a value row: its section's, else its file's."""
    m = SECTION_RELEASE.search(section)
    if m is None:
        return default
    if not VERSION.match(m.group(1)):
        raise InputError(f"{where}: the release in `## {section}` is not X.Y.Z")
    return m.group(1)


def parse_facts(files: dict[str, str]) -> dict[str, Row]:
    """The rows of the fact files, by name; `files` maps a file name to its
    text."""
    rows: dict[str, Row] = {}

    def add(row: Row, where: str) -> None:
        if row.name in rows:
            raise InputError(f"{where}: row `{row.name}` twice")
        rows[row.name] = row

    for name, (word, release, presets) in FILES.items():
        if name not in files:
            raise InputError(f"fact file {name} missing")
        table: list[str] | None = None
        above = False
        for header, cells, number, section in tables(files[name]):
            if header[0] != "#" or "verdict" not in header:
                continue
            if header is not table:
                table, above = header, False
            where = f"{name}:{number}"
            if len(cells) != len(header):
                raise InputError(f"{where}: {len(cells)} cells under a header of {len(header)}")
            key = clean(cells[0])
            verdict = clean(cells[header.index("verdict")])
            if not key:
                # A row with an empty id continues the row above it in the same
                # table (a later measurement of the same fact); its verdict is
                # the row's, so it states none of its own.
                if not above:
                    raise InputError(f"{where}: a row with no id and no row above it in its table")
                if verdict:
                    raise InputError(f"{where}: a row with no id states a verdict; give it its own id")
                continue
            above = True
            add(
                Row(
                    f"{word} {key}", name, needs=bool(NEEDS.search(verdict)),
                    release=section_release(section, release, where), preset=presets,
                ),
                where,
            )
    for name in SORTED:
        if name not in files:
            raise InputError(f"fact file {name} missing")
        for header, cells, number, section in tables(files[name]):
            where = f"{name}:{number}"
            by_text = False
            if name == "backlog.md" and header[:2] == ["line", "entry"]:
                row_name = f"backlog {clean(cells[0])}"
            elif name == "limits.md" and header[:2] == ["id", "file, heading"]:
                if not LIMIT_ID.match(clean(cells[0])):
                    raise InputError(f"{where}: id `{clean(cells[0])}` is not L and a number")
                row_name = f"limits {clean(cells[0])}"
            elif name == "limits.md" and header[:2] == ["file, heading", "limit"]:
                # A short row fails the cell count below.
                limit = cells[1].strip() if len(cells) > 1 else ""
                if run := DESIGN_RUN.search(section):
                    row_name = f"limits, design run {run.group(1)}: {limit}"
                elif date := HEADING_DATE.search(section):
                    row_name = f"limits, {date.group(1)}: {limit}"
                else:
                    raise InputError(f"{where}: a row without an id under `## {section}`, which names no design run or date")
                by_text = True
            elif name == "exceptions.md" and header[0] == "line" and header[1] in ("widget", "keys (first, count)"):
                row_name = f"exceptions {clean(cells[0])}"
            else:
                continue
            if len(cells) != len(header) or "class" not in header or "release" not in header:
                raise InputError(f"{where}: a row of {len(cells)} cells, or no class or release column")
            if name == "limits.md" and "already in" not in header:
                raise InputError(f"{where}: no `already in` column")
            cls = clean(cells[header.index("class")])
            releases = parse_releases(cells[header.index("release")], where) if cls in SORTED_CLASSES else ()
            first = ""
            if header[1] == "keys (first, count)":
                m = re.match(r"`([^`]+)`", cells[1])
                first = m.group(1) if m else ""
            elif header[1] == "widget":
                first = clean(cells[1])
            if name == "limits.md":
                elsewhere = clean(cells[header.index("already in")]) not in ("NEW", "-", "")
            else:
                elsewhere = name == "exceptions.md" and cls == "V"
            add(
                Row(
                    row_name, name, cls=cls, releases=releases, section=section, first_key=first,
                    elsewhere=elsewhere, by_text=by_text,
                ),
                where,
            )
    return rows


def row_named(name: str, rows: dict[str, Row]) -> tuple[str | None, str | None]:
    """The row `name` names in the findings' `row` key, and else why none:
    a row's name, or for limits.md's rows without an id the start of one's
    (see "Rows")."""
    if name in rows:
        return name, None
    if not BY_TEXT.match(name):
        return None, f"row `{name}` is no row of the fact files"
    found = [
        r.name for r in rows.values()
        if r.by_text and r.name.startswith(name) and (len(r.name) == len(name) or not r.name[len(name)].isalnum())
    ]
    if len(found) != 1:
        return None, f"row `{name}` is the start of {len(found)} rows of limits.md, not of one"
    return found[0], None


# ── docs/todo.md and the archive ──────────────────────────────────────────


@dataclass
class Entry:
    line: int
    heading: str
    text: str  # the whole block, its lines joined by newlines
    cls: str | None = None  # error, measure, toolkit, unknown, wish
    release: str | None = None
    marker: str | None = None
    key: str = ""
    body: str = ""


def entry_blocks(text: str, start: re.Pattern):
    """Each entry whose first line `start` matches: its line, its heading and
    its block, up to the next entry, heading or rule."""
    lines = text.splitlines()
    heading = ""
    i = 0
    while i < len(lines):
        m = HEADING.match(lines[i])
        if m:
            heading = m.group(2).strip()
        if start.match(lines[i]):
            j = i + 1
            while j < len(lines) and not ENTRY_END.match(lines[j]):
                j += 1
            block = lines[i:j]
            while block and not block[-1].strip():
                block.pop()
            yield i + 1, heading, "\n".join(block)
            i = j
            continue
        i += 1


def leading_marker(text: str) -> tuple[str | None, int]:
    """The row `text` names at its start, `(backlog 604)` or a limits row's
    name (see "The classes"), and where the text after it and its spaces
    starts; `(None, 0)` where it names none. A `(limits, ` that no `)`
    closes gives the rest of the text, which names no row."""
    m = MARKER.match(text)
    if m:
        end = m.end()
    elif text.startswith("(limits, "):
        depth = 0
        end = 0
        for i, ch in enumerate(text):
            depth += {"(": 1, ")": -1}.get(ch, 0)
            if depth == 0:
                end = i + 1
                break
        if not end:
            # No `)` closes it: what follows is no name of a row (a form error).
            return " ".join(text[1:].split()), 0
    else:
        return None, 0
    row = " ".join(text[1 : end - 1].split())
    if not (MARKER.match(text) or BY_TEXT.match(row)):
        return None, 0
    while end < len(text) and text[end].isspace():
        end += 1
    return row, end


def body_of(after_box: str) -> str:
    rest = LEADING_TAGS.sub("", after_box)
    rest = rest[leading_marker(rest)[1] :]
    return " ".join(rest.split())


def key_of(body: str) -> str:
    return " ".join(body.split()[:KEY_WORDS])


def parse_entries(text: str, start: re.Pattern = OPEN) -> list[Entry]:
    out = []
    for line, heading, block in entry_blocks(text, start):
        m = start.match(block.split("\n", 1)[0])
        after = (m.group(1) if m else "") + ("\n" + block.split("\n", 1)[1] if "\n" in block else "")
        entry = Entry(line, heading, block)
        c = CLASS.match(after)
        if c:
            entry.cls = c.group("kind") or c.group("plain")
            entry.release = c.group("release")
        entry.marker = leading_marker(LEADING_TAGS.sub("", after, count=1))[0]
        entry.body = body_of(after)
        entry.key = key_of(entry.body)
        out.append(entry)
    return out


def form_errors_todo(entries: list[Entry], rows: dict[str, Row]) -> list[str]:
    errors = []
    for e in entries:
        first = e.text.split("\n", 1)[0]
        if e.cls is None:
            errors.append(f"{TODO}:{e.line}: an open entry without a class: {first[:100]}")
        if e.marker is not None and e.marker not in rows:
            why = row_named(e.marker, rows)[1] if BY_TEXT.match(e.marker) else None
            errors.append(f"{TODO}:{e.line}: ({e.marker}) names no row of the fact files" + (f": {why}" if why else ""))
    return errors


def resolve_markers(entries: list[Entry], rows: dict[str, Row]) -> list[Entry]:
    """`entries`, each naming a limits row without an id by the start of its
    name given that row's whole name, where the start is of one row (see
    "Rows"); a start of none or of several is kept, and is a form error."""
    for e in entries:
        if e.marker is not None and e.marker not in rows:
            found, _ = row_named(e.marker, rows)
            if found:
                e.marker = found
    return entries


# ── docs/value-findings.toml ──────────────────────────────────────────────

FINDING_KEYS = {"row", "release", "preset", "scheme", "at", "context", "value", "source", "test"}
# The fields `Entry` of native-theme/src/value_findings.rs reads without a
# default, whatever holds the entry.
NEEDED_KEYS = ("row", "release", "preset", "scheme", "at", "value", "source")
SCHEMES = ("light", "dark")
# A `test`: a file under native-theme/ and its function (the test's `held_by`).
TEST_NAME = re.compile(r"^(?!/)(?:(?!\.\.?/)[^/:]+/)*[^/:]+::[A-Za-z0-9_]+$")
# A `context`'s keys and their values, None for a number: ThemeContext's
# fields (native-theme/src/query.rs; serde denies other names) but `scheme`,
# and the test's `reader_fixture` (native-theme/src/reader/cases.rs,
# KDE_FIXTURES).
TRUTH = (True, False)
CONTEXT_VALUES: dict[str, tuple[object, ...] | None] = {
    "contrast": ("normal", "increased", "high"),
    "motion": ("full", "reduced", "none"),
    "reduced_transparency": TRUTH,
    "backdrop_blur": TRUTH,
    "bold_text": TRUTH,
    "button_shapes": TRUTH,
    "differentiate_without_color": TRUTH,
    "window_active": TRUTH,
    "text_scale": None,
    "direction": ("ltr", "rtl"),
    "display_scale": None,
    "decoration_direction": ("ltr", "rtl"),
    "reader_fixture": (
        "breeze-dark", "breeze-light", "custom-accent", "font-rendering", "high-dpi", "malformed-values",
        "minimal", "missing-groups",
    ),
}
# The preset the KDE reader's fixtures read.
FIXTURE_PRESET = "kde-breeze"


def scalar(v: object) -> bool:
    """Text that is not empty, a number, `true` or `false`."""
    return isinstance(v, (int, float)) or (isinstance(v, str) and v.strip() != "")


def plain(v: object) -> bool:
    """A value inside a `value`'s table or array: text, a number, `true` or
    `false`, a table or an array of such, empty ones too; no date or time."""
    if isinstance(v, dict):
        return all(plain(x) for x in v.values())
    if isinstance(v, list):
        return all(plain(x) for x in v)
    return isinstance(v, (str, int, float))


def value_ok(v: object) -> bool:
    """A `value` (see "Rows")."""
    if isinstance(v, (dict, list)):
        return bool(v) and plain(v)
    return scalar(v)


def context_errors(v: object) -> list[str]:
    """What is wrong with a `context` (see "Rows")."""
    if not isinstance(v, dict) or not v:
        return ["`context` is not a table that is not empty"]
    out = []
    for k, x in v.items():
        if k not in CONTEXT_VALUES:
            out.append(f"`context` has the unknown key `{k}`")
            continue
        known = CONTEXT_VALUES[k]
        if known is None:
            if isinstance(x, bool) or not isinstance(x, (int, float)):
                out.append(f"`context.{k}` is not a number")
        # By type too: 1 equals true.
        elif not any(type(x) is type(one) and x == one for one in known):
            out.append(f"`context.{k}` is none of {', '.join(str(one).lower() for one in known)}")
    return out


@dataclass
class Findings:
    exists: bool
    rows: set[str] = field(default_factory=set)
    not_taken: set[str] = field(default_factory=set)
    findings: int = 0
    by_test: int = 0
    errors: list[str] = field(default_factory=list)


def parse_findings(text: str | None, rows: dict[str, Row]) -> Findings:
    out = Findings(exists=text is not None)
    if text is None:
        return out
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as err:
        out.errors.append(f"{FINDINGS}: not TOML: {err}")
        return out
    presets = set(BUILDER_OF)
    for key in data:
        if key not in ("entry", "not_taken"):
            out.errors.append(f"{FINDINGS}: `{key}` is neither [[entry]] nor [[not_taken]]")
    for i, f in enumerate(data.get("entry", []) if isinstance(data.get("entry", []), list) else [None], 1):
        where = f"{FINDINGS}: [[entry]] {i}"
        if not isinstance(f, dict):
            out.errors.append(f"{where}: not a table")
            continue
        for k in f:
            if k not in FINDING_KEYS:
                out.errors.append(f"{where}: unknown key `{k}`")
        for k in NEEDED_KEYS:
            if k not in f:
                out.errors.append(f"{where}: `{k}` missing")
        for k, v in f.items():
            if k == "context":
                out.errors.extend(f"{where}: {e}" for e in context_errors(v))
                continue
            if k == "value":
                ok = value_ok(v)
            else:
                ok = isinstance(v, str) and v.strip() != ""
            if not ok:
                out.errors.append(f"{where}: `{k}` is not a value of its kind")
        if isinstance(f.get("release"), str) and not VERSION.match(f["release"]):
            out.errors.append(f"{where}: release `{f['release']}` is not X.Y.Z")
        if isinstance(f.get("preset"), str) and f["preset"] not in presets:
            out.errors.append(f"{where}: preset `{f['preset']}` is none of {', '.join(sorted(presets))}")
        if isinstance(f.get("scheme"), str) and f["scheme"] not in SCHEMES:
            out.errors.append(f"{where}: scheme `{f['scheme']}` is none of {', '.join(SCHEMES)}")
        if isinstance(f.get("test"), str) and not TEST_NAME.match(f["test"]):
            out.errors.append(f"{where}: test `{f['test']}` is not <file under native-theme/>::<fn>")
        context = f.get("context")
        if isinstance(context, dict) and "reader_fixture" in context and f.get("preset") != FIXTURE_PRESET:
            out.errors.append(f"{where}: a reader fixture reads {FIXTURE_PRESET}, not `{f.get('preset')}`")
        row = f.get("row")
        if isinstance(row, str):
            found, why = row_named(row, rows)
            if why:
                out.errors.append(f"{where}: {why}")
            out.rows.add(found or row)
        out.findings += 1
        if "test" in f:
            out.by_test += 1
    for i, t in enumerate(data.get("not_taken", []) if isinstance(data.get("not_taken", []), list) else [None], 1):
        where = f"{FINDINGS}: [[not_taken]] {i}"
        if not isinstance(t, dict):
            out.errors.append(f"{where}: not a table")
            continue
        if set(t) != {"row", "reason"}:
            out.errors.append(f"{where}: holds {sorted(t)}, not `row` and `reason`")
        row, reason = t.get("row"), t.get("reason")
        if not (isinstance(row, str) and isinstance(reason, str) and row.strip() and reason.strip()):
            out.errors.append(f"{where}: `row` and `reason` are not both text")
            continue
        found, why = row_named(row, rows)
        if why:
            out.errors.append(f"{where}: {why}")
        out.not_taken.add(found or row)
    return out


# ── Reading the repository ─────────────────────────────────────────────────


class Repo:
    """The working tree and git, from the repository's root."""

    def __init__(self, root: Path):
        self.root = root

    def read(self, path: str) -> str | None:
        p = self.root / path
        if not p.exists():
            return None
        try:
            return p.read_text(encoding="utf-8")
        except UnicodeDecodeError as err:
            raise InputError(f"{path}: not UTF-8 ({err})") from err

    def fact_dirs(self) -> list[str]:
        found = [p for p in self.root.glob("docs/todo_v*_correct-values-facts")]
        found += [p for p in self.root.glob("docs/archive/todo_v*_correct-values-facts")]
        return sorted(str(p.relative_to(self.root)) for p in found if p.is_dir())

    def git(self, *args: str) -> str:
        try:
            done = subprocess.run(
                ["git", *args], cwd=self.root, capture_output=True, text=True, encoding="utf-8", check=False
            )
        except OSError as err:
            raise InputError(f"git: {err}") from err
        if done.returncode != 0:
            raise InputError(f"git {' '.join(args)}: {done.stderr.strip()}")
        return done.stdout

    def tags(self) -> list[str]:
        return self.git("tag", "--list", "v*").split()

    def show(self, tag: str, path: str) -> str | None:
        try:
            return self.git("show", f"{tag}:{path}")
        except InputError:
            return None


@dataclass
class Inputs:
    rows: dict[str, Row]
    entries: list[Entry]
    closed: list[Entry]
    findings: Findings
    exceptions: dict
    fact_dir: str


def load(repo: Repo) -> Inputs:
    dirs = repo.fact_dirs()
    if len(dirs) != 1:
        raise InputError(
            f"one folder docs/[archive/]todo_vX.Y.Z_correct-values-facts expected, found {len(dirs)}: {dirs}"
        )
    files = {}
    for name in list(FILES) + list(SORTED):
        text = repo.read(f"{dirs[0]}/{name}")
        if text is not None:
            files[name] = text
    rows = parse_facts(files)
    todo = repo.read(TODO)
    closed = repo.read(CLOSED)
    exceptions = repo.read(EXCEPTIONS)
    for path, text in ((TODO, todo), (CLOSED, closed), (EXCEPTIONS, exceptions)):
        if text is None:
            raise InputError(f"{path} missing")
    try:
        exc = tomllib.loads(exceptions or "")
    except tomllib.TOMLDecodeError as err:
        raise InputError(f"{EXCEPTIONS}: not TOML: {err}") from err
    return Inputs(
        rows=rows,
        entries=resolve_markers(parse_entries(todo or ""), rows),
        closed=resolve_markers(parse_entries(closed or "", DONE), rows),
        findings=parse_findings(repo.read(FINDINGS), rows),
        exceptions=exc,
        fact_dir=dirs[0],
    )


def workspace_version(repo: Repo) -> str:
    text = repo.read(CARGO)
    if text is None:
        raise InputError(f"{CARGO} missing")
    data = tomllib.loads(text)
    v = data.get("workspace", {}).get("package", {}).get("version") or data.get("package", {}).get("version")
    if not isinstance(v, str) or not VERSION.match(v):
        raise InputError(f"{CARGO}: no X.Y.Z version")
    return v


def last_release(repo: Repo, version: str) -> str:
    below = [t for t in repo.tags() if VERSION.match(t[1:]) and version_tuple(t[1:]) < version_tuple(version)]
    if not below:
        raise InputError(
            f"no release tag below {version}: fetch the last one (git fetch --depth=1 origin tag vX.Y.Z)"
        )
    return max(below, key=lambda t: version_tuple(t[1:]))


# ── The checks ─────────────────────────────────────────────────────────────


def form(inputs: Inputs) -> list[str]:
    return form_errors_todo(inputs.entries, inputs.rows) + inputs.findings.errors


def numbers(inputs: Inputs) -> list[str]:
    by = Counter(f"{e.cls} {e.release}" if e.release else str(e.cls) for e in inputs.entries)
    order = sorted(by, key=lambda k: (k.split()[0], version_tuple(k.split()[1]) if " " in k else (0, 0, 0)))
    parts = [f"[{k}] {by[k]}" for k in order if k != "None"]
    if by.get("None"):
        parts.append(f"without a class {by['None']}")
    out = [f"{TODO}: {len(inputs.entries)} open entries: " + ", ".join(parts)]
    f = inputs.findings
    if f.exists:
        out.append(
            f"{FINDINGS}: {f.findings} [[entry]] ({f.by_test} held by a test), {len(f.not_taken)} [[not_taken]]"
        )
    else:
        out.append(f"{FINDINGS}: does not exist: no entries (0 [[entry]], 0 [[not_taken]])")
    need = Counter(
        r.release for r in inputs.rows.values() if r.needs and r.name not in f.rows and r.name not in f.not_taken
    )
    total = Counter(r.release for r in inputs.rows.values() if r.needs)
    out.append(
        f"value rows (in {inputs.fact_dir}) that need an entry and have none: "
        + ", ".join(f"{rel} {need[rel]} of {total[rel]}" for rel in sorted(total, key=version_tuple))
    )
    return out


def same_entry(entry: Entry, candidates: list[Entry]) -> Entry | None:
    """The first of `candidates` whose text is three quarters `entry`'s."""
    text = entry.body[:400]
    for c in candidates:
        m = difflib.SequenceMatcher(None, text, c.body[:400], autojunk=False)
        # The quick ratios bound ratio() from above: they only skip work.
        if m.real_quick_ratio() >= SAME_TEXT and m.quick_ratio() >= SAME_TEXT and m.ratio() >= SAME_TEXT:
            return c
    return None


def stated_changelog_count(changelog: str, version: str) -> tuple[bool, int | None]:
    """Whether CHANGELOG.md has the entry `## [version]`, and the number it
    states as "N values … no platform source"."""
    m = re.search(rf"^## \[{re.escape(version)}\][^\n]*\n(.*?)(?=^## \[|\Z)", changelog, re.M | re.S)
    if not m:
        return False, None
    n = STATED_COUNT.search(m.group(1))
    return True, int(n.group(1)) if n else None


@dataclass
class Report:
    failures: list[str] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)


def release_check(
    inputs: Inputs,
    version: str,
    tag: str,
    old_todo: str,
    old_closed: str,
    builders: dict[str, str],
    changelog: str,
    count_values,
) -> Report:
    r = Report()
    v = version_tuple(version)
    # Open entries of this release or an earlier one.
    for e in inputs.entries:
        if e.cls in ("error", "measure") and e.release and version_tuple(e.release) <= v:
            r.failures.append(f"open [{e.cls} {e.release}]: {TODO}:{e.line} ({e.heading}) {e.key} …")
    # Value rows of the presets of this release or an earlier one.
    f = inputs.findings
    for row in inputs.rows.values():
        if row.needs and row.release and version_tuple(row.release) <= v:
            if row.name not in f.rows and row.name not in f.not_taken:
                r.failures.append(f"no entry for the {row.release} row {row.name} ({row.file})")
    # Entries gone since the last release.
    now = {e.key for e in inputs.entries}
    closed_keys = {e.key for e in inputs.closed}
    old_entries = parse_entries(old_todo)
    for e in old_entries:
        if e.key in now or e.key in closed_keys:
            continue
        if same_entry(e, inputs.entries) is not None or same_entry(e, inputs.closed) is not None:
            continue
        r.failures.append(
            f"gone since {tag} with no line in {CLOSED}: ({e.heading}) {e.key} …"
        )
    # Rows of the sorted fact files with neither an open entry nor a closed line.
    named = {e.marker for e in inputs.entries + inputs.closed if e.marker}
    for row in inputs.rows.values():
        if row.cls in SORTED_CLASSES and not row.elsewhere and row.name not in named:
            r.failures.append(
                f"sorted row {row.name} (class {row.cls}, {row.file}) has no open entry and no line in {CLOSED}"
            )
    # The CHANGELOG's count of values without a platform source.
    presets = sorted({p for row in inputs.rows.values() if row.release == version for p in row.preset})
    if presets:
        files = sorted({BUILDER_OF[p] for p in presets})
        missing = [name for name in files if name not in builders]
        if missing:
            raise InputError(f"{BUILDERS}: no {', '.join(missing)}")
        counted = sum(count_values(builders[name]) for name in files)
        has_entry, stated = stated_changelog_count(changelog, version)
        if not has_entry:
            r.failures.append(
                f"{CHANGELOG} has no entry ## [{version}] (it states how many values of "
                f"{', '.join(presets)} have no platform source: {counted} counted)"
            )
        elif stated is None:
            r.failures.append(
                f"{CHANGELOG} ## [{version}] does not state \"N values … no platform source\" "
                f"({counted} counted in {', '.join(files)})"
            )
        elif stated != counted:
            r.failures.append(
                f"{CHANGELOG} ## [{version}] states {stated} values without a platform source; "
                f"{counted} counted in {', '.join(files)}"
            )
    # What is printed with the request to release.
    old_by_key = {e.key: e for e in old_entries}
    for e in inputs.entries:
        old = old_by_key.get(e.key)
        if e.cls in ("toolkit", "unknown", "wish"):
            was = old if old is not None else same_entry(e, old_entries)  # also one reworded since
            if was is not None and was.cls != e.cls:
                r.notes.append(f"became [{e.cls}] since {tag}: {TODO}:{e.line} ({e.heading}) {e.key} …")
        if e.release and old is not None and old.release and version_tuple(e.release) > version_tuple(old.release):
            r.notes.append(
                f"release {old.release} at {tag}, now {e.release}: {TODO}:{e.line} ({e.heading}) {e.key} …"
            )
        row = inputs.rows.get(e.marker or "")
        first = row.earliest() if row else None
        if e.release and first and version_tuple(e.release) > version_tuple(first):
            r.notes.append(
                f"release {first} by the first sorting ({e.marker}: {'+'.join(row.releases)}), now "
                f"{e.release}: {TODO}:{e.line} {e.key} …"
            )
    old_closed_keys = {e.key for e in parse_entries(old_closed, DONE)}
    for e in inputs.closed:
        if e.key not in old_closed_keys and "no longer true" in e.text:
            r.notes.append(f"closed as no longer true since {tag}: ({e.heading}) {e.key} …")
    r.notes.extend(exception_notes(inputs))
    return r


def exception_keys(exceptions: dict) -> set[str]:
    """Every key of `docs/showcase-exceptions.toml`: a widget as
    `[section] Name`, a parity key as written."""
    out = set()
    for section, table in exceptions.items():
        if section == "parity":
            for group in table.get("group", []) if isinstance(table, dict) else []:
                out.update(k for k in group.get("keys", []) if isinstance(k, str))
        elif isinstance(table, dict):
            out.update(f"{section} {name}" for name in table)
    return out


def exception_key(row: Row) -> str:
    m = re.match(r"\[(\w+)\]", row.section)
    return f"{m.group(1)} {row.first_key}" if m else row.first_key


def exception_notes(inputs: Inputs) -> list[str]:
    standing = exception_keys(inputs.exceptions)
    out = []
    open_rows = [inputs.rows.get(e.marker or "") for e in inputs.entries]
    stands = [r for r in open_rows if r and r.file == "exceptions.md" and exception_key(r) in standing]
    of = sum(1 for r in open_rows if r and r.file == "exceptions.md")
    out.append(f"open entries made from an exception: {of}, of which {len(stands)} still stand in {EXCEPTIONS}")
    for e in inputs.closed:
        row = inputs.rows.get(e.marker or "")
        if row and row.file == "exceptions.md" and exception_key(row) in standing:
            out.append(f"closed while its exception `{exception_key(row)}` stands: ({e.marker}) {e.key} …")
    return out


# ── Running ────────────────────────────────────────────────────────────────


def preset_citations(scripts: Path):
    """scripts/check_preset_citations.py's count of the values a builder cites
    as `no platform source` (`scripts`: this script's folder)."""
    path = scripts / "check_preset_citations.py"
    spec = importlib.util.spec_from_file_location("check_preset_citations", path)
    if spec is None or spec.loader is None:
        raise InputError(f"{path}: cannot be loaded")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.no_platform_source_values


def run(repo: Repo, version: str | None, form_only: bool, count_values) -> int:
    inputs = load(repo)
    errors = form(inputs)
    for line in numbers(inputs):
        print(line)
    for err in errors:
        print(f"form: {err}")
    if form_only:
        print("form: " + ("ok" if not errors else f"{len(errors)} errors"))
        return 1 if errors else 0
    version = version or workspace_version(repo)
    tag = last_release(repo, version)
    old_todo = repo.show(tag, TODO)
    old_closed = repo.show(tag, CLOSED)
    if old_todo is None or old_closed is None:
        raise InputError(f"{TODO} or {CLOSED} not readable at {tag} (a shallow clone fetches the tag first)")
    builders = {}
    for name in set(BUILDER_OF.values()):
        text = repo.read(f"{BUILDERS}/{name}")
        if text is not None:
            builders[name] = text
    report = release_check(
        inputs, version, tag, old_todo, old_closed, builders, repo.read(CHANGELOG) or "", count_values
    )
    print(f"\nrelease {version}, the last release {tag}:")
    for note in report.notes:
        print(f"note: {note}")
    for failure in report.failures:
        print(f"open: {failure}")
    kinds = Counter(
        "open [error]/[measure] entries" if f.startswith("open [")
        else "value rows without an entry" if f.startswith("no entry for")
        else "entries gone without a closing line" if f.startswith("gone since")
        else "sorted rows without an entry" if f.startswith("sorted row")
        else "the CHANGELOG's count" for f in report.failures
    )
    if report.failures or errors:
        print(
            f"\nknown errors of {version}: {len(report.failures)} open ("
            + ", ".join(f"{k} {n}" for k, n in kinds.items())
            + (f"; {len(errors)} form errors" if errors else "")
            + ")"
        )
        return 1
    print(f"\nknown errors of {version}: none open")
    return 0


# ── Self-test ──────────────────────────────────────────────────────────────

SELF_FACTS_VALUE = """# x
| # | home | verdict |
|---|---|---|
| D1 | a | `WRONG` |
| D2 | b | `RIGHT` |
| D3 | c | RIGHT; the rest UNSTATED |
| D4 | d \\| e | **NO SOURCE** |
"""
SELF_FACTS_EMPTY = "# x\n"
SELF_BACKLOG = """# b
| line | entry | class | what | crates | size | checked how | release |
|---|---|---|---|---|---|---|---|
| 10 | One | E | w | c | S | h | 0.8.3+0.8.4 |
| 20 | Two | F | w | c | - | h | - |
| 30 | Three | M | w | c | S | h | 0.8.4 |
| 40 | Four | E | w | c | S | h | 0.8.4 |
"""
SELF_LIMITS = """# l
| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L4 | f | lim | E | w | c | S | NEW | h | 0.8.3? |
| L7 | f | lim2 | E | w | c | S | backlog.md 10 | h | 0.8.3 |
| L9 | f | lim3 | V | - | c | - | kde.md D1 | h | - |

## A specification's line (design run 4, 2026-12-15)

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| f | Hint style medium is not followed until a `scale` is told | E | w | c | S | NEW | h | 0.8.3 |
| f | Hint style full is the toolkit's | U | w | c | - | NEW | h | - |

## A later reading (2026-12-16)

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| f | No run named | E | w | c | S | NEW | h | closed when it is |
| f | A box (not a circle) is square | U | w | c | - | NEW | h | - |

## Another reading of that day (review, 2026-12-16)

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| f | No run here either | E | w | c | S | NEW | h | 0.8.4 |
| f | Counted elsewhere | E | w | c | S | L4 | h | 0.8.3 |
"""
SELF_EXCEPTIONS = """# e
## The groups
| line | keys (first, count) | class | what | size | checked how | release |
|---|---|---|---|---|---|---|
| 148 | `kde-breeze:a.b` and 1 more | E | w | S | h | 0.8.3 |
| 160 | `kde-breeze:c.d` | V | kde.md D1: w | - | h | - |
## [gpui] (1 entries)
| line | widget | class | what | size | checked how | release |
|---|---|---|---|---|---|---|
| 30 | Thing | E | w | S | h | 0.8.4 |
"""
SELF_TODO_OLD = """# t
### A
- [ ] [1.0] Alpha one two three four five six seven eight nine ten eleven twelve.
- [ ] [v0.7.x] Beta one two three four five six seven eight nine ten eleven twelve.
      more text
- [ ] [upstream] Gamma one two three four five six seven eight nine ten eleven twelve.
- [ ] [1.0] Delta is an entry that will be closed in the archive with words.
- [ ] [1.0] Epsilon is an entry that will vanish without any closing line at all.
- [ ] [1.0] Zeta has its opening words reworded a little later, the rest of it staying as it was before.
"""
SELF_TODO = """# t
### A
- [ ] [error 0.8.3] (backlog 10) Alpha one two three four five six seven eight nine ten eleven twelve.
- [ ] [wish] (backlog 20) Beta one two three four five six seven eight nine ten eleven twelve.
      more text
- [ ] [measure 0.8.5] (backlog 30) Gamma one two three four five six seven eight nine ten eleven twelve.
- [ ] [error 0.8.3] (exceptions 148) An exception's entry.
- [ ] [error 0.8.4] (limits L4) A limit's entry.
- [ ] [wish] Zeta had its opening words reworded a little later, the rest of it staying as it was before.
- [ ] [error 0.8.4] (limits, design run 4: Hint style medium is
      not followed) A limit without an id, its name broken over two lines.
- [ ] [toolkit] (limits, design run 4: Hint style full) The toolkit's, after a trial.
- [ ] [toolkit] (limits, 2026-12-16: A box (not a circle) is square) A name that holds a pair of parentheses.
- [ ] [error 0.8.4] (limits, 2026-12-16: No run here) A dated heading's row by the start of its name.
"""
SELF_CLOSED_OLD = "# c\n"
SELF_CLOSED = """# c
### Closed items from A
- [x] [1.0] Delta is an entry that will be closed in the archive with words.
  *Closed 2026-12-15, no longer true:* the code.
- [x] [error 0.8.4] (exceptions 30) Thing's entry.
  *Closed 2026-12-15 in abc1234:* fixed.
- [x] [1.0] (backlog 40) Four's entry, closed before the classes, under its old tag.
  *Closed 2026-12-15 in abc1234:* fixed.
- [x] [error 0.8.3] (limits, 2026-12-16: No run named) A dated heading's row, closed.
  *Closed 2026-12-23, fixed (abc1234):* the test `a_test`.
"""
SELF_EXC_TOML = """[gpui]
Thing = "a reason"
[parity]
[[parity.group]]
reason = "r"
keys = ["kde-breeze:a.b"]
"""


def self_inputs(todo: str, closed: str, findings: str | None) -> Inputs:
    files = {name: SELF_FACTS_EMPTY for name in FILES}
    files["kde.md"] = SELF_FACTS_VALUE
    files["backlog.md"] = SELF_BACKLOG
    files["limits.md"] = SELF_LIMITS
    files["exceptions.md"] = SELF_EXCEPTIONS
    rows = parse_facts(files)
    return Inputs(
        rows=rows,
        entries=resolve_markers(parse_entries(todo), rows),
        closed=resolve_markers(parse_entries(closed, DONE), rows),
        findings=parse_findings(findings, rows),
        exceptions=tomllib.loads(SELF_EXC_TOML),
        fact_dir="docs/x",
    )


class SelfRepo(Repo):
    """A repository of the self-test's texts: the release v0.8.1, whose
    `docs/todo.md` is the self-test's, and a `docs/todo.md` given."""

    FILES = {
        **{f"docs/x/{name}": SELF_FACTS_EMPTY for name in FILES},
        "docs/x/kde.md": SELF_FACTS_VALUE,
        "docs/x/backlog.md": SELF_BACKLOG,
        "docs/x/limits.md": SELF_LIMITS,
        "docs/x/exceptions.md": SELF_EXCEPTIONS,
        CLOSED: SELF_CLOSED,
        EXCEPTIONS: SELF_EXC_TOML,
    }

    def __init__(self, todo: str):
        super().__init__(Path("."))
        self.files = {**self.FILES, TODO: todo}

    def read(self, path: str) -> str | None:
        return self.files.get(path)

    def fact_dirs(self) -> list[str]:
        return ["docs/x"]

    def tags(self) -> list[str]:
        return ["v0.8.1"]

    def show(self, tag: str, path: str) -> str | None:
        return {TODO: SELF_TODO, CLOSED: SELF_CLOSED}.get(path) if tag == "v0.8.1" else None


def self_test() -> int:
    failures: list[str] = []

    def expect(label: str, got, want) -> None:
        if got != want:
            failures.append(f"{label}: got {got!r}, want {want!r}")

    files = {name: SELF_FACTS_EMPTY for name in FILES}
    files.update({"kde.md": SELF_FACTS_VALUE, "backlog.md": SELF_BACKLOG, "limits.md": SELF_LIMITS, "exceptions.md": SELF_EXCEPTIONS})
    rows = parse_facts(files)
    expect("value rows that need an entry", sorted(r.name for r in rows.values() if r.needs), ["KDE D1", "KDE D3", "KDE D4"])
    expect("a row's earliest release", rows["backlog 10"].earliest(), "0.8.3")
    expect("a limit's name and release", rows["limits L4"].releases, ("0.8.3",))
    expect(
        "sorted rows whose entry is another row's",
        sorted(r.name for r in rows.values() if r.elsewhere),
        ["exceptions 160", "limits L7", "limits L9", "limits, 2026-12-16: Counted elsewhere"],
    )
    expect("an exception's key", exception_key(rows["exceptions 30"]), "gpui Thing")
    black_box = "| # | part | verdict |\n|---|---|---|\n| GN-49 | 25 | **new** |\n"
    gn = parse_facts({**files, "gnome-black-box.md": black_box}).get("GNOME GN-49")
    expect(
        "a black-box row: its name, release, preset, need",
        (gn.release, gn.preset, gn.needs) if gn else None,
        ("0.8.3", ("adwaita",), False),
    )
    later = "\n## J. Later rows (2026-12-31) (release 0.8.4)\n\n" + black_box.replace("GN-49", "GN-85")
    after = "\n## K. Rows of the file's release\n\n" + black_box.replace("GN-49", "GN-86")
    sections = parse_facts({**files, "gnome-black-box.md": black_box + later + after})
    expect(
        "a row's release by its section",
        [sections[f"GNOME {key}"].release for key in ("GN-49", "GN-85", "GN-86")],
        ["0.8.3", "0.8.4", "0.8.3"],
    )
    for label, bad in (
        ("a missing fact file", {k: v for k, v in files.items() if k != "gnome.md"}),
        ("a release that is no version", {**files, "backlog.md": SELF_BACKLOG.replace("0.8.4 |", "soon |")}),
        ("a row twice", {**files, "kde-more.md": SELF_FACTS_VALUE}),
        ("a section's release that is no version", {**files, "gnome-black-box.md": later.replace("0.8.4)", "0.8)")}),
        ("a limit without its id", {**files, "limits.md": SELF_LIMITS.replace("| L4 |", "| 4 |")}),
    ):
        try:
            parse_facts(bad)
            failures.append(f"{label}: accepted")
        except InputError:
            pass

    entries = parse_entries(SELF_TODO)
    expect("classes", [(e.cls, e.release, e.marker) for e in entries][:3],
           [("error", "0.8.3", "backlog 10"), ("wish", None, "backlog 20"), ("measure", "0.8.5", "backlog 30")])
    expect("a key skips class and row", entries[0].key, "Alpha one two three four five six seven eight nine ten eleven")
    expect("a closed entry's row after an old tag", parse_entries(SELF_CLOSED, DONE)[2].marker, "backlog 40")
    expect("a block holds its lines", entries[1].text.count("\n"), 1)

    inputs = self_inputs(SELF_TODO, SELF_CLOSED, None)
    expect("form of a good todo", form(inputs), [])
    expect("no findings file", numbers(inputs)[1], f"{FINDINGS}: does not exist: no entries (0 [[entry]], 0 [[not_taken]])")
    bad_todo = SELF_TODO + "- [ ] [1.0] Old tag.\n- [ ] No tag.\n- [ ] [error 0.8] Short.\n- [ ] [wish] (backlog 99) No such row.\n"
    expect("form errors", len(form(self_inputs(bad_todo, SELF_CLOSED, None))), 4)
    # An entry with every field the comparing test reads.
    def entry(named: str, *more: str, **other: str | None) -> str:
        fields = {
            "row": f'"{named}"', "release": '"0.8.3"', "preset": '"kde-breeze"', "scheme": '"light"',
            "at": '"button.body.fill"', "value": '"#ffffff"', "source": '"s"', **other,
        }
        lines = [f"{key} = {value}" for key, value in fields.items() if value is not None]
        return "\n".join(["[[entry]]", *lines, *more]) + "\n"

    for label, text in (
        ("findings not TOML", "[[entry]\n"),
        ("an unknown table", "[[other]]\nrow = \"KDE D1\"\n"),
        ("a [[finding]] table", entry("KDE D1").replace("[[entry]]", "[[finding]]")),
        ("an entry of no row", entry("KDE D9")),
        ("an entry of no preset", entry("KDE D1", preset='"kde"')),
        ("a bad release", entry("KDE D1", release='"0.8"')),
        ("a not_taken without a reason", "[[not_taken]]\nrow = \"KDE D1\"\n"),
        ("a not_taken without a row", "[[not_taken]]\nreason = \"no field\"\n"),
        ("an unknown key", entry("KDE D1", 'note = "n"')),
    ):
        if not parse_findings(text, rows).errors:
            failures.append(f"{label}: accepted")
    # Each kind of entry: whole, without each field the comparing test reads,
    # and with a value it does not know.
    held = 'test = "src/color.rs::a_test"'
    fixture = 'context = { reader_fixture = "breeze-dark" }'
    for kind, more in (("a preset's", ()), ("a reader fixture's", (fixture,)), ("another test's", (held,))):
        expect(f"{kind} entry", parse_findings(entry("KDE D1", *more), rows).errors, [])
        for key in NEEDED_KEYS:
            expect(
                f"{kind} entry without its {key}",
                [e for e in parse_findings(entry("KDE D1", *more, **{key: None}), rows).errors if "missing" in e],
                [f"{FINDINGS}: [[entry]] 1: `{key}` missing"],
            )
        expect(
            f"{kind} entry of no scheme",
            parse_findings(entry("KDE D1", *more, scheme='"blue"'), rows).errors,
            [f"{FINDINGS}: [[entry]] 1: scheme `blue` is none of light, dark"],
        )
    for label, text in (
        ("a test without its file", entry("KDE D1", 'test = "a_test"')),
        ("a test outside the crate", entry("KDE D1", 'test = "../tools/x.rs::a_test"')),
        ("a test without its function", entry("KDE D1", 'test = "src/color.rs::"')),
        ("a fixture of another preset", entry("KDE D1", fixture, preset='"adwaita"')),
    ):
        expect(label, len(parse_findings(text, rows).errors), 1)
    good = entry("KDE D1") + entry("KDE D3", held) + "[[not_taken]]\nrow = \"KDE D4\"\nreason = \"no field\"\n"
    expect("good findings", parse_findings(good, rows).errors, [])

    # `value` and `context` as the list's header defines them (see "Rows").
    head = "[[entry]]\nrow = \"KDE D1\"\nrelease = \"0.8.3\"\npreset = \"kde-breeze\"\nscheme = \"light\"\nat = \"a\"\nsource = \"s\"\n"
    for label, text in (
        ("a shadow list", "value = [{ color = \"#0000004d\", offset_y = 2.0, blur = 8, spread = 0, inset = false }]"),
        ("a transition", "value = { duration_ms = 150, delay_ms = 0, timing = { cubic_bezier = [0.4, 0.0, 0.2, 1.0] } }"),
        ("an empty array inside a table", "value = { layers = [], kind = \"unstated\" }"),
        ("true", "value = true"),
        ("a number", "value = 1.5"),
        ("an inactive window", "value = \"#ffffff\"\ncontext = { window_active = false }"),
        ("no motion", "value = \"#ffffff\"\ncontext = { motion = \"none\" }"),
        ("a reader fixture and right to left", "value = 1\ncontext = { reader_fixture = \"breeze-dark\", direction = \"rtl\" }"),
        ("the title bar's own direction", "value = 6.0\ncontext = { direction = \"rtl\", decoration_direction = \"ltr\" }"),
        ("high contrast at a text scale", "value = 1\ncontext = { contrast = \"high\", text_scale = 2, display_scale = 1.5 }"),
    ):
        expect(f"accepted: {label}", parse_findings(head + text + "\n", rows).errors, [])
    for label, text in (
        ("an empty value", "value = \"\""),
        ("an empty table as value", "value = {}"),
        ("an empty array as value", "value = []"),
        ("a date as value", "value = 2026-12-23"),
        ("a date inside a value", "value = { at = 2026-12-23 }"),
        ("a context as text", "value = 1\ncontext = \"inactive\""),
        ("an empty context", "value = 1\ncontext = {}"),
        ("a context of an unknown key", "value = 1\ncontext = { window = false }"),
        ("a context stating the scheme", "value = 1\ncontext = { scheme = \"dark\" }"),
        ("a reader fixture that is no name", "value = 1\ncontext = { reader_fixture = true }"),
        ("a reader fixture of no file", "value = 1\ncontext = { reader_fixture = \"breeze\" }"),
        ("a context field as a table", "value = 1\ncontext = { motion = { full = true } }"),
        ("a contrast the theme does not know", "value = 1\ncontext = { contrast = \"more\" }"),
        ("a number for true", "value = 1\ncontext = { window_active = 1 }"),
        ("a text scale as text", "value = 1\ncontext = { text_scale = \"1.5\" }"),
    ):
        if not parse_findings(head + text + "\n", rows).errors:
            failures.append(f"{label}: accepted")

    # limits.md's rows without an id, named by their design run or date and text.
    expect(
        "the rows without an id",
        sorted(r.name for r in rows.values() if r.by_text),
        [
            "limits, 2026-12-16: A box (not a circle) is square",
            "limits, 2026-12-16: Counted elsewhere",
            "limits, 2026-12-16: No run here either",
            "limits, 2026-12-16: No run named",
            "limits, design run 4: Hint style full is the toolkit's",
            "limits, design run 4: Hint style medium is not followed until a `scale` is told",
        ],
    )
    expect("a `closed when` release is none", rows["limits, 2026-12-16: No run named"].releases, ())
    expect("a row without an id whose entry is another row's", rows["limits, 2026-12-16: Counted elsewhere"].elsewhere, True)
    for label, bad in (
        ("a row without an id under a heading of no run and no date", {**files, "limits.md": SELF_LIMITS.replace("## A later reading (2026-12-16)", "## A later reading")}),
        ("two rows without an id of one name", {**files, "limits.md": SELF_LIMITS.replace("| f | No run here either |", "| f | No run named |")}),
    ):
        try:
            parse_facts(bad)
            failures.append(f"{label}: accepted")
        except InputError:
            pass
    for label, name, want_row in (
        ("the whole text", "limits, design run 4: Hint style full is the toolkit's", "limits, design run 4: Hint style full is the toolkit's"),
        ("the text's start", "limits, design run 4: Hint style medium is not followed", "limits, design run 4: Hint style medium is not followed until a `scale` is told"),
        ("a start that ends in a word", "limits, design run 4: Hint style med", None),
        ("a start of two rows", "limits, design run 4: Hint style", None),
        ("another run's number", "limits, design run 5: Hint style full", None),
        ("a heading without a run", "limits, design run 4: No run named", None),
        ("a dated heading's row", "limits, 2026-12-16: No run named", "limits, 2026-12-16: No run named"),
        ("a start in the date's group across its headings", "limits, 2026-12-16: No run here", "limits, 2026-12-16: No run here either"),
        ("a start of two rows of the date", "limits, 2026-12-16: No run", None),
        ("another date", "limits, 2026-12-15: No run named", None),
    ):
        expect(f"a row without an id: {label}", row_named(name, rows)[0], want_row)
        not_taken = f"[[not_taken]]\nrow = \"{name}\"\nreason = \"r\"\n"
        expect(f"a [[not_taken]] of it: {label}", not parse_findings(not_taken, rows).errors, want_row is not None)

    builders = {"kde.rs": "x"}
    changelog = "## [0.8.3] - 2026-12-20\n\n- 2 values of kde-breeze say `no platform source`.\n## [0.8.2]\n"
    report = release_check(inputs, "0.8.3", "v0.8.2", SELF_TODO_OLD, SELF_CLOSED_OLD, builders, changelog, lambda t: 2)
    want = [
        "open [error 0.8.3]: docs/todo.md:3 ",
        "open [error 0.8.3]: docs/todo.md:7 ",
        "no entry for the 0.8.3 row KDE D1",
        "no entry for the 0.8.3 row KDE D3",
        "no entry for the 0.8.3 row KDE D4",
        "gone since v0.8.2 with no line in docs/archive/todo_closed.md: (A) Epsilon",
    ]
    expect("release 0.8.3 failures", [f for f in report.failures if not any(f.startswith(w) for w in want)], [])
    expect("release 0.8.3 failure count", len(report.failures), len(want))
    notes = "\n".join(report.notes)
    for part in (
        "became [wish] since v0.8.2",
        "became [wish] since v0.8.2: docs/todo.md:9 (A) Zeta had its",
        "closed as no longer true since v0.8.2: (Closed items from A) Delta",
        "open entries made from an exception: 1, of which 1 still stand",
        "closed while its exception `gpui Thing` stands",
    ):
        if part not in notes:
            failures.append(f"note missing: {part}")
    later = SELF_TODO.replace("[error 0.8.4] (limits L4)", "[error 0.8.5] (limits L4)")
    report = release_check(self_inputs(later, SELF_CLOSED, good), "0.8.3", "v0.8.2", SELF_TODO_OLD, SELF_CLOSED_OLD, builders, changelog, lambda t: 2)
    expect("the findings close the rows", [f for f in report.failures if f.startswith("no entry")], [])
    if "release 0.8.3 by the first sorting (limits L4: 0.8.3), now 0.8.5" not in "\n".join(report.notes):
        failures.append("a later release than the first sorting: not printed")
    report = release_check(inputs, "0.8.3", "v0.8.2", SELF_TODO_OLD, SELF_CLOSED_OLD, builders, changelog, lambda t: 3)
    expect("a wrong CHANGELOG count", sum("states 2 values" in f for f in report.failures), 1)
    report = release_check(inputs, "0.8.3", "v0.8.2", SELF_TODO_OLD, SELF_CLOSED_OLD, builders, "## [0.8.2]\n", lambda t: 2)
    expect("no CHANGELOG entry", sum("has no entry ## [0.8.3]" in f for f in report.failures), 1)
    report = release_check(inputs, "0.8.2", "v0.8.1", SELF_TODO_OLD, SELF_CLOSED_OLD, builders, "", lambda t: 2)
    expect("release 0.8.2: only the gone entry", [f.split(":")[0] for f in report.failures], ["gone since v0.8.1 with no line in docs/archive/todo_closed.md"])
    expect("the stated count", stated_changelog_count(changelog, "0.8.3"), (True, 2))
    for label, text, want_count in (
        ("the count after another number of values", "277 values corrected; 12 values have no platform source.", 12),
        ("the count before a version", "12 values of kde-breeze 0.8.3 have no platform source.", 12),
        ("no count in the sentence", "277 values corrected. Some have no platform source.", None),
    ):
        expect(label, stated_changelog_count(f"## [0.8.3]\n\n- {text}\n", "0.8.3"), (True, want_count))

    def fails(todo: str, version: str, start: str, changelog_text: str = changelog, closed: str = SELF_CLOSED) -> int:
        got = release_check(
            self_inputs(todo, closed, None), version, "v0.8.2", SELF_TODO, SELF_CLOSED_OLD, builders,
            changelog_text, lambda t: 2,
        )
        return sum(f.startswith(start) for f in got.failures)

    # A row of limits.md without an id counts as any sorted row: an open
    # entry or a closed line names it by its name or its name's start.
    medium = "sorted row limits, design run 4: Hint style medium is not followed until a `scale` is told "
    no_medium = SELF_TODO.replace(
        "- [ ] [error 0.8.4] (limits, design run 4: Hint style medium is\n"
        "      not followed) A limit without an id, its name broken over two lines.\n",
        "",
    )
    expect("an E row without an id and no entry", fails(no_medium, "0.8.2", medium), 1)
    expect("an E row without an id and its open entry", fails(SELF_TODO, "0.8.2", medium), 0)
    named = "sorted row limits, 2026-12-16: No run named "
    unclosed = SELF_CLOSED.replace("(limits, 2026-12-16: No run named)", "(limits L4)")
    expect("an E row without an id and its closed line", fails(SELF_TODO, "0.8.2", named), 0)
    expect("an E row without an id, its closed line gone", fails(SELF_TODO, "0.8.2", named, closed=unclosed), 1)
    expect(
        "a U row without an id and no entry",
        fails(SELF_TODO.replace("(limits, design run 4: Hint style full)", "(limits L4)"), "0.8.2", "sorted row limits, design run 4: Hint style full"),
        1,
    )
    expect("a row without an id whose entry is another row's is not counted", fails(SELF_TODO, "0.8.2", "sorted row limits, 2026-12-16: Counted"), 0)
    marked = {e.marker: e for e in self_inputs(SELF_TODO, SELF_CLOSED, None).entries if e.marker and e.marker.startswith("limits, ")}
    expect(
        "the names of the open entries, made whole",
        sorted(marked),
        [
            "limits, 2026-12-16: A box (not a circle) is square",
            "limits, 2026-12-16: No run here either",
            "limits, design run 4: Hint style full is the toolkit's",
            "limits, design run 4: Hint style medium is not followed until a `scale` is told",
        ],
    )
    expect("a name's parentheses are not the entry's text", marked["limits, 2026-12-16: A box (not a circle) is square"].key, "A name that holds a pair of parentheses.")
    expect("a name over two lines is not the entry's text", marked["limits, design run 4: Hint style medium is not followed until a `scale` is told"].key, "A limit without an id, its name broken over two lines.")
    for label, line in (
        ("a start of two rows", "- [ ] [wish] (limits, design run 4: Hint style) Two rows.\n"),
        ("a name of no row", "- [ ] [wish] (limits, 2026-12-16: Nothing of the kind) None.\n"),
        ("a name of an unclosed parenthesis", "- [ ] [wish] (limits, 2026-12-16: A box (not a circle is square) None.\n"),
    ):
        expect(f"form: {label}", len(form(self_inputs(SELF_TODO + line, SELF_CLOSED, None))), 1)

    gone = SELF_TODO.replace("- [ ] [error 0.8.3] (exceptions 148) An exception's entry.\n", "")
    expect("a sorted row's entry deleted since the last release", fails(gone, "0.8.3", "sorted row exceptions 148 "), 1)
    expect("a later sorted row's entry deleted", fails(gone, "0.8.2", "sorted row exceptions 148 "), 1)
    expect("every sorted row named", fails(SELF_TODO, "0.8.3", "sorted row"), 0)
    measure = SELF_TODO.replace("[measure 0.8.5] (backlog 30)", "[measure 0.8.3] (backlog 30)")
    expect("an open [measure] of the version", fails(measure, "0.8.3", "open [measure 0.8.3]"), 1)
    earlier = SELF_TODO.replace("[error 0.8.4] (limits L4)", "[error 0.8.2] (limits L4)")
    expect("an open [error] of an earlier release", fails(earlier, "0.8.3", "open [error 0.8.2]"), 1)
    expect(
        "a CHANGELOG entry without the count",
        fails(SELF_TODO, "0.8.3", f"{CHANGELOG} ## [0.8.3] does not state", "## [0.8.3]\n\n- Fixed.\n## [0.8.2]\n"),
        1,
    )
    for label, todo, want_code in (
        ("a full run without a failure", SELF_TODO, 0),
        ("a full run with a form error only", SELF_TODO + "- [ ] No tag.\n", 1),
    ):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            code = run(SelfRepo(todo), "0.8.2", False, lambda t: 2)
        expect(label, code, want_code)
        if want_code and "1 form errors" not in out.getvalue():
            failures.append(f"{label}: the form error is not counted")

    for failure in failures:
        print(f"self-test FAIL: {failure}", file=sys.stderr)
    if not failures:
        print("self-test ok")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    args = argv[1:]
    if args == ["--self-test"]:
        return self_test()
    version = None
    form_only = False
    while args:
        if args[0] == "--form":
            form_only = True
            args = args[1:]
        elif args[0] == "--version" and len(args) > 1 and VERSION.match(args[1]):
            version = args[1]
            args = args[2:]
        else:
            print(__doc__, file=sys.stderr)
            return 2
    try:
        return run(Repo(Path.cwd()), version, form_only, preset_citations(Path(__file__).resolve().parent))
    except (OSError, InputError, tomllib.TOMLDecodeError) as err:
        print(f"error: {err}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
