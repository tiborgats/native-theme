#!/usr/bin/env python3
"""Read every 0.8.0 builder's citations, and count them by kind.

A builder's value cites its source in a `//` comment above it, a
docs/platform-facts.md row by its section, `platform-facts.md (§2.3)`. A line
number drifts with every edit above it, so the rule refuses one; this script
compares no citation with the facts file's rows: it reads each citation and
its kind, and fails on a builder it cannot read.

Run from the repository root:

    python3 scripts/check_preset_citations.py
    python3 scripts/check_preset_citations.py --self-test

It prints, on stderr, the counts of every builder: its citations, and how
many of them cite platform-facts.md, `(uncited)` and another source. Exit 0
when it reads every builder, 2 on an input it cannot read: a file that is
not UTF-8, a facts file with no Chapter 2 rows, or a builder citation the
rule refuses.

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
A builder in CORRECTED (below) is one whose preset a release of 0.8.3 to
0.8.5 corrected (docs/archive/todo_v0.8.3_kde-spec.md §5, item 6). Its preset joins
the list with the commit that ends the last `(uncited)` in it, since this
check runs in every gate. In such a builder:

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
  indented less).
"""

from __future__ import annotations

import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

# The 0.7.2 preset TOMLs a builder's `0.7.2 <file> (uncited)` names, read at
# the release tag: 0.8.0 removed them.
PRESETS_TAG = "v0.7.2"
PRESETS = "native-theme/src/presets"
BUILDERS = Path("native-theme/src/presets")
FACTS = Path("docs/platform-facts.md")

# The corrected presets' builders, by file name (see "Corrected presets"
# above): kde.rs (kde-breeze) since the commit that ended its last
# `(uncited)`.
CORRECTED: frozenset[str] = frozenset({"kde.rs"})

ROW = re.compile(r"\|\s*`([a-z0-9_.]+)`\s*\|")
CHAPTER = re.compile(r"##\s+Chapter\s+(\d+)\b")
OTHER_H2 = re.compile(r"##\s")
SECTION = re.compile(r"#{3,4}\s+(\d+\.\d+(?:\.\d+)?)\s")


class InputError(Exception):
    """A preset or facts file the rule cannot read."""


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


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except UnicodeDecodeError as err:
        raise InputError(f"{path}: not UTF-8 ({err})") from err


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


def check_corrected(name: str, text: str) -> None:
    """The rules a corrected preset's builder meets beyond every builder's
    ("Corrected presets" above)."""
    lines = text.splitlines()
    for run in comment_runs(lines, RS_ANY_COMMENT):
        for number, line in run:
            if "(uncited)" in line:
                raise InputError(f"{name}:{number}: `(uncited)` in a corrected preset")
    cited_runs = {run_end for _, _, _, run_end in citations(text)}
    for number, _, source, run_end in citations(text):
        m = NO_SOURCE.match(source)
        if not m:
            continue
        reason = REASON_LEAD.sub("", m.group("reason")).strip()
        if not reason:
            raise InputError(f"{name}:{number}: `no platform source` without its reason")
        if C2_RULE.search(reason):
            continue
        if not NONE_VALUE.search(value_lines(lines, run_end)):
            raise InputError(
                f"{name}:{number}: `no platform source` beside a value that is stated, not "
                "unstated or none, and not made by a rule of C2"
            )
    for start, end in checked_functions(lines):
        for index in range(start + 1, end):
            line = lines[index]
            if RS_ANY_COMMENT.match(line) or not SHARED_DEFAULT.search(line):
                continue
            if not cited_above(lines, index, start, cited_runs):
                raise InputError(
                    f"{name}:{index + 1}: a shared default without a citation where it is used: "
                    f"{line.strip()}"
                )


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


def check_builder(
    name: str, text: str, facts: Facts, presets: frozenset[str], corrected: bool = False
) -> Counter:
    """One builder's citations, counted by kind; a corrected preset's builder
    checked by the rules of corrected presets too."""
    check_builder_facts(name, text, facts)
    if corrected:
        check_corrected(name, text)
    counts: Counter = Counter()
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
) -> dict[str, Counter]:
    unknown = sorted(corrected - builders.keys())
    if unknown:
        raise InputError(f"CORRECTED names no builder: {', '.join(unknown)}")
    return {
        name: check_builder(name, text, facts, presets, name in corrected)
        for name, text in builders.items()
    }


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
    out = {path.name: read_text(path) for path in sorted(root.glob("*.rs")) if path.name != "mod.rs"}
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
    try:
        count_builder_citations({"p.rs": SELF_TEST_CORRECTED}, facts, presets, corrected)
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
    ):
        try:
            count_builder_citations({"p.rs": builder}, facts, presets, corrected)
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
    if argv[1:]:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        facts = Facts(read_text(FACTS))
        builder_counts = count_builder_citations(
            load_builders(BUILDERS), facts, load_preset_names(PRESETS_TAG, PRESETS), CORRECTED
        )
    except (OSError, InputError) as err:
        print(f"error: {err}", file=sys.stderr)
        return 2
    for name, c in builder_counts.items():
        print(
            f"{BUILDERS / name}: {c['citations']} citations, {c['facts']} platform-facts.md, "
            f"{c['uncited']} uncited, {c['other']} other"
            + (", corrected" if name in CORRECTED else ""),
            file=sys.stderr,
        )
    print(f"corrected presets: {', '.join(sorted(CORRECTED)) or 'none yet'}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
