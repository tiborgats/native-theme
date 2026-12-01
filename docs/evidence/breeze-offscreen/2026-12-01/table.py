"""K-G2 third bullet: a QTableWidget's default row height and a row's vertical inset around its
text, under breeze, offscreen, default font. Args: <scheme>.
Cells hold text with no descenders ("Cell 10", "HEH") and with descenders ("Row gy"). Per row:
rowHeight, the item's visualRect, the viewport's background, and the rows of the cell holding
ink (pixels > 40 from the cell's background), with the inset above and below. Every line is a
pixel read back from the viewport's grab() or a number Qt returned."""
import sys

from PySide6.QtCore import QRect
from PySide6.QtGui import QFontMetrics
from PySide6.QtWidgets import QApplication, QStyle, QTableWidget, QTableWidgetItem

from pc import header, ink_columns, out, px, wait

app = QApplication(sys.argv[:1])
header(app)
texts = ["Cell 10", "HEH", "Row gy"]
t = QTableWidget(len(texts), 2)
for r, s in enumerate(texts):
    t.setItem(r, 0, QTableWidgetItem(s))
    t.setItem(r, 1, QTableWidgetItem(s))
t.resize(400, 300)
t.move(100, 100)
t.show()
t.activateWindow()
wait(800)
t.clearSelection()
t.setCurrentCell(-1, -1)
wait(300)
vh = t.verticalHeader()
fm = QFontMetrics(t.font())
out(f"font {t.font().toString()} | fm height {fm.height()} ascent {fm.ascent()} descent {fm.descent()} capHeight {fm.capHeight()}")
out(f"verticalHeader defaultSectionSize {vh.defaultSectionSize()} minimumSectionSize {vh.minimumSectionSize()}"
    f" sectionResizeMode {vh.sectionResizeMode(0).name} | showGrid {t.showGrid()} | PM_HeaderDefaultSectionSizeVertical"
    f" {t.style().pixelMetric(QStyle.PM_HeaderDefaultSectionSizeVertical, None, t)}")
img = t.viewport().grab().toImage()
for r, s in enumerate(texts):
    idx = t.model().index(r, 0)
    vr = t.visualRect(idx)
    bg = px(img, vr.right() - 3, vr.center().y())
    cols, rows = ink_columns(img, QRect(vr.left(), vr.top(), vr.width(), vr.height()), bg)
    grid_y = vr.bottom() + 1
    out(f"row {r} {s!r}: rowHeight {t.rowHeight(r)} rowViewportPosition {t.rowViewportPosition(r)} | visualRect x={vr.x()} y={vr.y()}"
        f" w={vr.width()} h={vr.height()} | cell background {bg} | pixel below the rect (y={grid_y}) {px(img, vr.right() - 3, grid_y)}")
    if rows:
        out(f"row {r} {s!r}: ink rows y={rows[0]}..{rows[-1]} ({rows[-1] - rows[0] + 1} px) x={cols[0]}..{cols[-1]} | inset above"
            f" {rows[0] - vr.top()} px, below {vr.bottom() - rows[-1]} px (visualRect top {vr.top()}, bottom {vr.bottom()})")
    col = [px(img, vr.left() + 2, y) for y in range(vr.top() - 1, vr.bottom() + 3)]
    out(f"row {r}: column x={vr.left() + 2} y={vr.top() - 1}..{vr.bottom() + 2}: {' '.join(col)}")
out("done")
