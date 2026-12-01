"""K-G2 first bullet: a text-only QMenu (Hide / Edit, Ctrl+E / Mark), default menu font, under
breeze with whatever breezerc the scheme's folder holds (run with "weak": MenuItemDrawStrongFocus=
false; with "light": the default). Args: <scheme> [rtl].
States: rest, hovered (pointer on Edit), pressed (left button held on Edit). For the Edit item:
every pixel that differs from the rest-state pixel at the same place (so the text, the same in all
states, drops out unless its colour changes), grouped by row and by column, with its colours; and
the text's ink bounding box at rest. Every line is a pixel read back from QMenu.grab() or a number
Qt returned."""
import sys
from collections import Counter, defaultdict

from PySide6.QtCore import QPoint, QRect, Qt
from PySide6.QtGui import QKeySequence
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication, QMenu

from pc import SCHEME, cfg, cfg_hex, header, hexc, ink_columns, out, px, wait
import os

RTL = len(sys.argv) > 2 and sys.argv[2] == "rtl"
app = QApplication(sys.argv[:1])
if RTL:
    app.setLayoutDirection(Qt.RightToLeft)
header(app)
brc = os.path.join(os.environ["XDG_CONFIG_HOME"], "breezerc")
out("breezerc:", open(brc).read().replace("\n", " | ") if os.path.exists(brc) else "(none)", "| RTL", RTL)
cp = cfg()
out(f"cfg [Colors:View] DecorationFocus {cfg_hex(cp, 'Colors:View', 'DecorationFocus')} DecorationHover {cfg_hex(cp, 'Colors:View', 'DecorationHover')}")
menu = QMenu()
a_hide = menu.addAction("Hide")
a_edit = menu.addAction("Edit")
a_edit.setShortcut(QKeySequence("Ctrl+E"))
a_mark = menu.addAction("Mark")
menu.popup(QPoint(200, 200))
wait(600)
g = menu.actionGeometry(a_edit)
out(f"menu {menu.width()}x{menu.height()} | Edit actionGeometry {g.getRect()} | font {menu.font().toString()}")

QTest.mouseMove(menu, QPoint(menu.width() + 40, menu.height() + 40))
wait(600)
rest = menu.grab().toImage()
panel = px(rest, g.left() + 8, g.center().y())
cols, rows = ink_columns(rest, QRect(g.left() + 1, g.top() + 1, g.width() - 2, g.height() - 2), panel)
out(f"rest: panel {panel} | text+shortcut ink bbox x={cols[0]}..{cols[-1]} y={rows[0]}..{rows[-1]}")


def changed(img, tag):
    diffs = []
    for y in range(max(0, g.top() - 3), min(img.height(), g.bottom() + 4)):
        for x in range(0, img.width()):
            a, b = img.pixelColor(x, y), rest.pixelColor(x, y)
            if a != b:
                diffs.append((x, y, hexc(a)))
    out(f"{tag}: activeAction {menu.activeAction().text() if menu.activeAction() else None} | pixels changed vs rest: {len(diffs)}")
    if not diffs:
        return
    xs = [d[0] for d in diffs]
    ys = [d[1] for d in diffs]
    out(f"{tag}: changed bbox x={min(xs)}..{max(xs)} y={min(ys)}..{max(ys)} | colours {Counter(d[2] for d in diffs).most_common(6)}")
    byrow = defaultdict(list)
    for x, y, c in diffs:
        byrow[y].append((x, c))
    for y in sorted(byrow):
        r = sorted(byrow[y])
        out(f"{tag}: row y={y}: {len(r)} px x={r[0][0]}..{r[-1][0]} colours {Counter(c for _, c in r).most_common(3)}")
    bycol = defaultdict(list)
    for x, y, c in diffs:
        bycol[x].append((y, c))
    full = [x for x in sorted(bycol) if len(bycol[x]) >= g.height() - 4]
    out(f"{tag}: columns changed over (nearly) the whole item height: {full}")
    out(f"{tag}: fill sample at ({g.left() + 8},{g.center().y()}) {px(img, g.left() + 8, g.center().y())};"
        f" row y={g.center().y()} x={g.left() - 1}..{g.left() + 6}: {[px(img, x, g.center().y()) for x in range(g.left() - 1, g.left() + 7)]};"
        f" x={g.right() - 6}..{g.right() + 1}: {[px(img, x, g.center().y()) for x in range(g.right() - 6, g.right() + 2)]}")


QTest.mouseMove(menu, g.center())
wait(800)
changed(menu.grab().toImage(), "hover")
QTest.mousePress(menu, Qt.LeftButton, Qt.NoModifier, g.center())
wait(600)
changed(menu.grab().toImage(), "pressed")
QTest.mouseMove(menu, QPoint(menu.width() + 40, menu.height() + 40))
wait(300)
QTest.mouseRelease(menu, Qt.LeftButton, Qt.NoModifier, QPoint(menu.width() + 40, menu.height() + 40))
wait(300)
out("done")
