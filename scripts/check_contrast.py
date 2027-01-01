#!/usr/bin/env python3
"""Every text on a fill of the presets and the palettes: its contrast, and
what a pair below WCAG AA is.

The contrast report of the 0.8.4 release (docs/todo.md, backlog 3649). Run
from the repository root:

    python3 -I scripts/check_contrast.py                   # a release
    python3 -I scripts/check_contrast.py --form            # while the work goes on
    python3 -I scripts/check_contrast.py --report adwaita  # one preset's table
    python3 -I scripts/check_contrast.py --palettes DIR    # the bundled palettes
    python3 -I scripts/check_contrast.py --self-test       # its own cases

Exit 0 when nothing fails, 1 when something does (each is printed), 2 on an
input it cannot read.

What is computed
----------------
The presets are read from their snapshots, light and dark,
`native-theme/tests/snapshots/<preset>.<scheme>.json`. `--palettes DIR` reads
instead the themes of the bundled palettes over the corrected presets, which
have no snapshot; the test `each_palette_over_each_preset` of
native-theme/tests/palette_themes.rs writes them, one file each, into the
folder its environment variable names.

- The colour roles: each surface's text and muted text on its background (on
  the view the window's where the view states none), the selections' and the
  accent's text on their fills, each status role's text on its fill and its
  standalone colour on the window and the view, the links, the disabled text
  and the caret on the window and the view.
- The widgets: each text part on the stack of the fills below it (`STACKS`),
  at rest and at every state set and every variant, position and so on that a
  rule of one of those parts names, by the model's own evaluation
  (native-theme/src/rules.rs). A text part no stack names is an error, so a
  new one cannot be forgotten, and so is a filled part that neither a stack
  nor `NO_TEXT` names. Icons and marks are no text.

A translucent fill is laid over what is below it and a translucent text over
its ground; of a gradient the stop that gives the lowest ratio counts. The
ratio is WCAG 2's. A text whose colour the preset does not state is not
computed (the toolkit draws its own) and is counted. A disabled text is
counted apart: WCAG 1.4.3 holds it to no ratio.

The record
----------
An enabled pair below 4.5 of a corrected preset (`CORRECTED` in
scripts/fact_rows.py) is the platform's own or an error of the preset.
`docs/contrast.toml` says which, in groups of two kinds. Both name

- `presets`: names, `*` for anything in them (`macos-*`); a palette over a
  preset is `adwaita+nord`, so `*+nord` is nord over every preset;
- `pairs`: the texts, as the report names them (`button.label`,
  `colors.selection.foreground`), `*` and `{a,b}` as in
  docs/unstated-properties.toml;
- `colours`: the pairs of colours, each the text's as stated and the ground's
  as shown (`#ffffff80 on #2d2d2d`). The judgement is of these colours: where
  a value changes, it has to be judged again.

`[[reason]]` has, beside them, `row`, the facts the colours stand in, in the
form of docs/unstated-properties.toml, and `reason`. `[[open]]` has
`question`: what has to be read or decided, or the error found.

What fails
----------
- a pair below 4.5 that no group names, a group out of form, a row that does
  not exist, and a preset, a text or a colour of a group that names no pair
  any more: with `--form` too;
- an open group: in the release check only.

The presets that are not corrected yet (`--report ios-13`), and the palettes
over them, are in no record.
"""

from __future__ import annotations

import argparse
import fnmatch
import importlib.util
import itertools
import json
import re
import sys
import tempfile
import tomllib
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

SNAPSHOTS = Path("native-theme/tests/snapshots")
RECORD = Path("docs/contrast.toml")
DOCS = Path("docs")
SCHEMES = ("light", "dark")
LEAST = 4.5

SURFACES = ("window", "view", "header", "sidebar", "card", "dialog", "popover", "tooltip", "osd")
STATUSES = ("error", "warning", "success", "info")
WINDOW, VIEW = "colors.window.background", "colors.view.background"

# Each text part with the fills below it, the lowest first. A view and a
# widget lie on the window.
STACKS: dict[str, tuple[str, ...]] = {
    "window.title": ("window.title_bar",),
    "button.label": ("button.body",),
    "input.text": ("input.field",),
    "input.placeholder": ("input.field",),
    "input.helper_text": (),
    "text_area.text": ("text_area.field",),
    "text_area.placeholder": ("text_area.field",),
    "text_area.helper_text": (),
    "checkbox.label": (),
    "radio.label": (),
    "switch.label": (),
    "progress_bar.label": (),
    "tab.label": ("tab.bar", "tab.tab"),
    "menu.section_label": ("menu.panel",),
    "menu.item_label": ("menu.panel", "menu.item"),
    "menu.shortcut": ("menu.panel", "menu.item"),
    "menu_bar.item_label": ("menu_bar.bar", "menu_bar.item"),
    "list.item_label": ("list.container", "list.row", "list.highlight"),
    "list.header_label": ("list.container", "list.header"),
    "sidebar.item_label": ("sidebar.container", "sidebar.item"),
    "sidebar.section_header": ("sidebar.container",),
    "toolbar.button_label": ("toolbar.bar", "toolbar.button"),
    "status_bar.label": ("status_bar.bar",),
    "combo_box.label": ("combo_box.field",),
    "combo_box.placeholder": ("combo_box.field",),
    "combo_box.item_label": ("combo_box.list", "combo_box.item"),
    "segmented_control.label": ("segmented_control.track", "segmented_control.segment"),
    "expander.header_label": ("expander.container", "expander.header"),
    "popover.text": ("popover.panel",),
    "dialog.title": ("dialog.panel",),
    "dialog.body": ("dialog.panel",),
    "tooltip.text": ("tooltip.panel",),
    "link.label": ("link.container",),
    "group_box.title": ("group_box.container",),
    "message.label": ("message.container",),
    "tag.label": ("tag.container",),
    "badge.label": ("badge.container",),
    "breadcrumb.item_label": ("breadcrumb.container", "breadcrumb.item"),
    "calendar.title": ("calendar.container",),
    "calendar.day_label": (VIEW, "calendar.container", "calendar.day"),
    "rich_text.code_label": (VIEW, "rich_text.code"),
    "rich_text.number": (VIEW,),
    "rich_text.link": (VIEW,),
    "rich_text.table_header": (VIEW, "rich_text.table", "rich_text.table_cell"),
    "rich_text.quote_label": (VIEW, "rich_text.quote"),
}
# The filled parts no text lies on: frames, marks, tracks, handles, lines, the
# buttons that hold an icon, and what holds other widgets.
NO_TEXT = {
    "window.{frame,frame_maximized,title_bar_maximized,tools_area,caption_button}",
    "{checkbox,radio}.indicator",
    "radio.dot",
    "switch.{track,thumb}",
    "slider.{container,track,active_track,thumb,thumb_dot,tick}",
    "progress_bar.{track,fill}",
    "scrollbar.{track,thumb}",
    "tab.{indicator,scroll_button,close_button,separator}",
    "menu.{separator,scroller}",
    "input.{step_button,step_buttons}",
    "list.{header_separator,header_rest,item_focus,item_check,selection_indicator}",
    "sidebar.{item_focus,selection_indicator}",
    "toolbar.{separator,extension_button}",
    "combo_box.{arrow_area,selection_indicator}",
    "segmented_control.{separator,indicator}",
    "expander.arrow_button",
    "card.container",
    "popover.arrow",
    "dialog.button_row",
    "splitter.{handle,grip}",
    "calendar.{year_popup,popup}",
    "rich_text.{bullet,rule}",
}
# What only a text part has.
TEXT_ALONE = {"family", "size_px", "weight", "line_height", "centre_baseline", "decoration"}
# The widgets that always have a variant.
ALWAYS_VARIANT = {"badge"}
# The colours a field of the calendar lays its holiday on.
HOLIDAY_ON = ("calendar.refused_day_fill", "calendar.refused_day_hover_fill", "colors.selection.background")

Colour = tuple[float, float, float, float]


class InputError(Exception):
    """An input this check cannot read."""


def colour(value: str) -> Colour:
    m = re.fullmatch(r"#([0-9a-f]{6})([0-9a-f]{2})?", value)
    if m:
        r, g, b = (int(m.group(1)[n : n + 2], 16) / 255 for n in (0, 2, 4))
        return r, g, b, int(m.group(2) or "ff", 16) / 255
    m = re.fullmatch(r"srgb\(([^)]*)\)", value)
    channels = [float(part) for part in m.group(1).split(",")] if m else []
    if len(channels) != 4:
        raise InputError(f"`{value}` is no colour this check can read")
    return channels[0], channels[1], channels[2], channels[3]


def paint(value) -> list[list[Colour]]:
    """The layers of a fill, bottom to top, each the colours it has: one, or a
    gradient's stops."""
    if value is None or value == "none":
        return []
    if isinstance(value, str):
        return [[colour(value)]]
    if isinstance(value, list):
        return [colours for layer in value for colours in paint(layer)]
    if isinstance(value, dict) and value.get("kind") == "solid":
        return [[colour(value["color"])]]
    if isinstance(value, dict) and isinstance(value.get("stops"), list):
        return [[colour(stop["color"]) for stop in value["stops"]]]
    raise InputError(f"{json.dumps(value)} is no fill this check can read")


def over(top: Colour, below: Colour) -> Colour:
    a = top[3]
    mixed = [top[n] * a + below[n] * (1 - a) for n in range(3)]
    return mixed[0], mixed[1], mixed[2], 1.0


def shown(c: Colour) -> str:
    """A colour in hexadecimal, its alpha where it is translucent."""
    parts = [round(min(max(x, 0.0), 1.0) * 255) for x in c]
    return "#" + "".join(f"{x:02x}" for x in (parts if parts[3] < 255 else parts[:3]))


def luminance(c: Colour) -> float:
    linear = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c[:3]]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def contrast(a: Colour, b: Colour) -> float:
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


@dataclass(frozen=True)
class Row:
    """A text on its ground in one scheme, at one condition."""

    theme: str
    scheme: str
    pair: str
    at: str
    text: str
    ground: str
    ratio: float
    disabled: bool

    @property
    def colours(self) -> str:
        return f"{self.text} on {self.ground}"


def field(theme: dict, path: str):
    """A value of a snapshot by its dotted path, None where it is not stated."""
    value = theme
    for name in path.split("."):
        value = value.get(name) if isinstance(value, dict) else None
    return value


def normalised(states: frozenset[str], exclusive: list) -> frozenset[str]:
    """Steps 0 and 1 of the model's evaluation."""
    out = set(states)
    if "focus_visible" in out:
        out.add("focused")
    for group in exclusive:
        first = next((flag for flag in group if flag in out), None)
        if first is not None:
            out -= set(group) - {first}
    if "focused" not in out:
        out.discard("focus_visible")
    return frozenset(out)


def evaluated(part, name: str, key: str, states: frozenset[str], axes: dict[str, object]):
    """A part's `key` (`fill`, `color`) for a query, None where nothing of it
    is stated."""
    if not isinstance(part, dict):
        return None
    if "base" not in part:
        return part.get(key)
    now = normalised(states, part.get("exclusive") or [])
    value = part["base"].get(key)
    for rule in part.get("rules") or []:
        stated = rule.get(name)
        if not isinstance(stated, dict) or stated.get(key) is None:
            continue
        if not set(rule.get("states", [])) <= now or set(rule.get("not_states", [])) & now:
            continue
        if all(axes.get(axis) == wanted for axis, wanted in conditions(rule, name).items()):
            value = stated[key]
    return value


def conditions(rule: dict, name: str) -> dict[str, object]:
    """What a rule asks beside the states: a variant, a position, …"""
    return {axis: value for axis, value in rule.items() if axis not in ("states", "not_states", name)}


def queries(parts: list[tuple[dict, str, str]]) -> list[tuple[frozenset[str], dict[str, object]]]:
    """Every state set a rule of these parts names, with every combination of
    the variants, positions and so on that a rule names for its colour."""
    sets: set[frozenset[str]] = {frozenset()}
    axes: dict[str, set] = defaultdict(lambda: {None})
    for part, name, key in parts:
        for rule in part.get("rules") or [] if isinstance(part, dict) else []:
            sets.add(frozenset(rule.get("states", [])))
            stated = rule.get(name)
            if not isinstance(stated, dict) or stated.get(key) is None:
                continue
            for axis, value in conditions(rule, name).items():
                axes[axis].add(value)
    names = sorted(axes)
    return [
        (states, {axis: value for axis, value in zip(names, values) if value is not None})
        for states in sorted(sets, key=lambda s: (len(s), sorted(s)))
        for values in itertools.product(*(sorted(axes[axis], key=lambda v: (v is not None, str(v))) for axis in names))
    ]


class Theme:
    """A snapshot and the rows read from it."""

    def __init__(self, name: str, scheme: str, snapshot: dict):
        self.name, self.scheme, self.snapshot = name, scheme, snapshot
        self.rows: list[Row] = []
        self.unstated: list[str] = []
        window = field(snapshot, WINDOW)
        if not isinstance(window, str) or colour(window)[3] < 1.0:
            raise InputError("the window's background is not stated, or not opaque")
        self.window = colour(window)

    def grounds(self, fills: list) -> list[Colour]:
        """The fills laid over the window in turn, one result for each stop
        of a gradient among them."""
        below = [self.window]
        for stops in itertools.chain.from_iterable(paint(fill) for fill in fills):
            below = [over(stop, ground) for ground in below for stop in stops]
        return below

    def add(self, pair: str, at: str, text, fills: list, disabled: bool) -> None:
        if not isinstance(text, str):
            self.unstated.append(f"{pair} {at}".strip())
            return
        stated = colour(text)
        worst = min(self.grounds(fills), key=lambda ground: contrast(over(stated, ground), ground))
        ratio = contrast(over(stated, worst), worst)
        self.rows.append(Row(self.name, self.scheme, pair, at, shown(stated), shown(worst), ratio, disabled))

    def roles(self) -> None:
        colors = self.snapshot["colors"]
        view = [field(self.snapshot, VIEW)]
        for surface in SURFACES:
            own = colors.get(surface) or {}
            if own.get("background") is None:
                continue
            for text in ("foreground", "foreground_muted"):
                value = own.get(text) or (colors["window"].get(text) if surface == "view" else None)
                if value is not None:
                    self.add(f"colors.{surface}.{text}", "", value, [own["background"]], False)
        for role in ("selection", "text_selection"):
            own = colors.get(role) or {}
            for kind in ("", "unfocused_"):
                if own.get(f"{kind}background") is not None and own.get(f"{kind}foreground") is not None:
                    fills = [*view, own[f"{kind}background"]]
                    self.add(f"colors.{role}.{kind}foreground", "", own[f"{kind}foreground"], fills, False)
        for role in ("accent", *STATUSES):
            own = colors.get(role) or {}
            if own.get("fill") is not None and own.get("foreground") is not None:
                self.add(f"colors.{role}.foreground", "", own["foreground"], [own["fill"]], False)
        alone = [(f"colors.{role}.standalone", field(colors, f"{role}.standalone")) for role in ("accent", *STATUSES)]
        alone += [(f"colors.{role}", colors.get(role)) for role in ("link", "link_visited", "disabled_text", "caret")]
        for pair, value in alone:
            if value is not None:
                self.add(pair, "on the window", value, [], pair.endswith("disabled_text"))
                self.add(pair, "on the view", value, view, pair.endswith("disabled_text"))

    def widgets(self) -> None:
        for pair, below in STACKS.items():
            part = field(self.snapshot, pair)
            if not isinstance(part, dict) or not part:
                continue
            widget, name = pair.split(".")
            stack = [(path, field(self.snapshot, path)) for path in below]
            parts = [(part, name, "color")]
            parts += [(body, path.split(".")[1], "fill") for path, body in stack if isinstance(body, dict)]
            for states, axes in queries(parts):
                if widget in ALWAYS_VARIANT and "variant" not in axes:
                    continue
                fills = [
                    evaluated(body, path.split(".")[1], "fill", states, axes) if isinstance(body, dict) else body
                    for path, body in stack
                ]
                at = " ".join([*(f"{value if axis == 'variant' else f'{axis}={value}'}" for axis, value in axes.items()), *sorted(states)])
                self.add(pair, at, evaluated(part, name, "color", states, axes), fills, "disabled" in states)
        holiday = field(self.snapshot, "calendar.holiday")
        if holiday is not None:
            view = field(self.snapshot, VIEW)
            self.add("calendar.holiday", "", holiday, [view], False)
            for path in HOLIDAY_ON:
                fill = field(self.snapshot, path)
                if fill is not None:
                    self.add("calendar.holiday", f"on {path}", holiday, [view, fill], False)

    def read(self) -> Theme:
        below = set(itertools.chain.from_iterable(STACKS.values()))
        below |= set(itertools.chain.from_iterable(alternatives(one) for one in NO_TEXT))
        for what, keys, known in (("text", TEXT_ALONE, set(STACKS)), ("filled part", {"fill"}, below)):
            unknown = sorted(set(parts_with(keys, self.snapshot)) - known)
            if unknown:
                raise InputError(
                    f"{', '.join(f'`{path}`' for path in unknown)}: a {what} scripts/check_contrast.py "
                    "does not know; write in its STACKS which text lies on what"
                )
        self.roles()
        self.widgets()
        return self


def parts_with(keys: set[str], snapshot: dict) -> list[str]:
    """The parts of the widgets that state one of `keys`, at rest or by a rule."""
    out = []
    for widget, fields in snapshot.items():
        if widget in ("colors", "typography", "icons") or not isinstance(fields, dict):
            continue
        for name, part in fields.items():
            if not isinstance(part, dict):
                continue
            bodies = [part, part.get("base") or {}]
            bodies += [rule.get(name) or {} for rule in part.get("rules") or []]
            if any(isinstance(body, dict) and set(body) & keys for body in bodies):
                out.append(f"{widget}.{name}")
    return out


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
    """A `[[reason]]` or an `[[open]]` of the record."""

    place: str
    open: bool
    presets: list[str]
    pairs: list[str]
    colours: list[str]
    text: str

    def covers(self, row: Row) -> bool:
        return (
            row.colours in self.colours
            and any(fnmatch.fnmatchcase(row.theme, p) for p in self.presets)
            and any(fnmatch.fnmatchcase(row.pair, p) for p in self.pairs)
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
            wanted = {"presets", "pairs", "colours", *fields}
            if set(entry) != wanted:
                odd = ", ".join(sorted(set(entry) ^ wanted))
                errors.append(f"{place}: has to hold {', '.join(sorted(wanted))} and nothing else (see: {odd})")
                continue
            lists = [entry["presets"], entry["pairs"], entry["colours"]]
            if not all(isinstance(x, list) and x and all(isinstance(y, str) and y for y in x) for x in lists):
                errors.append(f"{place}: presets, pairs and colours are lists of names")
                continue
            place += f" ({entry['presets'][0]}, {entry['pairs'][0]})"
            if not all(isinstance(entry[f], str) and entry[f].strip() for f in fields):
                errors.append(f"{place}: {' and '.join(fields)} cannot be empty")
                continue
            pairs = list(itertools.chain.from_iterable(alternatives(p) for p in entry["pairs"]))
            groups.append(Group(place, kind == "open", entry["presets"], pairs, entry["colours"], entry[fields[-1]]))
            if kind == "reason":
                rows.append((place, entry["row"]))
    return groups, rows, errors


def judge(low: list[Row], groups: list[Group]) -> tuple[list[Row], dict[str, list[Row]], list[str]]:
    """The pairs nothing names, those of each open group, and what of a group
    names no pair."""
    unnamed: list[Row] = []
    still_open: dict[str, list[Row]] = defaultdict(list)
    errors: list[str] = []
    for row in low:
        covering = [group for group in groups if group.covers(row)]
        if not covering:
            unnamed.append(row)
        elif all(group.open for group in covering):
            for group in covering:
                still_open[group.place].append(row)
    for group in groups:
        if not any(group.covers(row) for row in low):
            errors.append(f"{group.place}: names no pair below {LEAST}")
            continue
        for key in ("presets", "pairs", "colours"):
            for one in getattr(group, key):
                alone = Group(**{**group.__dict__, key: [one]})
                if not any(alone.covers(row) for row in low):
                    errors.append(f"{group.place}: `{one}` names no pair below {LEAST} of this group")
    return unnamed, dict(still_open), errors


def lines_of(rows: list[Row]) -> list[str]:
    """Rows by text and colours, with where they stand."""
    by: dict[tuple[str, str, str], dict[str, list[str]]] = defaultdict(lambda: defaultdict(list))
    ratios: dict[tuple[str, str, str], float] = {}
    for row in rows:
        key = (row.theme, row.pair, row.colours)
        by[key][row.scheme].append(row.at or "at rest")
        ratios[key] = row.ratio
    out = []
    for key in sorted(by, key=lambda k: (k[0], k[1], ratios[k])):
        where = "; ".join(f"{scheme}: {', '.join(dict.fromkeys(ats))}" for scheme, ats in by[key].items())
        out.append(f"  {key[0]}: {key[1]}: {key[2]}: {ratios[key]:.2f} ({where})")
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


def read_theme(path: Path, name: str, scheme: str) -> Theme:
    try:
        return Theme(name, scheme, json.loads(read(path))).read()
    except json.JSONDecodeError as e:
        raise InputError(f"{path}: {e}") from e
    except InputError as e:
        raise InputError(f"{path}: {e}") from e


def below(theme: Theme, disabled: bool = False) -> list[Row]:
    return [row for row in theme.rows if row.ratio < LEAST and row.disabled == disabled]


def read_palettes(root: Path, presets: list[str]) -> list[Theme]:
    """The themes the test wrote: `<preset>+<palette>.json`, the scheme the
    palette's own. Every palette has to stand over every preset."""
    themes = []
    for path in sorted(root.glob("*+*.json")):
        if path.stem.split("+", 1)[0] not in presets:
            continue
        try:
            scheme = str(field(json.loads(read(path)), "context.scheme")).lower()
        except json.JSONDecodeError as e:
            raise InputError(f"{path}: {e}") from e
        themes.append(read_theme(path, path.stem, scheme))
    names = {theme.name for theme in themes}
    palettes = {name.split("+", 1)[1] for name in names}
    missing = [f"{preset}+{palette}" for palette in sorted(palettes) for preset in presets if f"{preset}+{palette}" not in names]
    if missing or not palettes:
        raise InputError(f"{root}: {', '.join(missing) or 'no theme of a palette'} is not there")
    return themes


def run(form_only: bool, palettes: Path | None) -> int:
    facts = load_facts()
    presets = list(facts.CORRECTED)
    if palettes is not None:
        themes = read_palettes(palettes, presets)
    else:
        themes = [
            read_theme(SNAPSHOTS / f"{preset}.{scheme}.json", preset, scheme)
            for preset in presets
            for scheme in SCHEMES
        ]
    for theme in themes:
        print(
            f"{theme.name} {theme.scheme}: {len(theme.rows)} pairs, {len(below(theme))} below {LEAST}, "
            f"{len(below(theme, disabled=True))} more of a disabled text, {len(theme.unstated)} without a stated colour"
        )
    low = [row for theme in themes for row in below(theme)]
    groups, rows, errors = read_record(read(RECORD))
    try:
        known = facts.load(DOCS)
    except (facts.FactError, OSError, UnicodeDecodeError) as e:
        raise InputError(str(e)) from e
    for place, row in rows:
        why = facts.missing(row, known, DOCS)
        if why:
            errors.append(f"{place}: {why}")
    # A group is of the presets or of the palettes over them.
    groups = [g for g in groups if any("+" in preset for preset in g.presets) == (palettes is not None)]
    unnamed, still_open, faults = judge(low, groups)
    errors += faults
    opened = {row for found in still_open.values() for row in found}

    def count(found) -> int:
        return len({(row.theme, row.scheme, row.pair, row.colours) for row in found})

    print(
        f"{count(low)} texts on a ground below {LEAST}: {count(set(low) - opened - set(unnamed))} judged, "
        f"{count(opened)} open in {len(still_open)} groups, {count(unnamed)} named nowhere"
    )
    for error in errors:
        print(f"form: {error}")
    if unnamed:
        print(f"not judged ({RECORD} names them nowhere):")
        for line in lines_of(unnamed):
            print(line)
    if errors or unnamed:
        return 1
    if form_only or not still_open:
        return 0
    for group in groups:
        if group.place in still_open:
            print(f"open: {group.place}: {group.text}")
            for line in lines_of(still_open[group.place]):
                print(line)
    return 1


def report(preset: str) -> int:
    for scheme in SCHEMES:
        theme = read_theme(SNAPSHOTS / f"{preset}.{scheme}.json", preset, scheme)
        print(f"{preset} {scheme}: {len(theme.rows)} pairs, {len(below(theme))} below {LEAST}")
        for row in sorted(theme.rows, key=lambda row: (row.disabled, row.ratio)):
            print(f"  {row.ratio:6.2f}  {row.pair} {row.at}: {row.colours}")
        for name in theme.unstated:
            print(f"       -  {name}: no colour stated")
    return 0


def self_test() -> int:
    failures: list[str] = []

    def check(what: str, got, want) -> None:
        if got != want:
            failures.append(f"{what}: got {got!r}, want {want!r}")

    def refused(what: str, call) -> None:
        try:
            call()
        except InputError:
            return
        failures.append(f"{what}: read without an error")

    white, black = colour("#ffffff"), colour("#000000")
    check("the greatest ratio", round(contrast(white, black), 2), 21.0)
    check("its order", contrast(white, black) == contrast(black, white), True)
    # WCAG's own example of a grey that just misses 4.5 on white.
    check("just below", round(contrast(colour("#777777"), white), 2), 4.48)
    check("a translucent text", shown(over(colour("#00000080"), white)), "#7f7f7f")
    check("srgb()", shown(colour("srgb(0, 0.5, 1, 0.5)")), "#0080ff80")
    refused("no colour", lambda: colour("red"))
    refused("no fill", lambda: paint({"kind": "picture"}))

    def snapshot(**widgets) -> dict:
        surface = {"background": "#ffffff", "foreground": "#000000", "foreground_muted": None}
        return {"colors": {"window": surface, "view": {"background": "#00000080"}}, **widgets}

    def read_rows(snap: dict, pair: str) -> dict[str, tuple[str, float]]:
        theme = Theme("one", "light", snap).read()
        return {row.at: (row.colours, round(row.ratio, 2)) for row in theme.rows if row.pair == pair}

    button = {
        "body": {
            "base": {"fill": "#ffffff"},
            "exclusive": [["pressed", "hover"]],
            "rules": [
                {"states": ["hover"], "body": {"fill": "#eeeeee"}},
                {"states": ["pressed"], "not_states": ["disabled"], "body": {"fill": "#00000080"}},
                {"states": ["hover", "pressed"], "body": {"fill": "#123456"}},
                {"states": ["hover"], "body": {"corners": 4.0}},
                {"variant": "primary", "body": {"fill": {"kind": "linear_gradient", "stops": [
                    {"offset": 0.0, "color": "#777777"}, {"offset": 1.0, "color": "#000000"}]}}},
                {"size": "small", "body": {"min_size": [1.0, 1.0]}},
            ],
        },
        "label": {
            "base": {"family": "A", "color": "#000000"},
            "rules": [
                {"variant": "primary", "label": {"color": "#ffffff"}},
                {"states": ["disabled"], "label": {"color": "#777777"}},
            ],
        },
    }
    rows = read_rows(snapshot(button=button), "button.label")
    check("at rest", rows[""], ("#000000 on #ffffff", 21.0))
    check("a translucent fill over the window", rows["pressed"][0], "#000000 on #7f7f7f")
    # Of two flags of one exclusive group the first alone is left.
    check("an exclusive group", rows["hover pressed"][0], "#000000 on #7f7f7f")
    check("the worst stop of a gradient", rows["primary"], ("#ffffff on #777777", 4.48))
    check("a size that changes no colour", any("size" in at for at in rows), False)
    theme = Theme("one", "light", snapshot(button=button)).read()
    check("a disabled text apart", {row.at for row in below(theme, disabled=True)}, {"disabled", "primary disabled"})
    check("and not below", {row.at for row in below(theme)}, {"primary", "primary hover", "primary pressed", "primary hover pressed"})
    check("a view over the window", read_rows(snapshot(), "colors.view.foreground"), {"": ("#000000 on #7f7f7f", 5.24)})
    layers = [{"kind": "solid", "color": "#000000"}, {"kind": "solid", "color": "#ffffff80"}]
    check("layers, bottom to top", [shown(c) for c in Theme("one", "light", snapshot()).grounds([layers])], ["#808080"])
    bare = Theme("one", "light", snapshot(tooltip={"text": {"weight": 400}})).read()
    check("no colour stated", (bare.unstated, [r for r in bare.rows if r.pair == "tooltip.text"]), (["tooltip.text"], []))
    refused("a text no stack names", lambda: Theme("one", "light", snapshot(tree={"label": {"weight": 400}})).read())
    refused("a fill no stack names", lambda: Theme("one", "light", snapshot(tree={"row": {"fill": "#ffffff"}})).read())
    refused("a window that is not opaque", lambda: Theme("one", "light", {"colors": {"window": {"background": "#ffffff80"}}}))

    low = below(theme)

    def verdict(record: str):
        groups, _, errors = read_record(record)
        unnamed, still_open, faults = judge(low, groups)
        return len(unnamed), len(still_open), len(errors + faults)

    whole = (
        '[[reason]]\npresets = ["o*"]\npairs = ["{button}.label"]\n'
        'colours = ["#ffffff on #777777"]\nrow = "x"\nreason = "y"\n'
    )
    question = whole.replace("reason]]", "open]]").replace('row = "x"\nreason', "question")
    check("judged", verdict(whole), (0, 0, 0))
    check("named nowhere", verdict("")[0], len(low))
    check("open", verdict(question), (0, 1, 0))
    check("open and judged", verdict(question + whole), (0, 0, 0))
    # A value that changes takes its pair out of the group that judged it.
    check("another colour", verdict(whole.replace("#777777", "#767676")), (len(low), 0, 1))
    check("another preset", verdict(whole.replace('"o*"', '"o*", "two"')), (0, 0, 1))
    check("another text", verdict(whole.replace('"{button}.label"', '"{button,link}.label"')), (0, 0, 1))
    check("no row", verdict(whole.replace('row = "x"\n', ""))[2], 1)
    check("an empty reason", verdict(whole.replace('"y"', '" "'))[2], 1)
    check("another table", verdict(whole + "[[reasons]]\n")[2], 1)
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        text = json.dumps({"context": {"scheme": "dark"}, **snapshot()})
        for name in ("one+nord", "two+nord", "three+nord"):
            (root / f"{name}.json").write_text(text, encoding="utf-8")
        found = [(theme.name, theme.scheme) for theme in read_palettes(root, ["one", "two"])]
        check("the palettes over the corrected presets", found, [("one+nord", "dark"), ("two+nord", "dark")])
        refused("a palette not over every preset", lambda: read_palettes(root, ["one", "four"]))
        refused("no palette", lambda: read_palettes(root / "none", ["one"]))
    check("a palette over a preset", fnmatch.fnmatchcase("adwaita+nord", "*+nord"), True)

    for failure in failures:
        print(f"self-test: {failure}")
    print(f"self-test: {'FAILED' if failures else 'ok'}")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("--form", action="store_true", help="open groups do not fail")
    parser.add_argument("--palettes", metavar="DIR", type=Path, help="the palettes over the presets, from DIR")
    parser.add_argument("--report", metavar="PRESET", help="print every pair of one preset")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        return report(args.report) if args.report else run(args.form, args.palettes)
    except InputError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
