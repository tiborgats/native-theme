#!/usr/bin/env python3
"""Fit macOS 26's continuous corner (spec 0.8.4 §6 "The curve"; macos.md 2, 49; F2W-6, MAC-RDS-2.1).

The captures (cut by fits/cutouts.py, which names them):
- a push button and an unchecked check box in four sizes, run 51618929382, at 2x: one translucent
  fill, so a pixel is its alpha (20 or 25 of 255) times the covered part, rounded;
- a checked check box: opaque, but painted in more than one pass, so its edge is denser than the
  covered part; only reported;
- the window in its three toolbar styles, run 51695951352, at 1x over black: a white body, so a
  pixel is the covered part times 255, whatever shadow lies under it;
- alert, sheet, popover and menu panel at 1x over black and over white: glass with a rim; the
  difference of the two is what shows through, from which the covered part is estimated.

Formulas tried, each from the corner's radius r and the box, coordinates from the box's corner in
units of r, h the half side along the axis in units of r:
  circle        the quarter circle
  superellipse  |x|^n + |y|^n = 1 over an extent e, n and e fitted
  path          the three cubics of Apple's UIBezierPath rounded rectangle, as published at
                https://www.paintcodeapp.com/blogpost/code-for-ios-7-rounded-rectangles :
                (0, a) (0, 1.08849) (0, .86841) (.07491, .63149);
                (.07491, .63149) (.16906, .37282) (.37282, .16906) (.63149, .07491);
                (.63149, .07491) (.86841, 0) (1.08849, 0) (a', 0); a = a' = 1.52866
  path, r cut   the same with r held to h / 1.52866, as the published code does
  path, start cut   the same with a = min(1.52866, h) along each axis and r as it is

`edge 1`: the covered part as it is, what our renderers draw. `edge 2.2`: 1 - (1 - c)^(1 / 2.2), the
softer edge the window server gives a window's corner on macOS 26.
Run: python3 fit_corner.py (numpy, scipy, Pillow; no -I where scipy is the user's own).
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.optimize import least_squares

HERE = Path(__file__).resolve().parent / "fits"
sys.path.insert(0, str(HERE))
from coverage import bezier, coverage  # noqa: E402

A, B, C = 1.52866483, 1.08849323, 0.86840689
D, E, F, G = 0.63149399, 0.07491100, 0.37282392, 0.16905899


def path(hx=9.0, hy=9.0):
    ax, ay = min(A, hx), min(A, hy)
    return np.concatenate([
        bezier((0, ay), (0, B), (0, C), (E, D)),
        bezier((E, D), (G, F), (F, G), (D, E))[1:],
        bezier((D, E), (C, 0), (B, 0), (ax, 0))[1:],
    ])


def circle():
    t = np.linspace(0, np.pi / 2, 181)
    return np.stack([1 - np.cos(t), 1 - np.sin(t)], 1)


def superellipse(n, extent):
    t = np.linspace(0, np.pi / 2, 241)
    return np.stack([1 - np.cos(t) ** (2 / n), 1 - np.sin(t) ** (2 / n)], 1) * extent


def corner(curve, r, width, height, hx, hy, at=0.0):
    """Coverage of the box's top left quarter; r, hx, hy in pixels, `at` the box's corner."""
    points = np.concatenate([curve * r, [[max(hx, curve[:, 0].max() * r), 0]], [[hx, hy]],
                             [[0, max(hy, curve[:, 1].max() * r)]]]) + at
    return coverage(points, width, height)


def soft(c, edge):
    return 1 - np.clip(1 - c, 0, 1) ** (1 / edge)


def load(name):
    return np.asarray(Image.open(HERE / f"{name}.png").convert("RGBA")).astype(float)


def report(label, predicted, seen):
    off = np.abs(predicted - seen)
    print(f"  {label:58} greatest {off.max():6.2f}  rms {np.sqrt((off ** 2).mean()):5.2f}")


def controls():
    """(name, width, height in px, nominal radius in px, the fill's alpha)"""
    print("one translucent fill, 2x; differences in steps of 255 as drawn (half a step is rounding)")
    widths = {"mini": 92, "small": 110, "regular": 130, "large": 138}
    rows = [(f"push-{s}", widths[s], h, r, 20) for s, h, r in
            (("mini", 32, 8), ("small", 40, 10), ("regular", 48, 12), ("large", 56, 28))]
    rows += [(f"checkbox-off-{s}", h, h, r, 25) for s, h, r in
             (("mini", 24, 7), ("small", 28, 9), ("regular", 32, 11), ("large", 36, 13))]
    for name, w, h, r, alpha in rows:
        seen = np.minimum(load(f"corner-26-{name}")[:h // 2, :h // 2, 3], alpha)
        n = h // 2
        hx, hy = w / 2, h / 2

        def draw(curve, radius):
            return corner(curve, radius, n, n, hx, hy) * alpha

        free = least_squares(lambda p: (draw(path(hx / p[0], hy / p[0]), p[0]) - seen).ravel(), [r], diff_step=1e-3)
        print(f"{name}: box {w / 2} x {h / 2} pt, radius {r / 2} pt; with the radius free {free.x[0] / 2:.3f}")
        report("circle", draw(circle(), r), seen)
        cut = min(r, min(hx, hy) / A)
        report("path, r cut", draw(path(), cut), seen)
        report("path, start cut", draw(path(hx / r, hy / r), r), seen)
        wrong = np.abs(np.round(draw(path(hx / r, hy / r), r)) - seen).max()
        print(f"  {'path, start cut, rounded to whole steps':58} greatest {wrong:6.0f}")
    fit = []
    for name, w, h, r, alpha in rows[:7]:
        seen = np.minimum(load(f"corner-26-{name}")[:h // 2, :h // 2, 3], alpha)
        fit.append((seen, w / 2, h / 2, r, alpha))
    fit = [f for f in fit if f[2] / f[3] > 1.4]

    def left(p):
        return np.concatenate([(corner(superellipse(*p), r, len(s), len(s), hx, hy) * a - s).ravel()
                               for s, hx, hy, r, a in fit])

    s = least_squares(left, [2.5, 1.2], diff_step=1e-3)
    report(f"superellipse n {s.x[0]:.2f} e {s.x[1]:.2f}, the six with room", left(s.x), 0)
    print("opaque, painted in several passes; differences in steps of 255")
    for size, h, r in (("mini", 24, 7), ("small", 28, 9), ("regular", 32, 11), ("large", 36, 13)):
        n = h // 2
        seen = load(f"corner-26-checkbox-on-{size}")[:n, :n, 3]
        c = corner(path(n / r, n / r), r, n, n, n, n)
        s = least_squares(lambda p: ((1 - (1 - c) * (1 - p[0] * c)) * 255 - seen).ravel(), [0.8])
        report(f"checked {size}: a second pass of alpha {s.x[0]:.2f}", (1 - (1 - c) * (1 - s.x[0] * c)) * 255, seen)


def windows():
    print("window, 1x, differences in steps of 255")
    nominal = {"plain": 16, "toolbar_unified_compact": 20, "toolbar_unified": 26}
    seen = [load(f"corner-26-window-{k}")[::-1][:, :, 0] for k in nominal]
    n = seen[0].shape[0]

    def draw(curve, r, edge):
        return soft(corner(curve, r, n, n, 300, 300), edge) * 255

    for label, curve in (("circle", circle()), ("path", path())):
        for edge in (1.0, 2.2):
            s = least_squares(lambda p: np.concatenate(
                [(draw(curve, p[i], edge) - seen[i]).ravel() for i in range(3)]), [16, 20, 26], diff_step=1e-3)
            for (name, r), image, best in zip(nominal.items(), seen, s.x):
                report(f"{name}: {label}, edge {edge}, radius free {best:.2f}", draw(curve, best, edge), image)
                report(f"{name}: {label}, edge {edge}, radius {r}", draw(curve, r, edge), image)
    for edge in (1.0, 2.2):
        s = least_squares(lambda p: np.concatenate(
            [(draw(superellipse(p[0], p[1]), r, edge) - image).ravel()
             for r, image in zip(nominal.values(), seen)]), [2.5, 1.2], diff_step=1e-3)
        for (name, r), image in zip(nominal.items(), seen):
            report(f"{name}: superellipse n {s.x[0]:.2f} e {s.x[1]:.2f}, edge {edge}",
                   draw(superellipse(*s.x), r, edge), image)


def panels():
    """Glass: what shows through falls from `out` (under the shadow) to `rim` at the panel's edge."""
    print("glass panels, 1x, the covered part estimated from what shows through; radius free, edge 2.2")
    for name, out, rim, at in (("alert", 0.80, 0.14, 3.0), ("sheet", 0.85, 0.17, 3.0), ("popover", 0.90, 0.19, 15.5),
                               ("menu", 0.82, 0.17, 3.0)):
        black = load(f"corner-26-{name}-over-black")[:, :, 1]
        white = load(f"corner-26-{name}-over-white")[:, :, 1]
        through = (white - black) / (white[0, 0] - black[0, 0])
        n = through.shape[0]
        c = np.clip((out - through) / (out - rim), 0, 1)
        full = through < rim + 0.19
        inner = np.zeros_like(full)
        inner[1:, 1:] = full[1:, 1:] & (full[:-1, 1:] | full[1:, :-1])
        c = np.where(inner, 1, c)
        edge_row = int(at)
        mask = np.ones_like(c, bool)
        mask[:edge_row + (at % 1 > 0), :] = False  # the straight edges: the outline and the half pixel
        mask[:, :edge_row + (at % 1 > 0)] = False
        for label, curve in (("path", path()), ("circle", circle())):
            s = least_squares(lambda p: ((soft(corner(curve, p[0], n, n, 300, 300, at), 2.2) - c) * mask).ravel(),
                              [20], diff_step=1e-3)
            off = (soft(corner(curve, s.x[0], n, n, 300, 300, at), 2.2) - c) * mask
            print(f"  {name}: {label}, radius {s.x[0]:.2f}, rms {np.sqrt((off ** 2).sum() / mask.sum()):.3f} of 1")


if __name__ == "__main__":
    controls()
    windows()
    panels()
