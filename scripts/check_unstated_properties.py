#!/usr/bin/env python3
"""A property one corrected preset leaves out and another states has a reason.

Check 4 of the rationale's C7 (docs/todo_v0.8.3_correct-values-rationale.md).
Run from the repository root:

    python3 -I scripts/check_unstated_properties.py                # a release, of Cargo.toml's version
    python3 -I scripts/check_unstated_properties.py --version 0.8.4  # a release, before the version is set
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
or any of its rules does. `"none"` is a statement; null, `{}` and `[]` are
nothing. Which states a rule names is the value's matter, not this check's.

- A part or a widget a preset states nothing of is one case, under its own
  name (`breadcrumb`), not one for each of its properties.
- A property a preset states in part is a case of its own kind for what is
  left out: a side of a padding or a margin (`button.body.padding.top`), a
  dimension of a least or a greatest size (`dialog.panel.min_size.height`),
  and the value at rest where the preset states the property by rules alone
  and another preset's base states it (`toolbar.button.fill.rest`).
- A text's family, size, weight, style, width, spacing, line height and
  colour are one property, `text`: what a text leaves out of them it takes
  from the body's text (`Typography`), so nothing of them is missing where
  one is stated. Its colour the model gives from nowhere: scripts/check_contrast.py
  asks for a text whose colour is not stated.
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
  `{a,b}` for either. What is left out of a property stated in part is named
  whole, its last segment too (`*.*.padding.{top,bottom}`, `*.*.fill.rest`):
  a name above it does not stand for it.

`[[reason]]` has, beside them, `row`, the fact, and `reason`, what it says in
a few words. A row is a fact file's, `gnome.md E67`, or a document's words in
double quotes, `todo_v0.8.4_desktops-spec.md "Not built"`; several are joined
by `; `. An entry of docs/value-findings.toml whose value is "unstated" at
rest is a reason already and is not written again.

`[[open]]` has `question`: no fact was found, and this is what has to be read
or decided. It is a finding, not a reason: it fails the release check. It may
name its properties widely: a case that has a reason is not open.

What fails
----------
- a case that no reason and no open group names: with `--form` too, so a
  property nobody thought of stops CI on the day it is added;
- a group that is out of form, a row that does not exist, and a preset or a
  property of a group that names no case any more, `--form` too;
- a preset with snapshots that no list of scripts/fact_rows.py names,
  `--form` too, and one that this release or an earlier one was to correct:
  in the release check;
- an open group: in the release check only. `--form` prints how many cases
  are open.
"""

from __future__ import annotations

import argparse
import fnmatch
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `-I` leaves it out

import fact_rows as facts  # noqa: E402
from fact_rows import SCHEMES, InputError, read  # noqa: E402

RECORD = Path("docs/unstated-properties.toml")
FINDINGS = Path("docs/value-findings.toml")
DOCS = Path("docs")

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
# The properties that can be stated in part: by side, by dimension.
SIDES = {"padding", "margin"}
DIMENSIONS = {"min_size", "max_size"}
# The last segment of what is left out of a property stated in part.
IN_PART = {"top", "right", "bottom", "left", "width", "height", "rest"}

Property = tuple[str, ...]
# A case: a property, the preset that leaves it out, and in which scheme.
Case = tuple[str, str, str]


def nothing(value) -> bool:
    return value is None or value == {} or value == []


def held(key: str, value) -> set[str]:
    """The sides or the dimensions a value states."""
    if key in SIDES and isinstance(value, dict):
        return {side for side, room in value.items() if room is not None}
    if key in DIMENSIONS and isinstance(value, list):
        return {name for name, size in zip(("width", "height"), value) if not nothing(size) and size != "none"}
    return set()


def bodies(path: Property, value: dict) -> dict[str, set[str]]:
    """What a part with rules states, in its base or in any rule: each
    property with its sides or dimensions, and `rest` where the base states
    it."""
    stated: dict[str, set[str]] = defaultdict(set)
    found = [(value["base"], True)] + [
        (rule[path[-1]], False) for rule in value.get("rules", []) if isinstance(rule.get(path[-1]), dict)
    ]
    for body, rest in found:
        for key, inner in body.items():
            if not nothing(inner):
                stated[key] |= held(key, inner) | ({"rest"} if rest else set())
    return stated


def parts(snapshot: dict) -> dict[Property, dict[str, set[str]] | None]:
    """Each field of a snapshot by its path, with the properties it states
    where it is a part and None where it is a plain value."""
    out: dict[Property, dict[str, set[str]] | None] = {}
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
                out[path] = bodies(path, {"base": value})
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
            for name, held_of in stated.items():
                if name in NOT_COMPARED:
                    continue
                whole = path + ("text" if path in texts and name in TEXT else name,)
                properties |= {whole, *(whole + (one,) for one in held_of)}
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


def names(pattern: str, name: str) -> bool:
    """Whether a group's property (one alternative) is `name` or above it;
    what is left out of a property stated in part it has to name whole."""
    wanted, given = pattern.split("."), name.split(".")
    least = len(given) if len(given) == 4 and given[-1] in IN_PART else 1
    return least <= len(wanted) <= len(given) and all(
        fnmatch.fnmatchcase(part, one) for one, part in zip(wanted, given)
    )


class Group(facts.Group):
    def covers(self, case: Case) -> bool:
        return any(fnmatch.fnmatchcase(case[1], p) for p in self.lists["presets"]) and any(
            names(one, case[0]) for one in self.lists["properties"]
        )


def read_record(text: str) -> tuple[list[facts.Group], list[str]]:
    return facts.read_record(RECORD, text, Group, ("presets", "properties"))


def judge(
    cases: set[Case], groups: list[facts.Group], findings: list[facts.Finding]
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
            not finding.states
            and finding.of(preset, scheme)
            and (names(finding.property, name) or f"{finding.property}.rest" == name)
            for finding in findings
        )
        if reasons or written:
            continue
        for group in questions:
            still_open[group.place].append(case)
        if not questions:
            unnamed.append(case)
    for group in groups:
        left = still_open[group.place] if group.open else cases
        without = " without a reason" if group.open else ""
        for one in group.unused(left):
            errors.append(f"{group.place}: `{one}` names no case{without} any more")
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


def run(form_only: bool, one: str | None, version: str | None = None, lists=(facts.CORRECTED, facts.LATER)) -> int:
    corrected, later = lists
    presets = list(corrected)
    if one is not None and one not in presets:
        raise InputError(f"{one} is no corrected preset ({', '.join(presets)})")
    snapshots = {}
    for preset in presets:
        for scheme in SCHEMES:
            path = facts.SNAPSHOTS / f"{preset}.{scheme}.json"
            try:
                snapshots[preset, scheme] = json.loads(read(path))
            except json.JSONDecodeError as e:
                raise InputError(f"{path}: {e}") from e
    cases = find_cases(snapshots)
    groups, errors = read_record(read(RECORD))
    errors += facts.missing_rows(groups, DOCS)
    release = None if form_only else version or facts.workspace_version()
    errors += facts.uncorrected(facts.SNAPSHOTS, corrected, later, release)
    unnamed, still_open, faults = judge(cases, groups, facts.unstated_findings(FINDINGS, read(FINDINGS)))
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
    print(f"not read: {', '.join(f'{name} (to be corrected in {due})' for name, due in later.items()) or 'none'}")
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
                "base": {"fill": "none", "padding": {"top": 1.0}, "min_size": [4.0, "none"]},
                "rules": [{"states": ["HOVER"], "item": {"corners": 4.0, "stroke": "none", "padding": {"left": 2.0}}}],
            },
        },
    }
    two = {
        "preset": {"preset": "two"},
        "caret": {"width": None, "fade_ms": None},
        "tag": {"container": None, "gap": None},
        "menu": {
            "panel": {"fill": "#ffffff", "stroke": None},
            "item": {
                "base": {"fill": "none", "margin": 1.0, "padding": {"top": 1.0}, "stroke": "none", "min_size": [4.0, 5.0]}
            },
            "label": {"base": {"color": "#111111", "centre_baseline": 3.0}},
        },
    }
    three = {**two, "menu": {**two["menu"], "label": {"base": {"color": "#111111"}}}}
    snapshots = {("one", s): one for s in SCHEMES} | {("two", s): two for s in SCHEMES}

    def found(given) -> list[tuple[str, str]]:
        return sorted({(name, preset) for name, preset, _ in find_cases(given)})

    # A widget nothing is stated of is one case, "none" is a statement,
    # `exclusive` is no property; a side, a dimension and a value at rest that
    # are left out of what is stated are cases of their own.
    check(
        "cases",
        found(snapshots),
        [
            ("caret", "two"),
            ("menu.item.corners", "two"),
            ("menu.item.margin", "one"),
            ("menu.item.min_size.height", "one"),
            ("menu.item.padding.left", "two"),
            ("menu.item.stroke.rest", "one"),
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
    check("alternatives", facts.alternatives("a.{b,c}.{d,e}"), ["a.b.d", "a.b.e", "a.c.d", "a.c.e"])
    check("above", names("menu.panel", "menu.panel.stroke"), True)
    check("below", names("menu.panel.stroke", "menu.panel"), False)
    check("one segment", names("*.stroke", "menu.panel.stroke"), False)
    check("star", names("*.*.stroke", "menu.panel.stroke"), True)
    check("above what is left out in part", names("menu.panel.padding", "menu.panel.padding.top"), False)
    check("what is left out in part", names("*.*.padding.*", "menu.panel.padding.top"), True)

    def verdict(record: str, findings: str = ""):
        groups, errors = read_record(record)
        unnamed, still_open, faults = judge(find_cases(snapshots), groups, facts.unstated_findings(FINDINGS, findings))
        return sorted({n for n, _, _ in unnamed}), len(still_open), errors + faults

    whole = (
        '[[reason]]\npresets = ["two"]\nproperties = ["caret", "tag", "menu.{panel.stroke,item,item.padding.left}"]\n'
        'row = "x"\nreason = "y"\n'
    )
    rest = '[[reason]]\npresets = ["o*"]\nproperties = ["menu", "menu.item.{min_size.height,stroke.rest}"]\nrow = "x"\nreason = "y"\n'
    check("all named", verdict(whole + rest), ([], 0, []))
    check("none named", verdict(rest)[0], ["caret", "menu.item.corners", "menu.item.padding.left", "menu.panel.stroke", "tag"])
    check("open", verdict(whole + rest.replace("reason]]", "open]]").replace('row = "x"\nreason', "question")), ([], 1, []))
    finding = '[[entry]]\nrow = "G 1"\npreset = "two"\nscheme = "{}"\nat = "caret.width(NONE)[0]"\nvalue = "unstated"\n'
    above = finding.replace("caret.width", "caret")
    without = whole.replace('"caret", ', "")
    check("a finding is a reason", verdict(without + rest, above.format("light") + above.format("dark")), ([], 0, []))
    check("a finding of one scheme", verdict(without + rest, above.format("light"))[0], ["caret"])
    check("a finding of a state", verdict(without + rest, above.replace("NONE", "HOVER"))[0], ["caret"])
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

    def ran(form_only: bool, record: str, later: dict[str, str], version: str | None = None, more=()) -> int:
        """The exit code over the two presets and a third."""
        files = {"Cargo.toml": '[workspace.package]\nversion = "0.8.3"\n', str(FINDINGS): "", str(RECORD): record}
        files["docs/todo_v0.8.3_correct-values-facts/gnome.md"] = "| row | what |\n| E67 | tag |\n"
        for name, snapshot in (("one", one), ("two", two), ("three", three)):
            for scheme in SCHEMES:
                files[str(facts.SNAPSHOTS / f"{name}.{scheme}.json")] = json.dumps(snapshot)
        lists = ({"one": "", "two": ""}, later)
        return facts.exit_code(files, lambda: run(form_only, None, version, lists))[0]

    judged = (whole + rest).replace('row = "x"', 'row = "gnome.md E67"')
    asked = judged.replace("reason]]", "open]]", 1).replace('row = "gnome.md E67"\nreason', "question", 1)
    later = {"three": "0.8.4"}
    check("a release, all judged", ran(False, judged, later), 0)
    check("a release, an open group", ran(False, asked, later), 1)
    check("the form, an open group", ran(True, asked, later), 0)
    check("the form, a case named nowhere", ran(True, judged.replace('"tag", ', ""), later), 1)
    check("the form, a row that does not exist", ran(True, judged.replace("E67", "E68"), later), 1)
    check("the release that corrects a preset", ran(False, judged, later, "0.8.4"), 1)
    check("the form in that release", ran(True, judged, later, "0.8.4"), 0)
    check("a preset in no list", ran(True, judged, {}), 1)
    check("a preset in both lists", ran(True, judged, {**later, "one": "0.8.4"}), 1)
    check("a preset without a snapshot", ran(True, judged, {**later, "four": "0.8.4"}), 1)
    check("a record that is no TOML", ran(True, "[[", later), 2)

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
    parser.add_argument("--version", help="the release checked, where it is not Cargo.toml's")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        return run(args.form, args.cases, args.version)
    except InputError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
