#!/usr/bin/env python3
"""Generate the test vectors of Breeze's check box and radio button indicator.

Writes native-theme/tests/vectors/breeze_indicator.tsv, pixels the indicator
of a QCheckBox or QRadioButton covers partly, from two recorded measurements
of the installed Breeze 6.8.4, drawn offscreen by PySide6 6.12.1. No Breeze or
Qt code is transcribed here, and no colour or coverage is typed in: the script
names the pixels and takes their values from the recorded files.

    python3 -I scripts/generate_breeze_indicator_vectors.py DIR

DIR is the measurements' folder, `kde-measure` of the 0.8.3 work folder
(scratch-keep/todo_v0.8.3_correct-values/), which is not in the repository.
The script reads in it:

- run11/out_k211_<scheme>_x<scale>.json and .txt, written by
  run11/k211_strokes.py: the indicator settled, and the check fade with the
  pointer away;
- run11b/out_k211b_<scheme>_x<scale>.json, written by run11b/k211b_fade.py:
  the check fade's other cases.

It refuses a file whose SHA-256 is not the one the table was made from
(INPUTS).
"""

import hashlib
import json
import os
import re
import sys

OUTPUT = os.path.join(
    os.path.dirname(os.path.abspath(__file__)),
    os.pardir, "native-theme", "tests", "vectors", "breeze_indicator.tsv",
)

INPUTS = {
    "run11/out_k211_dark_x1.json": "53b7f4297aa601bd06f32db204e3f6c0ba86a588a8b12603e565adf47ca428d4",
    "run11/out_k211_dark_x1.txt": "c83c136fb4c5e844e3115d225f10986f7f3e54d8307fb44700ec745ee5445369",
    "run11/out_k211_light_x1.json": "9c561ae0e11b8daf673d6e98d1f5ad2539d93bc9814a437a6be465e7c03cfd42",
    "run11/out_k211_light_x1.txt": "155f788aee5aebd88e61e1ceabd4fa7ad6fd09ab882a11afd3a27da444489e57",
    "run11/out_k211_light_x2.json": "07dfa65ad3c4a91789725586649b4987ecfb213408748ea80f07d647f89bb16e",
    "run11/out_k211_light_x2.txt": "c92c4f7142789da2f412e55046754cf306de0b441df5d83a64f984fac8ec6bf8",
    "run11b/out_k211b_dark_x1.json": "64978206b4d89135cc5b3f46ccd8f8abe4aba471c330490f745d9faff358a1a9",
    "run11b/out_k211b_dark_x2.json": "8e012a4be16484eec881d8e50a42d01b56518ec814b0a8ad9c01d87a7958b2e3",
    "run11b/out_k211b_light_x1.json": "c4f9bc7e972d8311b06a421a1ea82ec5ecdf0de2e2ddadf34c8cd79b590e375f",
    "run11b/out_k211b_light_x2.json": "c24bc0d18949005fe903583f2214f2e898cca223b83676be9d9276fa76e93982",
}

# The settled pixels, by scheme, scale, control, the measurement's name of the
# state and the pixel's coverage (s, k).
SETTLED = [
    ("dark", 1, "check", "checked rest", (1.0, 0.1961)),
    ("dark", 1, "check", "checked rest", (0.0392, 0.4431)),
    ("dark", 1, "check", "checked hover", (1.0, 0.1961)),
    ("dark", 1, "check", "checked hover", (0.0392, 0.4431)),
    ("dark", 1, "check", "unchecked hover", (1.0, 0.1961)),
    ("dark", 1, "check", "unchecked hover", (0.0392, 0.4431)),
    ("dark", 1, "radio", "checked rest", (1.0, 0.1804)),
    ("dark", 1, "radio", "checked rest", (0.9843, 0.4784)),
    ("dark", 1, "radio", "checked hover", (1.0, 0.1804)),
    ("light", 1, "check", "checked rest", (0.0392, 0.4431)),
    ("light", 1, "check", "checked hover", (0.0392, 0.4431)),
    ("light", 1, "check", "unchecked hover", (0.8588, 0.6706)),
    ("light", 1, "check", "checked disabled", (0.8588, 0.6706)),
]
STATES = {
    "unchecked hover": "hover",
    "checked rest": "checked",
    "checked hover": "checked+hover",
    "checked disabled": "checked+disabled",
}

# Checking with the pointer away, on the pixel the measurement's "exact" line
# names: scheme, scale, control, progress.
CHECKING = [
    ("dark", 1, "check", "0.5"),
    ("dark", 1, "check", "0.9"),
    ("dark", 1, "radio", "0.9"),
    ("light", 2, "check", "0.9"),
    ("light", 1, "radio", "0.9"),
]

# The fade's other cases, by the second measurement's letter: the state now
# and the flag the fade goes to or leaves. Of each it records two pixels at
# the progress 0.5 and 0.9.
FADES = {
    "a": ("checked+hover", "checked"),
    "b": ("none", "checked"),
    "c": ("hover", "checked"),
    "d": ("partial", "partial"),
}
SCHEMES = ("light", "dark")
SCALES = (1, 2)
PROGRESS = [0.5, 0.9, 0.5, 0.9]

COLUMNS = ["scheme", "control", "state", "check", "c", "window", "s", "k", "result"]

HEAD = """\
# function: breeze_indicator
# route: observable_behaviour
# source: breeze@6.8.4
# source: qtbase@6.12.1
# generations: kde-breeze
# generator: scripts/generate_breeze_indicator_vectors.py
# date: 2026-12-16
# inputs: scheme:enum<Scheme> control:string state:string check:string c:option<number> window:colour s:number k:number
# outputs: result:colour
# written by scripts/generate_breeze_indicator_vectors.py; do not edit. Pixels the indicator of a QCheckBox or
# QRadioButton covers partly, as the installed Breeze draws it offscreen (PySide6 6.12.1) at scales 1 and 2. Provenance:
# the recorded outputs of two measurements (design run 11's M2, k211_strokes.py, and run 11b's M4, k211b_fade.py), which
# are not in the repository; the generator names the files and their SHA-256 and takes every value from them.
# First the settled rows (c none) and M2's check fade with the pointer away, then M4's fades: checked under the pointer,
# unchecked with the pointer away, unchecked under the pointer, partially checked with the pointer away.
# state: the state's flags joined by `+`; check: the flag the running check fade goes to or leaves, c its progress, 0
# unchecked and 1 on. window: the window behind the indicator. s, k: the shares of the pixel the indicator's shape (to the
# line's centre line) and its line cover, measured with each drawn alone. result: Breeze's pixel.
"""


def read(folder, name):
    """The text of the recorded file `name`, the one the table was made from."""
    with open(os.path.join(folder, name), "rb") as file:
        data = file.read()
    if hashlib.sha256(data).hexdigest() != INPUTS[name]:
        sys.exit(f"{name}: not the recorded file (its SHA-256 differs)")
    return data.decode("utf-8")


def settled(folder, scheme, scale, control, state, shares):
    recorded = json.loads(read(folder, f"run11/out_k211_{scheme}_x{scale}.json"))
    [pixel] = [p for p in recorded["pixels"][f"{control} {state}"] if (p["s"], p["k"]) == shares]
    return [scheme, control, STATES[state], "none", "none", pixel["bg"], pixel["s"], pixel["k"], pixel["breeze"]]


def checking(folder, scheme, scale, control, progress):
    name = f"run11/out_k211_{scheme}_x{scale}"
    recorded = json.loads(read(folder, f"{name}.json"))
    [window] = {p["bg"] for p in recorded["pixels"][f"{control} checked rest"]}
    lines = read(folder, f"{name}.txt").splitlines()
    [at] = [i for i, line in enumerate(lines) if line.startswith(f"{control} fade c {progress} ")]
    exact = re.search(
        r"exact \(coverage sums\): .* \(s ([\d.]+) k ([\d.]+), half [\d.]+\); Breeze (#[0-9a-f]{6})",
        lines[at + 1],
    )
    if exact is None:
        sys.exit(f"{name}.txt: no pixel for {control} at {progress}")
    return [scheme, control, "checked", "checked", progress, window, *exact.groups()]


def fades(folder, scheme, scale):
    recorded = json.loads(read(folder, f"run11b/out_k211b_{scheme}_x{scale}.json"))
    for case in recorded["cases"]:
        if [p["c"] for p in case["pixels"]] != PROGRESS:
            sys.exit(f"{scheme} x{scale}, {case['name']}: not two pixels at 0.5 and 0.9")
        state, flag = FADES[case["case"]]
        for p in case["pixels"]:
            yield [scheme, case["control"], state, flag, p["c"], recorded["window"], p["s"], p["k"], p["breeze"]]


def main(folder):
    rows = [settled(folder, *pixel) for pixel in SETTLED]
    rows += [checking(folder, *pixel) for pixel in CHECKING]
    for scheme in SCHEMES:
        for scale in SCALES:
            rows += fades(folder, scheme, scale)
    with open(OUTPUT, "w", encoding="utf-8") as out:
        out.write(HEAD)
        for row in [COLUMNS, *rows]:
            out.write("\t".join(str(cell) for cell in row) + "\n")
    print(f"wrote {os.path.normpath(OUTPUT)}: {len(rows)} rows")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
