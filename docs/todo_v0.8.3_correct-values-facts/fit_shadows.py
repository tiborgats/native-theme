#!/usr/bin/env python3
"""Fit one CSS shadow layer to each of Kirigami's shadows that kde-breeze states (S §4).

Kirigami's `ShadowedRectangle` draws no Gaussian (kde-more.md, "Kirigami's: what `size`
means"). Across a straight edge its alpha at the distance d from the edge of the moved
rectangle (negative inside) is

    k(d) = a (1 - s(t)),  t = clamp(d / T + 1/2, 0, 1),  s = 3 t^2 - 2 t^3,
    T = S (1 + 2 (S + o) / m),

with S the shadow's size, o the length of its offset, m = min(w, h) of the element and a the
colour's alpha. A CSS layer of spread 0 over the same edge is

    c(d) = a * 1/2 erfc(d / (sigma sqrt 2)),  sigma = blur / 2   (S §4).

Both are a / 2 on the edge, so the layer's spread is 0. For each row this finds the blur that
makes the largest difference E = max |k - c| over d in [-2T, 2T] (step at most T / 2000)
smallest, by golden-section search on [0.1 T, 2 T], and prints T, that blur, E in steps of 255,
and E at the blur rounded to one decimal, the value the preset states. Corners are not fitted
(S §4). Standard library only, no input: run with `python3 -I fit_shadows.py`.
"""

import math

# (row, element, w, h, size S, offset (x, y), alpha a): kde-more.md K11, K12, K13.
ROWS = [
    ("K11 popover.panel (Popup.qml)", 300.0, 200.0, 8.0, (0.0, 4.0), 0.3),
    ("K12 dialog.panel (Dialog.qml)", 400.0, 250.0, 10.0, (0.0, 1.0), 0.3),
    ("K13 card.container (DefaultCardBackground.qml)", 300.0, 150.0, 18.0, (0.0, 2.0), 0.05),
]

STEPS = 2000
GOLDEN = (math.sqrt(5.0) - 1.0) / 2.0


def width(w, h, size, offset):
    m = min(w, h)
    o = math.hypot(*offset)
    return size * (1.0 + 2.0 * (size + o) / m)


def kirigami(d, t_width, alpha):
    t = min(max(d / t_width + 0.5, 0.0), 1.0)
    return alpha * (1.0 - (3.0 * t * t - 2.0 * t * t * t))


def css(d, blur, alpha):
    sigma = blur / 2.0
    return alpha * 0.5 * math.erfc(d / (sigma * math.sqrt(2.0)))


def error(blur, t_width, alpha):
    step = t_width / STEPS
    worst = 0.0
    for i in range(-2 * STEPS, 2 * STEPS + 1):
        d = i * step
        worst = max(worst, abs(kirigami(d, t_width, alpha) - css(d, blur, alpha)))
    return worst


def fit(t_width, alpha):
    lo, hi = 0.1 * t_width, 2.0 * t_width
    x1 = hi - GOLDEN * (hi - lo)
    x2 = lo + GOLDEN * (hi - lo)
    e1, e2 = error(x1, t_width, alpha), error(x2, t_width, alpha)
    while hi - lo > 1e-6:
        if e1 < e2:
            hi, x2, e2 = x2, x1, e1
            x1 = hi - GOLDEN * (hi - lo)
            e1 = error(x1, t_width, alpha)
        else:
            lo, x1, e1 = x1, x2, e2
            x2 = lo + GOLDEN * (hi - lo)
            e2 = error(x2, t_width, alpha)
    blur = (lo + hi) / 2.0
    return blur, error(blur, t_width, alpha)


def main():
    print("row\tT\tbest blur\terror (steps of 255)\tstated blur\terror there (steps of 255)")
    for name, w, h, size, offset, alpha in ROWS:
        t_width = width(w, h, size, offset)
        blur, worst = fit(t_width, alpha)
        stated = round(blur, 1)
        at_stated = error(stated, t_width, alpha)
        print(
            f"{name}\t{t_width:.2f}\t{blur:.2f}\t{worst * 255:.2f}\t{stated:.1f}\t{at_stated * 255:.2f}"
        )


if __name__ == "__main__":
    main()
