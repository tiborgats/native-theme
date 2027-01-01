#!/usr/bin/env python3
"""The shadows of GNOME, Windows and macOS as the model's layers, fitted to our captures.

usage: python3 fit_shadows_desktops.py [name ...]     (numpy, scipy, Pillow; no -I when scipy is in the user site)

The counterpart of fit_shadows.py (KDE). Here the layers are fitted as the model draws them, the whole
panel at once: the box grown by the spread, moved, blurred with sigma = blur / 2, the layers over each
other (fits/shadow.py). Inputs: fits/shadow-*.png, cut from the captures by fits/cutouts.py.

For each part it prints
  fitted  the layers of the least greatest difference: (alpha, blur, spread, down)
  stated  the layers of fits.md, and what they leave
Differences are in steps of 255 of the shadow's alpha: greatest (and its pixel), root mean square, over
every pixel outside the part that shows the shadow alone. macOS draws a line one pixel wide round a panel;
it is one layer with spread 1 and no blur, read from the four straight sides and left out of the fit.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.optimize import least_squares

sys.path.insert(0, str(Path(__file__).resolve().parent / "fits"))
from shadow import blurred, layers_alpha  # noqa: E402

FITS = Path(__file__).resolve().parent / "fits"
SCALE = np.array([0.05, 3, 2, 2])
LOW, HIGH = np.array([0, 0.02, -40, -40]), np.array([1, 120, 40, 60])


def read(name):
    return np.asarray(Image.open(FITS / f"shadow-{name}.png").convert("RGBA")).astype(float)


def outside(box, radius, shape, grow=0.0):
    """The pixels no part of the box, grown, covers."""
    grown = (box[0] - grow, box[1] - grow, box[2] + grow, box[3] + grow)
    return blurred(grown, radius + grow, 0, shape[1], shape[0]) < 1e-3


def fit(alpha, mask, box, radius, starts, under=()):
    """Least squares from each start, then the greatest differences pressed down; the best by its greatest."""
    best = None
    for start in starts:
        n = len(start)

        def error(p):
            layers = list(under) + [tuple(layer) for layer in p.reshape(n, 4)]
            return (layers_alpha(box, radius, layers, alpha.shape[1], alpha.shape[0]) * 255 - alpha)[mask]

        limits = dict(bounds=(np.tile(LOW, n), np.tile(HIGH, n)), x_scale=np.tile(SCALE, n), diff_step=1e-4, max_nfev=60)
        first = least_squares(error, np.array(start, float).ravel(), **limits).x
        second = least_squares(lambda p: np.sign(error(p)) * np.abs(error(p)) ** 3, first, **limits).x
        for p in (first, second):
            greatest = np.abs(error(p)).max()
            if best is None or greatest < best[0]:
                best = (greatest, p.reshape(n, 4))
    return best[1]


def report(kind, alpha, mask, box, radius, layers):
    drawn = layers_alpha(box, radius, [tuple(layer) for layer in layers], alpha.shape[1], alpha.shape[0]) * 255
    error = np.where(mask, drawn - alpha, 0)
    y, x = np.unravel_index(np.abs(error).argmax(), error.shape)
    shown = "  ".join("({:.3g}, {:.4g}, {:.3g}, {:.4g})".format(*layer) for layer in layers)
    print(f"  {kind:7} {shown}")
    print(f"          greatest {abs(error[y, x]):.2f} at x {x}, y {y}; rms {np.sqrt((error[mask] ** 2).mean()):.2f};"
          f" strongest seen {alpha[mask].max():.0f}", flush=True)
    return error


# ---------------------------------------------------------------- GNOME: the render nodes state the layers
GNOME = {
    "gnome-window-active": ((25, 25, 585, 385), 15, [(0.15, 14, 5, 0), (0.1, 5, 2, 0), (0.05, 0, 1, 0)]),
    "gnome-window-inactive": ((25, 25, 585, 385), 15, [(0.08, 10, 5, 0), (0.05, 0, 1, 0)]),
    "gnome-window-active-contrast": ((25, 25, 585, 385), 15, [(0.15, 14, 5, 0), (0.1, 5, 2, 0), (0.8, 0, 1, 0)]),
    "gnome-dialog": ((50, 50, 410, 250), 15, [(0x08 / 255, 14, 2, 0), (0x1A / 255, 5, 2, 0), (0x0D / 255, 0, 1, 0)]),
    "gnome-menu": ((23, 33, 174, 321), 15, [(0x0D / 255, 0, 1, 0), (0x17 / 255, 5, 1, 1), (0x0D / 255, 14, 3, 2)]),
    "gnome-card": ((40, 40, 240, 120), 12, [(0x08 / 255, 0, 1, 0), (0x12 / 255, 3, 1, 1), (0x08 / 255, 6, 2, 2)]),
}


def gnome(name):
    box, radius, stated = GNOME[name]
    if "window" in name:
        alpha = 255 - (read(f"{name}-on-white") - read(f"{name}-on-black"))[:, :, 0]
    elif name == "gnome-menu":
        alpha = read(name)[:, :, 3]
    else:
        red = read(name)[:, :, 0]
        ground = red[0, 0]
        alpha = 255 * (1 - red / ground)
    mask = outside(box, radius, alpha.shape)
    if name == "gnome-menu":
        mask[:60] = False  # the arrow
    report("stated", alpha, mask, box, radius, stated)


# ---------------------------------------------------------------- Windows
ONE = [[(0.14, 10, 0, 5)], [(0.2, 20, -3, 8)]]
TWO = [[(0.1, 10, 0, 2), (0.15, 40, -2, 30)]]
DIALOG_TRIED = [
    [[(0.3, 40, 0, 20)]],
    [[(0.05, 6, 0, 1), (0.1, 16, 0, 8), (0.14, 50, 0, 32)], [(0.2, 12, 1.5, 2), (0.16, 23, 0, 28), (0.16, 90, -10, 55)]],
]
WINDOWS = {
    "tooltip": (4, [[(0.14, 6, 0, 4)]], {"light": [(0.13, 6, -0.6, 3.8)], "dark": [(0.24, 6, -0.6, 3.8)]}),
    "menu": (8, ONE, {"light": [(0.14, 12, -1.8, 8.7)], "dark": [(0.27, 12, -1.8, 8.7)]}),
    "flyout": (8, ONE, {"light": [(0.14, 11.4, -1.1, 7.8)], "dark": [(0.26, 11.4, -1.1, 7.8)]}),
    "list": (8, ONE, {"light": [(0.14, 12, -1.8, 8.7)], "dark": [(0.27, 12, -1.8, 8.7)]}),
    "dialog": (8, TWO, {"light": [(0.093, 12, 1.8, 3), (0.13, 39, -1.4, 37)],
                        "dark": [(0.22, 12, 2, 2.3), (0.27, 38, -1.4, 36)]}),
}
# The control that opened the panel shows in the capture.
ANCHOR = {"tooltip": (40, 78, 115, 128), "menu": (60, 152, 135, 198), "flyout": (60, 104, 135, 149)}


def windows(name):
    _, look, part = name.split("-")
    radius, starts, stated = WINDOWS[part]
    grey = read(name)[:, :, 0]
    height, width = grey.shape
    box = (48, 48, width - 48, height - 48)
    ground = 178.0 if part == "dialog" else 255.0
    alpha = 255 * (1 - grey / ground)
    # A line one pixel wide belongs to the dialog's border, outside its fill.
    mask = outside(box, radius, alpha.shape, 1 if part == "dialog" else 0)
    if part == "tooltip":
        x0, y0, x1, y1 = ANCHOR[part]
        mask[80] = False  # the button's upper edge, its sides and what stands under it
        mask[80:, 42:48] = mask[80:, 106:112] = False
        mask[88:] = False
    elif part in ANCHOR:
        x0, y0, x1, y1 = ANCHOR[part]
        mask[y0:y1, x0:x1] = False
    elif part == "list":
        mask[:20] = False
        mask[:, :12] = False
    for layers in DIALOG_TRIED if part == "dialog" else ():
        report("tried", alpha, mask, box, radius, fit(alpha, mask, box, radius, layers))
    report("fitted", alpha, mask, box, radius, fit(alpha, mask, box, radius, starts))
    report("stated", alpha, mask, box, radius, stated[look])


# ---------------------------------------------------------------- macOS
LARGE, SMALL, TIP = [[(0.4, 40, 0, 18)]], [[(0.27, 16, 0, 4)]], [[(0.2, 8, 0, 2)]]
WINDOW_BOX = {"15": (100, 100, 580, 408), "26": (100, 100, 580, 412)}
MACOS = {
    "window-key": (None, (10, 16.5), LARGE, {"light": (0.4, 40, 0, 18), "dark": (0.7, 40, 0, 18)}),
    "window-not-key": (None, (10, 16.5), [[(0.25, 24, 0, 8)]], {"light": (0.25, 24, 0, 8), "dark": (0.45, 24, 0, 8)}),
    "alert": ((40, 40, 300, "h-40"), (10, 26), LARGE, {"light": (0.4, 40, 0, 18), "dark": (0.7, 40, 0, 18)}),
    "sheet": ((40, 40, 300, "h-40"), (10, 26), LARGE, {"light": (0.26, 40, 0, 18), "dark": (0.46, 40, 0, 18)}),
    "menu": ((40, 40, None, "h-40"), (5, 12), SMALL, {"light": (0.25, 16, 0, 4), "dark": (0.31, 16, 0, 4)}),
    "popover": ((53, 53, 253, 153), (10, 21), SMALL, {"light": (0.25, 16, 0, 4), "dark": (0.3, 16, 0, 4)}),
    "tooltip": ((40, 40, 293, "h-40"), (0, 0), TIP, {"light": (0.2, 8, 0, 2), "dark": (0.25, 8, 0, 2)}),
}
MENU_RIGHT = {"15": 107, "26": 111}


def macos(name):
    system, look, part = name.split("-", 2)
    system = system[5:]
    box, radii, starts, stated = MACOS[part]
    radius = radii[system == "26"]
    alpha = read(name)[:, :, 3]
    height = alpha.shape[0]
    box = WINDOW_BOX[system] if box is None else tuple(
        MENU_RIGHT[system] if v is None else height - 40 if v == "h-40" else v for v in box)
    # Left out: the line, and at macOS 26's corners what its own curve and soft edge change.
    mask = outside(box, max(radius - 5, 0) if system == "26" else radius, alpha.shape, 1)
    if part == "popover":
        mask[103:] = False  # the arrow is below
    layers = fit(alpha, mask, box, radius, starts)
    error = report("fitted", alpha, mask, box, radius, layers)
    report("stated", alpha, mask, box, radius, [stated[look]])
    under = layers_alpha(box, radius, [stated[look]], alpha.shape[1], height)
    middle_x, middle_y = (box[0] + box[2]) // 2 - (20 if part == "popover" else 0), (box[1] + box[3]) // 2
    line = [1 - (1 - alpha[y, x] / 255) / (1 - under[y, x])
            for y, x in ((box[1] - 1, middle_x), (box[3], middle_x), (middle_y, box[0] - 1))]
    print("  line    alpha above {:.3f}, below {:.3f}, left {:.3f}".format(*line), flush=True)


# ---------------------------------------------------------------- macOS 15's controls
PAIR = [[(0.07, 0.1, 0.9, 0), (0.2, 1, 0.2, 1)], [(0.15, 0.1, 1, 0), (0.9, 2, -1.5, 1)],
        [(0.1, 1, 0, 0), (0.3, 1.5, -0.5, 1)], [(0.9, 3, -2.4, -0.5), (1, 2.1, -3.1, 2.8)]]
CONTROLS = {
    "macos15-light-push": ((8, 8, 70, 28), 5), "macos15-dark-push": ((8, 8, 70, 28), 5),
    "macos15-dark-checkbox-off": ((8, 8, 22, 22), 3.5), "macos15-light-segment": ((8, 8, 200, 28), 5),
}
CONTROL_STATED = {
    "macos15-light-push": [(0.96, 2.95, -2.44, -0.56), (1, 2.15, -3.16, 2.8)],
    "macos15-dark-push": [(1, 2.54, -2.48, -0.86), (1, 2.08, -2.56, 1.94)],
    "macos15-dark-checkbox-off": [(0.26, 0.88, 0.16, 0.05), (0.1, 0.77, 0.04, 1.04)],
    "macos15-light-segment": [(0.15, 0, 1, 0), (1, 2.05, -1.46, 1.04)],
}


def control(name):
    box, radius = CONTROLS[name]
    picture = read(name)
    alpha = picture[:, :, 3]
    ys, xs = np.mgrid[0:alpha.shape[0], 0:alpha.shape[1]]
    out = (ys < box[1]) | (ys >= box[3]) | (xs < box[0]) | (xs >= box[2])
    # The shadow alone is black; where the part covers a pixel it is lighter.
    mask = (picture[:, :, :3].max(axis=2) == 0) & (out | (alpha > 0))
    if "checkbox" in name:
        mask[:, 15:] = False
    straight = out & ((ys >= box[1] + 6) & (ys < box[3] - 6) | (xs >= box[0] + 6))
    for kind, layers in (("fitted", fit(alpha, mask, box, radius, PAIR)), ("stated", CONTROL_STATED.get(name))):
        if layers is not None:
            error = report(kind, alpha, mask, box, radius, layers)
            print(f"          along the straight sides {np.abs(error[straight & mask]).max():.2f}", flush=True)


NAMES = list(GNOME)
NAMES += [f"windows-{look}-{part}" for look in ("light", "dark") for part in WINDOWS]
NAMES += [f"macos{s}-{look}-{part}" for s in ("15", "26") for look in ("light", "dark") for part in MACOS]
NAMES += list(CONTROLS)


def main():
    for name in sys.argv[1:] or NAMES:
        print(name)
        (gnome if name in GNOME else control if name in CONTROLS else windows if name.startswith("windows") else macos)(name)


if __name__ == "__main__":
    main()
