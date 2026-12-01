"""Checks pc.kcu_overlay against native-theme/tests/vectors/kcu_overlay.tsv (read-only)."""
import os
import sys
import numpy as np
sys.argv = ["x", "port"]
from pc import kcu_overlay
T = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "..", "native-theme", "tests", "vectors", "kcu_overlay.tsv")
def color(cell):
    if cell.startswith("#"):
        h = cell[1:]
        b = lambda i: np.float32(int(h[i:i+2], 16)) / np.float32(255)
        return (b(0), b(2), b(4), b(6) if len(h) == 8 else np.float32(1.0))
    vals = [np.float32(float(v)) for v in cell[5:-1].split(",")]
    return tuple(vals)
lines = open(T).read().split("\n")
start = next(i for i, l in enumerate(lines) if l.startswith("under\t"))
rows = [l.split("\t") for l in lines[start:] if l.strip()]
hdr = rows[0]; rows = rows[1:]
iu, io, ir = hdr.index("under"), hdr.index("over"), hdr.index("result")
ok = bad = skipped = 0
for r in rows:
    try:
        u, o = color(r[iu]), color(r[io])
    except Exception as e:
        skipped += 1; continue
    if any(not (0 <= float(c) <= 1) for c in u + o):
        skipped += 1; continue
    got = kcu_overlay(u, o)
    exp = [float(v) for v in r[ir][5:-1].split(",")]
    e8 = "#%02x%02x%02x" % tuple(round(x * 255) for x in exp[:3])
    if got == e8: ok += 1
    else:
        bad += 1; print("MISMATCH", r[iu], r[io], got, e8)
print(f"rows {len(rows)} ok {ok} mismatch {bad} skipped(out-of-range/extended) {skipped}")
