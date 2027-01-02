#!/usr/bin/env python3
"""The marks of GNOME, Windows and macOS as `MarkShape::Lines` and `Boxes`, fitted to our captures.

usage: python3 fit_marks.py [name ...]     (numpy, scipy, Pillow; no -I when scipy is in the user site)

Each picture gives the covered part of every pixel: (value - ground) / (ink - ground), ground and ink as the capture
states them (ink: the value where the mark covers a pixel wholly; for the thin marks of Windows, which cover none
wholly, the brush of its row over the ground). Lines are drawn exactly (fits/stroke.py) and their points and width
fitted, with round and with square ends; the better is stated. A third fit, round ends and round
corners, shows what the corners' mitre costs; the model does not draw it today. Inputs: fits/mark-*.png, cut by fits/cutouts.py;
the spinners are read from docs/evidence/os-probe.

Printed: the stroke's width in logical pixels, the points in the square of one by one (its side given), rounded as
fits.md states them, and in logical pixels from the square's centre; then the greatest difference of the rounded
values over all pixels, as steps of 255 of the covered part, with the root mean square.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.optimize import least_squares

sys.path.insert(0, str(Path(__file__).resolve().parent / "fits"))
from coverage import coverage  # noqa: E402
from stroke import drawn  # noqa: E402

FITS = Path(__file__).resolve().parent / "fits"


def read(name):
    return np.asarray(Image.open(FITS / f"mark-{name.split()[0]}.png").convert("RGBA")).astype(float)


# name: (channel, ground, ink, scale, centre of the square in the cut-out's pixels, side of the square in logical
# pixels, the start's points from the centre, the start's width, symmetric across)
# ground "rows": the box's own vertical gradient, read in the column beside the mark.
CHECK = [(-4, 0), (-1.2, 2.8), (4, -3.5)]
DOWN = [(-4, -2), (0, 2), (4, -2)]
LINES = {
    "gnome-check": (0, 53, 255, 1, (10, 10), 20, CHECK, 2, False),
    "gnome-menu-check": (0, 255, 51, 1, (10, 10), 20, CHECK, 2, False),
    "gnome-arrow": (0, 250, 110, 1, (10, 10), 16, DOWN, 2, True),
    "gnome-row-arrow": (0, 255, 143, 1, (10, 10), 16, DOWN, 2, True),
    "windows-check": (0, 0, 255, 1, (10, 10), 12, CHECK, 1, False),
    # The secondary text brush over the menu, #9e000000 and #c5ffffff: at scale 2 the glyph covers pixels wholly, and
    # they are 95 (fits.md M6). Light ink on a dark ground is drawn heavier, so the dark pictures give a wider line.
    "windows-menu-check": (0, 249, 94.7, 1, (8, 8), 12, CHECK, 1, False),
    "windows-menu-check-200": (0, 249, 94.7, 2, (16, 16), 12, CHECK, 1, False),
    "windows-menu-check-dark": (0, 44, 207, 1, (8, 8), 12, CHECK, 1, False),
    "windows-menu-check-contrast": (0, 32, 255, 1, (8, 8), 12, CHECK, 1, False),
    # The submenu's arrow points right; it is turned to point down, as `marks.arrow` does.
    "windows-submenu-arrow": (0, 249, 94.7, 1, (8, 8), 12, DOWN, 1, True),
    "windows-submenu-arrow-200": (0, 249, 94.7, 2, (16, 16), 12, DOWN, 1, True),
    "windows-field-arrow": (0, 255, 97, 1, (8, 8), 12, DOWN, 1, True),
    "windows-expander-arrow": (0, 251, 26.6, 1, (9, 9), 12, DOWN, 1, True),
    "macos15-check": (0, "rows", 255, 1, (7, 7), 14, CHECK, 2, False),
    "macos15-disclosure": (3, 0, 255, 1, (6.5, 6.5), 13, [(-2, -4), (2, 0), (-2, 4)], 1.5, False),
    "macos26-check": (0, 0, 255, 2, (16, 16), 16, CHECK, 2, False),
    "macos26-combo-arrow": (0, 235, 36, 2, (13, 11), 16, DOWN, 1.5, True),
}


def covered(name):
    channel, ground, ink, *_ = LINES[name]
    a = read(name)[:, :, channel]
    if ground == "rows":
        ground = a[:, 1:2]  # every row's own, in the second column, left of the mark
    if name.startswith("windows-submenu-arrow"):
        a = a.T
    return (a - ground) / (ink - ground)


def line_fit(name):
    _, _, _, scale, centre, side, start, width, symmetric = LINES[name]
    seen = covered(name)
    use = np.ones(seen.shape, bool)
    if name == "gnome-check" or name == "windows-check":
        # The box's own corners are not the mark.
        yy, xx = np.mgrid[0:seen.shape[0], 0:seen.shape[1]]
        use = (abs(xx + 0.5 - centre[0]) < 7.5) & (abs(yy + 0.5 - centre[1]) < 7.5)
    elif name == "gnome-arrow":
        use[:, 16:] = False  # the label beside it
    elif name == "macos15-check":
        use[:, :2] = use[:, -2:] = use[:2] = use[-2:] = False
    centre = np.array(centre, float)

    def points(p):
        if symmetric:  # across, half across, top, tip
            q = [(p[0] - p[1], p[2]), (p[0], p[3]), (p[0] + p[1], p[2])]
        else:
            q = np.reshape(p[:-1], (-1, 2))
        return np.array(q, float)

    if symmetric:
        first = [0, start[2][0], start[0][1], start[1][1], width]
    else:
        first = [v for point in start for v in point] + [width]
    best = None
    for round_ends, round_corners in ((False, False), (True, False), (True, True)):
        def error(p):
            return (drawn(centre + points(p) * scale, max(p[-1], 0.2) * scale, round_ends, seen.shape, round_corners)
                    - seen)[use] * 255

        one = least_squares(error, first, diff_step=1e-4, x_scale=0.3).x
        two = least_squares(lambda p: np.sign(error(p)) * np.abs(error(p)) ** 3, one, diff_step=1e-4, x_scale=0.3,
                            max_nfev=60).x
        greatest, p = min(((np.abs(error(p)).max(), p) for p in (one, two)), key=lambda v: v[0])
        print(f"    {'round ' if round_ends else 'square'} ends, {'round ' if round_corners else 'mitred'} corner:"
              f" greatest {greatest:.1f}, rms {np.sqrt((error(p) ** 2).mean()):.1f}, width {p[-1]:.2f}", flush=True)
        if round_corners:
            rounded_too = (greatest, round_ends, p)
        elif best is None or greatest < best[0]:
            best = (greatest, round_ends, p)
    for label, (_, round_ends, p) in (("stated", best), ("with round corners", rounded_too)):
        unit = np.round(points(p) / side + 0.5, 3)
        stroke = round(float(p[-1]), 2)
        error = ((drawn(centre + (unit - 0.5) * side * scale, stroke * scale, round_ends, seen.shape,
                        label != "stated") - seen) * use) * 255
        y, x = np.unravel_index(np.abs(error).argmax(), error.shape)
        print(f"  {label}: square {side}, width {stroke}, {'round' if round_ends else 'square'} ends, "
              + "  ".join(f"[{x:g}, {y:g}]" for x, y in unit)
              + "; from the centre " + "  ".join(f"({x:.2f}, {y:.2f})" for x, y in points(p)))
        print(f"      greatest {abs(error[y, x]):.1f} at x {x}, y {y} (seen {seen[y, x] * 255:.0f}); rms"
              f" {np.sqrt((error[use] ** 2).mean()):.1f}", flush=True)


# ---------------------------------------------------------------- mixed marks: one box with a corner radius
# name: (channel, ground, ink, scale, centre, side of the square)
BOXES = {
    "gnome-mixed": (0, 53, 255, 1, (10, 10), 20),
    "windows-mixed": (0, 0, 255, 1, (10, 10), 12),
    "macos15-mixed": (0, "rows", 255, 1, (7, 7), 14),
    "macos26-mixed": (0, 0, 255, 2, (16, 16), 16),
}


def rounded(x0, y0, x1, y1, r):
    r = min(max(r, 0), (x1 - x0) / 2, (y1 - y0) / 2)
    if r < 1e-3:
        return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    a = np.linspace(0, np.pi / 2, 17)
    return np.concatenate([
        np.stack([x1 - r + r * np.sin(a), y0 + r - r * np.cos(a)], 1), np.stack([x1 - r + r * np.cos(a), y1 - r + r * np.sin(a)], 1),
        np.stack([x0 + r - r * np.sin(a), y1 - r + r * np.cos(a)], 1), np.stack([x0 + r - r * np.cos(a), y0 + r - r * np.sin(a)], 1)])


def box_fit(name):
    channel, ground, ink, scale, centre, side = BOXES[name]
    a = read(name)[:, :, channel]
    if ground == "rows":
        ground = a[:, 1:2]
    seen = (a - ground) / (ink - ground)
    yy, xx = np.mgrid[0:seen.shape[0], 0:seen.shape[1]]
    reach = side * scale * (0.62 if name == "windows-mixed" else 0.37)
    use = (abs(xx + 0.5 - centre[0]) < reach) & (abs(yy + 0.5 - centre[1]) < reach)

    def picture(p):
        cx, cy, w, h, r = p[:5]
        return coverage(rounded(centre[0] + (cx - w / 2) * scale, centre[1] + (cy - h / 2) * scale,
                                centre[0] + (cx + w / 2) * scale, centre[1] + (cy + h / 2) * scale, r * scale),
                        seen.shape[1], seen.shape[0])

    def error(p):
        return ((picture(p) - seen)[use]) * 255

    best = None
    for w, h, r in ((8, 2, 1), (8, 1.3, 0), (6, 2, 1), (10, 3.5, 1.5)):
        p = least_squares(error, [0, 0, w, h, r], diff_step=1e-4, x_scale=0.3,
                          bounds=([-3, -3, 1, 0.3, 0], [3, 3, 14, 8, 4])).x
        if best is None or np.abs(error(p)).max() < np.abs(error(best)).max():
            best = p
    cx, cy, w, h, r = best
    box = np.round(np.array([cx - w / 2, cy - h / 2, w, h]) / side + [0.5, 0.5, 0, 0], 3)
    corner = round(float(min(r, h / 2)) / side, 3)
    left, top, wide, high = box
    shown = [(left + wide / 2 - 0.5) * side, (top + high / 2 - 0.5) * side, wide * side, high * side, corner * side]
    print(f"  centre ({cx:.2f}, {cy:.2f}), {w:.2f} x {h:.2f}, corner radius {min(r, h / 2):.2f}")
    print(f"  stated: square {side}, box [{left:g}, {top:g}, {wide:g}, {high:g}], corner radius {corner:g}")
    print(f"  greatest {np.abs(error(shown)).max():.1f}; rms {np.sqrt((error(shown) ** 2).mean()):.1f}", flush=True)


# ---------------------------------------------------------------- the pop-up button's double chevron
# name: (channel, ground, ink, scale, centre, side)
DOUBLE = {"macos15-popup": (0, "rows", 255, 1, (8, 8), 16), "macos26-popup": (3, 20, 219, 2, (10, 20), 16)}


def double_fit(name):
    channel, ground, ink, scale, centre, side = DOUBLE[name]
    a = read(name)[:, :, channel]
    if ground == "rows":
        ground = np.median(a[:, [2, 3, -4, -3]], axis=1)[:, None]
    seen = (a - ground) / (ink - ground)
    use = np.ones(seen.shape, bool)
    if name == "macos15-popup":
        use[:2] = use[-2:] = False
        use[:, :3] = use[:, -3:] = False

    def chevrons(p):
        cx, half, upper_end, upper_tip, lower_end, lower_tip = p[:6]
        return [np.array([(cx - half, end), (cx, tip), (cx + half, end)])
                for end, tip in ((upper_end, upper_tip), (lower_end, lower_tip))]

    def error(p, round_ends, round_corners=False):
        picture = sum(drawn(np.array(centre) + line * scale, max(p[6], 0.2) * scale, round_ends, seen.shape, round_corners)
                      for line in chevrons(p))
        return ((picture - seen) * use) * 255

    best = None
    for kind in ((False, False), (True, False), (True, True)):
        round_ends, round_corners = kind
        start = [0, 2.5, -1.8, -4.2, 1.8, 4.2, 1.6]
        p = least_squares(lambda p: error(p, *kind).ravel(), start, diff_step=1e-4, x_scale=0.3).x
        q = least_squares(lambda p: np.sign(error(p, *kind).ravel()) * np.abs(error(p, *kind).ravel()) ** 3, p,
                          diff_step=1e-4, x_scale=0.3, max_nfev=60).x
        greatest, p = min(((np.abs(error(v, *kind)).max(), v) for v in (p, q)), key=lambda v: v[0])
        print(f"    {'round ' if round_ends else 'square'} ends, {'round ' if round_corners else 'mitred'} corner:"
              f" greatest {greatest:.1f}, rms {np.sqrt((error(p, *kind)[use] ** 2).mean()):.1f}, width {p[6]:.2f}", flush=True)
        if round_corners:
            rounded_too = (greatest, round_ends, p)
        elif best is None or greatest < best[0]:
            best = (greatest, round_ends, p)
    for label, (_, round_ends, p) in (("stated", best), ("with round corners", rounded_too)):
        units = [np.round(line / side + 0.5, 3) for line in chevrons(p)]
        stroke = round(float(p[6]), 2)
        picture = sum(drawn(np.array(centre) + (u - 0.5) * side * scale, stroke * scale, round_ends, seen.shape,
                            label != "stated") for u in units)
        left = ((picture - seen) * use) * 255
        print(f"  {label}: square {side}, width {stroke}, {'round' if round_ends else 'square'} ends, "
              + " and ".join("  ".join(f"[{x:g}, {y:g}]" for x, y in unit) for unit in units))
        print(f"      greatest {np.abs(left).max():.1f}; rms {np.sqrt((left[use] ** 2).mean()):.1f}", flush=True)


# ---------------------------------------------------------------- the spinner's spokes
EVIDENCE = Path(__file__).resolve().parent.parent / "evidence" / "os-probe"
SPOKES = {f"macos{system}-spokes-{short}": EVIDENCE / run / f"os-probe-macos-{system}" / "renders" / look
          / "progress_spinning-regular@2x.png"
          for system, run in (("14", "2026-10-11-run-38129819806"), ("15", "2026-10-14-run-38478334574"),
                              ("26", "2026-10-14-run-38478334574"))
          for look, short in (("aqua", "light"), ("darkAqua", "dark"))}


def spokes(name):
    a = np.asarray(Image.open(SPOKES[name]).convert("RGBA")).astype(float)
    alpha = a[:, :, 3]
    colour = a[:, :, 0][alpha > 40]
    size = alpha.shape[0]
    middle = size / 2
    turns = [(np.sin(k * np.pi / 4), -np.cos(k * np.pi / 4)) for k in range(8)]  # clockwise from the top

    def picture(p):
        inner, outer, width, round_part = p
        parts = []
        for dx, dy in turns:
            across = np.array([-dy, dx])
            out = np.array([dx, dy])
            shape = rounded(-width / 2, inner, width / 2, outer, round_part)
            corners = np.array([middle + x * across + y * out for x, y in np.asarray(shape, float)])
            parts.append(coverage(corners, size, size))
        return np.array(parts)

    def solve(p):
        parts = picture(p).reshape(8, -1)
        strength = np.linalg.lstsq(parts.T, alpha.ravel(), rcond=None)[0]
        return strength, strength @ parts - alpha.ravel()

    p = least_squares(lambda p: solve(p)[1], [16, 32, 8, 3.9], diff_step=1e-3, x_scale=1,
                      bounds=([5, 20, 3, 0], [22, 40, 12, 6])).x
    strength, error = solve(p)
    diameter = 2 * p[1]
    print(f"  colour {sorted(set(colour.astype(int).tolist()))[:4]}; outer diameter {diameter / 2:.2f} pt; length"
          f" {(p[1] - p[0]) / 2:.2f} pt = {(p[1] - p[0]) / diameter:.3f}; width {p[2] / 2:.2f} pt = {p[2] / diameter:.3f};"
          f" ends' radius {min(p[3], p[2] / 2) / 2:.2f} pt")
    print("  alpha, clockwise from the top: " + ", ".join(f"{v:.1f}" for v in strength))
    print("  as parts of the strongest:     " + ", ".join(f"{v / strength.max():.2f}" for v in strength))
    centres = [alpha[int(round(middle + 24 * dy - 0.5)), int(round(middle + 24 * dx - 0.5))] for dx, dy in turns]
    print("  the capture at each spoke's middle: " + ", ".join(f"{v:.0f}" for v in centres))
    y, x = np.unravel_index(np.abs(error).argmax(), alpha.shape)
    print(f"  greatest {np.abs(error).max():.1f} of {alpha.max():.0f} at x {x}, y {y} (seen {alpha[y, x]:.0f}); rms {np.sqrt((error ** 2).mean()):.1f}", flush=True)


def main():
    for name in sys.argv[1:] or [*LINES, *BOXES, *DOUBLE, *SPOKES]:
        print(name)
        (line_fit if name in LINES else box_fit if name in BOXES else double_fit if name in DOUBLE else spokes)(name)


if __name__ == "__main__":
    main()
