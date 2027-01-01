#!/usr/bin/env python3
"""Fit what macOS paints from the accent to the accent it reports (unit M2 of 0.8.4, macos.md 35 and 40).

Input: measured/macos-run-e-accents.toml (the painted pixels of each part under each accent) and
measured/macos-run-e-nscolors.toml (the NSColors reported with them), macOS 15, 26 and 27. The accent x is
`controlAccentColor` of the same start and appearance. Eight accents differ: graphite, red, orange, yellow, green, blue,
purple, pink; multicolour reads as blue in every pixel (MAC-50.2).

Formulas, in the specification's order, the simplest first; x and y are channels in 0..255, every result is rounded to
8 bits and clamped as `Color::to_srgb8` does:

    reported        y = x
    shared mix      y = x + t (g - x), t one of the three constants the preset has (0.025, 0.12, 0.04)
    mix             y = x + t (g - x), g = 0 (black) or 255 (white), one t for the three channels
    one line        y = s x + o, one s and o for the three channels (a mix with the grey o / (1 - s) where s < 1)
    line a channel  y = s x + o, an s and an o for each channel
    table           the measured colours

Each is fitted to make the greatest difference smallest (golden-section search on t or s; the best o for an s is known in
closed form; a measured 0 or 255 binds on one side only, as the clamp does). Its constants are then rounded as printed (t, s
to 0.001, o to 0.1) and the greatest difference is taken again with them, over all accents, all channels and every row of
pixels inside the part's edge rows. For a translucent part the difference is the one of the painted colour, the greater of
the two over black and over white, and the one of the solved straight colour stands beside it. A formula is taken when the
difference is at most 2 (spec §5). `left out` is the same fit made without one accent, in turn, and the greatest difference
it then has for that accent: what an accent outside Apple's eight may get.

macOS 15 paints its filled parts as vertical gradients. Each accent gets a line a channel over the height, 0 at the part's
top and 1 at its bottom, with a stop more where a channel reaches 0 or 255, and a flat end where the column has one; the
greatest difference is over every row but the edge rows, over all the parts of the group.

Run: `python3 -I fit_accents_macos.py > fit_accents_macos.out` (standard library only; about 5 s).
"""

import functools
import math
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent / "measured"
TOLERANCE = 2
ACCENTS = ["graphite", "red", "orange", "yellow", "green", "blue", "purple", "pink"]
SCHEMES = {"aqua": "light", "darkAqua": "dark"}
GOLDEN = (math.sqrt(5.0) - 1.0) / 2.0

PAINTED = tomllib.loads((HERE / "macos-run-e-accents.toml").read_text())
REPORTED = tomllib.loads((HERE / "macos-run-e-nscolors.toml").read_text())


def rgba(text):
    c = [int(text[i : i + 2], 16) for i in range(1, len(text), 2)]
    return tuple(c + [255] if len(c) == 3 else c)


def hexa(c):
    return "#" + "".join(f"{v:02x}" for v in (c[:3] if c[3] == 255 else c))


def to8(v):
    return min(max(math.floor(v + 0.5), 0), 255)


def accent(version, name, scheme):
    return rgba(PAINTED[version][name][scheme]["controlAccentColor"])[:3]


# --- the fits -------------------------------------------------------------------------------------------------------


def golden(f, lo, hi, steps=42):
    a, b = hi - GOLDEN * (hi - lo), lo + GOLDEN * (hi - lo)
    fa, fb = f(a), f(b)
    for _ in range(steps):
        if fa <= fb:
            hi, b, fb = b, a, fa
            a = hi - GOLDEN * (hi - lo)
            fa = f(a)
        else:
            lo, a, fa = a, b, fb
            b = lo + GOLDEN * (hi - lo)
            fb = f(b)
    return (lo + hi) / 2


def fit_mix(pairs, grey):
    t = golden(lambda t: max(abs(x + t * (grey - x) - y) for x, y in pairs), 0.0, 1.0)
    return max(abs(x + t * (grey - x) - y) for x, y in pairs), t


def fit_line(pairs, low=-0.5, high=3.0):
    """s and o of the line whose greatest difference from the pairs is smallest, a measured 0 or 255 being a clamp."""
    pairs = sorted(set(pairs))
    under = [(x, y) for x, y in pairs if y > 0]  # the line may not lie below these
    over = [(x, y) for x, y in pairs if y < 255]  # nor above these

    if not under or not over:  # every value at one clamp
        return 0.0, float(pairs[0][1])

    def bounds(s):
        a = max(y - s * x for x, y in under)
        b = max(s * x - y for x, y in over)
        return max((a + b) / 2, 0.0), (a - b) / 2

    s = golden(lambda s: bounds(s)[0], low, high)
    return s, bounds(s)[1]


@functools.cache
def fitted(kind, data):
    """`data`: ((accent name, x, y), ...) -> a function x -> y and its constants as text."""
    channels = [[(x[c], y[c]) for _, x, y in data] for c in range(3)]
    every = channels[0] + channels[1] + channels[2]
    if kind == "mix":
        (_, t0), (_, t1) = fit_mix(every, 0), fit_mix(every, 255)
        worst, t, grey = min((fit_mix(every, 0)[0], t0, 0), (fit_mix(every, 255)[0], t1, 255))
        t = round(t, 3)
        return mix(t, grey), f"t {t:.3f} to {'black' if grey == 0 else 'white'}"
    if kind == "one line":
        s, o = fit_line(every)
        s, o = round(s, 3), round(o, 1)
        return line([(s, o)] * 3), f"s {s:.3f} o {o:+.1f}"
    lines = [tuple(round(v, d) for v, d in zip(fit_line(pairs), (3, 1))) for pairs in channels]
    return line(lines), " ".join(f"{n} {s:.3f} {o:+.1f}" for n, (s, o) in zip("rgb", lines))


def mix(t, grey):
    return lambda x: tuple(to8(v + t * (grey - v)) for v in x)


def line(lines):
    return lambda x: tuple(to8(s * v + o) for v, (s, o) in zip(x, lines))


def straight(a, b):
    return max(abs(a[c] - b[c]) for c in range(3))


def painted(a, b):
    """The greatest difference of two colours with alpha, each laid over black and over white, in 8 bits."""
    def over(c, back):
        return [to8((v * c[3] + back * (255 - c[3])) / 255) for v in c[:3]]
    return max(abs(p - q) for back in (0, 255) for p, q in zip(over(a, back), over(b, back)))


# --- the parts ------------------------------------------------------------------------------------------------------

# part of the run, home in the model, the preset's own mix that could serve it
PARTS = [
    ("default_button", "button.body(DEFAULT)", 0.0),
    ("default_button_pressed", "button.body(DEFAULT|PRESSED)", None),
    ("checkbox_on", "checkbox.indicator(CHECKED)", 0.025),
    ("checkbox_mixed", "checkbox.indicator(INDETERMINATE)", 0.025),
    ("radio_on", "radio.indicator(CHECKED)", 0.025),
    ("checkbox_on_pressed", "checkbox.indicator(CHECKED|PRESSED)", 0.12),
    ("checkbox_mixed_pressed", "checkbox.indicator(INDETERMINATE|PRESSED)", 0.12),
    ("radio_on_pressed", "radio.indicator(CHECKED|PRESSED)", 0.12),
    ("checkbox_disabled_on", "checkbox.indicator(CHECKED|DISABLED)", 0.04),
    ("radio_disabled_on", "radio.indicator(CHECKED|DISABLED)", 0.04),
    ("switch_on", "switch.track(CHECKED)", 0.025),
    ("switch_on_pressed", "switch.track(CHECKED|PRESSED)", 0.12),
    ("switch_disabled_on", "switch.track(CHECKED|DISABLED)", 0.04),
    ("slider_fill", "slider.active_track", 0.025),
    ("slider_fill_pressed", "slider.active_track(PRESSED)", 0.12),
    ("progress_fill", "progress_bar.fill", 0.0),
    ("segment_selected", "segmented_control.segment(SELECTED)", 0.025),
    ("segment_selected_pressed", "segmented_control.segment(SELECTED|PRESSED)", 0.12),
    ("toolbar_toggle_on", "toolbar.button(CHECKED)", 0.0),
    ("toolbar_image_on", "toolbar.button(CHECKED), an icon alone", 0.0),
    ("toolbar_toggle_on_pressed", "toolbar.button(CHECKED|PRESSED)", None),
    ("toolbar_image_on_pressed", "toolbar.button(CHECKED|PRESSED), an icon alone", None),
    ("popup_arrow_cell", "combo_box.arrow_area", None),
    ("menu_row_highlighted", "menu.item(HOVER)", None),
]
NSCOLORS = [
    ("selectedContentBackgroundColor", "selection.background"),
    ("selectedTextBackgroundColor", "text_selection.background"),
    ("keyboardFocusIndicatorColor", "focus_ring"),
    ("textInsertionPointColor", "the caret"),
]


def rows(version, name, scheme, part):
    """The part's pixels inside its edge rows, top to bottom."""
    p = PAINTED[version][name][scheme][part]
    column = [rgba(c) for c in p["column"]]
    if part == "menu_row_highlighted":  # the column is the whole menu's, its first pixel window row 40
        column = column[p["y"] - 40 :][: p["rows"]]
        assert hexa4(column[0]) == p["top"], (version, name, scheme)
    return column[1:-1] if len(column) > 2 else column


def hexa4(c):
    return "#" + "".join(f"{v:02x}" for v in c)


def spread(column):
    return max(max(c[i] for c in column) - min(c[i] for c in column) for i in range(3))


def middle(column):
    return tuple(to8((max(c[i] for c in column) + min(c[i] for c in column)) / 2) for i in range(4))


def table_check():
    """macOS 15's one-colour parts and the menu's row against the slider's table."""
    for scheme in SCHEMES:
        for version, part in (("macos-15", "slider_fill_pressed"), ("macos-15", "progress_fill"),
                              ("macos-15", "menu_row_highlighted"), ("macos-26", "menu_row_highlighted")):
            worst = {a: max(straight(middle(rows("macos-15", a, scheme, "slider_fill")), c) for c in rows(version, a, scheme, part))
                     for a in ACCENTS}
            print(f"{version} {SCHEMES[scheme]:5} {part:22} colour against slider_fill's: "
                  + ", ".join(f"{a} {w}" for a, w in worst.items()))


def report(version, scheme, part, home, measured, mix_constant):
    """Every formula over `measured` ({accent: rows of pixels}); returns the one taken."""
    target = {a: middle(measured[a]) for a in ACCENTS}
    alphas = sorted(target[a][3] for a in ACCENTS)
    alpha = 0x70 if mix_constant == 0.04 and alphas[len(alphas) // 2] in (0x70, 0x71) else alphas[len(alphas) // 2]
    data = tuple((a, accent(version, a, scheme), target[a][:3]) for a in ACCENTS)
    grey = 0 if scheme == "aqua" else 255

    def differences(f, names):
        both = [0, 0]
        for a in names:
            y = f(accent(version, a, scheme)) + (alpha,)
            for pixel in measured[a]:
                both[0] = max(both[0], painted(y, pixel))
                both[1] = max(both[1], straight(y, pixel))
        return both

    print(f"{version} {SCHEMES[scheme]} | {home} | {part}, alpha {alpha:02x}"
          + (f" ({alphas[0]:02x} to {alphas[-1]:02x})" if alphas[0] != alphas[-1] else ""))
    taken = None
    without = [a for a in ACCENTS if a != "graphite"]
    tried = [("reported", lambda d: (mix(0.0, 0), ""))]
    if mix_constant:
        tried.append(("shared mix", lambda d: (mix(mix_constant, grey), f"t {mix_constant} to {'black' if grey == 0 else 'white'}")))
    tried += [(k, functools.partial(fitted, k)) for k in ("mix", "one line", "line a channel")]
    for kind, make in tried:
        f, constants = make(data)
        worst, plain = differences(f, ACCENTS)
        left = max((differences(make(tuple(d for d in data if d[0] != a))[0], [a])[0], a) for a in ACCENTS)
        text = f"    {kind:15}{constants:52} greatest {worst:3}"
        if alpha != 255:
            text += f" (straight {plain})"
        text += f"  left out {left[0]} ({left[1]})" if kind not in ("reported", "shared mix") else ""
        if worst > TOLERANCE and kind not in ("reported", "shared mix"):
            g, own = make(tuple(d for d in data if d[0] != "graphite"))
            some = differences(g, without)[0]
            loo = max((differences(make(tuple(d for d in data if d[0] not in (a, "graphite")))[0], [a])[0], a) for a in without)
            text += f" | graphite apart: {own} greatest {some} left out {loo[0]} ({loo[1]})"
        print(text)
        if taken is None and worst <= TOLERANCE:
            taken = (kind, constants, alpha, worst, left, f)
    print(f"    taken: {taken[0] + ' ' + taken[1] if taken else 'table'}")
    return taken, target


# --- macOS 15's gradients ---------------------------------------------------------------------------------------------

# part, rows of the body above the column's first, height of the body: read from the frames (body tops: the button's 117,
# the box's 121, the circle's 177, the switch's 173, the arrow's cell 175 in window pixels). The switch's three outer rows
# at each end hold an inner shadow and are left out of its fit.
BODY = {
    "default_button": (0, 20, 1),
    "checkbox_on": (1, 14, 1),
    "checkbox_mixed": (1, 14, 1),
    "radio_on": (1, 14, 1),
    "popup_arrow_cell": (1, 16, 1),
    "switch_on": (1, 22, 3),
}
GROUPS = [
    ("aqua", "", ["default_button", "checkbox_on", "checkbox_mixed", "radio_on", "popup_arrow_cell"]),
    ("aqua", "", ["switch_on"]),
    ("aqua", "_pressed", ["default_button", "checkbox_on", "checkbox_mixed", "radio_on"]),
    ("aqua", "_pressed", ["switch_on"]),
    ("darkAqua", "", ["default_button", "popup_arrow_cell"]),
    ("darkAqua", "", ["checkbox_on", "checkbox_mixed", "radio_on"]),
    ("darkAqua", "", ["switch_on"]),
    ("darkAqua", "_pressed", ["default_button", "checkbox_on", "checkbox_mixed", "radio_on"]),
    ("darkAqua", "_pressed", ["switch_on"]),
]


def samples(name, scheme, parts, suffix):
    out = []
    for part in parts:
        above, height, skip = BODY[part]
        column = [rgba(c) for c in PAINTED["macos-15"][name][scheme][part + suffix]["column"]]
        for i in range(skip, len(column) - skip):
            out.append(((above + i + 0.5) / height, column[i]))
    return out


def stops(points, start, end):
    """The stops of one accent's gradient: a line a channel over the offsets, flat before `start` and after `end`; a channel
    that reaches 0 or 255 on the way stays there, which takes a stop at that offset. With the greatest difference, the
    stops' colours in 8 bits and the offsets to 0.01."""
    def place(t):
        return (min(max(t, start), end) - start) / (end - start)

    def snapped(v):  # a pixel one level off a clamp is the clamp's
        return 0 if v <= 1 else 255 if v >= 254 else v

    lines = [fit_line([(place(t), snapped(c[i])) for t, c in points], -300.0, 300.0) for i in range(3)]
    offsets = {start, end}
    for s, o in lines:
        for bound in (0, 255):
            if abs(s) > 1e-6 and 0.02 < (bound - o) / s < 0.98 and max(s, -s) > 4:
                offsets.add(round(start + (end - start) * (bound - o) / s, 2))
    found = [(t, tuple(to8(s * place(t) + o) for s, o in lines)) for t in sorted(offsets)]
    worst = max(abs(to8(at(found, t)[i]) - c[i]) for t, c in points for i in range(3))
    return found, worst


def at(found, t):
    """A gradient's colour at the offset `t`."""
    if t <= found[0][0]:
        return found[0][1]
    for (t0, c0), (t1, c1) in zip(found, found[1:]):
        if t <= t1:
            return tuple(a + (t - t0) / (t1 - t0) * (b - a) for a, b in zip(c0, c1))
    return found[-1][1]


RANGES = [(0.0, 1.0)] + [(0.0, k / 20) for k in range(19, 7, -1)] + [(k / 20, 1.0) for k in range(1, 13)]


def gradients():
    """Each accent takes the first range of `RANGES` within the tolerance, else the best one."""
    switch = {}
    for scheme, suffix, parts in GROUPS:
        points = {a: samples(a, scheme, parts, suffix) for a in ACCENTS}
        names = [a for a in ACCENTS if points[a][0][1][3] > 250]
        found = {}
        for a in names:
            tried = [stops(points[a], start, end) for start, end in RANGES]
            found[a] = next((f for f in tried if f[1] <= TOLERANCE), min(tried, key=lambda f: f[1]))
        print(f"macos-15 {SCHEMES[scheme]} | {', '.join(p + suffix for p in parts)}: greatest {max(f[1] for f in found.values())}")
        for a in ACCENTS:
            if a not in names:
                print(f"    {a:9} {hexa(points[a][len(points[a]) // 2][1])}, no gradient")
            else:
                print(f"    {a:9} " + ", ".join(f"{t:g} {hexa(c + (255,))}" for t, c in found[a][0]) + f"  {found[a][1]}")
        for end_name, pick in (("first", 0), ("last", -1)):
            data = tuple((a, accent("macos-15", a, scheme), found[a][0][pick][1]) for a in names)
            texts = []
            for kind in ("mix", "one line", "line a channel"):
                f, constants = fitted(kind, data)
                worst = max(straight(f(x), y) for _, x, y in data)
                left = max((straight(fitted(kind, tuple(d for d in data if d[0] != a))[0](x), y), a) for a, x, y in data)
                texts.append(f"{kind} {constants}: {worst}, left out {left[0]} ({left[1]})")
            print(f"    the {end_name} stop from the accent: " + "; ".join(texts))
        if parts == ["switch_on"] and not suffix:
            switch[scheme] = found
    for scheme in SCHEMES:
        worst = 0
        for a, f in switch[scheme].items():
            column = [rgba(c) for c in PAINTED["macos-15"][a][scheme]["switch_disabled_on"]["column"]]
            for i in range(3, len(column) - 3):
                worst = max(worst, painted(tuple(to8(v) for v in at(f[0], (i + 1.5) / 22)) + (0x80,), column[i]))
        grey = middle([rgba(c) for c in PAINTED["macos-15"]["graphite"][scheme]["switch_disabled_on"]["column"]][3:-3])
        print(f"macos-15 {SCHEMES[scheme]} | switch_disabled_on: switch_on's stops at alpha 80, greatest {worst}"
              + ("" if "graphite" in switch[scheme] else f"; graphite {hexa(grey)}"))


# --- macos-monterey's two details of the unchecked box, dark (limits L191, L196) ------------------------------------------

# Run 53052267363, accents/red/darkAqua/specimens/normal-layer.png, `checkbox_off`, column 708 (8 px into the control),
# rows 121 to 134, the alphas of white; the pixels round the box in the same column and on row 128, the alphas of black.
UNCHECKED_DARK = [0x2E, 0x27, 0x29, 0x2A, 0x2D, 0x30, 0x33, 0x36, 0x39, 0x3C, 0x3F, 0x43, 0x46, 0x48]
RIM = {"above": [0x10, 0], "beside": [0x16, 0], "below": [0x29, 0x06]}


def unchecked_box():
    points = [((i + 0.5) / 14, a) for i, a in enumerate(UNCHECKED_DARK)][1:]
    s, o = fit_line(points, -300.0, 300.0)
    first, last = to8(o), to8(s + o)
    worst = max(abs(to8(first + t * (last - first)) - a) for t, a in points)
    print("macos-15 dark | the unchecked box's fill (L191)")
    print(f"    #ffffff{first:02x} at 0, #ffffff{last:02x} at 1, greatest difference {worst}; the first row reads "
          f"#ffffff{UNCHECKED_DARK[0]:02x}, a lighter line, and is left out")


def covered(lo, hi, sigma):
    """The mean of a blurred straight edge over the pixel from lo to hi outside it."""
    if sigma < 1e-6:
        return max(0.0, min(hi, 0.0) - lo) / (hi - lo)
    step = (hi - lo) / 16
    return sum(0.5 * math.erfc((lo + (k + 0.5) * step) / (sigma * math.sqrt(2))) for k in range(16)) / 16


def rim():
    for spreads in ([0], [k / 10 for k in range(-10, 11)]):
        best = None
        for blur in [k / 10 for k in range(0, 41)]:
            reach = functools.cache(lambda tenths, b=blur: covered(tenths / 10, tenths / 10 + 1, b / 2))
            for spread in spreads:
                for y in range(0, 11):
                    p = round(spread * 10)
                    shares = [(reach(y - p), 0x10), (reach(10 + y - p), 0), (reach(-p), 0x16), (reach(10 - p), 0),
                              (reach(-y - p), 0x29), (reach(10 - y - p), 0x06)]
                    for alpha in range(20, 256, 2):
                        worst = max(abs(alpha * s - m) for s, m in shares)
                        if best is None or worst < best[0] - 1e-9:
                            best = (worst, y / 10, blur, spread, alpha, [to8(alpha * s) for s, _ in shares])
        worst, y, blur, spread, alpha, got = best
        print(f"    offset_y {y:g}, blur {blur:g}, spread {spread:g}, #000000{alpha:02x}: greatest difference {worst:.1f}; above "
              f"{got[0]}, {got[1]} (16, 0), beside {got[2]}, {got[3]} (22, 0), below {got[4]}, {got[5]} (41, 6)")


# --- the parts of one colour ------------------------------------------------------------------------------------------


def main():
    tables, summary, formulas, lines = [], [], {}, []

    def note(version, scheme, part, taken):
        what = f"{taken[0]} {taken[1]}".strip() + f", alpha {taken[2]:02x}, greatest {taken[3]}" if taken else "table"
        left = f", left out {taken[4][0]}" if taken and taken[0] not in ("reported", "shared mix") else ""
        summary.append(f"{version} {SCHEMES[scheme]:5} {part:32} {what}{left}")

    print("== Parts of one colour: every formula, greatest difference in 1/255 over all accents ==")
    for version in PAINTED:
        for scheme in SCHEMES:
            for part, home, constant in PARTS:
                measured = {a: rows(version, a, scheme, part) for a in ACCENTS}
                if version == "macos-15" and (part.removesuffix("_pressed") in BODY or part == "switch_disabled_on"):
                    continue  # the gradients, below
                if all(measured[a] == measured["blue"] for a in ACCENTS) or max(
                    straight(middle(measured[a]), middle(measured["blue"])) for a in ACCENTS) <= 1:
                    print(f"{version} {SCHEMES[scheme]} | {home} | {part}: no accent, {hexa(middle(measured['blue']))}")
                    continue
                taken, target = report(version, scheme, part, home, measured, constant)
                note(version, scheme, part, taken)
                if taken:
                    formulas[version, scheme, part] = (taken[5], taken[2])
                    if taken[0] == "one line":
                        lines.append((version, scheme, part, measured, taken))
                if taken is None:
                    tables.append((version, scheme, part, target))
    print()
    print("== NSColors, macOS 15 (26 and 27 report the same) ==")
    for version in ("macos-26", "macos-27"):
        for a in ACCENTS:
            assert REPORTED[version][a] == REPORTED["macos-15"][a], (version, a)
    for scheme in SCHEMES:
        for key, home in NSCOLORS:
            measured = {a: [rgba(REPORTED["macos-15"][a][scheme][key])] for a in ACCENTS}
            taken, target = report("macos-15", scheme, key, home, measured, None)
            note("all", scheme, key, taken)
            if taken and taken[0] == "one line":
                lines.append(("all", scheme, key, measured, taken))
            if taken is None:
                tables.append(("all", scheme, key, target))
    print()
    print("== macOS 15's gradients: the stops of each accent, top to bottom ==")
    gradients()
    print()
    print("== Tables: the measured colour of each accent where no formula holds ==")
    for version, scheme, part, target in tables:
        print(f"{version} {SCHEMES[scheme]} | {part}: " + ", ".join(f"{a} {hexa(target[a])}" for a in ACCENTS))
    table_check()
    print()
    unchecked_box()
    print("macos-15 dark | the rim round the box as one shadow layer (L196), without and with a spread")
    rim()
    print()
    print("== macOS 27 with what is taken for 26 ==")
    for scheme in SCHEMES:
        for part, _, constant in PARTS:
            f, alpha = formulas.get(("macos-26", scheme, part), (None, None))
            if f is None:
                continue
            worst = max(painted(f(accent("macos-27", a, scheme)) + (alpha,), c) for a in ACCENTS
                        for c in rows("macos-27", a, scheme, part))
            print(f"{SCHEMES[scheme]:5} {part:32} greatest {worst}")
    print("A line with s < 1 and o > 0 as `Color::mix_srgb` with a grey, t = 1 - s, the grey o / t rounded:")
    for version, scheme, part, measured, taken in lines:
        slope, offset = (float(v) for v in taken[1].split()[1::2])
        if slope >= 1.0 or offset <= 0.0:
            continue
        t, g = round(1.0 - slope, 3), to8(offset / (1.0 - slope))
        where = "macos-15" if version == "all" else version
        worst = max(painted(mix(t, g)(accent(where, a, scheme)) + (taken[2],), c) for a in ACCENTS for c in measured[a])
        print(f"{version} {SCHEMES[scheme]:5} {part:28} t {t:.3f} to #{g:02x}{g:02x}{g:02x}, alpha {taken[2]:02x}: greatest {worst}")
    print()
    print("The switch with one set for both:")
    for scheme, part, text, f in (
        ("aqua", "switch_on", "mix t 0.025 to black", mix(0.025, 0)),
        ("aqua", "switch_on_pressed", "mix t 0.124 to black", mix(0.124, 0)),
        ("darkAqua", "switch_on", "one line s 0.969 o +6.0", line([(0.969, 6.0)] * 3)),
        ("darkAqua", "switch_on_pressed", "one line s 0.874 o +30.8", line([(0.874, 30.8)] * 3)),
    ):
        worst = [max(straight(f(accent(v, a, scheme)), c) for a in ACCENTS for c in rows(v, a, scheme, part))
                 for v in ("macos-26", "macos-27")]
        print(f"{SCHEMES[scheme]:5} {part:18} {text}: greatest {worst[0]} on 26, {worst[1]} on 27")
    print()
    print("== Summary: what is taken ==")
    for line_ in summary:
        print(line_)


if __name__ == "__main__":
    main()
