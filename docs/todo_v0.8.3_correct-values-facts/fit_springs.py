#!/usr/bin/env python3
"""GNOME's dialog and macOS 26's sheet coming in: their scale as a `CubicBezier`, and as a `Spring`, against our samples.

usage: python3 fit_springs.py     (numpy, scipy; no -I when scipy is in the user site)

GNOME: the scale in the dialog's transform node, every frame, read from the render nodes (measured/gnome-rows.md, GN-84.4;
captures gnome/runs/51931111166, 51932562319, passes R1);
the times the row does not print are the frames between, 16.65 ms apart. macOS 26: the sheet's width by its outline in the frames of the
screen recordings (measured/macos-rows.md, MAC-37.2; macos/runs/52070988181 and 52059484392, job
macos-26 dialogs-reduce-motion-off; runD_sheet_scale.py prints them), in whole pixels of 261: one pixel is 0.004.

progress = (scale - first) / (1 - first). Fitted: the curve's two points (x within 0 to 1, y free), its duration, the time
of its start before the first sample, and the scale it starts from where the samples do not show it. Differences are in
the scale, and in pixels of the sampled width.
"""

import numpy as np
from scipy.optimize import least_squares

GNOME = dict(t=[33.2, 49.8, 66.4, 83.1, 99.8, 116.5, 133.2, 149.9, 166.5, 183.2, 199.8, 216.5, 233.2, 249.9, 266.5, 283.2,
                299.9, 316.5, 333.1, 349.8],
             s=[0.81228, 0.8393, 0.8753, 0.9120, 0.9431, 0.9703, 0.9906, 1.00378, 1.0122, 1.0159, 1.01664, 1.0152, 1.0128,
                1.0097, 1.0067, 1.0042, 1.0020, 1.00047, 0.999483, 1.0], width=360)
SHEETS = {
    "aqua, run 52070988181": ([1117, 1150, 1200, 1250, 1267, 1283, 1333], [236, 239, 245, 255, 264, 264, 261], 261),
    "darkAqua, run 52070988181": ([1783, 1800, 1817, 1833, 1850, 1867, 1883, 1900, 1917, 1933, 1950, 1967],
                                  [238, 241, 244, 248, 253, 259, 266, 264, 263, 262, 262, 261], 261),
    "aqua, run 52059484392": ([1733, 1750, 1767, 1783, 1800, 1833, 1850, 1867, 1883, 1900, 1917],
                              [238, 240, 243, 247, 252, 265, 265, 264, 263, 262, 261], 261),
    "darkAqua, run 52059484392": ([1850, 1867, 1883, 1900, 1917, 1933, 1950, 1967, 1983, 2000, 2017, 2033, 2050],
                                  [239, 240, 243, 247, 253, 258, 266, 265, 263, 262, 262, 261, 261], 261),
}


def bezier(points, progress):
    """A CSS timing function: y at x = progress."""
    x1, y1, x2, y2 = points
    low, high = np.zeros_like(progress), np.ones_like(progress)
    for _ in range(40):
        u = (low + high) / 2
        x = 3 * (1 - u) ** 2 * u * x1 + 3 * (1 - u) * u * u * x2 + u ** 3
        low, high = np.where(x < progress, u, low), np.where(x < progress, high, u)
    u = (low + high) / 2
    return 3 * (1 - u) ** 2 * u * y1 + 3 * (1 - u) * u * u * y2 + u ** 3


def spring(stiffness, damping, seconds):
    """The model's Timing::Spring with mass 1: let go one short of its rest at no speed."""
    decay, square = damping / 2, stiffness - (damping / 2) ** 2
    t = np.maximum(seconds, 0)
    if square <= 0:
        return 1 - np.exp(-decay * t) * (1 + decay * t)
    w = np.sqrt(square)
    return 1 - np.exp(-decay * t) * (np.cos(w * t) + decay / w * np.sin(w * t))


def best(error, starts, low, high):
    found = None
    for start in starts:
        p = least_squares(error, start, bounds=(low, high), x_scale=np.maximum(np.abs(start), 0.05), diff_step=1e-5).x
        p = least_squares(lambda p: np.sign(error(p)) * np.abs(error(p) * 300) ** 3, p, bounds=(low, high),
                          x_scale=np.maximum(np.abs(start), 0.05), diff_step=1e-5, max_nfev=200).x
        if found is None or np.abs(error(p)).max() < np.abs(error(found)).max():
            found = p
    return found


def show(label, error, width, text):
    print(f"  {label}: {text}")
    print(f"      greatest {np.abs(error).max():.4f} of the scale = {np.abs(error).max() * width:.1f} px of {width}, at"
          f" sample {np.abs(error).argmax()}; rms {np.sqrt((error ** 2).mean()):.4f}", flush=True)


def curves(t, s, width, starts_from):
    """t in ms from the sampled clock's zero; starts_from: a given first scale, or None to fit it."""
    t, s = np.array(t, float), np.array(s, float)
    first = t[0]
    free = starts_from is None

    def scale(progress, from_):
        return from_ + (1 - from_) * progress

    def by_bezier(p):
        from_ = p[6] if free else starts_from
        return scale(bezier(p[:4], np.clip((t - first + p[4]) / p[5], 0, 1)), from_) - s

    def by_spring(p):
        from_ = p[3] if free else starts_from
        return scale(spring(p[0], p[1], (t - first + p[2]) / 1000), from_) - s

    extra = [0.84] if free else []
    starts = [[0.35, 0, 0.5, y, before, length, *extra] for y in (1.1, 1.5) for before, length in ((17, 250), (33, 320))]
    p = best(by_bezier, starts, [0, -1, 0, -1, 0, 100] + ([0.5] if free else []), [1, 3, 1, 3, 200, 700] + ([0.95] if free else []))
    show("CubicBezier", by_bezier(p), width, "({:.3f}, {:.3f}, {:.3f}, {:.3f}) over {:.0f} ms, begun {:.0f} ms before the first"
         " sample".format(*p[[0, 1, 2, 3, 5, 4]]) + (f", from scale {p[6]:.3f}" if free else f", from scale {starts_from}"))
    q = best(by_spring, [[k, c, b, *extra] for k in (300, 600) for c in (20, 35) for b in (17, 33)],
             [10, 0, 0] + ([0.5] if free else []), [5000, 200, 200] + ([0.95] if free else []))
    show("Spring", by_spring(q), width, "mass 1, stiffness {:.0f}, damping {:.1f}, begun {:.0f} ms before the first sample"
         .format(*q[:3]) + (f", from scale {q[3]:.3f}" if free else f", from scale {starts_from}"))
    return p, q


def main():
    print("GNOME, dialog (the exit ends at 0.809, its last sample before the dialog is gone)")
    for start in (0.8, None):
        curves(GNOME["t"], GNOME["s"], GNOME["width"], start)
    t, s = np.array(GNOME["t"]), np.array(GNOME["s"])
    for name, error in (
        ("CubicBezier, stated", 0.8 + 0.2 * bezier((0.33, 0.71, 0.27, 1.305), np.clip((t - 26) / 266, 0, 1)) - s),
        ("Spring, stated", 0.8 + 0.2 * spring(505, 28, (t - 16.6) / 1000) - s),
    ):
        show(name, error, 360, "(0.33, 0.71, 0.27, 1.305) over 266 ms, begun at 26 ms, from scale 0.8" if "Cubic" in name
             else "mass 1, stiffness 505, damping 28, begun at 16.6 ms, from scale 0.8")
    opacity = np.array([0.0627, 0.1961, 0.3765, 0.5608, 0.7137, 0.851, 0.9529])
    print(f"  the opacity at the first seven samples, against (scale - 0.8) / 0.2: greatest difference"
          f" {np.abs(opacity - (s[:7] - 0.8) / 0.2).max():.4f}")
    print("macOS 26, sheet (the recordings show no outline before the first sample; 0.84 is the first width of its button)")
    for name, (t, w, rest) in SHEETS.items():
        print(f" {name}")
        for start in (0.84, None):
            curves(t, np.array(w) / rest, rest, start)
    print(" all four together, each with a start of its own")
    together()


def together():
    data = [(np.array(t, float), np.array(w, float) / rest) for t, w, rest in SHEETS.values()]

    def run(shape, count):
        def error(p):
            out = []
            for i, (t, s) in enumerate(data):
                out.append(0.84 + 0.16 * shape(p[:count], t - t[0] + p[count + i]) - s)
            return np.concatenate(out)
        return error

    curve = run(lambda p, ms: bezier(p[:4], np.clip(ms / p[4], 0, 1)), 5)
    for most in (200, 50):  # 50 ms: the button's width 0.84 was seen 33 ms before the first outline
        p = best(curve, [[0.35, 0, 0.5, y, length, 40, 40, 40, 40] for y in (1.1, 1.5) for length in (220, 250, 320)],
                 [0, -1, 0, -1, 100] + [0] * 4, [1, 3, 1, 3, 700] + [most] * 4)
        show(f"CubicBezier, begun at most {most} ms before the first sample", curve(p), 261,
             "({:.3f}, {:.3f}, {:.3f}, {:.3f}) over {:.0f} ms, from scale 0.84; begun {:.0f}, {:.0f}, {:.0f}, {:.0f} ms before"
             .format(*p))
    swing = run(lambda p, ms: spring(p[0], p[1], ms / 1000), 2)
    q = best(swing, [[k, c, 50, 50, 50, 50] for k in (300, 600) for c in (20, 35)], [10, 0] + [0] * 4, [5000, 200] + [200] * 4)
    show("Spring", swing(q), 261, "mass 1, stiffness {:.0f}, damping {:.1f}, from scale 0.84".format(*q[:2]))


if __name__ == "__main__":
    main()
