"""Whether the sources a builder's citation names hold the value below it.

Read by scripts/check_preset_citations.py; it is no program of its own.

A citation's sources are

- the rows it names of the fact files (scripts/fact_rows.py);
- the rows of docs/platform-facts.md: of the sections it names, those whose
  property is a key of the citation or a name in its words (`hover_color`),
  read in the column of the builder's platform; a cell that points to another
  property (`← defaults.accent_color`, `≈ font.size`) is read with the cell it
  points to. With no section named, no row is read;
- the readings of the OS probe (docs/evidence/os-probe/*/os-probe-*/probe.toml)
  of a name the citation's words hold (`windowBackgroundColor`, `AccentDark1`),
  on the builder's platform, whatever the version and the appearance;
- the citation's own words: a value it works out (`34 less the padding of 12:
  22`) stands in them, with what it is worked out from.

The value is what the code beside the citation writes as a literal: a colour
(`srgb8(0x…)`, `0x…` and `Color::new` of four numbers) or a number. A name in
the code stands for a value cited where it is defined. A 2 that multiplies or
divides (`2.0 * PADDING`, `height / 2.0`) is not looked for, which is the
arithmetic of two sides and of halves.

A colour is held where its `#rrggbb` stands, or its channels as `r, g, b`, and
its alpha beside it: in the same `#rrggbbaa` or `#aarrggbb`, or as a number of
the source, a share, a percentage or of 255. An opaque colour is not held by a
colour the source gives an alpha (`#3daee9 at alpha 0.2`), and where the
citation's words name the colour they alone decide it. A number is held where
it stands, or as a percentage of a share below 1, or as a font weight's word
(`bold`); zero, and a colour of alpha zero, where a 0 or a word for it stands
too (`ZERO`: "none", "square", "no shadow").
"""

from __future__ import annotations

import itertools
import re
import tomllib
from collections import defaultdict
from pathlib import Path

from fact_rows import alternatives

# The words a source has for a font's weight.
WEIGHTS: dict[float, tuple[str, ...]] = {
    400.0: ("regular", "normal"),
    500.0: ("medium",),
    600.0: ("semibold",),
    700.0: ("bold",),
}

# A builder's column in docs/platform-facts.md and its platform's name in the
# OS probe's folders.
PLATFORM: dict[str, tuple[str, tuple[str, ...]]] = {
    "kde.rs": ("KDE", ()),
    "adwaita.rs": ("GNOME", ()),
    "windows.rs": ("Windows", ("os-probe-windows",)),
    "macos.rs": ("macOS", ("os-probe-macos", "os-probe-xcode")),
}

CELL_SPLIT = re.compile(r"(?<!\\)\|")
HEADING = re.compile(r"^#{2,5}\s+(?:Chapter )?(\d+(?:\.\d+)*)?")
SECTIONS = re.compile(r"§(\d+(?:\.\d+)*)")
POINTS_TO = re.compile(r"[←≈]\s*`?(?:defaults\.)?([a-z_.]+)")
NAME = re.compile(r"\b[a-z][a-z_]*(?:[._][a-z]+)+\b|(?<=`)[a-z][a-z_]*(?=`)")
PROBE_NAME = re.compile(r"\b[A-Za-z][a-z]+(?:[A-Z][A-Za-z0-9]*)+\b")
KEY = re.compile(r"`([a-z_{][a-z0-9_.{},]*)`")
HEX = re.compile(r"\b0x([0-9a-fA-F_]+)")
COLOR_NEW = re.compile(r"\bColor::new\(\s*([\d.]+),\s*([\d.]+),\s*([\d.]+),\s*([\d.]+),?\s*\)")
IDENTIFIER = re.compile(r"\b[A-Za-z_]\w*")
TWO_SIDES = re.compile(r"[*/]\s*2\.0(?:_f32)?(?![\d\w])|(?<![\w.])2\.0(?:_f32)?\s*\*")
ZERO = re.compile(
    r"\b(?:none|nothing|zero|square|transparent|flush|without|at once|instantly|immediately)\b"
    r"|\bno (?:\w+ ){0,3}?(?:room|space|gap|inset|padding|margin|shadow|stroke|line|radius|corners?|fill|blur|offset"
    r"|spread|fade|border|outline|motion|animation|transition)\b"
    r"|(?<![\w#.-])0(?:\.0+)?(?![\w.]*\w)"
)
# What follows a colour that is given an alpha: `at alpha 0.2`, `(L) at 13/255`,
# `) at 77`, `/ 5%`, `15 %`.
ALPHA_AFTER = re.compile(
    r"^[`*)\s]*(?:,\s*|\(\s*|/\s*)?(?:(?:\((?:l|d|light|dark)\)|in (?:light|dark))[,\s]*)*"
    r"(?:(?:at|with|of)\s+)?(?:an?\s+)?"
    r"(?:(?!full)(?:\w+ )?(?:alpha|opacity)\b|0?\.\d+\b|\d+/\d+\b|(?!100\b)\d{1,2}(?:\.\d+)?\s?%)"
    r"|^\) at \d+\b"
)
LENGTH = re.compile(r";\s*\d+\]")
LITERAL = re.compile(r"(?<![\w.])(\d+(?:\.\d+)?)(?:_?(?:f32|f64|u\d+|i\d+))?(?![\w.]*\w)")
NUMBER = re.compile(r"(?<![\w#.])(\d+(?:\.\d+)?)")


class ProbeError(Exception):
    """An OS probe's file that cannot be read."""


class Color(str):
    """A colour the code writes, `rrggbbaa`."""


def literals(code: str) -> list[Color | float]:
    """The colours and numbers `code` writes."""
    out: list[Color | float] = []

    def color(m: re.Match) -> str:
        channels = [float(part) for part in m.groups()]
        out.append(Color("".join(f"{round(channel * 255):02x}" for channel in channels)))
        return " "

    def hexadecimal(m: re.Match) -> str:
        out.append(Color(m.group(1).replace("_", "").lower().rjust(8, "0")))
        return " "

    rest = HEX.sub(hexadecimal, COLOR_NEW.sub(color, code))
    rest = TWO_SIDES.sub(" ", LENGTH.sub("]", rest))
    rest = IDENTIFIER.sub("", rest)
    out.extend(float(m.group(1)) for m in LITERAL.finditer(rest))
    return out


def places(text: str, rgb: str) -> list[str]:
    """What follows each place a lower-case `text` names the colour `rgb` in
    without an alpha of two digits."""
    red, green, blue = (int(rgb[i : i + 2], 16) for i in (0, 2, 4))
    forms = [rf"#{rgb}(?![0-9a-f])", rf"\b{red}[ ,]+{green}[ ,]+{blue}\b"]
    forms += {"ffffff": [r"\bwhite\b"], "000000": [r"\bblack\b"]}.get(rgb, [])
    return [text[m.end() : m.end() + 60] for form in forms for m in re.finditer(form, text)]


def holds(text: str, value: Color | float) -> bool:
    """Whether `text` holds `value`, as the docstring above says."""
    text = text.lower().replace("\u2212", "-")
    numbers = {float(n) for n in NUMBER.findall(text)}
    if not isinstance(value, Color):
        return (
            value in numbers
            or (0 < value < 1 and round(value * 100, 6) in numbers)
            or any(re.search(rf"\b{word}\b", text) for word in WEIGHTS.get(value, ()))
            or (value == 0 and ZERO.search(text) is not None)
        )
    rgb, alpha = value[:6], int(value[6:], 16)
    if f"#{value}" in text or f"#{value[6:]}{rgb}" in text:
        return True
    named = places(text, rgb)
    if alpha == 255:
        return any(not ALPHA_AFTER.match(after) for after in named)
    if alpha == 0 and ZERO.search(text):
        return True
    shares = (share for n in numbers for share in (n, n / 100, n / 255) if 0 < share <= 1)
    return bool(named) and any(abs(share * 255 - alpha) <= 0.5001 for share in shares)


def names_colour(text: str, rgb: str) -> bool:
    """Whether `text` names the colour `rgb`, at any alpha."""
    text = text.lower()
    return re.search(rf"#(?:[0-9a-f]{{2}})?{rgb}", text) is not None or bool(places(text, rgb))


def standing(rows: str, words: str, value: Color | float) -> str | None:
    """Where `value` stands: in a citation's `rows`, in its `words` alone, or
    nowhere."""
    if isinstance(value, Color) and value.endswith("ff") and names_colour(words, value[:6]) and not holds(words, value):
        return None
    return "row" if holds(rows, value) else "words" if holds(words, value) else None


def properties(keys: str, words: str) -> set[str]:
    """The names a row of docs/platform-facts.md may have for a citation's
    keys and the names in its words: each and the runs of its parts
    (`text_scale.caption.size` is the row `caption`)."""
    names = [name for key in KEY.findall(keys) for name in alternatives(key)] + NAME.findall(words)
    out: set[str] = set()
    for name in names:
        parts = name.split(".")
        for start, end in itertools.combinations(range(len(parts) + 1), 2):
            run = ".".join(parts[start:end])
            out.add(run)
            out.add(re.sub(r"\.(?:top|bottom)$", "_vertical", run))
            out.add(re.sub(r"\.(?:left|right)$", "_horizontal", run))
    return out


class PlatformFacts:
    """docs/platform-facts.md's tables with a column for each platform."""

    def __init__(self, text: str):
        # section -> property -> column -> cell
        self.sections: dict[str, dict[str, dict[str, str]]] = defaultdict(lambda: defaultdict(dict))
        section = ""
        header: list[str] | None = None
        for line in text.splitlines():
            m = HEADING.match(line)
            if m or line.startswith("#"):
                section, header = (m.group(1) or "") if m else "", None
                continue
            if not line.startswith("|"):
                header = None
                continue
            cells = [cell.strip() for cell in CELL_SPLIT.split(line.strip())[1:-1]]
            if header is None:
                header = [cell.split(" ")[0] for cell in cells]
                continue
            if set(line) <= set("|-: ") or not cells:
                continue
            for name in re.findall(r"`([^`]+)`", cells[0]) or [cells[0]]:
                row = self.sections[section][name.removeprefix("defaults.")]
                for column, cell in zip(header[1:], cells[1:]):
                    row[column] = f"{row.get(column, '')} {cell}"

    def cell(self, name: str, column: str, depth: int = 0) -> str:
        """The cells of `name` in the shared defaults' sections (§2.1)."""
        return " ".join(
            self.followed(rows[name].get(column, ""), column, depth)
            for section, rows in self.sections.items()
            if section.startswith("2.1.") and name in rows
        )

    def followed(self, text: str, column: str, depth: int = 0) -> str:
        """A cell and the cells it points to."""
        if depth == 4:
            return text
        for m in POINTS_TO.finditer(text):
            name = m.group(1).strip(".")
            text += " " + (
                self.cell(name, column, depth + 1) or self.cell(name.split(".", 1)[-1], column, depth + 1)
            )
        return text

    def text(self, keys: str, source: str, column: str) -> str:
        """The cells a citation names."""
        if "platform-facts.md" not in source:
            return ""
        wanted = properties(keys, source)
        out = []
        for cited in SECTIONS.findall(source):
            for section, rows in self.sections.items():
                if section == cited or section.startswith(f"{cited}."):
                    out.extend(
                        self.followed(row.get(column, ""), column) for name, row in rows.items() if name in wanted
                    )
        return " ".join(out)


def probe_readings(evidence: Path) -> dict[str, dict[str, str]]:
    """The OS probe's readings that are a colour or a number, by the probe's
    folder name and the reading's own name."""
    out: dict[str, dict[str, str]] = defaultdict(lambda: defaultdict(str))

    def walk(folder: str, table: dict) -> None:
        for name, value in table.items():
            if isinstance(value, dict):
                walk(folder, value)
            elif isinstance(value, (str, int, float, list)) and not isinstance(value, bool):
                text = str(value)
                if len(text) <= 40 and f" {text} " not in out[folder][name]:
                    out[folder][name] += f" {text} "

    for path in sorted(evidence.glob("*/os-probe-*/probe.toml")):
        try:
            walk(path.parent.name, tomllib.loads(path.read_text(encoding="utf-8")))
        except (OSError, ValueError) as err:
            raise ProbeError(f"{path}: {err}") from err
    return out


class Sources:
    """Everything a citation's value is looked for in."""

    def __init__(
        self,
        rows,
        facts: PlatformFacts,
        probes: dict[str, dict[str, str]],
        platform: dict[str, tuple[str, tuple[str, ...]]] = PLATFORM,
    ):
        self.rows, self.facts, self.probes, self.platform = rows, facts, probes, platform

    literals = staticmethod(literals)
    standing = staticmethod(standing)

    def names_row(self, words: str) -> bool:
        """Whether a comment names a row of the fact files or a section of
        docs/platform-facts.md."""
        return bool(
            self.rows.references(words)
            or self.rows.bare(words)
            or ("platform-facts.md" in words and SECTIONS.search(words))
        )

    @staticmethod
    def names_no_colour(text: str) -> bool:
        return not re.search(r"#[0-9a-fA-F]{6}", text)

    @staticmethod
    def holds_colour(text: str, value: Color | float) -> bool:
        return isinstance(value, Color) and holds(text, value)

    @staticmethod
    def written(value: Color | float) -> str:
        return f"#{value}" if isinstance(value, Color) else f"{value:g}"

    def text(self, builder: str, keys: str, source: str) -> str:
        """The text of the sources a citation names, empty where it names
        none of them."""
        column, folders = self.platform[builder]
        out = [self.rows.text(document, row) or "" for document, row in self.rows.references(source)]
        out.extend(self.rows.anywhere(row) or "" for row in self.rows.bare(source))
        out.append(self.facts.text(keys, source, column))
        for name in PROBE_NAME.findall(source):
            for folder, readings in self.probes.items():
                if folder.startswith(folders) and name in readings:
                    out.append(readings[name])
        return " ".join(part for part in out if part)
