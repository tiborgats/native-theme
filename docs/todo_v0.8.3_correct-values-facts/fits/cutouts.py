#!/usr/bin/env python3
"""Cuts the small pieces the fit scripts read out of the captures, losslessly.

usage: python3 -I cutouts.py <platform-measure folder> [name ...]

The captures of the October and December runs are too large for the repository; they stand in the
folder this takes (its `macos/runs/<run>/`, `windows/runs/<run>/`, `gnome/runs/<run>/`). Each row of
CUTS is (name, capture, box x0 y0 x1 y1 in its pixels); the piece goes to `<name>.png` beside this
file. Without names, all are cut. Needed again only to add a piece: the pieces are committed.
"""

import sys
from pathlib import Path

from PIL import Image

READS = "macos/runs/51618929382/os-probe-macos-26-reads/reads/controls/"
WINDOW = "macos/runs/51695951352/os-probe-macos-26-window/window/aqua/window-"
DIALOGS = "macos/runs/51712932105/os-probe-macos-26-dialogs/dialogs/aqua/"
MENUS = "macos/runs/51695951352/os-probe-macos-26-menus/menus/aqua/"

CUTS = []
# macOS 26's corner: a control's margin is 16 px at 2x, a window's region 40 px at 1x.
for size, height in (("mini", 16), ("small", 20), ("regular", 24), ("large", 28)):
    CUTS.append((f"corner-26-push-{size}", f"{READS}aqua-{size}-push-2x.png", (16, 16, 16 + height, 16 + height)))
for size, height in (("mini", 12), ("small", 14), ("regular", 16), ("large", 18)):
    box = (16, 16, 16 + height, 16 + height)
    CUTS.append((f"corner-26-checkbox-off-{size}", f"{READS}aqua-{size}-checkbox_off-2x.png", box))
    CUTS.append((f"corner-26-checkbox-on-{size}", f"{READS}aqua-{size}-checkbox_on-2x.png", box))
for name in ("plain", "toolbar_unified_compact", "toolbar_unified"):
    # The bottom corner on the left: no title bar there.
    CUTS.append((f"corner-26-window-{name}", f"{WINDOW}{name}-key-over-black.png", (40, "h-84", 84, "h-40")))
for name, source in (("alert", f"{DIALOGS}alert-buttons_3"), ("sheet", f"{DIALOGS}sheet"),
                     ("popover", f"{DIALOGS}popover-min_y"), ("menu", f"{MENUS}plain_3-rest-rest-w0")):
    for over in ("black", "white"):
        CUTS.append((f"corner-26-{name}-over-{over}", f"{source}-over-{over}.png", (37, 37, 84, 84)))


def at(value, size):
    return size + int(value[1:]) if isinstance(value, str) else value


def main():
    root, names = Path(sys.argv[1]), sys.argv[2:]
    here = Path(__file__).resolve().parent
    for name, source, (x0, y0, x1, y1) in CUTS:
        if names and name not in names:
            continue
        image = Image.open(root / source)
        w, h = image.size
        box = (at(x0, w), at(y0, h), at(x1, w), at(y1, h))
        image.crop(box).save(here / f"{name}.png", optimize=True)
        print(name, source, box)


if __name__ == "__main__":
    main()
