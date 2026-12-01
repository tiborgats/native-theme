"""K-MS: the shortcut column of a real QMenu under breeze, offscreen.

Args: <scheme> <point size>. The menu's font is Noto Sans Bold at that size, so the glyph stems
hold fully covered pixels (glyph cores). Items: "HEH" with shortcut Ctrl+H, "HEM" disabled with
shortcut Ctrl+M, "Mark" (no shortcut). States: rest (pointer off the menu), hovered (pointer on
HEH, no button), pressed (left button held on HEH), the disabled item at rest and with the
pointer on it. Per state and region (label, shortcut): the item's background next to the ink, the
glyph-core colour (the most frequent colour among the pixels at least 85 % as far from the
background as the farthest one), how many pixels have it, and the next colours. Every line is a
pixel read back from QMenu.grab() or a number Qt returned, except lines marked "computed".
"""
import sys

from PySide6.QtCore import QPoint, QRect, Qt
from PySide6.QtGui import QFont, QKeySequence, QPalette
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QMenu

from pc import SCHEME, cfg, cfg_hex, core_colour, header, hexc, ink_columns, out, palette_dump, px, runs, wait

PT = int(sys.argv[2]) if len(sys.argv) > 2 else 36
app = QApplication(sys.argv[:1])
header(app)
cp = cfg()
out(f"cfg [Colors:Window] ForegroundInactive {cfg_hex(cp, 'Colors:Window', 'ForegroundInactive')}"
    f" | [Colors:View] DecorationFocus {cfg_hex(cp, 'Colors:View', 'DecorationFocus')} DecorationHover {cfg_hex(cp, 'Colors:View', 'DecorationHover')}")

menu = QMenu()
f = QFont("Noto Sans", PT)
f.setBold(True)
menu.setFont(f)
a1 = menu.addAction("HEH")
a1.setShortcut(QKeySequence("Ctrl+H"))
a2 = menu.addAction("HEM")
a2.setShortcut(QKeySequence("Ctrl+M"))
a2.setEnabled(False)
a3 = menu.addAction("Mark")
menu.popup(QPoint(100, 100))
wait(600)
out(f"menu visible {menu.isVisible()} size {menu.width()}x{menu.height()} font {menu.font().toString()} isActiveWindow {menu.isActiveWindow()}")
palette_dump(menu.palette(), "menu palette")


def regions(img, act, tag):
    g = menu.actionGeometry(act)
    bgx, cy = g.left() + 8, g.center().y()
    bg = px(img, bgx, cy)
    inner = QRect(g.left() + 3, g.top() + 3, g.width() - 6, g.height() - 6)
    cols, rows = ink_columns(img, inner, bg)
    rs = runs(cols, gap=1)
    # the widest blank gap separates the label from the shortcut
    gaps = [(rs[i + 1][0] - rs[i][1], i) for i in range(len(rs) - 1)]
    out(f"{tag}: actionGeometry {g.getRect()} | background sample ({bgx},{cy}) {bg} | ink column runs {rs}")
    if not gaps:
        out(f"{tag}: only one ink run")
        return
    _, gi = max(gaps)
    lab = QRect(rs[0][0], inner.top(), rs[gi][1] - rs[0][0] + 1, inner.height())
    sc = QRect(rs[gi + 1][0], inner.top(), rs[-1][1] - rs[gi + 1][0] + 1, inner.height())
    gx = (rs[gi][1] + rs[gi + 1][0]) // 2
    bg_gap = px(img, gx, cy)
    out(f"{tag}: background in the gap between label and shortcut ({gx},{cy}) {bg_gap}; right of the shortcut"
        f" ({min(g.right() - 3, rs[-1][1] + 3)},{cy}) {px(img, min(g.right() - 3, rs[-1][1] + 3), cy)}")
    for nm, r, b in [("label", lab, bg), ("shortcut", sc, bg_gap)]:
        res = core_colour(img, r, b)
        if res is None:
            out(f"{tag} {nm}: no ink")
            continue
        c, n, dmax, top = res
        out(f"{tag} {nm}: x={r.left()}..{r.right()} core {c} (count {n}) on {b}; max distance {dmax}; top {top}")


def state(tag, setup):
    setup()
    wait(700)
    img = menu.grab().toImage()
    out(f"{tag}: activeAction {menu.activeAction().text() if menu.activeAction() else None} | mouseButtons {int(app.mouseButtons().value)}")
    return img


g1 = menu.actionGeometry(a1)
g2 = menu.actionGeometry(a2)
img = state("rest", lambda: QTest.mouseMove(menu, QPoint(menu.width() + 40, menu.height() + 40)))
regions(img, a1, "rest enabled")
regions(img, a2, "rest disabled")
img = state("hover", lambda: QTest.mouseMove(menu, g1.center()))
regions(img, a1, "hover enabled")
img = state("pressed", lambda: QTest.mousePress(menu, Qt.LeftButton, Qt.NoModifier, g1.center()))
regions(img, a1, "pressed enabled")
# move away with the button still held, then release off the menu so nothing fires
QTest.mouseMove(menu, QPoint(menu.width() + 40, menu.height() + 40))
wait(300)
img = state("pointer on disabled", lambda: QTest.mouseMove(menu, g2.center()))
regions(img, a2, "pointer-on disabled")
QTest.mouseRelease(menu, Qt.LeftButton, Qt.NoModifier, QPoint(menu.width() + 40, menu.height() + 40))
wait(300)
out("done")
