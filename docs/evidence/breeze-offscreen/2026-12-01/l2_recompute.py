"""K-L2: recompute the hovered-row fills with kcu_overlay (port checked 44/44 against the
project's vectors) from the palette the 2026-11-20 evidence printed, and compare with its
measured fills. Everything here is computed, except the 'measured' values copied from
docs/evidence/breeze-offscreen/2026-11-20/views_{light,dark}.txt (line 3, 9, 24)."""
import sys
sys.argv = ["x", "L2"]
from pc import ov, flt_over, lsb
cases = [
    # scheme, what, base (views_*.txt:3), highlight (views_*.txt:3), measured (views_*.txt:9 / :24), claimed
    ("light", "L2 unfocused hover (Inactive Highlight)", "#ffffff", "#c2e0f5", "#ecf5fb", "#ecf5fb"),
    ("dark", "L2 unfocused hover (Inactive Highlight)", "#141618", "#1b4155", "#16232b", "#16232b"),
    ("light", "focused hover (Active Highlight)", "#ffffff", "#3daee9", "#c4e6f8", "#c4e6f8"),
    ("dark", "focused hover (Active Highlight)", "#141618", "#3daee9", "#204357", "#204357"),
]
for sch, what, base, hl, meas, claim in cases:
    a77 = ov(base, hl, 77 / 255)
    a03 = ov(base, hl, 0.3)
    fl = flt_over(base, hl, 0.3)
    print(f"[{sch}] {what}: kcu_overlay(alpha 77/255) {a77} | kcu_overlay(alpha 0.3 f32) {a03} | float over 0.3 rounded {fl}"
          f" | measured 2026-11-20 {meas} | claimed {claim} | 77/255 vs measured {lsb(a77, meas)} LSB, 0.3 kcu vs measured {lsb(a03, meas)} LSB, float vs measured {lsb(fl, meas)} LSB")

# The palette's 16-bit Inactive Highlight (l2_qt.txt: light (49797,57489,62894), dark (6925,16757,21966)),
# entered at 16-bit precision, painted at alpha 0.3 and at 77/255 (computed).
import numpy as np
from pc import kcu_overlay, hex_to_f, q16
for sch, base, c16, meas in [("light", "#ffffff", (49797, 57489, 62894), "#ecf5fb"), ("dark", "#141618", (6925, 16757, 21966), "#16232b")]:
    f = [np.float32(v) / np.float32(65535) for v in c16]
    assert [q16(x) for x in f] == list(c16)
    for a in (0.3, 77 / 255):
        got = kcu_overlay(hex_to_f(base), (f[0], f[1], f[2], np.float32(a)))
        print(f"[{sch}] L2 with the 16-bit Inactive Highlight, alpha {a:.5f}: kcu_overlay {got} | measured {meas} | {lsb(got, meas)} LSB")
