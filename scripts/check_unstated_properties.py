#!/usr/bin/env python3
"""A property one corrected preset leaves out and another states has a reason.

Check 4 of the rationale's C7 (docs/todo_v0.8.3_correct-values-rationale.md).
Run from the repository root:

    python3 -I scripts/check_unstated_properties.py                # a release
    python3 -I scripts/check_unstated_properties.py --form         # while the work goes on
    python3 -I scripts/check_unstated_properties.py --cases adwaita  # one preset's list
    python3 -I scripts/check_unstated_properties.py --self-test    # its own cases

Exit 0 when nothing fails, 1 when something does (each is printed), 2 on an
input it cannot read.

What is compared
----------------
The snapshots of the corrected presets (`CORRECTED` in scripts/fact_rows.py),
light and dark, `native-theme/tests/snapshots/<preset>.<scheme>.json`. A
property is `widget.field` (`menu.exit_transition`) or `widget.part.property`
(`menu.panel.shadows`), and the same outside the widgets (`colors.scrim`,
`caret.width`, `window.title_bar.stroke`). A preset states it where its base
or any of its rules does: which states a rule names is the value's matter,
not this check's. `"none"` is a statement; null, `{}` and `[]` are nothing.

- A part or a widget a preset states nothing of is one case, under its own
  name (`breadcrumb`), not one for each of its properties.
- A text's family, size, weight, style, width, spacing, line height and
  colour are one property, `text`: what a text leaves out of them it takes
  from the body's text (`Typography`), so nothing of them is missing where
  one is stated.
- `exclusive` says how a part's rules combine and is no property.
- The model's required values (native-theme/src/required.rs) have a default
  in the snapshots and do not show here as left out.

The record
----------
`docs/unstated-properties.toml` holds groups of two kinds. Both name

- `presets`: names, or a name with `*` for what is true of a platform at any
  version (`macos-*`, which a later macOS preset then shares);
- `properties`: a property, or the part or widget above it, which stands for
  all below. `*` stands for anything within one segment (`*.label.line_gap`),
  `{a,b}` for either.

`[[reason]]` has, beside them, `row`, the fact, and `reason`, what it says in
a few words. A row is a fact file's, `gnome.md E67`, or a document's words in
double quotes, `todo_v0.8.4_desktops-spec.md "Not built"`; several are joined
by `; `. An entry of docs/value-findings.toml whose value is "unstated" is a
reason already and is not written again.

`[[open]]` has `question`: no fact was found, and this is what has to be read
or decided. It is a finding, not a reason: it fails the release check. It may
name its properties widely: a case that has a reason is not open.

What fails
----------
- a case that no reason and no open group names: with `--form` too, so a
  property nobody thought of stops CI on the day it is added;
- a group that is out of form, a row that does not exist, and a preset or a
  property of a group that names no case any more, `--form` too;
- an open group: in the release check only. `--form` prints how many cases
  are open.
"""

from __future__ import annotations

import argparse
import fnmatch
import importlib.util
import itertools
import json
import re
import sys
import tomllib
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

SNAPSHOTS = Path("native-theme/tests/snapshots")
RECORD = Path("docs/unstated-properties.toml")
FINDINGS = Path("docs/value-findings.toml")
DOCS = Path("docs")
SCHEMES = ("light", "dark")

NOT_PROPERTIES = {"name", "preset", "context", "custom_colors", "custom_metrics"}
NOT_COMPARED = {"exclusive", "origin"}
# What a text takes from the body's where it leaves it out.
TEXT = {
    "family",
    "defined_size",
    "size_px",
    "weight",
    "style",
    "width",
    "letter_spacing",
    "optical_size",
    "line_height",
    "color",
}
# What only a text has: one of them makes a part a text in every preset.
TEXT_ALONE = {"family", "size_px", "weight", "line_height", "centre_baseline"}
# What a part with no rules (a panel, a window's frame) has.
SURFACE = {
    "fill",
    "stroke",
    "corners",
    "shadows",
    "padding",
    "margin",
    "min_size",
    "max_size",
    "stroke_inset",
}
# The groups whose fields hold records of properties, not parts.
RECORDS = {"colors", "icons", "typography"}

Property = tuple[str, ...]
# A case: a property, the preset that leaves it out, and in which scheme.
Case = tuple[str, str, str]


class InputError(Exception):
    """An input this check cannot read."""


def nothing(value) -> bool:
    return value is None or value == {} or value == []


def bodies(path: Property, value: dict) -> dict:
    """What a part with rules states, in its base or in any rule."""
    stated: dict = {}
    found = [value["base"]] + [
        rule[path[-1]] for rule in value.get("rules", []) if isinstance(rule.get(path[-1]), dict)
    ]
    for body in found:
        for key, inner in body.items():
            if not nothing(inner):
                stated[key] = inner
    return stated


def parts(snapshot: dict) -> dict[Property, dict | None]:
    """Each field of a snapshot by its path, with the properties it states
    where it is a part and None where it is a plain value."""
    out: dict[Property, dict | None] = {}
    for group, fields in snapshot.items():
        if group in NOT_PROPERTIES or nothing(fields):
            continue
        if not isinstance(fields, dict):
            out[(group,)] = None
            continue
        for name, value in fields.items():
            if nothing(value):
                continue
            path = (group, name)
            if isinstance(value, dict) and "base" in value:
                out[path] = bodies(path, value)
            elif isinstance(value, dict) and (group in RECORDS or set(value) & (SURFACE | TEXT_ALONE)):
                out[path] = {key: inner for key, inner in value.items() if not nothing(inner)}
            else:
                out[path] = None
    return out


def stated_properties(snapshots: dict[tuple[str, str], dict]) -> dict[tuple[str, str], set[Property]]:
    """What each preset states in each scheme."""
    read = {key: parts(snapshot) for key, snapshot in snapshots.items()}
    texts = {
        path
        for found in read.values()
        for path, stated in found.items()
        if stated is not None and set(stated) & TEXT_ALONE
    }
    out: dict[tuple[str, str], set[Property]] = {}
    for key, found in read.items():
        properties: set[Property] = set()
        for path, stated in found.items():
            if stated is None:
                properties.add(path)
                continue
            for name in stated:
                if name in NOT_COMPARED:
                    continue
                properties.add(path + ("text" if path in texts and name in TEXT else name,))
        out[key] = properties
    return out


def find_cases(snapshots: dict[tuple[str, str], dict]) -> set[Case]:
    """Every property one preset states and another leaves out, each at the
    highest level the other states nothing of."""
    stated = stated_properties(snapshots)
    every = set().union(*stated.values()) if stated else set()
    cases: set[Case] = set()
    for (preset, scheme), properties in stated.items():
        levels = {path[:n] for path in properties for n in range(1, len(path) + 1)}
        for path in every - properties:
            for n in range(1, len(path) + 1):
                if path[:n] not in levels:
                    cases.add((".".join(path[:n]), preset, scheme))
                    break
    return cases


def alternatives(pattern: str) -> list[str]:
    """`a.{b,c}` as `a.b` and `a.c`."""
    m = re.search(r"\{([^{}]*)\}", pattern)
    if m is None:
        return [pattern]
    return [
        one
        for choice in m.group(1).split(",")
        for one in alternatives(pattern[: m.start()] + choice.strip() + pattern[m.end() :])
    ]


def names(pattern: str, name: str) -> bool:
    """Whether a group's property (one alternative) is `name` or above it."""
    wanted, given = pattern.split("."), name.split(".")
    return len(wanted) <= len(given) and all(
        fnmatch.fnmatchcase(part, one) for one, part in zip(wanted, given)
    )


@dataclass
class Group:
    """A `[[reason]]` or an `[[open]]` of the record."""

    place: str
    open: bool
    presets: list[str]
    properties: list[str]
    text: str

    def covers(self, case: Case) -> bool:
        return any(fnmatch.fnmatchcase(case[1], p) for p in self.presets) and any(
            names(one, case[0]) for one in self.properties
        )


def read_record(text: str) -> tuple[list[Group], list[tuple[str, str]], list[str]]:
    """The record's groups, each reason's place with its row, and what is out
    of form."""
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise InputError(f"{RECORD}: {e}") from e
    errors: list[str] = []
    groups: list[Group] = []
    rows: list[tuple[str, str]] = []
    for table in sorted(set(data) - {"reason", "open"}):
        errors.append(f"{RECORD}: `{table}` is no table of the record")
    for kind, fields in (("reason", ("row", "reason")), ("open", ("question",))):
        for n, entry in enumerate(data.get(kind, []), 1):
            place = f"[[{kind}]] {n}"
            first = entry.get("properties")
            if isinstance(first, list) and first:
                place += f" ({first[0]})"
            wanted = {"presets", "properties", *fields}
            if set(entry) != wanted:
                odd = ", ".join(sorted(set(entry) ^ wanted))
                errors.append(f"{place}: has to hold {', '.join(sorted(wanted))} and nothing else (see: {odd})")
                continue
            lists = [entry["presets"], entry["properties"]]
            if not all(isinstance(x, list) and x and all(isinstance(y, str) and y for y in x) for x in lists):
                errors.append(f"{place}: presets and properties are lists of names")
                continue
            if not all(isinstance(entry[f], str) and entry[f].strip() for f in fields):
                errors.append(f"{place}: {' and '.join(fields)} cannot be empty")
                continue
            properties = list(itertools.chain.from_iterable(alternatives(p) for p in entry["properties"]))
            groups.append(Group(place, kind == "open", entry["presets"], properties, entry[fields[-1]]))
            if kind == "reason":
                rows.append((place, entry["row"]))
    return groups, rows, errors


def unstated_findings(text: str) -> list[tuple[str, str | None, str | None, str]]:
    """The entries of docs/value-findings.toml whose value is "unstated": the
    property, the preset and the scheme (None: both), and the row."""
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise InputError(f"{FINDINGS}: {e}") from e
    out = []
    for entry in data.get("entry", []):
        if entry.get("value") == "unstated" and "at" in entry:
            at = re.sub(r"\([^)]*\)|\[\d+\]", "", entry["at"])
            out.append((at, entry.get("preset"), entry.get("scheme"), str(entry.get("row"))))
    return out


def judge(
    cases: set[Case], groups: list[Group], findings: list[tuple[str, str | None, str | None, str]]
) -> tuple[list[Case], dict[str, list[Case]], list[str]]:
    """The cases nothing names, those of each open group, and the faults of
    the record against the cases."""
    unnamed: list[Case] = []
    still_open: dict[str, list[Case]] = defaultdict(list)
    errors: list[str] = []
    for case in sorted(cases):
        name, preset, scheme = case
        reasons = [g for g in groups if not g.open and g.covers(case)]
        questions = [g for g in groups if g.open and g.covers(case)]
        written = any(
            names(at, name) and p in (None, preset) and s in (None, scheme) for at, p, s, _ in findings
        )
        if reasons or written:
            continue
        for group in questions:
            still_open[group.place].append(case)
        if not questions:
            unnamed.append(case)
    for group in groups:
        left = still_open[group.place] if group.open else cases
        for preset in group.presets:
            alone = Group(group.place, group.open, [preset], group.properties, "")
            if not any(alone.covers(case) for case in left):
                errors.append(f"{group.place}: `{preset}` leaves out none of its properties{' without a reason' if group.open else ''}")
        for one in group.properties:
            alone = Group(group.place, group.open, group.presets, [one], "")
            if not any(alone.covers(case) for case in left):
                errors.append(f"{group.place}: `{one}` is left out by none of its presets{' without a reason' if group.open else ''}")
    return unnamed, {place: found for place, found in still_open.items() if found}, sorted(set(errors))


def lines_of(cases: list[Case], presets: list[str]) -> list[str]:
    """Cases by widget and property, each with the presets that leave it out."""
    by: dict[str, dict[str, set[str]]] = defaultdict(lambda: defaultdict(set))
    for name, preset, scheme in cases:
        by[name][preset].add(scheme)
    out = []
    for name in sorted(by):
        who = [
            preset if len(by[name][preset]) == len(SCHEMES) else f"{preset} ({', '.join(sorted(by[name][preset]))})"
            for preset in presets
            if preset in by[name]
        ]
        out.append(f"  {name}: {', '.join(who)}")
    return out


def load_facts():
    """scripts/fact_rows.py, which stands beside this script."""
    path = Path(__file__).resolve().parent / "fact_rows.py"
    spec = importlib.util.spec_from_file_location("fact_rows", path)
    if spec is None or spec.loader is None:
        raise InputError(f"{path}: cannot be loaded")
    module = importlib.util.module_from_spec(spec)
    sys.modules["fact_rows"] = module
    spec.loader.exec_module(module)
    return module


def read(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        raise InputError(f"{path}: {e}") from e


def run(form_only: bool, one: str | None) -> int:
    facts = load_facts()
    presets = list(facts.CORRECTED)
    if one is not None and one not in presets:
        raise InputError(f"{one} is no corrected preset ({', '.join(presets)})")
    snapshots = {}
    for preset in presets:
        for scheme in SCHEMES:
            path = SNAPSHOTS / f"{preset}.{scheme}.json"
            try:
                snapshots[preset, scheme] = json.loads(read(path))
            except json.JSONDecodeError as e:
                raise InputError(f"{path}: {e}") from e
    cases = find_cases(snapshots)
    groups, rows, errors = read_record(read(RECORD))
    try:
        known = facts.load(DOCS)
    except (facts.FactError, OSError, UnicodeDecodeError) as e:
        raise InputError(str(e)) from e
    for place, row in rows:
        why = facts.missing(row, known, DOCS)
        if why:
            errors.append(f"{place}: {why}")
    unnamed, still_open, faults = judge(cases, groups, unstated_findings(read(FINDINGS)))
    errors += faults

    def count(found) -> int:
        return len({(name, preset) for name, preset, _ in found})

    opened = {case for found in still_open.values() for case in found}
    if one is not None:
        for title, found in (("without a word", set(unnamed)), ("open", opened)):
            print(f"{one}, {title}: {count(c for c in found if c[1] == one)}")
            for line in lines_of([c for c in found if c[1] == one], presets):
                print(line)
        return 0
    per = Counter(preset for _, preset in {(name, preset) for name, preset, _ in cases})
    print(
        f"{len({name for name, _, _ in cases})} properties left out by a corrected preset that another states, "
        f"{count(cases)} cases ({', '.join(f'{p} {per[p]}' for p in presets)})"
    )
    print(
        f"{count(cases) - count(opened) - count(unnamed)} have their reason, {count(opened)} are open "
        f"in {len(still_open)} groups, {count(unnamed)} are named nowhere"
    )
    for error in errors:
        print(f"form: {error}")
    if unnamed:
        print("without a reason (docs/unstated-properties.toml names them nowhere):")
        for line in lines_of(unnamed, presets):
            print(line)
    if errors or unnamed:
        return 1
    if form_only or not still_open:
        return 0
    for group in groups:
        if group.place in still_open:
            print(f"open: {group.place}: {group.text}")
            for line in lines_of(still_open[group.place], presets):
                print(line)
    return 1


def self_test() -> int:
    failures: list[str] = []

    def check(what: str, got, want) -> None:
        if got != want:
            failures.append(f"{what}: got {got!r}, want {want!r}")

    one = {
        "preset": {"preset": "one"},
        "caret": {"width": 1.0, "fade_ms": None},
        "tag": {
            "container": {"exclusive": True, "base": {"fill": "#ffffff"}, "rules": []},
            "label": {"base": {"family": "A", "color": "#000000"}},
            "gap": 4.0,
        },
        "menu": {
            "panel": {"fill": "#ffffff", "stroke": "none"},
            "item": {
                "base": {"fill": "none"},
                "rules": [{"states": ["HOVER"], "item": {"corners": 4.0, "padding": None}}],
            },
        },
    }
    two = {
        "preset": {"preset": "two"},
        "caret": {"width": None, "fade_ms": None},
        "tag": {"container": None, "gap": None},
        "menu": {
            "panel": {"fill": "#ffffff", "stroke": None},
            "item": {"base": {"fill": "none", "margin": 1.0}},
            "label": {"base": {"color": "#111111", "centre_baseline": 3.0}},
        },
    }
    three = {**two, "menu": {**two["menu"], "label": {"base": {"color": "#111111"}}}}
    snapshots = {("one", s): one for s in SCHEMES} | {("two", s): two for s in SCHEMES}

    def found(given) -> list[tuple[str, str]]:
        return sorted({(name, preset) for name, preset, _ in find_cases(given)})

    # A widget nothing is stated of is one case, a value only a rule states is
    # stated, "none" is a statement, `exclusive` is no property.
    check(
        "cases",
        found(snapshots),
        [
            ("caret", "two"),
            ("menu.item.corners", "two"),
            ("menu.item.margin", "one"),
            ("menu.label", "one"),
            ("menu.panel.stroke", "two"),
            ("tag", "two"),
        ],
    )
    # A text that states its colour alone is a text, as the other presets' is.
    check(
        "text",
        found({("two", "light"): two, ("three", "light"): three}),
        [("menu.label.centre_baseline", "three")],
    )
    check("one scheme", found({("one", "light"): one, ("one", "dark"): {**one, "caret": {}}}), [("caret", "one")])
    check("alternatives", alternatives("a.{b,c}.{d,e}"), ["a.b.d", "a.b.e", "a.c.d", "a.c.e"])
    check("above", names("menu.panel", "menu.panel.stroke"), True)
    check("below", names("menu.panel.stroke", "menu.panel"), False)
    check("one segment", names("*.stroke", "menu.panel.stroke"), False)
    check("star", names("*.*.stroke", "menu.panel.stroke"), True)

    def verdict(record: str, findings: str = ""):
        groups, _, errors = read_record(record)
        unnamed, still_open, faults = judge(find_cases(snapshots), groups, unstated_findings(findings))
        return sorted({n for n, _, _ in unnamed}), len(still_open), errors + faults

    whole = (
        '[[reason]]\npresets = ["two"]\nproperties = ["caret", "tag", "menu.{panel.stroke,item}"]\n'
        'row = "x"\nreason = "y"\n'
    )
    rest = '[[reason]]\npresets = ["o*"]\nproperties = ["menu"]\nrow = "x"\nreason = "y"\n'
    check("all named", verdict(whole + rest), ([], 0, []))
    check("none named", verdict(rest)[0], ["caret", "menu.item.corners", "menu.panel.stroke", "tag"])
    check("open", verdict(whole + rest.replace("reason]]", "open]]").replace('row = "x"\nreason', "question")), ([], 1, []))
    finding = '[[entry]]\nrow = "G 1"\npreset = "two"\nscheme = "{}"\nat = "caret.width(NONE)[0]"\nvalue = "unstated"\n'
    above = finding.replace("caret.width", "caret")
    without = whole.replace('"caret", ', "")
    check("a finding is a reason", verdict(without + rest, above.format("light") + above.format("dark")), ([], 0, []))
    check("a finding of one scheme", verdict(without + rest, above.format("light"))[0], ["caret"])
    check("a finding below the case", verdict(without + rest, finding.format("light"))[0], ["caret"])
    both = whole + rest + '[[open]]\npresets = ["two"]\nproperties = ["tag"]\nquestion = "z"\n'
    check("open, all with a reason", len(verdict(both)[2]), 2)
    some = without + rest + '[[open]]\npresets = ["two"]\nproperties = ["*"]\nquestion = "z"\n'
    check("open, one without a reason", verdict(some), ([], 1, []))
    check("a property named for nothing", len(verdict(whole.replace('"tag"', '"tag", "list"') + rest)[2]), 1)
    check("a preset named for nothing", len(verdict(whole.replace('"two"', '"two", "four"') + rest)[2]), 1)
    check("no row", len(verdict(whole.replace('row = "x"\n', "") + rest)[2]), 1)
    check("an empty reason", len(verdict(whole.replace('"y"', '" "') + rest)[2]), 1)
    check("another table", len(verdict(whole + rest + "[[reasons]]\n")[2]), 1)

    facts = load_facts()
    known = facts.FactRows(
        {
            "gnome.md": "| row | what |\n|---|---|\n| E67 | tag |\n| 2.46 | x |\n",
            "measured/gnome-rows.md": "### GN-1: a\n| GN-1.2 | y |\n### GN-2: b\nz\n",
        }
    )
    here = Path("docs-of-the-self-test")
    check("a row", facts.missing("gnome.md E67, 2.46", known, here), None)
    check("a row anywhere", facts.missing("gnome.md GN-1.2; gnome-rows.md GN-2", known, here), None)
    check("no such row", facts.missing("gnome.md E67, E68", known, here), "`gnome.md` has no row `E68`")
    check("no row at all", facts.missing("gnome.md", known, here) is None, False)
    check("no document", facts.missing('spec.md "words"', known, here) is None, False)
    check("below a heading", "GN-1.2" in (known.text("gnome-rows.md", "GN-1") or ""), True)
    check("not below the next", "GN-1.2" in (known.text("gnome-rows.md", "GN-2") or ""), False)

    for failure in failures:
        print(f"self-test: {failure}")
    print(f"self-test: {'FAILED' if failures else 'ok'}")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("--form", action="store_true", help="open groups do not fail")
    parser.add_argument("--cases", metavar="PRESET", help="print the cases of one preset that have no reason")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        return run(args.form, args.cases)
    except InputError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
