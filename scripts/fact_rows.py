"""The corrected presets, the rows of the fact files they are corrected from,
by the document and the id a citation names, and the records that judge them.

Read by scripts/check_preset_citations.py, scripts/check_unstated_properties.py
and scripts/check_contrast.py; it is no program of its own. A preset joins
those checks with its line in CORRECTED. Until then it stands in LATER with the
release that corrects it: a preset with snapshots that is in neither list
fails the two checks that read the snapshots, and so does one in LATER whose
release is the one being checked, or an older one (`uncorrected`).

The fact files are the Markdown files of `docs/todo_vX.Y.Z_correct-values-facts/`
or, after a release, of the same folder in `docs/archive/` (one such folder),
its `measured/` among them. An id names

- a table row whose first cell is the id, or starts with it (`| E29 |`,
  `| R3. §5 "the status …" |`);
- a heading that starts with it (`### MAC-3: the focus ring`), and then
  everything below it up to the next heading of its level, its rows included;
- for an id with a word before its hyphen, a line that starts with it (`GN-85
  is the run whose rows stand in …`);
- a line that starts with its tables in bold (`**K747's tables**: the colour
  …`), and then everything below it up to the next heading or the next such
  line.

Of a row the cells of its `today` and `builder constant` columns are left out,
which say what the preset stated when the row was written, unless the row finds
them right.

A reference is a document's name and the ids after it, joined by `, `, ` and `
or ` to ` (`gnome.md E22`, `measured/macos-rows.md MAC-18.3 to 18.9` names two
rows, its second id completed from the first). An id with a word before a
hyphen (`GN-47`, `W-121`, `MAC-33.5`, `EVENTS-1.3`) is one row in the whole
folder, so it stands where any fact file has it: `windows.md W-45` is the row
of `measured/windows-rows.md` that windows.md's own rows name so. Every other
id (`E29`, `R8`, `2.46`, `107`) is a row of the document named and of no other.

A record (`docs/unstated-properties.toml`, `docs/contrast.toml`) holds
`[[reason]]` and `[[open]]` groups of lists of names (`read_record`), in which
`{a,b}` stands for either.
"""

from __future__ import annotations

import contextlib
import io
import itertools
import re
import tempfile
import tomllib
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

SNAPSHOTS = Path("native-theme/tests/snapshots")
MANIFEST = Path("Cargo.toml")
SCHEMES = ("light", "dark")

# The presets corrected from the fact files, each with its builder in
# native-theme/src/presets/.
CORRECTED: dict[str, str] = {
    "kde-breeze": "kde.rs",
    "adwaita": "adwaita.rs",
    "windows-11": "windows.rs",
    "macos-monterey": "macos.rs",
    "macos-tahoe": "macos.rs",
    "macos-golden-gate": "macos.rs",
}
# The presets with snapshots that are not corrected yet, each with the release
# that corrects it.
LATER: dict[str, str] = {
    "macos-golden-gate": "0.8.4",
    "ios-13": "0.8.5",
    "material-3": "0.8.5",
}

FACT_DIR = re.compile(r"^todo_v\d+\.\d+\.\d+_correct-values-facts$")
ID = r"(?:[A-Z][A-Z0-9]*-)*[A-Z]{0,8}\d+(?:\.\d+)*[a-z]?"
HEADING = re.compile(r"^(#+)\s+(.*)$")
CELL_SPLIT = re.compile(r"(?<!\\)\|")
TODAY = re.compile(r"(?:value |the crate )?today$|builder constant")
RIGHT = re.compile(r"(?:the same|RIGHT|FIXED ALREADY)\b")
ROW_ID = re.compile(rf"^({ID})(?:[., ]|$)")
HEADING_ID = re.compile(rf"^({ID})\b")
DOCUMENT = re.compile(r"(?<![\w/.-])((?:measured/)?[a-z][a-z-]*\.md)")
# An id after a document or another id, and no upstream file (`E1.scss`), no
# size (`8 px`).
NEXT_ID = re.compile(rf"^(,? and |, | to | )({ID})(?=[\s,;:.)'\"\]]|$)(?!\s(?:px|%|pt|ms|of|high|wide)\b)(?!\.[a-z])")
HYPHENED = re.compile(r"^[A-Z][A-Z0-9]*-")
TABLES_OF = re.compile(rf"^\*\*({ID})'s tables?\*\*")
BARE_ID = re.compile(r"(?<![\w./-])((?:GN|W|MAC|MAC-[A-Z]+|F2[A-Z]|EVENTS|MENUS|TEXT|TEXTC|RUNA)-\d+(?:\.\d+)*[a-z]?)(?![\w-])")


class InputError(Exception):
    """An input a check cannot read."""


def stated(cells: list[str], header: list[str]) -> str:
    """A row without the cells of what the preset said on the day the row was
    written (`today`, `builder constant`), which are no fact; with them where
    its verdict finds them right, since its fact then reads "the same"."""
    if any(RIGHT.match(cell.strip()) for cell in cells):
        return "|".join(cells)
    return "|".join(cell for cell, name in itertools.zip_longest(cells, header, fillvalue="") if not TODAY.match(name))


def index(text: str) -> dict[str, str]:
    """Each id of a fact file with the text of its rows and headings."""
    found: dict[str, list[str]] = defaultdict(list)
    header: list[str] | None = None
    open_headings: list[tuple[int, str]] = []
    tables_of: str | None = None
    for line in text.splitlines():
        m = HEADING.match(line)
        if m or TABLES_OF.match(line):
            tables = TABLES_OF.match(line)
            tables_of = tables.group(1) if tables else None
        if tables_of is not None:
            found[tables_of].append(line)
        if not line.startswith("|"):
            header = None
        if m:
            level = len(m.group(1))
            open_headings = [h for h in open_headings if h[0] < level]
            for _, above in open_headings:
                found[above].append(line)
            named = HEADING_ID.match(m.group(2).replace("`", ""))
            if named:
                open_headings.append((level, named.group(1)))
                found[named.group(1)].append(line)
            continue
        if line.startswith("|"):
            cells = CELL_SPLIT.split(line)
            if header is None:
                header = [cell.strip() for cell in cells]
            line = stated(cells, header)
            named = ROW_ID.match(re.sub(r"[`*]", "", cells[1]).strip()) if len(cells) > 1 else None
            if named:
                found[named.group(1)].append(line)
        elif (named := HEADING_ID.match(line)) and HYPHENED.match(named.group(1)):
            found[named.group(1)].append(line)
        for _, above in open_headings:
            found[above].append(line)
    return {key: "\n".join(lines) for key, lines in found.items()}


class FactRows:
    """The fact files' rows: `files` maps a file's path inside the folder
    (`gnome.md`, `measured/gnome-rows.md`) to its text."""

    def __init__(self, files: dict[str, str]):
        if not files:
            raise InputError("no fact file")
        self.files = {name: index(text) for name, text in files.items()}
        self.paths: dict[str, str] = {name: name for name in self.files}
        for name in self.files:
            self.paths.setdefault(name.rsplit("/", 1)[-1], name)

    def knows(self, document: str) -> bool:
        return document in self.paths

    def text(self, document: str, row: str) -> str | None:
        """The text of the row `row` of `document`, None where none is."""
        path = self.paths.get(document)
        if path is not None and row in self.files[path]:
            return self.files[path][row]
        if HYPHENED.match(row):
            return self.anywhere(row)
        return None

    def anywhere(self, row: str) -> str | None:
        """The text of a row whose id is one in the whole folder."""
        found = [rows[row] for rows in self.files.values() if row in rows]
        return "\n".join(found) if found else None

    def references(self, text: str) -> list[tuple[str, str]]:
        """The rows `text` names, each its document and its id."""
        out: list[tuple[str, str]] = []
        for m in DOCUMENT.finditer(text):
            document = m.group(1)
            if not self.knows(document):
                continue
            at = m.end()
            last: str | None = None
            while n := NEXT_ID.match(text[at:]):
                row = n.group(2)
                if last is not None and self.text(document, row) is None:
                    # `MAC-18.3 to 18.9`, `MAC-CTL-9.1, 9.2`: the word of the id before.
                    word = re.match(r"(?:[A-Z][A-Z0-9]*-)+", last)
                    if word and re.match(r"\d+(?:\.\d+)*$", row):
                        row = word.group(0) + row
                out.append((document, row))
                last = row
                at += n.end()
        return out

    def bare(self, text: str) -> list[str]:
        """The hyphened ids `text` names, with a document's name or without."""
        return BARE_ID.findall(text)


def folder(docs: Path) -> Path:
    found = [
        path
        for root in (docs, docs / "archive")
        if root.is_dir()
        for path in sorted(root.iterdir())
        if path.is_dir() and FACT_DIR.match(path.name)
    ]
    if len(found) != 1:
        raise InputError(f"{docs}: {len(found)} folders of fact files, not one")
    return found[0]


def load(docs: Path) -> FactRows:
    root = folder(docs)
    return FactRows(
        {str(path.relative_to(root)): read(path) for path in sorted(root.glob("**/*.md"))}
    )


def missing(reference: str, rows: FactRows, docs: Path) -> str | None:
    """Why `reference`, a record's `row`, names nothing, None where it does:
    the rows of a fact file (`gnome.md E67`), or words a document of docs/ or
    docs/archive/ holds, in double quotes (`x-spec.md "Not built"`), several
    joined by `; `."""
    for part in reference.split("; "):
        quoted = re.match(r'^([\w.-]+\.md) "([^"]+)"$', part)
        if quoted:
            name, words = quoted.groups()
            texts = [read(p) for p in (docs / name, docs / "archive" / name) if p.is_file()]
            if not texts:
                return f"no document `{name}` in docs/ or docs/archive/"
            if not any(words in " ".join(text.split()) for text in texts):
                return f"`{name}` does not hold the words \"{words}\""
            continue
        named = rows.references(part)
        if not named:
            return f"`{part}` names no row of the fact files"
        for document, row in named:
            if rows.text(document, row) is None:
                return f"`{document}` has no row `{row}`"
    return None


def read(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        raise InputError(f"{path}: {e}") from e


def toml(path: Path, text: str) -> dict:
    try:
        return tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise InputError(f"{path}: {e}") from e


def workspace_version() -> str:
    version = toml(MANIFEST, read(MANIFEST)).get("workspace", {}).get("package", {}).get("version")
    if not isinstance(version, str):
        raise InputError(f"{MANIFEST}: no workspace version")
    return version


def order(version: str) -> tuple[int, ...]:
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise InputError(f"`{version}` is no version X.Y.Z")
    return tuple(int(part) for part in version.split("."))


def uncorrected(snapshots: Path, corrected: dict[str, str], later: dict[str, str], release: str | None) -> list[str]:
    """What is wrong with the two lists against the presets that have
    snapshots (`<preset>.light.json`) and, in a release's check, against its
    version."""
    found = {path.name.split(".")[0] for scheme in SCHEMES for path in snapshots.glob(f"*.{scheme}.json")}
    listed = corrected.keys() | later.keys()
    faults = [f"{name} has snapshots and stands neither in CORRECTED nor in LATER" for name in sorted(found - listed)]
    faults += [f"{name} stands in a list and has no snapshot" for name in sorted(listed - found)]
    faults += [f"{name} stands in both lists" for name in sorted(corrected.keys() & later.keys())]
    if release is not None:
        faults += [
            f"{name} is to be corrected in {due} and is not: this check does not read it"
            for name, due in later.items()
            if order(due) <= order(release)
        ]
    return [f"scripts/fact_rows.py: {fault}" for fault in faults]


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


@dataclass
class Group:
    """A `[[reason]]` or an `[[open]]` of a record. A check says in its own
    `covers` which of its cases a group names."""

    place: str
    open: bool
    lists: dict[str, list[str]]
    text: str
    row: str

    def covers(self, case) -> bool:
        raise NotImplementedError

    def unused(self, cases) -> list[str]:
        """The names of the group that, with its other lists, name no case."""
        cases = [case for case in cases if self.covers(case)]
        return [
            one
            for key, names in self.lists.items()
            for one in names
            if not any(type(self)(**{**self.__dict__, "lists": {**self.lists, key: [one]}}).covers(c) for c in cases)
        ]


def read_record(
    path: Path, text: str, make: type[Group], lists: tuple[str, ...], optional: tuple[str, ...] = ()
) -> tuple[list[Group], list[str]]:
    """A record's groups and what is out of form: each holds its `lists` of
    names (the `optional` ones where it needs them) and, a reason, `row` and
    `reason`, an open group `question`."""
    data = toml(path, text)
    errors = [f"{path}: `{table}` is no table of the record" for table in sorted(set(data) - {"reason", "open"})]
    groups: list[Group] = []
    for kind, fields in (("reason", ("row", "reason")), ("open", ("question",))):
        for n, entry in enumerate(data.get(kind, []), 1):
            place = f"[[{kind}]] {n}"
            wanted = {*lists, *fields}
            if set(entry) - set(optional) != wanted:
                odd = ", ".join(sorted((set(entry) - set(optional)) ^ wanted))
                errors.append(f"{place}: has to hold {', '.join(sorted(wanted))} and nothing else (see: {odd})")
                continue
            held = {key: entry[key] for key in (*lists, *optional) if key in entry}
            if not all(isinstance(x, list) and x and all(isinstance(y, str) and y for y in x) for x in held.values()):
                errors.append(f"{place}: {', '.join(held)} are lists of names")
                continue
            place += f" ({', '.join(held[key][0] for key in lists[:2])})"
            if not all(isinstance(entry[f], str) and entry[f].strip() for f in fields):
                errors.append(f"{place}: {' and '.join(fields)} cannot be empty")
                continue
            names = {key: list(itertools.chain.from_iterable(map(alternatives, x))) for key, x in held.items()}
            groups.append(make(place, kind == "open", names, entry[fields[-1]], entry.get("row", "")))
    return groups, errors


def missing_rows(groups: list[Group], docs: Path) -> list[str]:
    """The rows the reasons name that do not exist."""
    known = load(docs)
    return [
        f"{group.place}: {why}" for group in groups if not group.open and (why := missing(group.row, known, docs))
    ]


@dataclass(frozen=True)
class Finding:
    """An entry of docs/value-findings.toml whose value is "unstated"."""

    property: str
    states: str
    preset: str | None
    scheme: str | None

    def of(self, preset: str, scheme: str) -> bool:
        return self.preset in (None, preset) and self.scheme in (None, scheme)


def unstated_findings(path: Path, text: str) -> list[Finding]:
    """The entries whose value is "unstated", each with its property without
    its states (`min_size[0]` is `min_size.width`) and the states, empty at
    rest. An entry with no preset or no scheme is of every one."""
    out = []
    for entry in toml(path, text).get("entry", []):
        if entry.get("value") == "unstated" and "at" in entry:
            asked = re.search(r"\(([^)]*)\)", entry["at"])
            at = re.sub(r"\([^)]*\)", "", entry["at"])
            at = re.sub(r"(_size)\[([01])\]$", lambda m: m.group(1) + (".width", ".height")[int(m.group(2))], at)
            states = "" if asked is None or asked.group(1) == "NONE" else asked.group(1)
            out.append(Finding(re.sub(r"\[\d+\]", "", at), states, entry.get("preset"), entry.get("scheme")))
    return out


def exit_code(files: dict[str, str], call) -> tuple[int, str]:
    """What a check's run gives in a repository of these files alone, and
    what it prints: for the checks' self-tests."""
    said = io.StringIO()
    with tempfile.TemporaryDirectory() as folder, contextlib.chdir(folder), contextlib.redirect_stdout(said):
        for name, text in files.items():
            path = Path(name)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        try:
            return call(), said.getvalue()
        except InputError as e:
            return 2, str(e)
