#!/usr/bin/env python3
"""Read every builder's citations, count them by kind, and hold a corrected
preset's values against the rows they cite.

A builder's value cites its source in a `//` comment above it, a
docs/platform-facts.md row by its section, `platform-facts.md (§2.3)`. A line
number drifts with every edit above it, so the rule refuses one. In the
builder of a corrected preset ("Corrected presets" below) every row a comment
names exists, and the value beside a citation stands in the sources it names.

Run from the repository root:

    python3 scripts/check_preset_citations.py
    python3 scripts/check_preset_citations.py --self-test
    python3 scripts/check_preset_citations.py --without-row adwaita.rs

It prints, on stderr, the counts of every builder: its citations, and how
many of them cite platform-facts.md, `(uncited)` and another source; for a
corrected one also how its values stand. Exit 0 when every builder meets the
rules, 2 on a fault, each on its own line: a file that is not UTF-8, a facts
file with no Chapter 2 rows, or a builder citation the rule refuses.
`--without-row` lists what no source this check reads holds in a corrected
builder, for a person to look up; none of it is a fault, and each kind is
counted:

- `without row`: a value whose citation names neither a row nor a reading of
  the OS probe (an upstream file alone, as a rule) and holds it in its words;
- `words`: a value the citation's words hold and the row it names does not
  (worked out from it, or written wrong);
- `uncited`: a constant, or a field with a comment, whose literal no citation
  and no row stands above.

Rule
----
Presets: each native-theme/src/presets/*.rs but mod.rs.

Citations. A citation is a `//` comment (not `///` or `//!`) that starts
with the keys it cites, each in backticks, joined by `, `, ` and ` or
`, also `, then optionally words that say which of their values it cites
(`corners`, `focus stroke`, `DISABLED`, `in the view that has the focus`),
more keys among them, then `:` and its source. Keys and words go on to the
next line where a line ends before the `:`. Outside backticks the words hold
no `;`, no parenthesis, no sentence's end (`. `), no `is` or `are` and no
document's name (`kde.md`), so prose that starts a line with a key is no
citation. The source runs over the `//` lines below it up to the next
citation or the comment's end, the lines joined by a space (spec rule 4: a
comment is not stretched over the lines below it). A key is a model key,
lower case (`list.hover_border_color`), its alternatives in braces
(`defaults.{danger,warning}_text_color`); a comment that starts with another
backticked word (`L2`) is no citation.

Kinds. By the start of the source:

- facts: `platform-facts.md` or `docs/platform-facts.md`, by its sections
  in parentheses, `(§2.3)` or `(§2.1.3, §2.3)`, or bare, `§2.13`, the
  third form the 0.7.2 TOMLs carry;
- uncited: `0.7.2 <file> (uncited)`, a value the 0.7.2 TOML `<file>`
  (native-theme/src/presets/<file> at the tag v0.7.2; 0.8.0 removed the
  TOMLs, and a shallow clone fetches the tag first:
  `git fetch --depth=1 origin tag v0.7.2`) leaves uncited;
- other: any other source (an upstream file at its version, another
  document of the repository).

Every `platform-facts.md` in a builder's comments, a citation's or not, is
read: one followed by `:` and a number cites a line, which the rule refuses
(spec rule 4); one followed by parentheses must hold `§` sections and
nothing else; and every section either form names must be a `###` or
`####` heading of the facts file. A citation with no source, a `(uncited)`
not in the form above, or a TOML that does not exist is refused too.

Corrected presets
-----------------
The builders of the presets a release of 0.8.3 to 0.8.5 corrected
(docs/archive/todo_v0.8.3_kde-spec.md §5, item 6) are those `CORRECTED` in
scripts/fact_rows.py names, each with its platform in scripts/cited_values.py.
In such a builder:

- `(uncited)` is refused, in any comment;
- a citation whose source is `no platform source` needs its reason after it
  (`no platform source: <reason>`), and stands only beside a value left
  unstated or "none" (the code lines after the comment, up to the first that
  ends in `,`, `;`, `)`, `]` or `}`, hold `None`: `None`, `Paint::None`,
  `Stroke::None`) or beside one made by a rule of the rationale's C2 (its
  reason says so in that form: `made by a rule of the rationale's C2`);
- a shared default needs a citation where it is used: in every function of
  the builder but the helpers `outline` and `corners` themselves, whatever
  it returns (a `…Widget`, a `RuleBuilder`, a `WindowChrome`), every code
  line that takes a colour role (`roles.`), a value of the layout
  (`layout.`) or the layout's radius or line through a helper
  (`corners(layout`, `outline(layout`) has a citation in the comment
  directly above it, or directly above the line that opens the list or call
  it stands in (the nearest line above it, inside the function, that is
  indented less);
- a row of the fact files that any comment names exists (`gnome.md E29`,
  `gnome-rows.md GN-47`, `W-45`);
- the value beside a citation stands in the sources the citation names or in
  its own words, as scripts/cited_values.py reads them: a value no source
  states is worked out in the citation's words from what a source does. Of
  several citations above one colour, one whose source names no colour takes
  what the others hold.
  A comment that names a row and has no citation is one without a key, where a
  constant or a field stands below it. The value is the whole of it, to its
  last bracket, and the constants, or the fields and the list's elements, that
  follow it without an empty line or a comment; what a citation or a row
  inside it stands above is that one's. The unit tests are not read.
"""

from __future__ import annotations

import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `-I` leaves it out

import cited_values as values  # noqa: E402
import fact_rows as rows  # noqa: E402
from fact_rows import InputError  # noqa: E402

# The 0.7.2 preset TOMLs a builder's `0.7.2 <file> (uncited)` names, read at
# the release tag: 0.8.0 removed them.
PRESETS_TAG = "v0.7.2"
PRESETS = "native-theme/src/presets"
BUILDERS = Path("native-theme/src/presets")
DOCS = Path("docs")
FACTS = DOCS / "platform-facts.md"
EVIDENCE = DOCS / "evidence" / "os-probe"

ROW = re.compile(r"\|\s*`([a-z0-9_.]+)`\s*\|")
CHAPTER = re.compile(r"##\s+Chapter\s+(\d+)\b")
OTHER_H2 = re.compile(r"##\s")
SECTION = re.compile(r"#{3,4}\s+(\d+\.\d+(?:\.\d+)?)\s")


class Facts:
    """The facts file's Chapter 2 rows, counted: a facts file with none is an
    input error."""

    def __init__(self, text: str):
        self.rows = 0
        self.sections: set[str] = set()
        chapter: str | None = None
        section: str | None = None
        for line in text.splitlines():
            m = CHAPTER.match(line)
            if m:
                chapter, section = m.group(1), None
            elif OTHER_H2.match(line):
                chapter, section = None, None
            m = SECTION.match(line)
            if m:
                section = m.group(1)
                self.sections.add(section)
            if chapter == "2" and section is not None and ROW.match(line):
                self.rows += 1
        if not self.rows:
            raise InputError(f"{FACTS}: no Chapter 2 rows")


RS_COMMENT = re.compile(r"^\s*//(?![/!])\s?(.*)$")
RS_ANY_COMMENT = re.compile(r"^\s*//[/!]?\s?(.*)$")
RS_KEY = r"`[a-z_{][a-z0-9_.{},]*`"
RS_KEYS = rf"{RS_KEY}(?:(?:, also |, | and ){RS_KEY})*"
# The words after the keys: outside backticks no `:`, no `;`, no parenthesis,
# no sentence's end, no `is` or `are` and no document's name.
RS_WORDS = r"(?:(?=[ ,])(?:`[^`]+`|(?!\.\s|\.md\b|\b(?:is|are)\b)[^:;()`])*)?"
RS_HEAD = re.compile(rf"^({RS_KEYS}{RS_WORDS}):(?:\s+(.*))?$")
RS_HEAD_GOES_ON = re.compile(rf"^{RS_KEYS}{RS_WORDS}(?<!\.)$")
RS_FACTS = re.compile(
    r"(?<![\w.-])(?:docs/)?platform-facts\.md"
    r"(?::(?P<line>\d+)|\s+\((?P<paren>§[^)]*)\)|\s+(?P<bare>§\d+(?:\.\d+)*))"
)
RS_SECTIONS = re.compile(r"§(\d+(?:\.\d+)*)(?:, §(\d+(?:\.\d+)*))*")
RS_LEADS_WITH_FACTS = re.compile(r"^(?:docs/)?platform-facts\.md\s+(?:\(§|§)")
RS_UNCITED = re.compile(r"^0\.7\.2 (\S+) \(uncited\)")


def comment_runs(lines: list[str], pattern: re.Pattern) -> list[list[tuple[int, str]]]:
    """The runs of consecutive comment lines `pattern` matches, each line's
    number (from 1) and text without its marker."""
    runs: list[list[tuple[int, str]]] = []
    current: list[tuple[int, str]] = []
    for number, line in enumerate(lines, start=1):
        m = pattern.match(line)
        if m:
            current.append((number, m.group(1).strip()))
        elif current:
            runs.append(current)
            current = []
    if current:
        runs.append(current)
    return runs


def citations(text: str) -> list[tuple[int, str, str, int]]:
    """The citations of a builder: each one's line, its keys with their words
    (as written), its source (its lines joined by a space) and the last line
    of the comment it stands in."""
    out: list[tuple[int, str, str, int]] = []
    for run in comment_runs(text.splitlines(), RS_COMMENT):
        run_end = run[-1][0]
        current: tuple[int, str, list[str]] | None = None
        i = 0
        while i < len(run):
            number, line = run[i]
            head = line
            j = i
            while RS_HEAD_GOES_ON.match(head) and j + 1 < len(run):
                j += 1
                head = f"{head} {run[j][1]}"
            m = RS_HEAD.match(head)
            if m:
                if current is not None:
                    out.append((current[0], current[1], " ".join(current[2]).strip(), run_end))
                current = (number, m.group(1), [m.group(2) or ""])
                i = j + 1
                continue
            if current is not None:
                current[2].append(line)
            i += 1
        if current is not None:
            out.append((current[0], current[1], " ".join(current[2]).strip(), run_end))
    return out


def builder_citations(name: str, text: str) -> list[tuple[int, str]]:
    """The citations of a builder: each one's line and source, its lines
    joined by a space."""
    return [(number, source) for number, _, source, _ in citations(text)]


NO_SOURCE = re.compile(r"^no platform source\b(?P<reason>.*)$")
REASON_LEAD = re.compile(r"^[\s:;,.(—–-]+")
VALUE_END = re.compile(r"[,;)\]}]$")
TRAILING_COMMENT = re.compile(r"\s*//.*$")
NONE_VALUE = re.compile(r"\bNone\b")
SHARED_DEFAULT = re.compile(r"\broles\.\w|\blayout\.\w|\b(?:corners|outline)\(\s*layout\b")
FN_START = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+(\w+)")
# The helpers that apply the layout's line and radius: their own definitions
# take the shared default, and each use of them is checked where it stands.
HELPERS = frozenset({"outline", "corners"})
C2_RULE = re.compile(r"\bmade by a rule of the rationale's C2\b")


def key_count(keys: str) -> int:
    """How many values a citation's keys name: one per key, a key's braces
    multiplying it by their alternatives (`defaults.{danger,warning}_text_color`
    names two)."""
    total = 0
    for key in re.findall(RS_KEY, keys):
        n = 1
        for alternatives in re.findall(r"\{([^}]*)\}", key):
            n *= alternatives.count(",") + 1
        total += n
    return total


def no_platform_source_values(text: str) -> int:
    """How many values a builder's citations say `no platform source` for."""
    return sum(key_count(keys) for _, keys, source, _ in citations(text) if NO_SOURCE.match(source))


def value_lines(lines: list[str], after: int) -> str:
    """The code a comment ending on line `after` (from 1) stands beside: the
    code lines below it, up to the first that ends a value."""
    out: list[str] = []
    for line in lines[after:]:
        code = TRAILING_COMMENT.sub("", line).rstrip()
        if not code.strip():
            if out:
                break
            continue
        out.append(code)
        if VALUE_END.search(code):
            break
    return "\n".join(out)


STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
CONSTANT = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+(?!fn\b)\w+\s*:")
FIELD = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?[a-z_]\w*\s*:(?!:)")
CLOSES = re.compile(r"^\s*[)\]}]")
UNIT_TESTS = "#[cfg(test)]"


def bare_code(line: str) -> str:
    """A line without its comment and what its strings hold."""
    return TRAILING_COMMENT.sub("", STRING.sub('""', line)).rstrip()


def one_value(lines: list[str], index: int, judged: set[int]) -> tuple[list[str], int]:
    """The code of the value that starts at line `index` (from 0), to its last
    bracket, and the line after it. What stands inside it below a comment
    ending on a line of `judged` (from 1) is left out."""
    out: list[str] = []
    depth = 0
    while index < len(lines):
        if RS_ANY_COMMENT.match(lines[index]):
            while index < len(lines) and RS_ANY_COMMENT.match(lines[index]):
                index += 1
            if out and index in judged:
                _, _, index = values_below(lines, index, judged)
            continue
        code = bare_code(lines[index])
        if depth == 0 and (CLOSES.match(code) or (out and not code.strip())):
            break
        index += 1
        if not code.strip():
            continue
        out.append(code)
        depth += sum(map(code.count, "([{")) - sum(map(code.count, ")]}"))
        if depth <= 0 and VALUE_END.search(code):
            break
    return out, index


def values_below(lines: list[str], after: int, judged: set[int]) -> tuple[str, set[int], int]:
    """The code the comment ending on line `after` (from 1) stands for, the
    lines (from 1) its values start on, and the line after them: the value below it, and the
    constants, or the fields and elements, that follow it without an empty
    line or a comment. Of a function, nothing."""
    index = after
    while index < len(lines) and not lines[index].strip():
        index += 1
    if index >= len(lines) or FN_START.match(lines[index]):
        return "", set(), index
    constant = CONSTANT.match(lines[index]) is not None
    starts = {index + 1}
    out, index = one_value(lines, index, judged)
    while index < len(lines) and out:
        line = lines[index]
        if not line.strip() or RS_ANY_COMMENT.match(line) or CLOSES.match(line):
            break
        if (CONSTANT.match(line) is not None) != constant or not (constant or out[-1].endswith(",")):
            break
        starts.add(index + 1)
        more, index = one_value(lines, index, judged)
        out += more
    return "\n".join(out), starts, index


def corrected_faults(name: str, text: str, sources) -> tuple[list[str], Counter]:
    """What breaks the rules a corrected preset's builder meets beyond every
    builder's ("Corrected presets" above), and how its values stand."""
    faults: list[str] = []
    lines = text.splitlines()
    for run in comment_runs(lines, RS_ANY_COMMENT):
        for number, line in run:
            if "(uncited)" in line:
                faults.append(f"{name}:{number}: `(uncited)` in a corrected preset")
        words = " ".join(line for _, line in run)
        named = sources.rows.references(words)
        for document, row in named:
            if sources.rows.text(document, row) is None:
                faults.append(f"{name}:{run[0][0]}: {document} has no row {row}")
        for row in sources.rows.bare(words):
            if row not in {row for _, row in named} and sources.rows.anywhere(row) is None:
                faults.append(f"{name}:{run[0][0]}: no fact file has a row {row}")
    cited = citations(text)
    cited_runs = {run_end for _, _, _, run_end in cited}
    for number, _, source, run_end in cited:
        m = NO_SOURCE.match(source)
        if not m:
            continue
        reason = REASON_LEAD.sub("", m.group("reason")).strip()
        if not reason:
            faults.append(f"{name}:{number}: `no platform source` without its reason")
        elif not C2_RULE.search(reason) and not NONE_VALUE.search(value_lines(lines, run_end)):
            faults.append(
                f"{name}:{number}: `no platform source` beside a value that is stated, not "
                "unstated or none, and not made by a rule of C2"
            )
    for start, end in checked_functions(lines):
        for index in range(start + 1, end):
            line = lines[index]
            if RS_ANY_COMMENT.match(line) or not SHARED_DEFAULT.search(line):
                continue
            if not cited_above(lines, index, start, cited_runs):
                faults.append(
                    f"{name}:{index + 1}: a shared default without a citation where it is used: "
                    f"{line.strip()}"
                )
    counts: Counter = Counter()
    for number, keys, held, missing in value_standings(name, text, sources):
        counts[held] += 1
        if held == "not held":
            faults.append(
                f"{name}:{number}: {keys}: {', '.join(missing)} stands neither in what the "
                "comment above names nor in its words"
            )
    return faults, counts


def value_standings(name: str, text: str, sources) -> list[tuple[int, str, str, list[str]]]:
    """How the values below each citation, and below each comment that names a
    row without one, stand: the comment's line, its keys or the code it stands
    above, `row` (a source holds them all), `words` (its own words hold one,
    with a source), `without row` (they do, and no source this check reads is
    named), `no literal`, `not held` or `uncited` (nothing is cited), and the
    literals it is about. Where several citations stand above one value, each
    the use another key makes of it, one that names no colour at all
    (`QPalette::Highlight`) takes the colour the others hold, as `words`."""
    lines = text.splitlines()
    if UNIT_TESTS in lines:
        lines = lines[: lines.index(UNIT_TESTS)]
    out: list[tuple[int, str, str, list[str]]] = []
    cited = citations("\n".join(lines))
    keyed = {run_end for _, _, _, run_end in cited}
    cited = [c for c in cited if "(uncited)" not in c[2] and not NO_SOURCE.match(c[2])]
    runs = [(run[0][0], run[-1][0], " ".join(line for _, line in run)) for run in comment_runs(lines, RS_ANY_COMMENT)]
    below: dict[int, str] = {}
    for start, end, words in runs:
        if end < len(lines) and end not in keyed and (CONSTANT.match(lines[end]) or FIELD.match(lines[end])):
            below[end] = words
            if sources.names_row(words):
                cited.append((start, "", words, end))
    judged = {end for _, _, _, end in cited} | keyed
    above: dict[int, str] = defaultdict(str)
    for _, keys, source, end in cited:
        above[end] += f" {sources.text(name, keys, source)} {source}"
    seen: set[int] = set()
    for number, keys, source, end in cited:
        code, starts, _ = values_below(lines, end, judged)
        seen |= starts
        found = sources.literals(code)
        held_by = sources.text(name, keys, source)
        standing = {value: sources.standing(held_by, source, value) for value in found}
        if sources.names_no_colour(f"{held_by} {source}"):
            standing |= {
                value: "words"
                for value, where in standing.items()
                if where is None and sources.holds_colour(above[end], value)
            }
        missing = [value for value in found if standing[value] is None]
        loose = [value for value in found if standing[value] == "words"]
        if missing:
            held = "not held"
        elif not found:
            held = "no literal"
        elif not loose:
            held = "row"
        else:
            held = "words" if held_by else "without row"
        what = keys or lines[end].strip()
        out.append((number, what, held, [sources.written(value) for value in missing or loose]))
    every = {end for _, end, _ in runs}
    for index, line in enumerate(lines):
        if index + 1 in seen or index in keyed or not (CONSTANT.match(line) or index in below):
            continue
        code, _ = one_value(lines, index, every)
        found = sources.literals("\n".join(code))
        if found:
            out.append((index + 1, line.strip(), "uncited", [sources.written(value) for value in found]))
    return sorted(out, key=lambda row: row[0])


def checked_functions(lines: list[str]) -> list[tuple[int, int]]:
    """The first and closing lines (indexes from 0) of every function with a
    body but the helpers `outline` and `corners`: a `fn` up to the `}` at its
    indentation (a function inside another is checked as part of it)."""
    out: list[tuple[int, int]] = []
    index = 0
    while index < len(lines):
        m = FN_START.match(lines[index])
        if not m:
            index += 1
            continue
        indent = m.group(1)
        sig = index
        while sig < len(lines) and not lines[sig].rstrip().endswith("{") and not lines[sig].rstrip().endswith(";"):
            sig += 1
        if sig >= len(lines) or lines[sig].rstrip().endswith(";"):
            index = sig + 1
            continue
        end = sig + 1
        while end < len(lines) and lines[end].rstrip() != f"{indent}}}":
            end += 1
        if m.group(2) not in HELPERS:
            out.append((index, end))
        index = end + 1
    return out


def indentation(line: str) -> int:
    return len(line) - len(line.lstrip())


def cited_above(lines: list[str], index: int, start: int, cited_runs: set[int]) -> bool:
    """Whether a citation stands directly above line `index`, or directly
    above the nearest line above it, after the function's line `start`, that
    is indented less."""
    if index in cited_runs:  # the comment's last line (from 1) is the line above
        return True
    own = indentation(lines[index])
    for above in range(index - 1, start, -1):
        line = lines[above]
        if not line.strip() or RS_ANY_COMMENT.match(line):
            continue
        if indentation(line) < own:
            return above in cited_runs
    return False


def check_builder_facts(name: str, text: str, facts: Facts) -> None:
    """Every `platform-facts.md` in the builder's comments, as the rule
    "Builders" reads it."""
    for run in comment_runs(text.splitlines(), RS_ANY_COMMENT):
        joined = " ".join(line for _, line in run)
        for m in RS_FACTS.finditer(joined):
            where = f"{name}:{run[0][0]}"
            if m.group("line") is not None:
                raise InputError(f"{where}: cites platform-facts.md:{m.group('line')}, a line")
            cited = m.group("paren") or m.group("bare")
            if not RS_SECTIONS.fullmatch(cited):
                raise InputError(f"{where}: platform-facts.md ({cited}) names no sections alone")
            for section in re.findall(r"§(\d+(?:\.\d+)*)", cited):
                if section not in facts.sections:
                    raise InputError(f"{where}: platform-facts.md has no section §{section}")


def check_builder(name: str, text: str, facts: Facts, presets: frozenset[str], sources=None) -> Counter:
    """One builder's citations, counted by kind; a corrected preset's builder,
    which has its `sources`, checked by the rules of corrected presets too."""
    check_builder_facts(name, text, facts)
    counts: Counter = Counter()
    if sources is not None:
        faults, counts = corrected_faults(name, text, sources)
        if faults:
            raise InputError("\n".join(faults))
    for number, source in builder_citations(name, text):
        where = f"{name}:{number}"
        counts["citations"] += 1
        uncited = RS_UNCITED.match(source)
        if not source:
            raise InputError(f"{where}: a citation with no source")
        if RS_LEADS_WITH_FACTS.match(source):
            counts["facts"] += 1
        elif uncited:
            if uncited.group(1) not in presets:
                raise InputError(
                    f"{where}: no 0.7.2 preset {PRESETS}/{uncited.group(1)} at {PRESETS_TAG}"
                )
            counts["uncited"] += 1
        else:
            counts["other"] += 1
        if "(uncited)" in source and not uncited:
            raise InputError(f"{where}: `(uncited)` outside the form `0.7.2 <file> (uncited)`")
    return counts


def count_builder_citations(
    builders: dict[str, str],
    facts: Facts,
    presets: frozenset[str],
    corrected: frozenset[str] = frozenset(),
    sources=None,
) -> dict[str, Counter]:
    unknown = sorted(corrected - builders.keys())
    if unknown:
        raise InputError(f"CORRECTED names no builder: {', '.join(unknown)}")
    out: dict[str, Counter] = {}
    faults: list[str] = []
    for name, text in builders.items():
        try:
            out[name] = check_builder(name, text, facts, presets, sources if name in corrected else None)
        except InputError as err:
            faults.append(str(err))
    if faults:
        raise InputError("\n".join(faults))
    return out


def load_sources(corrected: frozenset[str], facts: str):
    """What a corrected builder's citations are held against."""
    homeless = sorted(corrected - values.PLATFORM.keys())
    if homeless:
        raise InputError(f"cited_values.py: PLATFORM names no platform for {', '.join(homeless)}")
    try:
        return values.Sources(rows.load(DOCS), values.PlatformFacts(facts), values.probe_readings(EVIDENCE))
    except values.ProbeError as err:
        raise InputError(str(err)) from err


def load_preset_names(tag: str, root: str) -> frozenset[str]:
    """The `.toml` file names under `root` at `tag`; an InputError where git
    fails, the tag missing from a shallow clone among the causes."""
    try:
        done = subprocess.run(
            ["git", "ls-tree", "--name-only", f"{tag}:{root}"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
    except OSError as err:
        raise InputError(f"git: {err}") from err
    if done.returncode != 0:
        raise InputError(
            f"git ls-tree {tag}:{root}: {done.stderr.strip()} (a shallow clone fetches "
            f"the tag with `git fetch --depth=1 origin tag {tag}`)"
        )
    names = frozenset(n for n in done.stdout.splitlines() if n.endswith(".toml"))
    if not names:
        raise InputError(f"{tag}:{root}: no presets")
    return names


def load_builders(root: Path) -> dict[str, str]:
    out = {path.name: rows.read(path) for path in sorted(root.glob("*.rs")) if path.name != "mod.rs"}
    if not out:
        raise InputError(f"{root}: no builders")
    return out


SELF_TEST_FACTS = """# Title
## Chapter 1: What OSes Provide
| `font` | Body text |
## Chapter 2: Cross-Platform Property Mapping
### 2.3 Button
| Property | KDE |
| `background_color` | x |
## Appendix
"""

SELF_TEST_FACTS_WITHOUT_ROWS = """# Title
## Chapter 1: What OSes Provide
| `font` | Body text |
## Chapter 2: Cross-Platform Property Mapping
### 2.3 Button
| Property | KDE |
## Appendix
"""

SELF_TEST_BUILDER = """//! The module: `docs/platform-facts.md` by section, no citation.
/// A doc comment citing docs/platform-facts.md §2.3, checked, not counted.
const A: u8 = 0;
    // `defaults.text_color`: platform-facts.md (§2.3): a section, the source going on
    // to this line (BreezeLight.colors:137, breeze v6.7.5)
    // `defaults.danger_text_color`, `warning_text_color`,
    // `info_text_color`: platform-facts.md
    // (§2.3): a key list and a source split over lines
    // `toolbar.background_color`: platform-facts.md §2.3 background_color: the third form
    // `defaults.border.color`, also `input.font.color`: 0.7.2 p.toml
    // (uncited)
    // `menu.active_text_color` and `menu.bar_hover_text_color`: 0.7.2 p.toml (uncited)
    // `scrollbar.thumb` in the view that has the focus: docs/issues/x.md (S3): another source
    // `L2`: no citation, and so is this line
    // `list.hover_border_color`: "a quote", another source
    // `defaults.{danger,warning}_text_color`: platform-facts.md (§2.3), braces
    // `inputs.palette` and `inputs.accent` are not applied yet: no citation
    // `tab.tab` focus stroke: docs/issues/x.md (S4): words before the source
    // `slider.track`, `slider.active_track` DISABLED: platform-facts.md (§2.3): a state
    // `switch.track` off and `switch.thumb` stroke, HOVER and FOCUS_VISIBLE: x.qml: two parts
    // `scrollbar.thumb` in the view that has the focus, the pointer on the
    // bar but off the handle: platform-facts.md (§2.3): words split over lines
    // `card.container`: platform-facts.md (§2.3), the line of
    // `list.row_border_color`, kde.md U27: a document, so the source still
    // `button.body`, drawn in x.cpp (here: a parenthesis), no citation, and
    // `menu.item` as well. No citation: a sentence's end
"""


SELF_TEST_CORRECTED = """const A: u8 = 0;
fn button(roles: &ColorRoles, layout: &LayoutMetrics) -> ButtonWidget {
    let body = RuleBuilder::new()
        // `button.border.color`, `button.border.corner_radius`: platform-facts.md (§2.3), the
        // frame and its corners
        .base([
            outline(layout, roles.window.border),
            corners(layout),
        ])
        // `button.hover_background`: platform-facts.md (§2.3), no hover fill
        .rule(HOVER, [fill(roles.button.background)]);
    // `button.{shadow,glow}`: no platform source: Breeze draws none, so it is none
    let shadow = Shadows::None;
    // `button.min_width`: no platform source: made by a rule of the rationale's C2 (the larger
    // source wins)
    let width = 80.0;
    ButtonWidget::new(body, shadow, width)
}
fn outline(layout: &LayoutMetrics, color: Color) -> PartProp {
    stroke(layout.border_width, color)
}
fn corners(layout: &LayoutMetrics) -> PartProp {
    PartProp::Corners(Corners::uniform(layout.radius))
}
"""


SELF_TEST_ROWS = """# Rows
| row | value |
| E1 | 12 px, bold, at 15 % |
| E2 | #3daee9 at alpha 0.2, over 34 |
| E4 | #3daee9, no line; 4 |
| E5 | 500 ms, then 50 ms |
**E5's tables**: in ms
| scale | wait |
| 0.9 | 77 |
### GN-4: a heading's rows
| thing | 8 |
"""

SELF_TEST_VALUES = """## Chapter 2: Cross-Platform Property Mapping
#### 2.1.3 Colors
| Property | macOS | KDE |
|---|---|---|
| `accent_color` | #ff0000 | 61,174,233 |
### 2.3 Button
| Property | macOS | KDE |
|---|---|---|
| `background_color` | 5 | ← `defaults.accent_color` |
| `min_height` | 20 | 28 |
| `radius` | 20 | 3 |
"""

SELF_TEST_HELD = """// `a`: x.md E1
const A: f32 = 12.0;
// `a`: x.md E1
const A: u16 = 700;
// `a`: x.md E1
const A: f32 = 0.15;
// `a`: x.md E1, E2 and E4
const A: [f32; 3] = [12.0, 34.0, 0.0];
// `a`: x.md E4
const A: Color = srgb8(0x3dae_e9ff);
// `a`: x.md E2
const A: Color = srgb8(0x3dae_e933);
// `a`: x.md E1, twice
const A: f32 = 2.0 * 12.0;
// `a`: GN-4
const A: f32 = 8.0;
// `button.background_color`: platform-facts.md (§2.3)
const A: Color = srgb8(0x3dae_e9ff);
// `button.min_height`: platform-facts.md (§2.3)
const A: f32 = 28.0;
// `a`: platform-facts.md (§2.3) `radius`
const A: f32 = 3.0;
// `a`: accentColor, probe
const A: Color = srgb8(0x0a84_ffff);
// `a`: x.md E1 and the line of 1: 13
const A: f32 = 13.0;
// `a`: max-width 55px (upstream.scss)
const A: f32 = 55.0;
// `a`: the palette's highlight (GN-4)
// `b`: x.md E4
const A: Color = srgb8(0x3dae_e9ff);
// `a`: x.md E1
const A: f32 = B;
/// The waits (x.md E5).
const A: u32 = 500;
const B: u32 = 50;

const C: Part = Part {
    // x.md E1
    size: 12.0,
    weight: 700,
    // `b`: x.md E5's table
    sizes: [
        77.0,
        // `c`: x.md E4
        4.0,
        0.0,
    ],
};
// the text at 16 % (_colors.scss)
const D: Color = srgb8(0x00ff_0029);
const E: f32 = 6.0;
// prose
#[cfg(test)]
const F: f32 = 6.0;
"""


def self_test() -> int:
    failures = []
    Facts(SELF_TEST_FACTS)
    try:
        Facts(SELF_TEST_FACTS_WITHOUT_ROWS)
        failures.append("a facts file with no Chapter 2 rows: accepted")
    except InputError:
        pass
    facts = Facts(SELF_TEST_FACTS)
    presets = frozenset({"p.toml"})
    counts = count_builder_citations({"p.rs": SELF_TEST_BUILDER}, facts, presets)
    want = {"citations": 13, "facts": 7, "uncited": 2, "other": 4}
    if dict(counts["p.rs"]) != want:
        failures.append(f"builder counts: got {dict(counts['p.rs'])}, want {want}")
    for label, builder in (
        ("a builder citing a line", "// `a`: platform-facts.md:12 (§2.3)\n"),
        ("a builder citing a line in a doc comment", "/// x (docs/platform-facts.md:12)\n"),
        ("a builder citing a section the facts lack", "// `a`: platform-facts.md (§2.4)\n"),
        ("a builder citing a bare section the facts lack", "//! platform-facts.md §9\n"),
        ("a builder citing more than sections", "// `a`: platform-facts.md (§2.3, rows)\n"),
        ("a builder citation with no source", "// `a`:\n"),
        ("a builder citing a TOML that does not exist", "// `a`: 0.7.2 q.toml (uncited)\n"),
        ("a builder's `(uncited)` in another form", "// `a`: p.toml (uncited)\n"),
        ("a builder citation with words and no source", "// `a` focus stroke:\n"),
        ("a builder's `(uncited)` in another form after words", "// `a` HOVER: p.toml (uncited)\n"),
    ):
        try:
            count_builder_citations({"p.rs": builder}, facts, presets)
            failures.append(f"{label}: accepted")
        except InputError:
            pass
    corrected = frozenset({"p.rs"})
    sources = values.Sources(
        rows.FactRows({"x.md": SELF_TEST_ROWS}),
        values.PlatformFacts(SELF_TEST_VALUES),
        {"os-probe-p-1": {"accentColor": " #0a84ffff "}},
        {"p.rs": ("KDE", ("os-probe-p",))},
    )
    try:
        got = count_builder_citations({"p.rs": SELF_TEST_HELD}, facts, presets, corrected, sources)["p.rs"]
        want = {"row": 17, "words": 2, "without row": 1, "no literal": 1, "uncited": 2}
        if {kind: got[kind] for kind in want} != want:
            failures.append(f"how values stand: got {dict(got)}, want {want}")
    except InputError as err:
        failures.append(f"a corrected builder whose sources hold its values: refused ({err})")
    try:
        count_builder_citations({"p.rs": SELF_TEST_CORRECTED}, facts, presets, corrected, sources)
    except InputError as err:
        failures.append(f"a corrected builder that meets the rules: refused ({err})")
    if no_platform_source_values(SELF_TEST_CORRECTED) != 3:
        failures.append(
            f"values without a platform source: got {no_platform_source_values(SELF_TEST_CORRECTED)}, want 3"
        )
    try:
        count_builder_citations({"p.rs": SELF_TEST_BUILDER}, facts, presets, frozenset({"q.rs"}))
        failures.append("a corrected builder that does not exist: accepted")
    except InputError:
        pass
    for label, builder in (
        ("a corrected builder with `(uncited)`", "// `a`: 0.7.2 p.toml (uncited)\nconst A: u8 = 0;\n"),
        ("a corrected builder with `no platform source` and no reason", "// `a`: no platform source\nnone: None,\n"),
        (
            "a corrected builder with `no platform source` beside a stated value",
            "// `a`: no platform source: nobody measured it\nconst A: f32 = 4.0;\n",
        ),
        (
            "a corrected builder with a shared default used uncited",
            "fn tooltip(roles: &ColorRoles) -> TooltipWidget {\n    let x = 1;\n    fill(roles.window.background)\n}\n",
        ),
        (
            "a corrected builder with a layout helper uncited in a list",
            "fn card(layout: &LayoutMetrics) -> CardWidget {\n    // `card.border.color`: platform-facts.md (§2.3), the line\n"
            "    let x = 1;\n    CardWidget::new([\n        outline(layout, RED),\n        corners(layout),\n    ])\n}\n",
        ),
        (
            "a corrected builder with a shared default used uncited in a function that returns no widget",
            "fn indicator(roles: &ColorRoles) -> RuleBuilder {\n    let x = 1;\n    fill(roles.window.background)\n}\n",
        ),
        (
            "a corrected builder with a shared default used uncited in another helper",
            "fn border(roles: &ColorRoles) -> PartProp {\n    let x = 1;\n    stroke(1.0, roles.window.border)\n}\n",
        ),
        (
            "a corrected builder with `no platform source` naming C2 not in its form",
            "// `a`: no platform source: unlike C2, nobody measured it\nconst A: f32 = 4.0;\n",
        ),
        (
            "a corrected builder with `no platform source` naming C20",
            "// `a`: no platform source: made by a rule of the rationale's C20\nconst A: f32 = 4.0;\n",
        ),
        ("a row that does not exist", "// `a`: x.md E3: 4\nconst A: f32 = 4.0;\n"),
        ("a row that does not exist, in a doc comment", "/// See x.md E3.\nconst A: f32 = 4.0;\n"),
        ("a hyphened row no fact file has", "// `a`: GN-9 (measured): 4\nconst A: f32 = 4.0;\n"),
        ("a number the row does not hold", "// `a`: x.md E1\nconst A: f32 = 7.0;\n"),
        ("a number only another row holds", "// `a`: x.md E1\nconst A: f32 = 34.0;\n"),
        ("a colour the row does not hold", "// `a`: x.md E1\nconst A: Color = srgb8(0x1122_33ff);\n"),
        ("a colour at another alpha", "// `a`: x.md E2\nconst A: Color = srgb8(0x3dae_e980);\n"),
        ("the cell of another platform", "// `button.background_color`: platform-facts.md (§2.3)\nconst A: f32 = 5.0;\n"),
        ("the cell of another property", "// `button.radius`: platform-facts.md (§2.3)\nconst A: f32 = 28.0;\n"),
        ("a probe's reading of another name", "// `a`: linkColor, probe\nconst A: Color = srgb8(0x0a84_ffff);\n"),
        ("an opaque colour the row gives an alpha", "// `a`: x.md E2\nconst A: Color = srgb8(0x3dae_e9ff);\n"),
        (
            "an opaque colour the words give an alpha",
            "// `a`: x.md E4: #3daee9 at 50 %\nconst A: Color = srgb8(0x3dae_e9ff);\n",
        ),
        ("a zero where the row has a number", "// `a`: x.md E2\nconst A: f32 = 0.0;\n"),
        ("a constant whose comment names a row without a key", "// the height (x.md E1)\nconst A: f32 = 99.0;\n"),
        ("the same in a doc comment", "/// The height (x.md E1).\nconst A: f32 = 99.0;\n"),
        ("a field whose comment names a row without a key", "    // the height (x.md E1)\n    height: 99.0,\n"),
        ("a second constant below one comment", "// x.md E5\nconst A: u32 = 500;\nconst B: u32 = 51;\n"),
        ("a second field below one comment", "    // x.md E1\n    size: 12.0,\n    weight: 400,\n"),
        ("a later element of a list", "// `a`: x.md E5\nconst A: [u32; 2] = [\n    500,\n    51,\n];\n"),
        ("a second value of a list", "// `a`: x.md E1\nconst A: [f32; 2] = [12.0, 13.0];\n"),
    ):
        try:
            count_builder_citations({"p.rs": builder}, facts, presets, corrected, sources)
            failures.append(f"{label}: accepted")
        except InputError:
            pass
        try:
            count_builder_citations({"p.rs": builder}, facts, presets)
        except InputError as err:
            failures.append(f"{label}, not corrected: refused ({err})")
    for failure in failures:
        print(f"self-test FAIL: {failure}", file=sys.stderr)
    if not failures:
        print("self-test ok")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    if argv[1:] == ["--self-test"]:
        return self_test()
    listed = argv[2] if len(argv) == 3 and argv[1] == "--without-row" else None
    if argv[1:] and listed is None:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        facts = rows.read(FACTS)
        presets = rows.CORRECTED
        corrected = frozenset(presets.values())
        sources = load_sources(corrected, facts)
        builders = load_builders(BUILDERS)
        if listed is not None:
            if listed not in corrected:
                raise InputError(f"{listed}: no corrected preset's builder")
            for number, keys, held, literals in value_standings(listed, builders[listed], sources):
                if held in ("without row", "words", "uncited"):
                    print(f"{listed}:{number}: {held}: {keys}: {', '.join(literals)}")
            return 0
        builder_counts = count_builder_citations(
            builders, Facts(facts), load_preset_names(PRESETS_TAG, PRESETS), corrected, sources
        )
    except (OSError, InputError) as err:
        for line in str(err).splitlines():
            print(f"error: {line}", file=sys.stderr)
        return 2
    for name, c in builder_counts.items():
        print(
            f"{BUILDERS / name}: {c['citations']} citations, {c['facts']} platform-facts.md, "
            f"{c['uncited']} uncited, {c['other']} other",
            file=sys.stderr,
        )
        if name in corrected:
            print(
                f"  corrected: {c['row']} values held by a source, {c['words']} worked out from one in "
                f"the citation's words, {c['without row']} without a row, {c['no literal']} without a literal, "
                f"{c['uncited']} literals uncited",
                file=sys.stderr,
            )
    print(f"corrected presets: {', '.join(presets)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
