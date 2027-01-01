"""The corrected presets, and the rows of the fact files they are corrected
from, by the document and the id a citation names.

Read by scripts/check_preset_citations.py, scripts/check_unstated_properties.py
and scripts/check_contrast.py, which load it beside themselves; it is no
program of its own. A preset joins those checks with its line in CORRECTED.

The fact files are the Markdown files of `docs/todo_vX.Y.Z_correct-values-facts/`
or, after a release, of the same folder in `docs/archive/` (one such folder),
its `measured/` among them. An id names

- a table row whose first cell is the id, or starts with it (`| E29 |`,
  `| R3. §5 "the status …" |`);
- a heading that starts with it (`### MAC-3: the focus ring`), and then
  everything below it up to the next heading of its level, its rows included;
- for an id with a word before its hyphen, a line that starts with it (`GN-85
  is the run whose rows stand in …`).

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
"""

from __future__ import annotations

import itertools
import re
from collections import defaultdict
from pathlib import Path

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
BARE_ID = re.compile(r"(?<![\w./-])((?:GN|W|MAC|MAC-[A-Z]+|F2[A-Z]|EVENTS|MENUS|TEXT|TEXTC|RUNA)-\d+(?:\.\d+)*[a-z]?)(?![\w-])")


class FactError(Exception):
    """Fact files that cannot be read."""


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
    for line in text.splitlines():
        m = HEADING.match(line)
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
            raise FactError("no fact file")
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
        raise FactError(f"{docs}: {len(found)} folders of fact files, not one")
    return found[0]


def load(docs: Path) -> FactRows:
    root = folder(docs)
    return FactRows(
        {str(path.relative_to(root)): path.read_text(encoding="utf-8") for path in sorted(root.glob("**/*.md"))}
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
            texts = [p.read_text(encoding="utf-8") for p in (docs / name, docs / "archive" / name) if p.is_file()]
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
