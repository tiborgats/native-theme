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

# The shadows: the left half of a panel with its margin (a window's and a panel's shadow is the same on both sides).
MAC = "macos/runs/"
for system, panels in (("15", "51709888734"), ("26", "51712932105")):
    for look in ("aqua", "darkAqua"):
        short = {"aqua": "light", "darkAqua": "dark"}[look]
        for name, source, width in (
            ("window-key", f"52070988181/os-probe-macos-{system}-window/window/{look}/window-plain-key", 341),
            ("window-not-key", f"52070988181/os-probe-macos-{system}-window/window/{look}/window-plain-not_key", 341),
            ("menu", f"51695951352/os-probe-macos-{system}-menus/menus/{look}/plain_3-rest-rest-w0", 80),
            ("alert", f"{panels}/os-probe-macos-{system}-dialogs/dialogs/{look}/alert-buttons_3", 171),
            ("sheet", f"{panels}/os-probe-macos-{system}-dialogs/dialogs/{look}/sheet", 171),
            ("popover", f"{panels}/os-probe-macos-{system}-dialogs/dialogs/{look}/popover-min_y", 154),
            ("tooltip", f"52053201519/os-probe-macos-{system}-events/button-pass-events/{look}/tool_tips/tip-long", 168),
        ):
            CUTS.append((f"shadow-macos{system}-{short}-{name}", f"{MAC}{source}-layer.png", (0, 0, width, "h-0")))
for look, short in (("aqua", "light"), ("darkAqua", "dark")):
    controls = f"{MAC}51618929382/os-probe-macos-15-controls/button-pass-controls/{look}/controls/normal-layer.png"
    CUTS.append((f"shadow-macos15-{short}-push", controls, (698, 109, 738, 145)))
    CUTS.append((f"shadow-macos15-{short}-checkbox-off", controls, (14, 113, 30, 143)))
    CUTS.append((f"shadow-macos15-{short}-segment", controls, (335, 166, 361, 202)))
WINDOWS = "windows/runs/51651747874/winui-host-windows-11-arm/"
for look, short in (("L", "light"), ("D", "dark")):
    for name, source in (("tooltip", "tooltip"), ("menu", "menu_flyout"), ("flyout", "flyout"), ("list", "combobox"),
                         ("dialog", "dialog")):
        CUTS.append((f"shadow-windows-{short}-{name}", f"{WINDOWS}{look}/run1/pw3-{look}-white_{source}.png",
                     (0, 0, "w-0", "h-0")))
SHEET = "gnome/probe/out/sheet/run1/light_normal_t1/"
PASS = "gnome/runs/51634506234/gnome-passes-P1/run1/s1/"
for name, source in (("window-active", "L/adw_window__active"), ("window-inactive", "L/adw_window_all_buttons__inactive"),
                     ("window-active-contrast", "LH/adw_window__active")):
    for over in ("black", "white"):
        CUTS.append((f"shadow-gnome-{name}-on-{over}", f"{PASS}{source}.on_{over}.png", (0, 0, 306, 410)))
CUTS.append(("shadow-gnome-menu", f"{SHEET}menu__open@popup0.png", (0, 0, "w-0", "h-0")))
CUTS.append(("shadow-gnome-card", f"{SHEET}card__rest.png", (0, 0, "w-0", "h-0")))
CUTS.append(("shadow-gnome-dialog", f"{PASS}L/adw_dialog_floating__open.png", (220, 170, 450, 470)))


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
