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
folder its environment variable names. Each of them stands there a second time
in an inactive window (`<preset>+<palette>.inactive.json`), of which the texts
that differ are read, at `inactive`, and so does each preset without a palette
(`<preset>.<scheme>.inactive.json`), which they are compared with.

- The colour roles: each surface's text and muted text on its background (on
  the view the window's where the view states none), the selections' and the
  accent's text on their fills, each status role's text on its fill and its
  standalone colour on the window and the view, the links, the disabled text
  and the caret on the window and the view.
- The widgets: each text part on the stack of the fills below it (`STACKS`,
  and `ALSO` where it can lie on another): at rest, at every state set that a
  rule for a colour or a fill of the stack names, at every union of these sets
  (a selected row under the pointer), and at every variant, position and so on
  that such a rule names. Two sets that every part of the stack evaluates as
  one, by its exclusive groups, are one. It is the model's own evaluation
  (native-theme/src/rules.rs). A text part no stack names is an error, so a
  new one cannot be forgotten, and so is a filled part that neither a stack
  nor `NO_TEXT` names. Icons and marks are no text.

A translucent fill is laid over what is below it, a text's own plate over them
all, and a translucent text over its ground; of a gradient the stop that gives the lowest ratio counts. The
ratio is WCAG 2's. A disabled text is counted apart: WCAG 1.4.3 holds it to
no ratio. A text part that states something but not its colour has none (the
model gives it none from elsewhere, and the toolkit draws its own): nothing
can be computed, so it has to be named as a pair below 4.5 has, in the colours
`unstated`. An entry of docs/value-findings.toml whose value is "unstated" at
rest (`tooltip.text.color`) names it too.

Under a palette
---------------
A palette's author chose its pairs, and a preset's recipe was chosen for other
colours. So of the palettes' enabled texts below 4.5 those are right, and in
no record, that stand in one of three ways (`WAYS`). Each is computed from the
palette's definition (`DEFINITIONS`) and the preset's theme without a palette,
and the count and the lowest contrast of each are printed:

- the palette's own pair: a text colour on a ground, or a text on its fill, as
  the palette defines them (`TEXT_SLOTS`, `GROUND_SLOTS`, `ON_FILLS`);
- the platform's layer in the palette's colours: such a pair, its text at no
  less than the alpha the preset's text has in the same place, and each fill
  over the ground, at the preset's alpha, the slot that plays the part of the
  preset's: the window's text for a grey on the text's side (black in light,
  white in dark), a ground for a grey on the other, for a colour its own slot,
  the accent or the selection;
- no greater share than without the palette: such a pair of which the text
  keeps at least the part of the contrast, or of the distance of the two
  colours, that the preset's text keeps in the same place and state. What the
  preset's text gains there allows no loss, but for the texts on the accent
  and the selection, which can be dark where the preset's are light. Below 3
  no text is right in this way.

In each of the three the text has the colour of the slot with its part: the
window's text is no `foreground_muted`, and only the texts of `DERIVED` may be
another shade of their slot. And no fill that is seen below it has still the
preset's own colour: that is mended in the preset.

Any other has its entry, by its cause.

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
  as shown (`#ffffff80 on #2d2d2d`), or `unstated`. The judgement is of these
  colours: where a value changes, it has to be judged again;
- `at`, where the judgement is of some states alone: each name holds words of
  the report's condition or the scheme, all of which a case has to have
  (`pressed`, `dark rest`, `primary hover`); `rest` is no state. A reason that
  speaks of a state (`STATE_WORDS`) needs it where the preset has the text in
  several.

`[[reason]]` has, beside them, `row`, the facts the colours stand in, in the
form of docs/unstated-properties.toml, and `reason`. `[[open]]` has
`question`: what has to be read or decided, or the error found.

What fails
----------
- a pair below 4.5 that no group names, a group out of form, a row that does
  not exist, a preset, a text, a colour or an `at` of a group that names no
  pair any more, and a preset with snapshots that no list of
  scripts/fact_rows.py names: with `--form` too;
- an open group, the palettes' among them, whether `--palettes` is given or
  not, and a preset that this release or an earlier one was to correct: in
  the release check only.

The presets that are not corrected yet (`--report ios-13`), and the palettes
over them, are in no record. CI's parity job writes the palettes' themes and
reads them (`--palettes DIR --form`); every release passes it.
"""

from __future__ import annotations

import argparse
import fnmatch
import itertools
import json
import math
import re
import sys
import tempfile
from collections import defaultdict
from dataclasses import dataclass, replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))  # `-I` leaves it out

import fact_rows as facts  # noqa: E402
from fact_rows import SCHEMES, SNAPSHOTS, InputError, alternatives, read  # noqa: E402

RECORD = Path("docs/contrast.toml")
FINDINGS = Path("docs/value-findings.toml")
DOCS = Path("docs")
DEFINITIONS = Path("native-theme/src/palette/bundled.rs")
# What the name of a theme in an inactive window ends in.
INACTIVE = ".inactive"
LEAST = 4.5
# Below this WCAG passes no text of any size (SC 1.4.3).
LEAST_LARGE = 3.0
UNSTATED = "unstated"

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
    "tree.item_label": ("list.container", "tree.row", "tree.highlight"),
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
    "calendar.weekday_label": (VIEW, "calendar.container"),
    "calendar.day_label": (VIEW, "calendar.container", "calendar.day"),
    "rich_text.code_label": (VIEW, "rich_text.code"),
    "rich_text.number": (VIEW,),
    "rich_text.link": (VIEW,),
    "rich_text.table_header": (VIEW, "rich_text.table", "rich_text.table_cell"),
    "rich_text.quote_label": (VIEW, "rich_text.quote"),
}
# The other stack a text can lie on, where the preset states its lowest fill,
# and how the report names it: the block a window draws behind its menu bar and
# tool bars (a tool bar elsewhere lies on the window), a maximized window's bar.
ALSO: dict[str, tuple[str, tuple[str, ...]]] = {
    "window.title": ("maximized", ("window.title_bar_maximized",)),
    "menu_bar.item_label": ("tools-area", ("window.tools_area", "menu_bar.bar", "menu_bar.item")),
    "toolbar.button_label": ("tools-area", ("window.tools_area", "toolbar.bar", "toolbar.button")),
}
# The filled parts no text lies on: frames, marks, tracks, handles, lines, the
# buttons that hold an icon, and what holds other widgets.
NO_TEXT = {
    "window.{frame,frame_maximized,caption_button}",
    "{checkbox,radio}.indicator",
    "radio.dot",
    "switch.{track,thumb,on_mark,off_mark}",
    "slider.{container,track,active_track,thumb,thumb_dot,tick}",
    "progress_bar.{track,fill}",
    "scrollbar.{track,thumb}",
    "tab.{indicator,scroll_button,close_button,separator}",
    "menu.{separator,scroller}",
    "input.{step_button,step_buttons}",
    "list.{header_separator,header_rest,item_focus,item_check,selection_indicator}",
    "tree.{arrow_button,selection_indicator}",
    "sidebar.{item_focus,selection_indicator}",
    "toolbar.{separator,extension_button}",
    "combo_box.{arrow_button,edit_arrow_button,selection_indicator}",
    "segmented_control.{separator,indicator}",
    "expander.{arrow_button,content}",
    "card.container",
    "popover.arrow",
    "dialog.button_row",
    "splitter.{handle,grip}",
    "calendar.{year_popup,popup}",
    "rich_text.{bullet,rule}",
}
# The parts that state only what they have otherwise than another, each with
# that other.
INSTEAD = {f"tree.{part}": f"list.{part}" for part in ("row", "highlight", "item_label")}
# What only a text part has.
TEXT_ALONE = {"family", "size_px", "weight", "line_height", "centre_baseline", "decoration"}
# The states a reason can speak of, as its words say them.
STATE_WORDS = {
    "hover": r"hover(?:ed|s)?|under the pointer",
    "pressed": r"press(?:ed|es)",
    "checked": r"checked|(?:is|are|one) on",
    "selected": r"selected|chosen",
    "rest": r"at rest",
}
# The widgets that always have a variant.
ALWAYS_VARIANT = {"badge"}
# The colours a field of the calendar lays its holiday on.
HOLIDAY_ON = ("calendar.refused_day_fill", "calendar.refused_day_hover_fill", "colors.selection.background")

# The slots of a palette that are grounds, each with the surfaces it is; those
# that are texts on them, each with the role that holds it in a theme; and the
# texts of the two fills that have one, each with its fill's slot and its role.
GROUND_SLOTS = {
    "window_bg": ("window",),
    "view_bg": ("view",),
    "surface_bg": ("card", "dialog", "popover"),
    "header_bg": ("header",),
    "sidebar_bg": ("sidebar",),
    "tooltip_bg": ("tooltip",),
}
TEXT_SLOTS = {
    "foreground": "colors.window.foreground",
    "foreground_muted": "colors.window.foreground_muted",
    "link": "colors.link",
    "caret": "colors.caret",
    "error": "colors.error.fill",
    "warning": "colors.warning.fill",
    "success": "colors.success.fill",
    "info": "colors.info.fill",
}
ON_FILLS = {
    "accent_fg": ("accent", "colors.accent.foreground"),
    "selection_fg": ("selection_bg", "colors.selection.foreground"),
}
ROLES = {**TEXT_SLOTS, **{text: role for text, (_, role) in ON_FILLS.items()}}
# The roles whose colour a fill can have, each slot's.
FILL_ROLES = {
    **{slot: tuple(f"colors.{surface}.background" for surface in surfaces) for slot, surfaces in GROUND_SLOTS.items()},
    "foreground": (TEXT_SLOTS["foreground"],),
    "accent": ("colors.accent.fill",),
    "selection_bg": ("colors.selection.background",),
    **{status: (TEXT_SLOTS[status],) for status in STATUSES},
}
# The texts that are a slot's by their name, in a variant or in every one,
# whatever the preset's own colour of it: shades of the link and of the error,
# the day of rest, the text of a surface and that of the text selection.
DERIVED = {
    ("link.label", None): "link",
    ("colors.link_visited", None): "link",
    ("button.label", "destructive"): "error",
    ("calendar.holiday", None): "error",
    ("colors.text_selection.foreground", None): "selection_fg",
    ("tooltip.text", None): "foreground",
    **{(f"colors.{surface}.foreground", None): "foreground" for surface in SURFACES},
}
# How a text under a palette is right without a word in the record.
WAYS = {
    "pair": "the palette's own pair",
    "layer": "the platform's layer in the palette's colours",
    "share": "no greater share than without the palette",
}

Colour = tuple[float, float, float, float]
Palette = dict[str, str]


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
    """A text on its ground in one scheme, at one condition; its colour
    `UNSTATED` where the preset states none."""

    theme: str
    scheme: str
    pair: str
    at: str
    text: str
    ground: str
    ratio: float
    disabled: bool
    states: frozenset[str] = frozenset()
    # Of a widget's text: the variant, position and so on, and the fills below.
    axes: tuple[tuple[str, object], ...] = ()
    below: tuple[str, ...] | None = None

    @property
    def colours(self) -> str:
        return UNSTATED if self.text == UNSTATED else f"{self.text} on {self.ground}"

    @property
    def words(self) -> set[str]:
        return {self.scheme, *self.at.split(), *(() if self.states else ("rest",))}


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
    """Every state set a rule of these parts names for its colour and every
    union of them, with every combination of the variants, positions and so on
    that such a rule names. Of the sets that all the parts evaluate as one, the
    smallest."""
    named: set[frozenset[str]] = set()
    axes: dict[str, set] = defaultdict(lambda: {None})
    for part, name, key in parts:
        for rule in part.get("rules") or [] if isinstance(part, dict) else []:
            stated = rule.get(name)
            if not isinstance(stated, dict) or stated.get(key) is None:
                continue
            named.add(frozenset(rule.get("states", [])))
            named |= {frozenset({flag}) for flag in rule.get("not_states", [])}
            for axis, value in conditions(rule, name).items():
                axes[axis].add(value)
    sets: set[frozenset[str]] = {frozenset()}
    for one in named:
        sets |= {one | other for other in sets}
    exclusive = [part.get("exclusive") or [] for part, _, _ in parts if isinstance(part, dict)]
    distinct: dict[tuple[frozenset[str], ...], frozenset[str]] = {}
    for states in sorted(sets, key=lambda s: (len(s), sorted(s))):
        distinct.setdefault(tuple(normalised(states, groups) for groups in exclusive), states)
    names = sorted(axes)
    return [
        (states, {axis: value for axis, value in zip(names, values) if value is not None})
        for states in distinct.values()
        for values in itertools.product(*(sorted(axes[axis], key=lambda v: (v is not None, str(v))) for axis in names))
    ]


class Theme:
    """A snapshot and the rows read from it."""

    def __init__(self, name: str, scheme: str, snapshot: dict, inactive: bool = False):
        self.name, self.scheme, self.snapshot, self.inactive = name, scheme, snapshot, inactive
        self.rows: list[Row] = []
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

    def worst(self, text: Colour, fills: list) -> Colour:
        """Of the grounds these fills give, the one `text` has the least
        contrast on."""
        return min(self.grounds(fills), key=lambda ground: contrast(over(text, ground), ground))

    def add(self, pair: str, at: str, text, fills: list, states: frozenset[str] = frozenset(), axes=(), below=None) -> None:
        disabled = "disabled" in states
        if not isinstance(text, str):
            self.rows.append(Row(self.name, self.scheme, pair, at, UNSTATED, "", 0.0, disabled, states, axes, below))
            return
        stated = colour(text)
        worst = self.worst(stated, fills)
        ratio = contrast(over(stated, worst), worst)
        row = Row(self.name, self.scheme, pair, at, shown(stated), shown(worst), ratio, disabled, states, axes, below)
        self.rows.append(row)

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
                    self.add(f"colors.{surface}.{text}", "", value, [own["background"]])
        for role in ("selection", "text_selection"):
            own = colors.get(role) or {}
            for kind in ("", "unfocused_"):
                if own.get(f"{kind}background") is not None and own.get(f"{kind}foreground") is not None:
                    fills = [*view, own[f"{kind}background"]]
                    self.add(f"colors.{role}.{kind}foreground", "", own[f"{kind}foreground"], fills)
        for role in ("accent", *STATUSES):
            own = colors.get(role) or {}
            if own.get("fill") is not None and own.get("foreground") is not None:
                self.add(f"colors.{role}.foreground", "", own["foreground"], [own["fill"]])
        alone = [(f"colors.{role}.standalone", field(colors, f"{role}.standalone")) for role in ("accent", *STATUSES)]
        alone += [(f"colors.{role}", colors.get(role)) for role in ("link", "link_visited", "disabled_text", "caret")]
        for pair, value in alone:
            if value is not None:
                states = frozenset({"disabled"} if pair.endswith("disabled_text") else ())
                self.add(pair, "on the window", value, [], states)
                self.add(pair, "on the view", value, view, states)

    def widgets(self) -> None:
        for pair, below in STACKS.items():
            self.text(pair, "", below)
            place, other = ALSO.get(pair, ("", ()))
            if other and paint(field(self.snapshot, f"{other[0]}.fill")):
                self.text(pair, place, other)

    def text(self, pair: str, place: str, below: tuple[str, ...]) -> None:
        part = field(self.snapshot, pair)
        if not isinstance(part, dict) or not part:
            return
        widget = pair.split(".")[0]
        keys = {pair: "color", **dict.fromkeys(below, "fill")}
        keys |= {INSTEAD[path]: key for path, key in keys.items() if path in INSTEAD}
        bodies = [(field(self.snapshot, path), path.split(".")[1], key) for path, key in keys.items()]
        for states, axes in queries([one for one in bodies if isinstance(one[0], dict)]):
            if widget in ALWAYS_VARIANT and "variant" not in axes:
                continue
            own = [(path, key) for path, key in keys.items() if path in INSTEAD]
            if own and all(self.asked(path, key, states, axes) is None for path, key in own):
                continue  # all of it is the other's, whose own text it is read as
            asked = [f"{value if axis == 'variant' else f'{axis}={value}'}" for axis, value in axes.items()]
            at = " ".join([*([place] if place else []), *asked, *sorted(states)])
            self.add(pair, at, *self.place(pair, below, states, axes), states, tuple(axes.items()), below)

    def place(self, pair: str, below: tuple[str, ...], states: frozenset[str], axes: dict[str, object]) -> tuple[object, list]:
        """A text's colour and the fills below it for a query, its own plate
        the last of them."""

        def asked(path: str, key: str):
            value = self.asked(path, key, states, axes)
            return asked(INSTEAD[path], key) if value is None and path in INSTEAD else value

        fills = [asked(path, "fill") for path in below]
        plate = self.asked(pair, "plate", states, axes)
        return asked(pair, "color"), fills if plate is None else [*fills, plate]

    def asked(self, path: str, key: str, states: frozenset[str], axes: dict[str, object]):
        part = field(self.snapshot, path)
        return evaluated(part, path.split(".")[1], key, states, axes) if isinstance(part, dict) else part

    def holiday(self) -> None:
        holiday = field(self.snapshot, "calendar.holiday")
        if holiday is not None:
            view = field(self.snapshot, VIEW)
            self.add("calendar.holiday", "", holiday, [view])
            for path in HOLIDAY_ON:
                fill = field(self.snapshot, path)
                if fill is not None:
                    self.add("calendar.holiday", f"on {path}", holiday, [view, fill])

    def read(self) -> Theme:
        below = set(itertools.chain.from_iterable(STACKS.values()))
        below |= {stack[0] for _, stack in ALSO.values()}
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
        self.holiday()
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


def read_definitions(text: str) -> dict[str, Palette]:
    """The bundled palettes by name: each slot's colour in hexadecimal."""
    out: dict[str, Palette] = {}
    heads = list(re.finditer(r'name: Arc::from\("([^"]+)"\)', text))
    for head, end in itertools.zip_longest(heads, (head.start() for head in heads[1:])):
        slots = re.findall(r"(\w+): srgb8\(0x([0-9a-f]{4})_([0-9a-f]{4})\)", text[head.end() : end])
        out[head.group(1)] = {slot: shown(colour(f"#{high}{low}")) for slot, high, low in slots}
    wanted = {*GROUND_SLOTS, *ROLES, *(fill for fill, _ in ON_FILLS.values())}
    for name, slots in out.items():
        if wanted - set(slots):
            raise InputError(f"{DEFINITIONS}: {name} has no colour for {', '.join(sorted(wanted - set(slots)))}")
    return out


class Judge:
    """What is right under a palette by its definition and by the preset
    without it (the module's head, "Under a palette")."""

    def __init__(self, plain: Theme, palette: Palette):
        self.plain, self.palette = plain, palette
        grounds = {palette[slot] for slot in GROUND_SLOTS}
        self.own = {(slot, ground) for slot in TEXT_SLOTS for ground in grounds}
        for text, (fill, _) in ON_FILLS.items():
            self.own |= {(text, shown(over(colour(palette[fill]), colour(ground)))) for ground in grounds}

    def way(self, theme: Theme, row: Row) -> str | None:
        """One of `WAYS`, None where the row is right by none."""
        slots = [slot for slot in self.written_in(row) if self.holds(row, slot)]
        if not slots or self.keeps_a_fill(theme, row):
            return None
        if any((slot, row.ground) in self.own for slot in slots if row.text == self.palette[slot]):
            return "pair"
        if row.below is None:
            return None
        starts = list(self.starts(theme, row, slots))
        if any(self.is_layer(theme, row, *start) for start in starts):
            return "layer"
        if row.ratio < LEAST_LARGE or self.takes_another_part(theme, row):
            return None
        if any(self.keeps_share(theme, row, *start) for start in starts):
            return "share"
        return None

    def without(self, row: Row):
        """The text's colour in the preset without the palette, in the same
        place and state."""
        if row.below is None:
            return field(self.plain.snapshot, row.pair)
        return self.plain.place(row.pair, row.below, row.states, dict(row.axes))[0]

    def written_in(self, row: Row) -> list[str]:
        """The slots that play the part the preset's text has there: the one
        its name says or it is a shade of (`DERIVED`); those whose colour it
        is; on a coloured fill the two for such a text; for any other grey the
        window's text, and for a fainter one than that the muted one too; for
        any other colour the link."""
        derived = self.derived(row)
        if derived:
            return [derived]
        text = self.without(row)
        if not isinstance(text, str):
            return ["foreground_muted" if row.pair.endswith(".foreground_muted") else "foreground"]
        own = [slot for slot, role in ROLES.items() if same_colour(field(self.plain.snapshot, role), text)]
        window = field(self.plain.snapshot, TEXT_SLOTS["foreground"])
        if self.coloured_below(row):
            own += [*ON_FILLS, *(["foreground"] if text[:7] == window[:7] else [])]
        elif not grey(colour(text)):
            own = own or ["link"]
        else:
            own.append("foreground")
            if not same_colour(window, text):
                own.append("foreground_muted")
        return list(dict.fromkeys(own))

    def of_text(self, value: str) -> bool:
        """A grey is on the side of the scheme's text, dark in light and light
        in dark."""
        text = field(self.plain.snapshot, TEXT_SLOTS["foreground"])
        return (sum(colour(value)[:3]) < 1.5) == (sum(colour(text)[:3]) < 1.5)

    def coloured_below(self, row: Row) -> bool:
        """The uppermost fill of the preset there is the accent's or another
        colour."""
        if row.below is None:
            return False
        _, fills = self.plain.place(row.pair, row.below, row.states, dict(row.axes))
        stops = [stop for fill in fills for layer in paint(fill) for stop in layer if stop[3] > 0]
        return bool(stops) and not grey(stops[-1])

    def derived(self, row: Row) -> str | None:
        """The slot of `DERIVED`; a variant's only where the preset's text
        there is not the one of every variant (a destructive button that is on
        has the accent's)."""
        axes = dict(row.axes)
        slot = DERIVED.get((row.pair, axes.get("variant")))
        if slot and axes.get("variant") and row.below is not None:
            common = self.plain.place(row.pair, row.below, row.states, {**axes, "variant": "standard"})[0]
            slot = None if common == self.without(row) else slot
        return DERIVED.get((row.pair, None)) or slot

    def holds(self, row: Row, slot: str) -> bool:
        """The text has the slot's colour, or is another shade of it than the
        preset's."""
        if row.text[:7] == self.palette[slot][:7]:
            return True
        return slot == self.derived(row) and not same_colour(self.without(row), row.text)

    def keeps_a_fill(self, theme: Theme, row: Row) -> bool:
        """A fill that shows below the text has still the preset's colour,
        which is none of the palette's."""
        if row.below is None:
            return False
        _, fills = theme.place(row.pair, row.below, row.states, dict(row.axes))
        _, plain = self.plain.place(row.pair, row.below, row.states, dict(row.axes))
        opaque = [at for at, fill in enumerate(fills) if isinstance(fill, str) and fill != "none" and alpha(fill) == 255]
        for fill, own in list(zip(fills, plain))[max(opaque, default=0) :]:
            stops = [stop for layer in paint(fill) for stop in layer if stop[3] > 0]
            if isinstance(fill, str) and isinstance(own, str) and own != "none" and stops:
                mine = any(same_layer(stops[0], colour(value)) for value in self.palette.values())
                if same_layer(stops[0], colour(own)) and not mine:
                    return True
            elif stops and fill == own:
                return True
        return False

    def takes_another_part(self, theme: Theme, row: Row) -> bool:
        """A layer below the text has the colour of a slot, and of none that
        plays the part of the preset's layer there."""
        _, fills = theme.place(row.pair, row.below, row.states, dict(row.axes))
        _, plain = self.plain.place(row.pair, row.below, row.states, dict(row.axes))
        for fill, own in zip(fills, plain):
            if not isinstance(fill, str) or fill == "none" or not 0 < alpha(fill) < 255:
                continue
            slots = [slot for slot, value in self.palette.items() if same_layer(colour(fill), colour(value))]
            parts = self.plays(own) if isinstance(own, str) and own != "none" else []
            if slots and not any(self.palette[slot] == self.palette[part] for slot in slots for part in parts):
                return True
        return False

    def plays(self, fill: str) -> list[str]:
        """The slots that play the part of a layer of the preset: its text's for
        a grey one on the text's side, a ground's for any other grey; for
        another colour those that have it, the accent's and the selection's."""
        if grey(colour(fill)):
            return ["foreground"] if self.of_text(fill) else list(GROUND_SLOTS)
        own = []
        for slot, roles in FILL_ROLES.items():
            values = [field(self.plain.snapshot, role) for role in roles]
            if any(isinstance(value, str) and same_layer(colour(fill), colour(value)) for value in values):
                own.append(slot)
        return own + [fill for fill, _ in ON_FILLS.values()]

    def starts(self, theme: Theme, row: Row, slots: list[str]):
        """The palette's own pairs this text and its stack are made from: a
        slot, the states it is shown in, all or some of the row's, and how
        many of the fills make its ground."""
        for count in range(len(row.states), -1, -1):
            for states in map(frozenset, itertools.combinations(sorted(row.states), count)):
                _, fills = theme.place(row.pair, row.below or (), states, dict(row.axes))
                for level in range(len(fills), -1, -1):
                    grounds = {shown(ground) for ground in theme.grounds(fills[:level])}
                    for slot in slots:
                        if any((slot, ground) in self.own for ground in grounds):
                            yield slot, states, level

    def is_layer(self, theme: Theme, row: Row, slot: str, states: frozenset[str], level: int) -> bool:
        """The text is the slot's, or its colour at no less than the alpha the
        preset's text has there, and each fill over the own pair's ground is the
        slot's that plays the part of the preset's fill there (`plays`), at
        that fill's alpha or at its share of the text's."""
        text, fills = theme.place(row.pair, row.below or (), row.states, dict(row.axes))
        plain_text, plain_fills = self.plain.place(row.pair, row.below or (), row.states, dict(row.axes))
        if not isinstance(text, str) or not isinstance(plain_text, str):
            return False
        mine, text = self.palette[slot], shown(colour(text))
        if text != mine and (text[:7] != mine[:7] or alpha(text) < alpha(plain_text)):
            return False
        _, ground = theme.place(row.pair, row.below or (), states, dict(row.axes))
        for at, (fill, plain) in enumerate(zip(fills, plain_fills)):
            if not paint(fill) or at < level and fill == ground[at]:
                continue
            if not isinstance(fill, str) or not isinstance(plain, str) or plain == "none":
                return False
            if alpha(fill) == 255 or not any(same_layer(colour(fill), colour(self.palette[slot])) for slot in self.plays(plain)):
                return False
            if alpha(fill) != alpha(plain) and share(theme, fill) != share(self.plain, plain):
                return False
        return True

    def keeps_share(self, theme: Theme, row: Row, slot: str, states: frozenset[str], level: int) -> bool:
        """The text keeps as great a part of the own pair's contrast, or of the
        distance of its two colours, as the preset's keeps of the preset's."""
        mine = self.palette[slot]
        start, _ = theme.place(row.pair, row.below or (), states, dict(row.axes))
        there, _ = self.plain.place(row.pair, row.below or (), states, dict(row.axes))
        plain = field(self.plain.snapshot, ROLES[slot])
        if isinstance(start, str) and isinstance(there, str) and shown(colour(start))[:7] == mine[:7]:
            plain = there
        kept = []
        for one, own in ((theme, mine), (self.plain, plain)):
            _, grounds = one.place(row.pair, row.below or (), states, dict(row.axes))
            text, fills = one.place(row.pair, row.below or (), row.states, dict(row.axes))
            if not isinstance(own, str) or not isinstance(text, str):
                return False
            now, was = measured(one, colour(text), fills), measured(one, colour(own), grounds[:level])
            if 0.0 in was:
                return False
            kept.append([part / whole for part, whole in zip(now, was)])

        # A palette's text on its accent can be dark where the preset's is light: what a darker
        # layer takes from the one it gives to the other, so there a change counts either way.
        def least(was: float) -> float:
            return min(was, 1 / was if slot in ON_FILLS and was else 1.0)

        return any(round(now, 2) >= round(least(was), 2) for now, was in zip(*kept))


def measured(theme: Theme, text: Colour, fills: list) -> tuple[float, float]:
    """The contrast of a text on its fills and the distance of the two
    colours."""
    ground = theme.worst(text, fills)
    seen = over(text, ground)
    return contrast(seen, ground), math.dist(seen[:3], ground[:3])


def alpha(value: str) -> int:
    return round(colour(value)[3] * 255)


def grey(value: Colour) -> bool:
    """A neutral colour, libadwaita's black and Breeze's greys with a breath
    of blue among them."""
    return max(value[:3]) - min(value[:3]) < 0.1


def same_colour(value, other: str) -> bool:
    return isinstance(value, str) and shown(colour(value)) == shown(colour(other))


def same_layer(fill: Colour, slot: Colour) -> bool:
    """Whether a layer is of a slot's colour, as 8 bits hold it multiplied by
    its alpha, which is how Qt's raster lays it."""
    return all(abs(a - b) * fill[3] * 255 <= 1.0 for a, b in zip(fill[:3], slot[:3]))


def share(theme: Theme, fill: str) -> float:
    """A layer's alpha as a part of the window text's: libadwaita's layers
    are its `currentColor`, which has an alpha of its own, at so much."""
    text = field(theme.snapshot, TEXT_SLOTS["foreground"])
    return round(alpha(fill) / alpha(text), 2) if isinstance(text, str) and alpha(text) else 0.0


class Group(facts.Group):
    def covers(self, case: Row) -> bool:
        return (
            case.colours in self.lists["colours"]
            and any(fnmatch.fnmatchcase(case.theme, p) for p in self.lists["presets"])
            and any(fnmatch.fnmatchcase(case.pair, p) for p in self.lists["pairs"])
            and ("at" not in self.lists or any(set(one.split()) <= case.words for one in self.lists["at"]))
        )

    @property
    def of_palettes(self) -> bool:
        return any("+" in preset for preset in self.lists["presets"])


def read_record(text: str) -> tuple[list[Group], list[str]]:
    return facts.read_record(RECORD, text, Group, ("presets", "pairs", "colours"), ("at",))


def without_at(groups: list[Group], low: list[Row], rows: list[Row]) -> list[str]:
    """The reasons that speak of a state of a text the preset has in several,
    and do not say `at` which their judgement is."""
    several: dict[tuple[str, str], set[frozenset[str]]] = defaultdict(set)
    for row in rows:
        several[row.theme, row.pair].add(row.states)
    out = []
    for group in groups:
        said = [state for state, words in STATE_WORDS.items() if re.search(rf"\b(?:{words})\b", group.text)]
        covered = [row for row in low if group.covers(row)]
        if group.open or "at" in group.lists or not said:
            continue
        if any(len(several[row.theme, row.pair]) > 1 for row in covered):
            now = sorted({" ".join(sorted(row.states)) or "rest" for row in covered})
            out.append(f"{group.place}: speaks of `{'`, `'.join(said)}` and has no `at`; its pairs stand at {', '.join(now)}")
    return out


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
        unused = group.unused(low)
        if len(unused) == sum(map(len, group.lists.values())):
            errors.append(f"{group.place}: names no pair below {LEAST}")
        else:
            errors += [f"{group.place}: `{one}` names no pair below {LEAST} of this group" for one in unused]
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
        ratio = "" if key[2] == UNSTATED else f": {ratios[key]:.2f}"
        out.append(f"  {key[0]}: {key[1]}: {key[2]}{ratio} ({where})")
    return out


def read_theme(path: Path, name: str, scheme: str, inactive: bool = False) -> Theme:
    try:
        return Theme(name, scheme, json.loads(read(path)), inactive).read()
    except json.JSONDecodeError as e:
        raise InputError(f"{path}: {e}") from e
    except InputError as e:
        raise InputError(f"{path}: {e}") from e


def below(theme: Theme, disabled: bool = False) -> list[Row]:
    """The pairs below 4.5, a text without a colour not among them."""
    return [row for row in theme.rows if row.ratio < LEAST and row.disabled == disabled and row.text != UNSTATED]


def unstated(theme: Theme, findings: list[facts.Finding]) -> list[Row]:
    """The enabled texts whose colour the preset leaves out without saying so
    in docs/value-findings.toml."""
    return [
        row
        for row in theme.rows
        if row.text == UNSTATED
        and not row.disabled
        and not any(
            finding.property == f"{row.pair}.color" and not finding.states and finding.of(theme.name, theme.scheme)
            for finding in findings
        )
    ]


def read_palettes(root: Path, presets: list[str]) -> list[Theme]:
    """The themes the test wrote: `<preset>+<palette>.json`, the scheme the
    palette's own, each followed by the same in an inactive window, of which
    the rows are those the first does not have. Every palette has to stand over
    every preset."""
    themes = []
    for path in sorted(root.glob("*+*.json")):
        if path.stem.split("+", 1)[0] not in presets or path.stem.endswith(INACTIVE):
            continue
        try:
            scheme = str(field(json.loads(read(path)), "context.scheme")).lower()
        except json.JSONDecodeError as e:
            raise InputError(f"{path}: {e}") from e
        active = read_theme(path, path.stem, scheme)
        inactive = read_theme(path.with_name(f"{path.stem}{INACTIVE}.json"), path.stem, scheme, True)
        seen = {(row.pair, row.at, row.colours) for row in active.rows}
        inactive.rows = [
            replace(row, at=f"inactive {row.at}".strip())
            for row in inactive.rows
            if (row.pair, row.at, row.colours) not in seen
        ]
        themes += [active, inactive]
    names = {theme.name for theme in themes}
    palettes = {name.split("+", 1)[1] for name in names}
    missing = [f"{preset}+{palette}" for palette in sorted(palettes) for preset in presets if f"{preset}+{palette}" not in names]
    if missing or not palettes:
        raise InputError(f"{root}: {', '.join(missing) or 'no theme of a palette'} is not there")
    return themes


def right_by_rule(themes: list[Theme], folder: Path) -> list[Row]:
    """Prints how many of the palettes' pairs below 4.5 each of `WAYS` passes
    and the lowest of them, and returns the others. `folder` holds the presets
    without a palette in an inactive window."""
    definitions = read_definitions(read(DEFINITIONS))
    plain: dict[tuple[str, str, bool], Theme] = {}
    judged = []
    for theme in themes:
        preset, palette = theme.name.split("+", 1)
        if palette not in definitions:
            raise InputError(f"{DEFINITIONS}: no palette {palette}")
        key = (preset, theme.scheme, theme.inactive)
        if key not in plain:
            file = f"{preset}.{theme.scheme}"
            path = folder / f"{file}{INACTIVE}.json" if theme.inactive else SNAPSHOTS / f"{file}.json"
            plain[key] = read_theme(path, preset, theme.scheme, theme.inactive)
        judge_of = Judge(plain[key], definitions[palette])
        judged += [(row, judge_of.way(theme, row)) for row in below(theme)]
    passed: dict[str, list[Row]] = {way: [] for way in WAYS}
    left = []
    for row, way in judged:
        passed.get(way or "", left).append(row)
    for way, rows in passed.items():
        texts = {(row.theme, row.pair, row.colours) for row in rows}
        lowest = min(rows, key=lambda row: row.ratio, default=None)
        least = f", the lowest {lowest.ratio:.2f}: {lowest.theme} {lowest.pair} ({lowest.at or 'at rest'}), {lowest.colours}" if lowest else ""
        print(f"right as {WAYS[way]}: {len(texts)}{least}")
    return left


def run(form_only: bool, palettes: Path | None, version: str | None = None, lists=(facts.CORRECTED, facts.LATER)) -> int:
    corrected, later = lists
    presets = list(corrected)
    if palettes is not None:
        themes = read_palettes(palettes, presets)
    else:
        themes = [
            read_theme(SNAPSHOTS / f"{preset}.{scheme}.json", preset, scheme)
            for preset in presets
            for scheme in SCHEMES
        ]
    # What a preset leaves out it leaves out under every palette.
    findings = facts.unstated_findings(FINDINGS, read(FINDINGS)) if palettes is None else []
    bare = [row for theme in themes for row in unstated(theme, findings)] if palettes is None else []
    for theme in themes:
        print(
            f"{theme.name} {theme.scheme}{' inactive' if theme.inactive else ''}: {len(theme.rows)} pairs, {len(below(theme))} below {LEAST}, "
            f"{len(below(theme, disabled=True))} more of a disabled text, "
            f"{len([row for row in bare if (row.theme, row.scheme) == (theme.name, theme.scheme)])} without a stated colour"
        )
    if palettes is None:
        low = [row for theme in themes for row in below(theme)] + bare
    else:
        low = right_by_rule(themes, palettes)
    everything, errors = read_record(read(RECORD))
    errors += facts.missing_rows(everything, DOCS)
    release = None if form_only else version or facts.workspace_version()
    errors += facts.uncorrected(SNAPSHOTS, corrected, later, release)
    # A group is of the presets or of the palettes over them.
    groups = [group for group in everything if group.of_palettes == (palettes is not None)]
    unnamed, still_open, faults = judge(low, groups)
    errors += faults + without_at(groups, low, [row for theme in themes for row in theme.rows])
    opened = {row for found in still_open.values() for row in found}

    def count(found) -> int:
        return len({(row.theme, row.scheme, row.pair, row.colours) for row in found})

    print(
        f"{count(low)} texts below {LEAST} or without a colour: {count(set(low) - opened - set(unnamed))} judged, "
        f"{count(opened)} open in {len(still_open)} groups, {count(unnamed)} named nowhere"
    )
    print(f"not read: {', '.join(f'{name} (to be corrected in {due})' for name, due in later.items()) or 'none'}")
    for error in errors:
        print(f"form: {error}")
    if unnamed:
        print(f"not judged ({RECORD} names them nowhere):")
        for line in lines_of(unnamed):
            print(line)
    if errors or unnamed:
        return 1
    asked = [group for group in everything if group.open]
    if form_only or not asked:
        return 0
    for group in asked:
        print(f"open: {group.place}: {group.text}")
        for line in lines_of(still_open.get(group.place, [])):
            print(line)
    return 1


def report(preset: str) -> int:
    for scheme in SCHEMES:
        theme = read_theme(SNAPSHOTS / f"{preset}.{scheme}.json", preset, scheme)
        print(f"{preset} {scheme}: {len(theme.rows)} pairs, {len(below(theme))} below {LEAST}")
        for row in sorted(theme.rows, key=lambda row: (row.disabled, row.ratio)):
            ratio = f"{row.ratio:6.2f}" if row.text != UNSTATED else "     -"
            print(f"  {ratio}  {row.pair} {row.at}: {row.colours}")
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
    row_part = {
        "row": {
            "base": {"fill": "#ffffff"},
            "rules": [
                {"states": ["selected"], "row": {"fill": "#000080"}},
                {"states": ["hover"], "row": {"fill": "#eeeeee"}},
            ],
        },
        "item_label": {
            "base": {"family": "A", "color": "#000000"},
            "rules": [{"states": ["selected"], "item_label": {"color": "#ffffff"}}],
        },
    }
    rows = read_rows(snapshot(list=row_part), "list.item_label")
    check("two rules at once", rows["hover selected"], ("#ffffff on #eeeeee", 1.16))
    apart = {**row_part, "row": {**row_part["row"], "exclusive": [["selected", "hover"]]}}
    check("two states one part excludes", read_rows(snapshot(list=apart), "list.item_label")["hover selected"][0], "#ffffff on #000080")
    alone = {**apart, "item_label": {**row_part["item_label"], "exclusive": [["selected", "hover"]]}}
    check("two that every part excludes", sorted(read_rows(snapshot(list=alone), "list.item_label")), ["", "hover", "selected"])
    tree = {
        "row": {"base": {}},
        "highlight": {"base": {}, "rules": [{"states": ["selected"], "highlight": {"fill": "none"}}]},
        "item_label": {"base": {}, "rules": [{"states": ["hover"], "item_label": {"color": "#777777"}}]},
    }
    lit = snapshot(list={**row_part, "highlight": {"fill": "#123456"}}, tree=tree)
    check(
        "a part that states only what it has otherwise",
        {at: colours for at, (colours, _) in read_rows(lit, "tree.item_label").items()},
        {"hover": "#777777 on #123456", "selected": "#ffffff on #000080", "hover selected": "#777777 on #eeeeee"},
    )
    bars = {"toolbar": {"button_label": {"base": {"color": "#767676"}}}, "window": {"tools_area": {"fill": "#eeeeee"}}}
    check(
        "the tools area",
        {at: colours for at, (colours, _) in read_rows(snapshot(**bars), "toolbar.button_label").items()},
        {"": "#767676 on #ffffff", "tools-area": "#767676 on #eeeeee"},
    )
    plated = {"text": {"base": {"color": "#101010"}, "rules": [{"states": ["hover"], "text": {"color": "#ffffff", "plate": "#000000"}}]}}
    plated["field"] = {"fill": "#eeeeee"}
    check(
        "a text on its own plate",
        {at: colours for at, (colours, _) in read_rows(snapshot(input=plated), "input.text").items()},
        {"": "#101010 on #eeeeee", "hover": "#ffffff on #000000"},
    )
    theme = Theme("one", "light", snapshot(button=button)).read()
    check("a disabled text apart", {row.at for row in below(theme, disabled=True)} >= {"disabled", "primary disabled"}, True)
    check("and not below", {row.at for row in below(theme)}, {"primary", "primary hover", "primary pressed", "primary hover pressed"})
    check("a view over the window", read_rows(snapshot(), "colors.view.foreground"), {"": ("#000000 on #7f7f7f", 5.24)})
    layers = [{"kind": "solid", "color": "#000000"}, {"kind": "solid", "color": "#ffffff80"}]
    check("layers, bottom to top", [shown(c) for c in Theme("one", "light", snapshot()).grounds([layers])], ["#808080"])
    bare = Theme("one", "light", snapshot(tooltip={"text": {"weight": 400}})).read()
    check("no colour stated", [(r.pair, r.colours) for r in unstated(bare, [])], [("tooltip.text", "unstated")])
    check("no colour stated, no pair below", below(bare), [])
    check("as a finding says", unstated(bare, [facts.Finding("tooltip.text.color", "", "one", None)]), [])
    check("a finding of a state", len(unstated(bare, [facts.Finding("tooltip.text.color", "HOVER", "one", None)])), 1)
    refused("a text no stack names", lambda: Theme("one", "light", snapshot(unknown={"label": {"weight": 400}})).read())
    refused("a fill no stack names", lambda: Theme("one", "light", snapshot(unknown={"row": {"fill": "#ffffff"}})).read())
    refused("a window that is not opaque", lambda: Theme("one", "light", {"colors": {"window": {"background": "#ffffff80"}}}))

    low = below(theme)

    def verdict(record: str):
        groups, errors = read_record(record)
        unnamed, still_open, faults = judge(low, groups)
        faults += without_at(groups, low, theme.rows)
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
    at = whole.replace("row =", 'at = ["{}"]\nrow =').replace("{button}", "button")
    check("at a state", verdict(at.replace("{}", "pressed")), (len([r for r in low if "pressed" not in r.states]), 0, 0))
    check("at rest", verdict(at.replace("{}", "light rest")), (len([r for r in low if r.states]), 0, 0))
    check("in the other scheme", verdict(at.replace("{}", "dark")), (len(low), 0, 1))
    spoken = whole.replace('"y"', '"a pressed button"')
    check("a reason that speaks of a state", verdict(spoken), (0, 0, 1))
    check("the same, with its state", verdict(spoken.replace("row =", 'at = ["rest", "pressed", "hover"]\nrow =')), (0, 0, 0))
    check("no row", verdict(whole.replace('row = "x"\n', ""))[2], 1)
    check("an empty reason", verdict(whole.replace('"y"', '" "'))[2], 1)
    check("another table", verdict(whole + "[[reasons]]\n")[2], 1)
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        text = json.dumps({"context": {"scheme": "dark"}, **snapshot()})
        for name, window in itertools.product(("one+nord", "two+nord", "three+nord"), ("", INACTIVE)):
            (root / f"{name}{window}.json").write_text(text, encoding="utf-8")
        found = [(theme.name, theme.scheme, theme.inactive) for theme in read_palettes(root, ["one", "two"])]
        want = [(name, "dark", inactive) for name in ("one+nord", "two+nord") for inactive in (False, True)]
        check("the palettes over the corrected presets", found, want)
        grey = {"window": {"title": {"color": "#999999"}}}
        faint = json.dumps({"context": {"scheme": "dark"}, **snapshot(**grey)})
        (root / f"one+nord{INACTIVE}.json").write_text(faint, encoding="utf-8")
        found = [(row.at, row.colours) for theme in read_palettes(root, ["one"]) for row in theme.rows if theme.inactive]
        check("what an inactive window changes", found, [("inactive", "#999999 on #ffffff")])
        (root / f"two+nord{INACTIVE}.json").unlink()
        refused("no inactive window", lambda: read_palettes(root, ["one", "two"]))
        refused("a palette not over every preset", lambda: read_palettes(root, ["one", "four"]))
        refused("no palette", lambda: read_palettes(root / "none", ["one"]))

    slots = dict.fromkeys(("window_bg", "view_bg", "header_bg", "sidebar_bg", "tooltip_bg"), "#ffffff")
    slots |= dict.fromkeys(("surface_bg", "selection_bg"), "#eeeeee") | {"accent": "#2266cc", "error": "#aa2222"}
    slots |= dict.fromkeys(("foreground", "selection_fg"), "#555555") | {"foreground_muted": "#999999", "caret": "#885500"}
    slots |= {"accent_fg": "#ffffff", "link": "#2266cc", "warning": "#775500", "success": "#227722", "info": "#2266cc"}

    def way(pair: str, text: tuple[str, str], fills: tuple[str, str], rest: tuple[str, str] = ("#ffffff", "#ffffff")) -> str | None:
        """How a pressed text of a widget is right: the preset's and the
        palette's colour of it, of the fill below it, and of that at rest."""
        read_as = []
        for name, color, pressed, still, fore in zip(("one", "one+own"), text, fills, rest, ("#000000", "#555555")):
            widget, part = pair.split(".")
            below = STACKS[pair][0].split(".")[1]
            snap = snapshot(
                **{
                    widget: {
                        part: {"base": {"color": color}},
                        below: {"base": {"fill": still}, "rules": [{"states": ["pressed"], below: {"fill": pressed}}]},
                    }
                }
            )
            snap["colors"]["window"] = {**snap["colors"]["window"], "foreground": fore}
            read_as.append(Theme(name, "light", snap).read())
        plain, over_it = read_as
        row = next(row for row in over_it.rows if row.pair == pair and row.at == "pressed")
        return Judge(plain, slots).way(over_it, row)

    same = ("#ffffff", "#ffffff")
    check("the palette's own pair", way("input.placeholder", ("#666666", "#999999"), same), "pair")
    check("its text on a grey of the preset", way("input.placeholder", ("#666666", "#999999"), ("#dddddd", "#dddddd")), None)
    faint = ("#00000066", "#55555566")
    check("the preset's layer of the palette's text", way("input.placeholder", faint, same), "layer")
    check("a fainter one", way("input.placeholder", (faint[0], "#55555533"), same), None)
    black, grey = "#00000066", "#55555566"
    texts = ("#000000", "#555555")
    check("a grey the preset left", way("input.placeholder", ("#888888", "#888888"), same), None)
    check("the preset's layer below it", way("input.text", texts, (black, grey)), "layer")
    check("a layer that keeps the preset's black", way("input.text", texts, (black, black)), None)
    check("a faint one that does", way("input.text", texts, ("#00000009", "#00000009")), None)
    check("a layer in the palette's error", way("input.text", texts, ("#00000040", "#aa222240")), None)
    check("a layer in its caret's colour", way("input.text", texts, ("#00000080", "#88550080")), None)
    check("a white layer in its ground's", way("input.text", texts, ("#ffffffb3", "#eeeeeeb3")), "layer")
    check("the window's text in the muted one", way("input.text", ("#000000", "#999999"), same), None)
    check("the window's text in the success's", way("input.text", ("#000000", "#227722"), same), None)
    check("no greater share", way("input.text", texts, ("#808080", "#c0c0c0")), "share")
    check("no greater share, below 3", way("input.text", texts, ("#808080", "#a0a0a0")), None)
    check("a greater share", way("input.text", texts, ("#eeeeee", "#c0c0c0")), None)
    grows = way("input.text", texts, ("#ffffff", "#b0b0b0"), ("#777777", "#ffffff"))
    check("a loss where the preset's text gains", grows, None)
    check("the same of a text on the accent", way("button.label", ("#ffffff", "#ffffff"), ("#2266cc", "#5588dd"), ("#88aaee", "#2266cc")), "share")

    def visited(own: str, mine: str) -> str | None:
        """How a visited link in the preset's colour and in the palette's
        theme is right."""
        plain, over_it = (snapshot(), snapshot())
        plain["colors"]["link_visited"], over_it["colors"]["link_visited"] = own, mine
        row = next(row for row in Theme("one+own", "light", over_it).read().rows if row.pair == "colors.link_visited")
        return Judge(Theme("one", "light", plain).read(), slots).way(Theme("one+own", "light", over_it), row)

    def destructive(own: str) -> str | None:
        """How a destructive button that is on, the palette's text of the
        accent on a shade of it, is right, the preset's text there `own`."""
        read_as = []
        for name, text, rest, shade in (("one", own, "#88aaee", "#2266cc"), ("one+own", "#ffffff", "#2266cc", "#5588dd")):
            on = {"states": ["checked"], "label": {"color": "#ffffff"}, "body": {"fill": shade}}
            red = {"states": ["checked"], "variant": "destructive", "label": {"color": text}}
            button = {
                "body": {"base": {"fill": rest}, "rules": [{k: on[k] for k in ("states", "body")}]},
                "label": {"base": {"color": "#ffffff"}, "rules": [{k: on[k] for k in ("states", "label")}, red]},
            }
            read_as.append(Theme(name, "light", snapshot(button=button)).read())
        plain, over_it = read_as
        row = next(row for row in over_it.rows if row.pair == "button.label" and row.at == "destructive checked")
        return Judge(plain, slots).way(over_it, row)

    check("the accent's text on a destructive button that is on", destructive("#ffffff"), "share")
    check("the accent's text where the preset's is its error's", destructive("#cc0000"), None)

    check("a visited link in the palette's link", visited("#9b59b6", "#2266cc"), "pair")
    check("the preset's own visited link", visited("#9b59b6", "#9b59b6"), None)
    lines = "\n".join(f"{slot}: srgb8(0x{value[1:5]}_{value[5:]}ff)," for slot, value in slots.items())
    definition = f'name: Arc::from("nord"),\n{lines}\n'
    check("a definition", read_definitions(definition), {"nord": slots})
    refused("a definition without a colour", lambda: read_definitions(definition.replace("link:", "line:")))

    def ran(form_only: bool, record: str, version: str = "0.8.3", palette: str | None = None) -> int:
        """The exit code over a preset whose button label is below 4.5, one
        that is not corrected, and a palette over the first."""

        def theme_of(label: str) -> dict:
            return snapshot(button={"label": {"base": {"family": "A", "color": label}}})

        files = {"Cargo.toml": "", str(FINDINGS): "", str(RECORD): record, str(DEFINITIONS): definition}
        files["docs/todo_v0.8.3_correct-values-facts/gnome.md"] = "| row | what |\n| E67 | tag |\n"
        for name, scheme in itertools.product(("one", "two"), SCHEMES):
            files[str(SNAPSHOTS / f"{name}.{scheme}.json")] = json.dumps(theme_of("#777777"))
        if palette is not None:
            for window in ("", INACTIVE):
                files[f"themes/one+nord{window}.json"] = json.dumps({"context": {"scheme": "dark"}, **theme_of(palette)})
            files[f"themes/one.dark{INACTIVE}.json"] = json.dumps(theme_of("#777777"))
        folder = None if palette is None else Path("themes")
        lists = ({"one": ""}, {"two": "0.8.4"})
        return facts.exit_code(files, lambda: run(form_only, folder, version, lists))[0]

    grey = (
        '[[reason]]\npresets = ["one"]\npairs = ["button.label"]\ncolours = ["#777777 on #ffffff"]\n'
        'row = "gnome.md E67"\nreason = "y"\n'
    )
    asked = grey.replace("reason]]", "open]]").replace('row = "gnome.md E67"\nreason', "question")
    nord = '[[open]]\npresets = ["*+nord"]\npairs = ["button.label"]\ncolours = ["#888888 on #ffffff"]\nquestion = "z"\n'
    check("a release, all judged", ran(False, grey), 0)
    check("a release, an open group", ran(False, asked), 1)
    check("the form, an open group", ran(True, asked), 0)
    check("the form, a pair named nowhere", ran(True, ""), 1)
    check("the form, a row that does not exist", ran(True, grey.replace("E67", "E68")), 1)
    check("a release, an open group of a palette", ran(False, grey + nord), 1)
    check("the form, an open group of a palette", ran(True, grey + nord), 0)
    check("the palettes, open", ran(True, grey + nord, palette="#888888"), 0)
    check("the palettes, named nowhere", ran(True, grey, palette="#888888"), 1)
    check("the release that corrects a preset", ran(False, grey, "0.8.4"), 1)
    check("a record that is no TOML", ran(True, "[["), 2)
    check("a palette over a preset", fnmatch.fnmatchcase("adwaita+nord", "*+nord"), True)

    for failure in failures:
        print(f"self-test: {failure}")
    print(f"self-test: {'FAILED' if failures else 'ok'}")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("--form", action="store_true", help="open groups do not fail")
    parser.add_argument("--palettes", metavar="DIR", type=Path, help="the palettes over the presets, from DIR")
    parser.add_argument("--version", help="the release checked, where it is not Cargo.toml's")
    parser.add_argument("--report", metavar="PRESET", help="print every pair of one preset")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        return report(args.report) if args.report else run(args.form, args.palettes, args.version)
    except InputError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
