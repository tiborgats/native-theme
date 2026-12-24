#!/usr/bin/env python3
"""The Android host's output tools, run by run.sh on the runner (standard library only).

    python3 -I measure.py merge <run dir>
        Merges the probe passes' TOML fragments (<run>/measure/P-*/**/*.toml)
        into <run>/measure/index.toml: each fragment becomes one [[fragment]]
        with its path, its tables nested under it ([context] becomes
        [fragment.context], [[value]] becomes [[fragment.value]]).

    python3 -I measure.py compare <run1 dir> <run2 dir> <compare.txt>
        Compares every file under capture/ and measure/ of the two runs
        (index.toml left out: its fragments are compared one by one). A file
        written from the device's real clock (DEVICE_CLOCK below) is compared
        value by value: TOML and text line by line under their table, PNGs
        pixel by pixel; each difference is written into compare.txt, none
        fails the run. Every other file must be byte-identical; one that
        differs or is missing in one run fails it (exit status 1).
"""

import fnmatch
import hashlib
import os
import struct
import sys
import zlib

# Files written from the device's real clock (probe-passes.md, "The minimal
# shape of the 0.8.5 host", item 4), as paths under the run folder.
DEVICE_CLOCK = [
    "measure/ripple*",
    "measure/all-hosts.toml",
    "measure/P-6/*",
    "measure/P-7/*",
    "measure/P-10/*",
    "measure/P-11/*",
    "measure/P-8/*/frames-switch-pressed*",
    "measure/P-8/*/frames-switch-released*",
    "measure/P-8/*/frames-ripple-*",
]


def files(root):
    found = []
    for top in ("capture", "measure"):
        base = os.path.join(root, top)
        for folder, _, names in os.walk(base):
            for name in names:
                path = os.path.relpath(os.path.join(folder, name), root)
                if path != os.path.join("measure", "index.toml"):
                    found.append(path)
    return sorted(found)


def sha256(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def device_clock(path):
    return any(fnmatch.fnmatch(path, pattern) for pattern in DEVICE_CLOCK)


def png_pixels(path):
    """(width, height, rows of bytes) of an 8-bit, non-interlaced PNG, or None."""
    with open(path, "rb") as handle:
        data = handle.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    position = 8
    idat = b""
    width = height = depth = colour = interlace = None
    while position + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[position:position + 8])
        body = data[position + 8:position + 8 + length]
        position += 12 + length
        if kind == b"IHDR":
            width, height, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
        elif kind == b"IEND":
            break
    channels = {6: 4, 2: 3, 0: 1, 4: 2}.get(colour)
    if width is None or depth != 8 or interlace != 0 or channels is None:
        return None
    raw = zlib.decompress(idat)
    stride = width * channels
    rows = []
    previous = bytearray(stride)
    offset = 0
    for _ in range(height):
        kind = raw[offset]
        line = bytearray(raw[offset + 1:offset + 1 + stride])
        offset += 1 + stride
        for i in range(stride):
            left = line[i - channels] if i >= channels else 0
            up = previous[i]
            corner = previous[i - channels] if i >= channels else 0
            if kind == 1:
                line[i] = (line[i] + left) & 0xFF
            elif kind == 2:
                line[i] = (line[i] + up) & 0xFF
            elif kind == 3:
                line[i] = (line[i] + (left + up) // 2) & 0xFF
            elif kind == 4:
                estimate = left + up - corner
                pa, pb, pc = abs(estimate - left), abs(estimate - up), abs(estimate - corner)
                predictor = left if pa <= pb and pa <= pc else (up if pb <= pc else corner)
                line[i] = (line[i] + predictor) & 0xFF
        rows.append(bytes(line))
        previous = line
    return width, height, channels, rows


def compare_png(one, two):
    a = png_pixels(one)
    b = png_pixels(two)
    if a is None or b is None:
        return ["not a readable 8-bit PNG"]
    if a[:3] != b[:3]:
        return [f"size {a[0]}x{a[1]} -> {b[0]}x{b[1]}"]
    width, height, channels, _ = a
    changed = 0
    first = None
    for y, (row_a, row_b) in enumerate(zip(a[3], b[3])):
        if row_a == row_b:
            continue
        for x in range(width):
            if row_a[x * channels:(x + 1) * channels] != row_b[x * channels:(x + 1) * channels]:
                changed += 1
                if first is None:
                    first = (x, y)
    return [f"{changed} of {width * height} pixels differ, the first at {first}"] if changed else []


def keyed_lines(path):
    """Each line of a text file under the table it stands in: ((table, count), line)."""
    keyed = []
    table = ("", 0)
    counts = {}
    with open(path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            line = line.rstrip("\n")
            stripped = line.strip()
            if stripped.startswith("["):
                counts[stripped] = counts.get(stripped, 0) + 1
                table = (stripped, counts[stripped])
                continue
            if stripped:
                keyed.append((table, line))
    return keyed


def compare_text(one, two):
    a = keyed_lines(one)
    b = keyed_lines(two)
    notes = []
    width = max(len(a), len(b))
    for i in range(width):
        left = a[i] if i < len(a) else None
        right = b[i] if i < len(b) else None
        if left == right:
            continue
        where = (left or right)[0]
        before = left[1] if left else "(none)"
        after = right[1] if right else "(none)"
        notes.append(f"{where[0]} #{where[1]}: {before}  ->  {after}")
    return notes


def compare(run1, run2, out):
    one = set(files(run1))
    two = set(files(run2))
    failed = 0
    lines = []
    byte_same = byte_differ = device_same = device_differ = 0
    for path in sorted(one | two):
        kind = "device" if device_clock(path) else "byte"
        if path not in one or path not in two:
            lines.append(f"MISSING in run {'1' if path not in one else '2'}: {path} ({kind})")
            failed += 1
            continue
        a = os.path.join(run1, path)
        b = os.path.join(run2, path)
        if sha256(a) == sha256(b):
            if kind == "byte":
                byte_same += 1
            else:
                device_same += 1
            continue
        if kind == "byte":
            byte_differ += 1
            failed += 1
            lines.append(f"DIFFERS (byte-compared): {path}")
            continue
        device_differ += 1
        notes = compare_png(a, b) if path.endswith(".png") else compare_text(a, b)
        lines.append(f"device clock, by value: {path}")
        lines.extend(f"    {note}" for note in notes)
    summary = (
        f"byte-compared: {byte_same} identical, {byte_differ} differ; "
        f"device clock: {device_same} identical, {device_differ} differ by value (listed); "
        f"missing: {sum(1 for l in lines if l.startswith('MISSING'))}"
    )
    with open(out, "w", encoding="utf-8") as handle:
        handle.write("# run 1 against run 2 (tools/android-host/measure.py compare)\n")
        handle.write("# device-clock files (" + ", ".join(DEVICE_CLOCK) + "): compared by value, reported, never failing\n")
        handle.write(summary + "\n\n")
        handle.write("\n".join(lines) + ("\n" if lines else ""))
    print(summary)
    return 1 if failed else 0


def merge(run):
    base = os.path.join(run, "measure")
    fragments = []
    for folder, _, names in os.walk(base):
        for name in names:
            path = os.path.join(folder, name)
            relative = os.path.relpath(path, base)
            if name.endswith(".toml") and relative.startswith("P-"):
                fragments.append(relative)
    out = ["# The probe passes' TOML fragments of this run (tools/android-host/measure.py merge)."]
    for relative in sorted(fragments):
        out.append("")
        out.append("[[fragment]]")
        out.append('path = "' + relative.replace("\\", "/") + '"')
        with open(os.path.join(base, relative), encoding="utf-8") as handle:
            for line in handle:
                line = line.rstrip("\n")
                stripped = line.strip()
                if stripped.startswith("[["):
                    out.append("[[fragment." + stripped[2:])
                elif stripped.startswith("["):
                    out.append("[fragment." + stripped[1:])
                else:
                    out.append(line)
    with open(os.path.join(base, "index.toml"), "w", encoding="utf-8") as handle:
        handle.write("\n".join(out) + "\n")
    print(f"{len(fragments)} fragments merged into {os.path.join(base, 'index.toml')}")
    return 0


def main(argv):
    if len(argv) == 3 and argv[1] == "merge":
        return merge(argv[2])
    if len(argv) == 5 and argv[1] == "compare":
        return compare(argv[2], argv[3], argv[4])
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
