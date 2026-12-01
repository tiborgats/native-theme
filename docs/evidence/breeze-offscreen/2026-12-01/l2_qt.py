"""K-L2 cross-check with Qt itself: the palette's 16-bit Highlight values, and QPainter's raster
engine painting Highlight at alpha 77/255 (8-bit QColor), at alphaF 0.3 (16-bit), and the 8-bit
hex colour at alpha 77, over Base on a 1x1 ARGB32_Premultiplied image.
These are paints by Qt's engine, not by Breeze; 'computed' kcu_overlay values beside them."""
import sys
from PySide6.QtCore import Qt
from PySide6.QtGui import QColor, QImage, QPainter, QPalette
from PySide6.QtWidgets import QApplication
from pc import out, header, ov, hexc
app = QApplication(sys.argv[:1])
header(app)
pal = app.palette()
def paint(base, c):
    img = QImage(1, 1, QImage.Format_ARGB32_Premultiplied)
    img.fill(base)
    p = QPainter(img)
    p.fillRect(0, 0, 1, 1, c)
    p.end()
    return img.pixelColor(0, 0).name()
for gname, g in [("Active", QPalette.Active), ("Inactive", QPalette.Inactive)]:
    base = pal.color(g, QPalette.Base)
    hl = pal.color(g, QPalette.Highlight)
    r64 = hl.rgba64()
    out(f"{gname} Highlight {hl.name()} 16-bit ({r64.red()},{r64.green()},{r64.blue()},{r64.alpha()}) multiples of 257: "
        f"{all(v % 257 == 0 for v in (r64.red(), r64.green(), r64.blue()))} | Base {base.name()} 16-bit ({base.rgba64().red()},{base.rgba64().green()},{base.rgba64().blue()})")
    c77 = QColor(hl); c77.setAlpha(77)
    c03 = QColor(hl); c03.setAlphaF(0.3)
    c8 = QColor(hl.name()); c8.setAlpha(77)
    out(f"{gname}: QPainter paint over Base: palette colour alpha 77 -> {paint(base, c77)}; palette colour alphaF 0.3 -> {paint(base, c03)};"
        f" 8-bit #{hl.name()[1:]} alpha 77 -> {paint(base, c8)}")
    out(f"{gname}: computed kcu_overlay(8-bit hex, 77/255) {ov(base.name(), hl.name(), 77/255)}; kcu_overlay(8-bit hex, 0.3) {ov(base.name(), hl.name(), 0.3)}")
